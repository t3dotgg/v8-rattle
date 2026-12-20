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

use crate::include::v8_maybe::{Dtor, NewWithZone};
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::functional::equal_to;
use crate::lib::memory::{
    AllocatorU32, ConstructAt, ConstructAtI32Pair, allocator, allocator_traits, default_delete, unique_ptr,
};
use crate::lib::new::launder;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::type_traits::{CallWithSeed, false_type};
use crate::lib::utility::{NewPiecewiseConstructT, pair, piecewise_construct_t};
use crate::lib::vector::vector;
use crate::src::base::{hashing, small_map};
use crate::src::base::growing_circular_queue::Allocate;
use crate::src::base::lazy_instance::Construct;
use crate::src::base::small_vector::SmallVector;
use crate::src::common::globals::WasmCodePointer;
use crate::src::heap::memory_pool::Ctor;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    ConstructBasicBlock, DecomposePair, DecomposePairEmplaceDecomposable, Destroy, FlatHashMapPolicy, Transfer,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::DecomposeValue;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::Element;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    FindOrPrepareInsert, NonIterableIteratorAtSlot,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    ConstructBasePage, EmplaceAtAstRawString, EmplaceDecomposable, EqualToAstRawString, FindOrPrepareInsertSmall,
    FindOrPrepareInsertSmallUsize, HashOfWithKeyBasePage, RawHashSetHash, RawHashSetIteratorHash,
    RawHashSetIteratorZoneAllocator, ToSlot, Value, Value_2, Value_4, raw_hash_set_2, raw_hash_set_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashWithSeed, HashWithSeed_2};
use std::marker::PhantomData;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Node;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{Binding, Scope};
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetStringView;
#[cfg(feature = "torque_base")]
use crate::lib::set::SetItem;
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::{Item, Symbol};
#[cfg(feature = "unittests")]
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::lib::functional::{EqualToI32, EqualToU16, EqualToU8};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::decompose_value_string_view;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::FindOrPrepareInsertSmallString;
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
use crate::lib::memory::AllocatorHeapObjectTagged;
#[cfg(feature = "v8")]
use crate::lib::optional::OptionalVariable;
#[cfg(feature = "v8")]
use crate::lib::utility::PairMutablePage;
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
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::IS_LAYOUT_COMPATIBLE_VALUE;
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
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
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
use crate::lib::functional::Eq;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::CallDfaState;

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
    pub unsafe fn set_is_hashtablez_enabled(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 0, 1, value as u8)
    }

    /// True if `alignof(slot_type) > alignof(size_t)` or the allocator is not
    /// `std::allocator`. When true, the policy object is an instance of
    /// `CustomAllocPolicy`.
    #[inline(always)]
    pub unsafe fn is_custom_alloc(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_custom_alloc(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 1, 1, value as u8) }
}

impl HashtableTypeInfo {
    #[inline]
    pub unsafe fn soo_capacity(self) -> u8 { (if self.soo_enabled { hashtable_soo_capacity() } else { 0usize }) as u8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedType<const ALIGNMENT: usize, T = *mut rt::c_void> {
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
pub unsafe fn allocate<Alloc: Copy, T: Copy, U: Copy, V: Copy>(alloc_: *mut Alloc, n: usize) -> *mut rt::c_void
where
    T: New<Alloc, U> + Allocate<V>,
{
    // On macOS, "mem_alloc" is a #define with one argument defined in
    // rpc/types.h, so we can't name the variable "mem_alloc" and initialize it
    // with the "foo(bar)" syntax.
    let mut my_mem_alloc = <T as New<Alloc, U>>::new(*alloc_);
    let p = allocator_traits::<T>::allocate::<V>(
        &raw mut my_mem_alloc,
        n.wrapping_add(size_of::<V>()).wrapping_sub(1) / size_of::<V>(),
    ) as *mut rt::c_void;
    p
}

/// Returns true if the destruction of the value with given Allocator will be
/// trivial.
#[inline]
pub unsafe fn is_destruction_trivial() -> false_type { rt::zeroed!(false_type) }

/// The pointer must have been previously obtained by calling
/// Allocate<Alignment>(alloc, n).
pub unsafe fn deallocate<T: Copy, U: Copy>(alloc_: *mut allocator<T>, p: *mut rt::c_void, n: usize) {
    // On macOS, "mem_alloc" is a #define with one argument defined in
    // rpc/types.h, so we can't name the variable "mem_alloc" and initialize it
    // with the "foo(bar)" syntax.
    let mut my_mem_alloc = allocator::<U>::new(*alloc_);
    allocator_traits::deallocate(
        &raw mut my_mem_alloc,
        p as *mut U,
        n.wrapping_add(size_of::<U>()).wrapping_sub(1) / size_of::<U>(),
    );
}

/// Ensures the argument is a std::pair, and returns std::pair::first as const&.
/// Necessary for proper handling of public subclasses of std::pair.
pub unsafe fn pair_const_first<T1: Copy, T2: Copy>(p: *const pair<T1, T2>) -> *const T1 { &raw const (*p).first }

/// A helper function for implementing apply() in map policies.
pub unsafe fn decompose_pair_ref<F: Copy, T: Copy, U: Copy, V: Copy>(f: *mut F, p: *mut pair<T, U>) -> V
where
    F: CallWithLhsHeapObjectHeader<T, *const T, U, V, T, *const T, *mut U, (), ()>,
{
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    <F as CallWithLhsHeapObjectHeader<T, *const T, U, V, T, *const T, *mut U, (), ()>>::call(
        f,
        *pair_const_first(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn decompose_pair_string<T: Copy, U: Copy>(f: EqualElement<T, StringEq>, p: *mut pair<string, U>) -> bool
where
    EqualElement<T, StringEq>: CallWithLhsString<U, *mut U>,
{
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    <EqualElement<T, StringEq> as CallWithLhsString<U, *mut U>>::call(
        f,
        pair_const_first(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn decompose_pair_isolate<T: Copy>(
    f: *mut EqualElement<*mut rt::c_void, HashEqEq<*mut Isolate>>,
    p: *mut pair<*mut Isolate, vector<T, allocator<T>>>,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement::call_isolate(f, *pair_const_first(p), &raw const (*p).first, &raw mut (*p).second)
}

pub unsafe fn decompose_pair<F: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    f: *mut F,
    p: *mut pair<T, U>,
) -> V
where
    F: CallWithLhsHeapObjectHeader<*const T, *const T, U, V, T, W, X, Y, ()>,
{
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    <F as CallWithLhsHeapObjectHeader<*const T, *const T, U, V, T, W, X, Y, ()>>::call(
        f,
        pair_const_first(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn decompose_pair_ref_2<F: Copy, T: Copy, U: Copy, V: Copy>(f: F, p: *mut pair<T, U>) -> V
where
    F: CallMutablePage<T, U, V, *const T, *mut U>,
{
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    <F as CallMutablePage<T, U, V, *const T, *mut U>>::call(
        f,
        *pair_const_first(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn decompose_pair_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    f: *mut EmplaceDecomposable<T>,
    p: *mut pair<U, V>,
) -> pair<W, bool>
where
    T: FindOrPrepareInsert<U, map_slot_type<U, V>, (), X, (), (), ()>
        + EmplaceAtAstRawString<U, V, *mut U, V, U, V>
        + NonIterableIteratorAtSlot<map_slot_type<U, V>, W>,
{
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EmplaceDecomposable::<T>::call::<U, *mut U, V, W, V, X, U, V>(
        f,
        pair_const_first(p),
        &raw mut (*p).first,
        &raw mut (*p).second,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn decompose_pair_3<T: Copy, U: Copy>(
    f: *mut EmplaceDecomposable<
        raw_hash_set<FlatHashMapPolicy<T, U>, hash::Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>,
    >,
    p: *mut pair<T, U>,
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
        FindOrPrepareInsertSmall<T, map_slot_type<T, U>, ()>
            + EqualToAstRawString<T, map_slot_type<T, U>, T, ()>
            + ToSlot<map_slot_type<T, U>>,
    HashWithSeed: Hash<T, T, hash::Hash<T>>,
    FlatHashMapPolicy<T, U>: Value_2<hash::Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>,
    FunctionRef<unsafe fn(usize, usize) -> usize>:
        function_ref::New<*mut HashKey<hash::Hash<T>, T, true, 0>, HashKey<hash::Hash<T>, T, true, 0>>,
    *mut pair<T, U>: ConstructAt<T, *mut U, T, U> + ConstructAt<T, *mut U, T, U>,
{
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EmplaceDecomposable::<raw_hash_set<FlatHashMapPolicy<T, U>, hash::Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>>::call_move::<T, ()>(f, pair_const_first(p), &raw mut (*p).first, &raw mut (*p).second)
}

pub trait CallWithLhsHeapObjectHeader<T, U, V, W, K2, Args0, Args1, X, Y>: Sized {
    unsafe fn call(this: *const Self, lhs: T, p2: U, p3: *mut V) -> W;
}

pub trait CallMutablePage<T, U, V, Args0, Args1>: Sized {
    unsafe fn call(this: Self, key: T, p2: Args0, p3: Args1) -> V;
}

pub trait CallWithLhsString<T, Args1>: Sized {
    unsafe fn call(this: Self, lhs: *const string, p2: *const string, p3: Args1) -> bool;
}

impl<T: Copy, U: Copy, V: Copy, F: Copy> DecomposePair<T, U, V, F, *mut pair<T, U>, ()> for *mut F
where
    F: CallWithLhsHeapObjectHeader<T, *const T, U, V, T, *const T, *mut U, (), ()>,
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, p: *mut pair<T, U>) -> V { decompose_pair_ref::<F, T, U, V>(f, p) }
}

#[cfg(feature = "v8")]
impl<U: Copy, T: Copy> DecomposePair<string, U, bool, EqualElement<T, StringEq>, *mut pair<string, U>, ()>
    for EqualElement<T, StringEq>
where
    Self: CallWithLhsString<U, *mut U>,
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, p: *mut pair<string, U>) -> bool { decompose_pair_string::<T, U>(f, p) }
}

impl<U: Copy, V: Copy, W: Copy, T: Copy, X: Copy>
    DecomposePair<U, V, pair<W, bool>, EmplaceDecomposable<T>, pair<U, V>, X> for *mut EmplaceDecomposable<T>
where
    T: FindOrPrepareInsert<U, map_slot_type<U, V>, (), X, (), (), ()>
        + EmplaceAtAstRawString<U, V, *mut U, V, U, V>
        + NonIterableIteratorAtSlot<map_slot_type<U, V>, W>,
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, p: *mut pair<U, V>) -> pair<W, bool> { decompose_pair_2::<T, U, V, W, X>(f, p) }
}

pub unsafe fn decompose_pair_emplace_decomposable<
    K: Copy,
    V_2: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
>(
    f: *mut EmplaceDecomposable<T>,
    k: *mut U,
    v: *mut V,
) -> pair<W, bool>
where
    T: FindOrPrepareInsert<U, map_slot_type<U, X>, (), Y, (), (), ()>
        + EmplaceAtAstRawString<U, X, *mut U, V, K, V_2>
        + NonIterableIteratorAtSlot<map_slot_type<U, X>, W>,
{
    let key = k as *const U;
    EmplaceDecomposable::<T>::call::<U, *mut U, V, W, X, Y, K, V_2>(f, key, k, v)
}

#[cfg(feature = "v8")]
pub unsafe fn decompose_pair_emplace_decomposable_ref<V: Copy, T: Copy, U: Copy>(
    f: *mut EmplaceDecomposable<raw_hash_set_2<FlatHashMapPolicy<*const T, U>>>,
    k: *mut *const T,
    v: *mut U,
) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<*const T, U>, map_slot_type<*const T, U>>, bool>
where
    raw_hash_set_2<FlatHashMapPolicy<*const T, U>>:
        FindOrPrepareInsert<*const T, map_slot_type<*const T, U>, (), (), (), (), ()>,
    *mut pair<*const T, U>:
        ConstructAt<*const T, *mut U, *mut *const T, V> + ConstructAt<*const T, *mut U, *mut *const T, V>,
{
    let key = k as *const *const T;
    EmplaceDecomposable::<raw_hash_set_2<FlatHashMapPolicy<*const T, U>>>::call_ptr::<V>(f, key, k, v)
}

#[cfg(feature = "v8")]
pub unsafe fn decompose_pair_emplace_decomposable_2<V: Copy, T: Copy, U: Copy>(
    f: *mut EmplaceDecomposable<RawHashSetHash<FlatHashMapPolicy<*mut T, V>, U>>,
    k: *const *mut T,
    v: *mut V,
) -> pair<RawHashSetIteratorHash<FlatHashMapPolicy<*mut T, V>, U, map_slot_type<*mut T, V>>, bool>
where
    RawHashSetHash<FlatHashMapPolicy<*mut T, V>, U>: FindOrPrepareInsertSmallUsize<*mut T, map_slot_type<*mut T, V>>
        + HashOfWithKeyBasePage<*mut T, *mut T>
        + ConstructBasePage<T, V, *const *mut T>,
    FlatHashMapPolicy<*mut T, V>: Value_4<U>,
    HashEqEq<*mut T>: CallWithValue<*mut T, *mut T>,
    FunctionRef<unsafe fn(usize, usize) -> usize>:
        function_ref::New<*mut HashKey<U, *mut T, false, 8>, HashKey<U, *mut T, false, 8>>,
{
    let key = k;
    EmplaceDecomposable::call::<_, _, _, _, V, (), *const *mut T, V>(f, key, k, v)
}

#[cfg(feature = "v8")]
pub unsafe fn decompose_pair_emplace_decomposable_isolate<T: Copy>(
    f: *mut EmplaceDecomposable<raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>>,
    k: *const *mut Isolate,
    v: *mut vector<T, allocator<T>>,
) -> pair<
    raw_hash_set_iterator<
        FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>,
        map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
    >,
    bool,
>
where
    FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>: Value,
{
    let key = k;
    EmplaceDecomposable::<raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>>::call_isolate(
        f, key, k, v,
    )
}

impl<U: Copy, V: Copy, W: Copy, K: Copy, V_2: Copy, T: Copy, X: Copy, Y: Copy>
    DecomposePairEmplaceDecomposable<*mut U, V, W, K, V_2, X, Y> for *mut EmplaceDecomposable<T>
where
    T: FindOrPrepareInsert<U, map_slot_type<U, X>, (), Y, (), (), ()>
        + EmplaceAtAstRawString<U, X, *mut U, V, K, V_2>
        + NonIterableIteratorAtSlot<map_slot_type<U, X>, W>,
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, k: *mut U, v: *mut V) -> pair<W, bool> {
        decompose_pair_emplace_decomposable::<K, V_2, T, U, V, W, X, Y>(f, k, v)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, V: Copy, U: Copy>
    DecomposePairEmplaceDecomposable<
        *const *mut T,
        V,
        RawHashSetIteratorHash<FlatHashMapPolicy<*mut T, V>, U, map_slot_type<*mut T, V>>,
        *const *mut T,
        V,
        (),
        (),
    > for *mut EmplaceDecomposable<RawHashSetHash<FlatHashMapPolicy<*mut T, V>, U>>
where
    RawHashSetHash<FlatHashMapPolicy<*mut T, V>, U>: FindOrPrepareInsertSmallUsize<*mut T, map_slot_type<*mut T, V>>
        + HashOfWithKeyBasePage<*mut T, *mut T>
        + ConstructBasePage<T, V, *const *mut T>,
    FlatHashMapPolicy<*mut T, V>: Value_4<U>,
    HashEqEq<*mut T>: CallWithValue<*mut T, *mut T>,
    FunctionRef<unsafe fn(usize, usize) -> usize>:
        function_ref::New<*mut HashKey<U, *mut T, false, 8>, HashKey<U, *mut T, false, 8>>,
{
    #[inline(always)]
    unsafe fn decompose_pair(
        f: Self,
        k: *const *mut T,
        v: *mut V,
    ) -> pair<RawHashSetIteratorHash<FlatHashMapPolicy<*mut T, V>, U, map_slot_type<*mut T, V>>, bool> {
        decompose_pair_emplace_decomposable_2::<V, T, U>(f, k, v)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    DecomposePairEmplaceDecomposable<
        *const *mut Isolate,
        vector<T, allocator<T>>,
        raw_hash_set_iterator<
            FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>,
            map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
        >,
        *const *mut Isolate,
        vector<T, allocator<T>>,
        (),
        (),
    > for *mut EmplaceDecomposable<raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>>
where
    FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>: Value,
{
    #[inline(always)]
    unsafe fn decompose_pair(
        f: Self,
        k: *const *mut Isolate,
        v: *mut vector<T, allocator<T>>,
    ) -> pair<
        raw_hash_set_iterator<
            FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>,
            map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
        >,
        bool,
    > {
        decompose_pair_emplace_decomposable_isolate::<T>(f, k, v)
    }
}

/// A helper function for implementing apply() in set policies.
pub unsafe fn decompose_value_ref_2<F: Copy, T: Copy, U: Copy>(f: F, arg: *mut T) -> U
where
    F: CallWithLhs<T, U, *mut T>,
{
    let key = arg as *const T;
    <F as CallWithLhs<T, U, *mut T>>::call(f, *key, arg)
}

pub unsafe fn decompose_value_ref<F: Copy, T: Copy, U: Copy>(f: *mut F, arg: *mut T) -> U
where
    F: CallHeapObjectHeader<T, T, U, *mut T, (), (), ()>,
{
    let key = arg as *const T;
    <F as CallHeapObjectHeader<T, T, U, *mut T, (), (), ()>>::call(f, *key, arg)
}

pub unsafe fn decompose_value<F: Copy, Arg: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    f: *mut F,
    arg: *mut T,
) -> U
where
    F: CallHeapObjectHeader<*const T, T, U, Arg, V, W, X>,
{
    let key = arg as *const T;
    <F as CallHeapObjectHeader<*const T, T, U, Arg, V, W, X>>::call(f, key, arg)
}

pub unsafe fn decompose_value_emplace_decomposable<
    Arg: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    f: *mut EmplaceDecomposable<T>,
    arg: *const U,
) -> pair<V, bool>
where
    EmplaceDecomposable<T>: CallHeapObjectHeaderCopy<U, V, Arg, W, X, Y, Z>,
{
    let key = arg;
    <EmplaceDecomposable<T> as CallHeapObjectHeaderCopy<U, V, Arg, W, X, Y, Z>>::call(f, key, arg)
}

#[cfg(feature = "unittests")]
pub unsafe fn decompose_value_dictionary_entry<T: Copy>(
    f: *mut EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>>>,
    arg: *const DictionaryEntry<T>,
) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<T>>, DictionaryEntry<T>>, bool>
where
    raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>>: FindOrPrepareInsertSmallString<T>,
    HashWithSeed: Hash<DictionaryEntry<T>, *const DictionaryEntry<T>, hash::Hash<DictionaryEntry<T>>>,
    *const DictionaryEntry<T>: Eq<T>,
    FlatHashSetPolicy<DictionaryEntry<T>>: Value,
    FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<
            *mut HashKey<hash::Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
            HashKey<hash::Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
        >,
    DictionaryEntry<T>: NewWithZone<*const DictionaryEntry<T>, (), false, (), (), false>,
{
    let key = arg;
    EmplaceDecomposable::<raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>>>::call_2::<*const DictionaryEntry<T>>(
        f, key, arg,
    )
}

pub trait CallHeapObjectHeader<T, U, V, Args0, W, X, Y>: Sized {
    unsafe fn call(this: *const Self, key: T, args: *mut U) -> V;
}

pub trait CallWithLhs<T, U, Args0>: Sized {
    unsafe fn call(this: Self, lhs: T, p2: Args0) -> U;
}

pub trait CallHeapObjectHeaderCopy<T, U, Args0, V, W, X, Y>: Sized {
    unsafe fn call(this: *const Self, key: *const T, args: *const T) -> pair<U, bool>;
}

impl<T: Copy, U: Copy, F: Copy> DecomposeValue<*mut T, U, F, *mut T, (), (), (), ()> for *mut F
where
    F: CallHeapObjectHeader<T, T, U, *mut T, (), (), ()>,
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: *mut T) -> U { decompose_value_ref::<F, T, U>(f, arg) }
}

#[cfg(feature = "unittests")]
rt::forward!(EqualElement<string_view, StringEq> as DecomposeValue<*mut string, bool, EqualElement<string_view, StringEq>, *mut string, (), (), (), ()>: decompose_value(f: Self, arg: *mut string) -> bool = decompose_value_string_view);

impl<U: Copy, V: Copy, T: Copy, Arg: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    DecomposeValue<*const U, pair<V, bool>, EmplaceDecomposable<T>, Arg, W, X, Y, Z> for *mut EmplaceDecomposable<T>
where
    EmplaceDecomposable<T>: CallHeapObjectHeaderCopy<U, V, Arg, W, X, Y, Z>,
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: *const U) -> pair<V, bool> {
        decompose_value_emplace_decomposable::<Arg, T, U, V, W, X, Y, Z>(f, arg)
    }
}

/// Helper functions for asan and msan.
#[inline]
pub unsafe fn sanitizer_poison_memory_region(m: *const rt::c_void, s: usize) {}

#[inline]
pub unsafe fn sanitizer_poison_object<T: Copy>(object: *const T) {}

#[inline]
pub unsafe fn sanitizer_unpoison_object<T: Copy>(object: *const T) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLayoutCompatible<K, V> {
    pub _empty: u8,
    pub _of: PhantomData<(K, V)>,
}

#[cfg(feature = "unittests")]
pub type IsLayoutCompatibleASTNode = IsLayoutCompatible<i32, vector<*mut ASTNode, allocator<*mut ASTNode>>>;

#[cfg(feature = "unittests")]
pub type IsLayoutCompatibleMoveOnlyAny =
    IsLayoutCompatible<string, unique_ptr<MoveOnlyAny, default_delete<MoveOnlyAny>>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatiblePooledVirtualMemory =
    IsLayoutCompatible<*mut Isolate, vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatiblePooledPage = IsLayoutCompatible<*mut Isolate, vector<PooledPage, allocator<PooledPage>>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleTypedSlots =
    IsLayoutCompatible<*mut MutablePage, unique_ptr<TypedSlots, default_delete<TypedSlots>>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleElidedStringPart = IsLayoutCompatible<V<String>, pair<ElidedStringPart, ElidedStringPart>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatiblePhi = IsLayoutCompatible<*mut BasicBlock, *mut ZoneVector<pair<*mut Phi, Key>>>;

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
    pub unsafe fn mutable_value(&self) -> *mut pair<K, V> { &raw const self.value as *mut pair<K, V> }

    #[inline(always)]
    pub unsafe fn key(&self) -> *mut K { &raw const self.value as *mut K }
}

#[cfg(feature = "unittests")]
pub type MapSlotTypeASTNode = map_slot_type<i32, vector<*mut ASTNode, allocator<*mut ASTNode>>>;

#[cfg(feature = "unittests")]
pub type MapSlotTypeMoveOnlyAny = map_slot_type<string, unique_ptr<MoveOnlyAny, default_delete<MoveOnlyAny>>>;

#[cfg(feature = "v8")]
pub type MapSlotTypePooledVirtualMemory =
    map_slot_type<*mut Isolate, vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>>;

#[cfg(feature = "v8")]
pub type MapSlotTypePooledPage = map_slot_type<*mut Isolate, vector<PooledPage, allocator<PooledPage>>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeTypedSlots = map_slot_type<*mut MutablePage, unique_ptr<TypedSlots, default_delete<TypedSlots>>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeElidedStringPart = map_slot_type<V<String>, pair<ElidedStringPart, ElidedStringPart>>;

#[cfg(feature = "v8")]
pub type MapSlotTypePhi = map_slot_type<*mut BasicBlock, *mut ZoneVector<pair<*mut Phi, Key>>>;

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
pub type MapSlotPolicyASTNode = map_slot_policy<i32, vector<*mut ASTNode, allocator<*mut ASTNode>>>;

#[cfg(feature = "unittests")]
pub type MapSlotPolicyMoveOnlyAny = map_slot_policy<string, unique_ptr<MoveOnlyAny, default_delete<MoveOnlyAny>>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyPooledVirtualMemory =
    map_slot_policy<*mut Isolate, vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyPooledPage = map_slot_policy<*mut Isolate, vector<PooledPage, allocator<PooledPage>>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyTypedSlots =
    map_slot_policy<*mut MutablePage, unique_ptr<TypedSlots, default_delete<TypedSlots>>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyElidedStringPart = map_slot_policy<V<String>, pair<ElidedStringPart, ElidedStringPart>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyPhi = map_slot_policy<*mut BasicBlock, *mut ZoneVector<pair<*mut Phi, Key>>>;

impl<K: Copy, V: Copy> map_slot_policy<K, V> {
    #[inline]
    pub unsafe fn emplace(slot: *mut map_slot_type<K, V>) {
        // The construction of union doesn't do anything at runtime but it allows us
        // to access its members without violating aliasing rules.
        rt::new_at(slot, map_slot_type::<K, V>::new());
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_ptr_allocator_move<T: Copy>(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *const T,
        args_2: *mut V,
    ) where
        *mut pair<K, V>: ConstructAt<T, V, *const T, V> + ConstructAt<T, V, *const T, V>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::construct_with_2_args::<
                pair<K, V>,
                *const T,
                V,
                allocator<pair<K, V>>,
                T,
                V,
            >(*alloc_, (*slot).mutable_value(), *args, *args_2);
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_with_2_args::<
                pair<K, V>,
                *const T,
                V,
                allocator<pair<K, V>>,
                T,
                V,
            >(*alloc_, &raw mut (*slot).value, *args, *args_2);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_ptr_allocator<Args0: Copy, Args1: Copy, T: Copy>(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *mut K,
        args_2: *mut T,
    ) where
        *mut pair<K, V>: ConstructAt<K, T, Args0, Args1> + ConstructAt<K, T, Args0, Args1>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::construct_with_2_args::<
                pair<K, V>,
                Args0,
                Args1,
                allocator<pair<K, V>>,
                K,
                T,
            >(*alloc_, (*slot).mutable_value(), *args, *args_2);
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_with_2_args::<
                pair<K, V>,
                Args0,
                Args1,
                allocator<pair<K, V>>,
                K,
                T,
            >(*alloc_, &raw mut (*slot).value, *args, *args_2);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_ptr_zone_allocator<Args0: Copy, Args1: Copy, T: Copy>(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *mut T,
        args_2: *mut V,
    ) where
        *mut pair<K, V>: ConstructAt<T, V, Args0, Args1> + ConstructAt<T, V, Args0, Args1>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_with_2_args::<
                pair<K, V>,
                Args0,
                Args1,
                *mut ZoneAllocator<pair<K, V>>,
                T,
                V,
            >(alloc_, (*slot).mutable_value(), *args, *args_2);
        } else {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_with_2_args::<
                pair<K, V>,
                Args0,
                Args1,
                *mut ZoneAllocator<pair<K, V>>,
                T,
                V,
            >(alloc_, &raw mut (*slot).value, *args, *args_2);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_allocator<Args1: Copy, Args2: Copy, T: Copy>(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *const piecewise_construct_t,
        args_2: *mut Args1,
        args_3: *mut Args2,
    ) where
        *mut pair<K, V>: ConstructAtI32Pair<piecewise_construct_t, Args1, Args2, *const piecewise_construct_t, Args1, Args2, T, 0>
            + ConstructAtI32Pair<piecewise_construct_t, Args1, Args2, *const piecewise_construct_t, Args1, Args2, T, 0>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::construct_with_3_args::<
                pair<K, V>,
                *const piecewise_construct_t,
                Args1,
                Args2,
                _,
                _,
                _,
                _,
                T,
                0,
            >(*alloc_, (*slot).mutable_value(), *args, *args_2, *args_3);
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_with_3_args::<
                _,
                *const piecewise_construct_t,
                Args1,
                Args2,
                _,
                _,
                _,
                _,
                T,
                0,
            >(*alloc_, &raw mut (*slot).value, *args, *args_2, *args_3);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_ptr_zone_allocator_move<Args0: Copy, Args1: Copy>(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *mut K,
        args_2: *mut Args1,
    ) where
        *mut pair<K, V>: ConstructAt<K, *mut Args1, Args0, Args1> + ConstructAt<K, *mut Args1, Args0, Args1>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_with_2_args::<
                pair<K, V>,
                Args0,
                Args1,
                *mut ZoneAllocator<pair<K, V>>,
                K,
                *mut Args1,
            >(alloc_, (*slot).mutable_value(), *args, args_2);
        } else {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_with_2_args::<
                pair<K, V>,
                Args0,
                Args1,
                *mut ZoneAllocator<pair<K, V>>,
                K,
                *mut Args1,
            >(alloc_, &raw mut (*slot).value, *args, args_2);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_ptr_allocator_move_2<T: Copy>(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *const T,
        args_2: *mut V,
    ) where
        *mut pair<K, V>: ConstructAt<T, *mut V, *const T, V> + ConstructAt<T, *mut V, *const T, V>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::construct_with_2_args::<
                pair<K, V>,
                *const T,
                V,
                allocator<pair<K, V>>,
                T,
                *mut V,
            >(*alloc_, (*slot).mutable_value(), *args, args_2);
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_with_2_args::<
                pair<K, V>,
                *const T,
                V,
                allocator<pair<K, V>>,
                T,
                *mut V,
            >(*alloc_, &raw mut (*slot).value, *args, args_2);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_zone_allocator<Args1: Copy, T: Copy>(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *const piecewise_construct_t,
        args_2: *mut Args1,
        args_3: *mut tuple_0,
    ) where
        pair<K, V>: NewPiecewiseConstructT<Args1, T> + NewPiecewiseConstructT<Args1, T>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_with_3_args::<pair<K, V>, _, _, _, _, _, _, _, T, _>(
                alloc_,
                (*slot).mutable_value(),
                *args,
                *args_2,
                *args_3,
            );
        } else {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_with_3_args::<_, _, _, _, _, _, _, _, T, _>(
                alloc_,
                &raw mut (*slot).value,
                *args,
                *args_2,
                *args_3,
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy<const N: u32>(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
    ) -> false_type
    where
        V: Dtor<(), (), (), 0, 0, N>,
    {
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::destroy::<pair<K, V>, (), (), N>(
                *alloc_,
                (*slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator<pair<K, V>>>::destroy::<pair<K, V>, (), (), N>(
                *alloc_,
                &raw mut (*slot).value,
            );
        }
        is_destruction_trivial()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_pair_allocator(
        alloc_: *mut allocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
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
                launder(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<K, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::construct_with_arg_ref(
                *alloc_,
                (*new_slot).mutable_value(),
                *(*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_with_arg_ref(
                *alloc_,
                &raw mut (*new_slot).value,
                (*old_slot).value,
            );
        }
        is_relocatable
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_zone_allocator<T: Copy, const N: bool>(
        alloc_: *mut ZoneAllocator<T>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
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
                launder(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<K, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<T>>::construct_with_arg_ref(
                alloc_,
                (*new_slot).mutable_value(),
                *(*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<ZoneAllocator<T>>::construct_with_arg_ref(
                alloc_,
                &raw mut (*new_slot).value,
                (*old_slot).value,
            );
        }
        is_relocatable
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_allocator<T: Copy>(
        alloc_: *mut allocator<T>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> false_type
    where
        Self: Destroy<allocator<T>, map_slot_type<K, V>>,
        V: NewWithZone<*mut V, (), false, (), (), false>,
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
                launder(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<K, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<T>>::construct_with_arg::<pair<K, V>, *mut pair<K, V>, (), false, (), (), false>(
                *alloc_,
                (*new_slot).mutable_value(),
                (*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator<T>>::construct_with_arg::<pair<K, V>, *mut pair<K, V>, (), false, (), (), false>(
                *alloc_,
                &raw mut (*new_slot).value,
                &raw mut (*old_slot).value,
            );
        }
        <Self as Destroy<allocator<T>, map_slot_type<K, V>>>::destroy(alloc_, old_slot);
        is_relocatable
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_pair_zone_allocator(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> false_type
    where
        V: Ctor<*mut V, 0, (), (), (), (), (), (), (), (), (), ()>,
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
                launder(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<K, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_with_arg_ref_3::<
                pair<K, V>,
                *mut ZoneAllocator<pair<K, V>>,
                *mut pair<K, V>,
                0,
            >(alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_with_arg_ref_3::<
                pair<K, V>,
                *mut ZoneAllocator<pair<K, V>>,
                *mut pair<K, V>,
                0,
            >(alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        is_relocatable
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer<const N: usize>(
        alloc_: *mut allocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> false_type
    where
        V: Ctor<*mut V, N, (), (), (), (), (), (), (), (), (), ()> + Dtor<(), (), (), 0, 0, 0>,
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
                launder(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<K, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::construct_with_arg_ref_3::<
                pair<K, V>,
                allocator<pair<K, V>>,
                *mut pair<K, V>,
                N,
            >(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_with_arg_ref_3::<
                pair<K, V>,
                allocator<pair<K, V>>,
                *mut pair<K, V>,
                N,
            >(*alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        Self::destroy::<0>(alloc_, old_slot);
        is_relocatable
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_pair_zone_allocator_2<const N: bool>(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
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
                launder(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<K, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_with_arg_ref_2::<pair<K, V>, _>(
                alloc_,
                (*new_slot).mutable_value(),
                (*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_with_arg_ref_2(
                alloc_,
                &raw mut (*new_slot).value,
                &raw mut (*old_slot).value,
            );
        }
        is_relocatable
    }
}

impl<T: Copy, V: Copy> map_slot_policy<*const T, V> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_map_slot_type<Args1: Copy>(
        alloc_: *mut allocator<pair<*const T, V>>,
        slot: *mut map_slot_type<*const T, V>,
        args: *mut *const T,
        args_2: *mut V,
    ) where
        *mut pair<*const T, V>:
            ConstructAt<*const T, *mut V, *mut *const T, Args1> + ConstructAt<*const T, *mut V, *mut *const T, Args1>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<*const T, V>>>::construct_with_2_args::<
                pair<*const T, V>,
                *mut *const T,
                Args1,
                allocator<pair<*const T, V>>,
                *const T,
                *mut V,
            >(*alloc_, (*slot).mutable_value(), *args, args_2);
        } else {
            allocator_traits::<allocator<pair<*const T, V>>>::construct_with_2_args::<
                pair<*const T, V>,
                *mut *const T,
                Args1,
                allocator<pair<*const T, V>>,
                *const T,
                *mut V,
            >(*alloc_, &raw mut (*slot).value, *args, args_2);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_ptr(
        alloc_: *mut allocator<pair<*const T, V>>,
        new_slot: *mut map_slot_type<*const T, V>,
        old_slot: *mut map_slot_type<*const T, V>,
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
                launder(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<*const T, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<*const T, V>>>::construct_with_arg_ref_2::<pair<*const T, V>, _>(
                *alloc_,
                (*new_slot).mutable_value(),
                (*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator<pair<*const T, V>>>::construct_with_arg_ref_2(
                *alloc_,
                &raw mut (*new_slot).value,
                &raw mut (*old_slot).value,
            );
        }
        is_relocatable
    }
}

impl<V: Copy> map_slot_policy<i32, V> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_i32(
        alloc_: *mut allocator<pair<i32, V>>,
        slot: *mut map_slot_type<i32, V>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1<*const i32>,
        args_3: *mut tuple_0,
    ) where
        V: Construct,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::construct_allocator_tuple_pair::<_, i32, V, _>(
                *alloc_,
                (*slot).mutable_value(),
                *args,
                *args_2,
                *args_3,
            );
        } else {
            allocator_traits::construct_allocator_tuple_pair(*alloc_, &raw mut (*slot).value, *args, *args_2, *args_3);
        }
    }
}

impl<K: Copy, T: Copy, const N: usize> map_slot_policy<K, SmallVector<T, N>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr<const M: usize>(
        alloc_: *mut allocator<pair<K, SmallVector<T, N>>>,
        slot: *mut map_slot_type<K, SmallVector<T, N>>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1<*const K>,
        args_3: *mut tuple_0,
    ) {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::construct_allocator_tuple_pair_2::<_, SmallVector<T, N>, M>(
                *alloc_,
                (*slot).mutable_value(),
                *args,
                *args_2,
                *args_3,
            );
        } else {
            allocator_traits::construct_allocator_tuple_pair_2::<_, _, M>(
                *alloc_,
                &raw mut (*slot).value,
                *args,
                *args_2,
                *args_3,
            );
        }
    }
}

#[cfg(feature = "v8")]
impl<V: Copy> map_slot_policy<OpIndex, V> {
    #[inline]
    pub unsafe fn construct_ptr_op_index<Args0: Copy, Args1: Copy, T: Copy>(
        alloc_: *mut ZoneAllocator<pair<OpIndex, V>>,
        slot: *mut map_slot_type<OpIndex, V>,
        args: *const OpIndex,
        args_2: *mut T,
    ) where
        *mut pair<OpIndex, V>: ConstructAt<OpIndex, T, Args0, Args1> + ConstructAt<OpIndex, T, Args0, Args1>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<OpIndex, V>>>::construct_with_2_args::<
                pair<OpIndex, V>,
                Args0,
                Args1,
                *mut ZoneAllocator<pair<OpIndex, V>>,
                OpIndex,
                T,
            >(alloc_, (*slot).mutable_value(), *args, *args_2);
        } else {
            allocator_traits::<ZoneAllocator<pair<OpIndex, V>>>::construct_with_2_args::<
                pair<OpIndex, V>,
                Args0,
                Args1,
                *mut ZoneAllocator<pair<OpIndex, V>>,
                OpIndex,
                T,
            >(alloc_, &raw mut (*slot).value, *args, *args_2);
        }
    }
}

impl<K: Copy, T: Copy> map_slot_policy<K, *mut T> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_zone_allocator_2(
        alloc_: *mut ZoneAllocator<pair<K, *mut T>>,
        slot: *mut map_slot_type<K, *mut T>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1<*const K>,
        args_3: *mut tuple_0,
    ) {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<K, *mut T>>>::construct_ref_tuple_2::<_, _, T>(
                alloc_,
                (*slot).mutable_value(),
                *args,
                *args_2,
                *args_3,
            );
        } else {
            allocator_traits::<ZoneAllocator<pair<K, *mut T>>>::construct_ref_tuple_2(
                alloc_,
                &raw mut (*slot).value,
                *args,
                *args_2,
                *args_3,
            );
        }
    }
}

impl<T: Copy, U: Copy> map_slot_policy<*mut T, *mut U> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr(
        alloc_: *mut ZoneAllocator<pair<*mut T, *mut U>>,
        slot: *mut map_slot_type<*mut T, *mut U>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1_2<*mut *mut T>,
        args_3: *mut tuple_0,
    ) {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<*mut T, *mut U>>>::construct_ref_tuple_3::<_, _, U>(
                alloc_,
                (*slot).mutable_value(),
                *args,
                *args_2,
                *args_3,
            );
        } else {
            allocator_traits::<ZoneAllocator<pair<*mut T, *mut U>>>::construct_ref_tuple_3(
                alloc_,
                &raw mut (*slot).value,
                *args,
                *args_2,
                *args_3,
            );
        }
    }
}

impl<V: Copy> map_slot_policy<string, V> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_string_pair(
        alloc_: *mut allocator<pair<string, V>>,
        slot: *mut map_slot_type<string, V>,
    ) -> false_type {
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::destroy_pair_2::<string, V>(*alloc_, (*slot).mutable_value());
        } else {
            allocator_traits::destroy_pair_2(*alloc_, &raw mut (*slot).value);
        }
        is_destruction_trivial()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_string_pair(
        alloc_: *mut allocator<pair<string, V>>,
        new_slot: *mut map_slot_type<string, V>,
        old_slot: *mut map_slot_type<string, V>,
    ) -> false_type {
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
                launder(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<string, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::construct_string_move_string_pair_2(
                *alloc_,
                (*new_slot).mutable_value(),
                (*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::construct_string_move_allocator_ref(
                *alloc_,
                &raw mut (*new_slot).value,
                &raw mut (*old_slot).value,
            );
        }
        Self::destroy_string_pair(alloc_, old_slot);
        is_relocatable
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> map_slot_policy<*mut Isolate, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_allocator_ptr<U: Copy>(
        alloc_: *mut allocator<U>,
        slot: *mut map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
    ) -> false_type
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::destroy_pair_4::<*mut Isolate, T>(*alloc_, (*slot).mutable_value());
        } else {
            allocator_traits::destroy_pair_4(*alloc_, &raw mut (*slot).value);
        }
        is_destruction_trivial()
    }
}

#[cfg(feature = "v8")]
rt::forward!(map_slot_policy<u32, SmallVector<u8, 8>> as Element<map_slot_type<u32, SmallVector<u8, 8>>, pair<u32, SmallVector<u8, 8>>>: element(slot: *mut map_slot_type<u32, SmallVector<u8, 8>>) -> *mut pair<u32, SmallVector<u8, 8>> = Self::element_mut);

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, T: Copy> flat_hash_map::Construct<allocator<pair<K, V>>, K, V, *const T, V, *const T, V>
    for map_slot_policy<K, V>
where
    *mut pair<K, V>: ConstructAt<T, V, *const T, V> + ConstructAt<T, V, *const T, V>,
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *const T,
        args_2: *mut V,
    ) {
        map_slot_policy::<K, V>::construct_ptr_ptr_allocator_move::<T>(alloc_, slot, args, args_2)
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, T: Copy, Args0: Copy, Args1: Copy>
    flat_hash_map::Construct<allocator<pair<K, V>>, K, V, *mut K, T, Args0, Args1> for map_slot_policy<K, V>
where
    *mut pair<K, V>: ConstructAt<K, T, Args0, Args1> + ConstructAt<K, T, Args0, Args1>,
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *mut K,
        args_2: *mut T,
    ) {
        map_slot_policy::<K, V>::construct_ptr_ptr_allocator::<Args0, Args1, T>(alloc_, slot, args, args_2)
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, T: Copy, Args0: Copy, Args1: Copy>
    flat_hash_map::Construct<ZoneAllocator<pair<K, V>>, K, V, *mut T, V, Args0, Args1> for map_slot_policy<K, V>
where
    *mut pair<K, V>: ConstructAt<T, V, Args0, Args1> + ConstructAt<T, V, Args0, Args1>,
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *mut T,
        args_2: *mut V,
    ) {
        map_slot_policy::<K, V>::construct_ptr_ptr_zone_allocator::<Args0, Args1, T>(alloc_, slot, args, args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(map_slot_policy<*const AllocateOp, *const AllocateOp> as ConstructBasicBlock<ZoneAllocator<pair<*const AllocateOp, *const AllocateOp>>, *const AllocateOp, *const AllocateOp, tuple_1_2<*mut *const AllocateOp>, tuple_0, ()>: construct(alloc_: *mut ZoneAllocator<pair<*const AllocateOp, *const AllocateOp>>, slot: *mut map_slot_type<*const AllocateOp, *const AllocateOp>, args: *const piecewise_construct_t, args_2: *mut tuple_1_2<*mut *const AllocateOp>, args_3: *mut tuple_0) = Self::construct_ptr);
#[cfg(feature = "v8")]
rt::forward!(map_slot_policy<*const AllocateOp, u32> as ConstructBasicBlock<ZoneAllocator<pair<*const AllocateOp, u32>>, *const AllocateOp, u32, tuple_1_2<*mut *const AllocateOp>, tuple_0, ()>: construct(alloc_: *mut ZoneAllocator<pair<*const AllocateOp, u32>>, slot: *mut map_slot_type<*const AllocateOp, u32>, args: *const piecewise_construct_t, args_2: *mut tuple_1_2<*mut *const AllocateOp>, args_3: *mut tuple_0) = Self::construct_ptr);

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, Args1: Copy, Args2: Copy, T: Copy>
    ConstructBasicBlock<allocator<pair<K, V>>, K, V, Args1, Args2, T> for map_slot_policy<K, V>
where
    *mut pair<K, V>: ConstructAtI32Pair<piecewise_construct_t, Args1, Args2, *const piecewise_construct_t, Args1, Args2, T, 0>
        + ConstructAtI32Pair<piecewise_construct_t, Args1, Args2, *const piecewise_construct_t, Args1, Args2, T, 0>,
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *const piecewise_construct_t,
        args_2: *mut Args1,
        args_3: *mut Args2,
    ) {
        map_slot_policy::<K, V>::construct_ptr_allocator::<Args1, Args2, T>(alloc_, slot, args, args_2, args_3)
    }
}

#[cfg(feature = "v8")]
impl<V: Copy, T: Copy, Args0: Copy, Args1: Copy>
    flat_hash_map::Construct<ZoneAllocator<pair<OpIndex, V>>, OpIndex, V, *const OpIndex, T, Args0, Args1>
    for map_slot_policy<OpIndex, V>
where
    *mut pair<OpIndex, V>: ConstructAt<OpIndex, T, Args0, Args1> + ConstructAt<OpIndex, T, Args0, Args1>,
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut ZoneAllocator<pair<OpIndex, V>>,
        slot: *mut map_slot_type<OpIndex, V>,
        args: *const OpIndex,
        args_2: *mut T,
    ) {
        map_slot_policy::<OpIndex, V>::construct_ptr_op_index::<Args0, Args1, T>(alloc_, slot, args, args_2)
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, T: Copy> ConstructBasicBlock<ZoneAllocator<pair<K, *mut T>>, K, *mut T, tuple_1<*const K>, tuple_0, ()>
    for map_slot_policy<K, *mut T>
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut ZoneAllocator<pair<K, *mut T>>,
        slot: *mut map_slot_type<K, *mut T>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1<*const K>,
        args_3: *mut tuple_0,
    ) {
        map_slot_policy::<K, *mut T>::construct_ptr_zone_allocator_2(alloc_, slot, args, args_2, args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    ConstructBasicBlock<ZoneAllocator<pair<*mut T, *mut U>>, *mut T, *mut U, tuple_1_2<*mut *mut T>, tuple_0, ()>
    for map_slot_policy<*mut T, *mut U>
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut ZoneAllocator<pair<*mut T, *mut U>>,
        slot: *mut map_slot_type<*mut T, *mut U>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1_2<*mut *mut T>,
        args_3: *mut tuple_0,
    ) {
        map_slot_policy::<*mut T, *mut U>::construct_ptr(alloc_, slot, args, args_2, args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(map_slot_policy<*mut InlinedAllocation, CandidateStatus> as ConstructBasicBlock<ZoneAllocator<pair<*mut InlinedAllocation, CandidateStatus>>, *mut InlinedAllocation, CandidateStatus, tuple_1_2<*mut *mut InlinedAllocation>, tuple_0, ()>: construct(alloc_: *mut ZoneAllocator<pair<*mut InlinedAllocation, CandidateStatus>>, slot: *mut map_slot_type<*mut InlinedAllocation, CandidateStatus>, args: *const piecewise_construct_t, args_2: *mut tuple_1_2<*mut *mut InlinedAllocation>, args_3: *mut tuple_0) = Self::construct_ptr);

#[cfg(feature = "v8")]
impl<T: Copy> Destroy<allocator<pair<i32, T>>, map_slot_type<i32, T>> for map_slot_policy<i32, T>
where
    T: Dtor<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(alloc_: *mut allocator<pair<i32, T>>, slot: *mut map_slot_type<i32, T>) -> false_type {
        map_slot_policy::<i32, T>::destroy::<0>(alloc_, slot)
    }
}

#[cfg(feature = "redline")]
rt::forward!(map_slot_policy<*mut Scope, FlatHashSetStringView> as Destroy<allocator<pair<*mut Scope, FlatHashSetStringView>>, map_slot_type<*mut Scope, FlatHashSetStringView>>: destroy(alloc_: *mut allocator<pair<*mut Scope, FlatHashSetStringView>>, slot: *mut map_slot_type<*mut Scope, FlatHashSetStringView>) -> false_type = Self::destroy::<16>);
#[cfg(feature = "v8")]
rt::forward!(map_slot_policy<u32, SmallVector<u8, 8>> as Destroy<AllocatorU32, map_slot_type<u32, SmallVector<u8, 8>>>: destroy(alloc_: *mut AllocatorU32, slot: *mut map_slot_type<u32, SmallVector<u8, 8>>) -> false_type = Self::destroy::<0>);
#[cfg(feature = "v8")]
rt::forward!(MapSlotPolicyTypedSlots as Destroy<allocator<PairMutablePage>, MapSlotTypeTypedSlots>: destroy(alloc_: *mut allocator<PairMutablePage>, slot: *mut MapSlotTypeTypedSlots) -> false_type = Self::destroy::<0>);
#[cfg(feature = "v8")]
rt::forward!(map_slot_policy<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>> as Destroy<AllocatorHeapObjectTagged, map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>: destroy(alloc_: *mut AllocatorHeapObjectTagged, slot: *mut map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>) -> false_type = Self::destroy::<0>);

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<U: Copy, T: Copy> Destroy<allocator<U>, map_slot_type<*mut Isolate, vector<T, allocator<T>>>>
    for map_slot_policy<*mut Isolate, vector<T, allocator<T>>>
where
    T: Dtor<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(
        alloc_: *mut allocator<U>,
        slot: *mut map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
    ) -> false_type {
        map_slot_policy::<*mut Isolate, vector<T, allocator<T>>>::destroy_allocator_ptr::<U>(alloc_, slot)
    }
}

#[cfg(feature = "v8")]
rt::forward!(map_slot_policy<BlockIndex, OptionalVariable> as Destroy<ZoneAllocator<pair<BlockIndex, OptionalVariable>>, map_slot_type<BlockIndex, OptionalVariable>>: destroy(alloc_: *mut ZoneAllocator<pair<BlockIndex, OptionalVariable>>, slot: *mut map_slot_type<BlockIndex, OptionalVariable>) -> false_type = Self::destroy_block_index);

#[cfg(feature = "v8")]
impl<T: Copy, K: Copy, V: Copy, const N: bool> Transfer<ZoneAllocator<T>, K, V, N> for map_slot_policy<K, V> {
    #[inline(always)]
    unsafe fn transfer(
        alloc_: *mut ZoneAllocator<T>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> false_type {
        map_slot_policy::<K, V>::transfer_zone_allocator::<T, N>(alloc_, new_slot, old_slot)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, K: Copy, V: Copy> Transfer<allocator<T>, K, V, false> for map_slot_policy<K, V>
where
    Self: Destroy<allocator<T>, map_slot_type<K, V>>,
    V: NewWithZone<*mut V, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn transfer(
        alloc_: *mut allocator<T>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> false_type {
        map_slot_policy::<K, V>::transfer_allocator::<T>(alloc_, new_slot, old_slot)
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
pub type HashElementString_2 = HashElement<hash::Hash<V<String>>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementNone = HashElement<hash::Hash<V<None_>>, true, 0>;

#[cfg(feature = "torque_base")]
pub type HashElementUsize = HashElement<hashing::hash<pair<usize, *mut Symbol>>, false, 8>;

impl<Hash: Copy> HashElement<Hash, true, 0> {
    #[inline]
    pub unsafe fn new(h: Hash, s: usize) -> Self { Self { seed: s, _of: PhantomData } }
}

impl<Hash: Copy> HashElement<Hash, false, 8> {
    #[inline]
    pub unsafe fn new(h: Hash, s: usize) -> Self { Self { seed: s >> 8, _of: PhantomData } }
}

#[cfg(feature = "v8")]
impl<K: Copy> HashElement<HashEqHash<K>, true, 0> {
    #[inline]
    pub unsafe fn call_ptr_ref(this: *const Self, key: K, p2: *mut K) -> usize
    where
        HashEqHash<K>: HashWithSeed_2<K, K>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_hash_eq_hash::<K, _, _>(
            HashEqHash::<K> { _empty: 0, _of: PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_ptr<T: Copy>(this: *const Self, key: K, p2: *const K, p3: *mut T) -> usize
    where
        HashEqHash<K>: HashWithSeed_2<K, K>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_hash_eq_hash::<K, _, _>(
            HashEqHash::<K> { _empty: 0, _of: PhantomData },
            key,
            (*this).seed,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HashElement<HashEqHash<T>, true, 0> {
    #[inline]
    pub unsafe fn call<K: Copy, U: Copy>(this: *const Self, key: U) -> usize
    where
        HashEqHash<T>: HashWithSeed_2<U, K>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_hash_eq_hash::<K, _, _>(
            HashEqHash::<T> { _empty: 0, _of: PhantomData },
            key,
            (*this).seed,
        )
    }
}

#[cfg(feature = "v8")]
impl HashElement<StringHash, true, 0> {
    #[inline]
    pub unsafe fn call<K: Copy, T: Copy>(this: *const Self, key: T) -> usize
    where
        HashWithSeed: HashStringHash<T, K>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        <HashWithSeed as HashStringHash<T, K>>::hash(
            rt::zeroed!(HashWithSeed),
            StringHash { _empty: 0 },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_2<K: Copy, T: Copy, U: Copy>(this: *const Self, key: T, p2: *const K, p3: *mut U) -> usize
    where
        HashWithSeed: HashStringHash<T, K>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        <HashWithSeed as HashStringHash<T, K>>::hash(
            rt::zeroed!(HashWithSeed),
            StringHash { _empty: 0 },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_ref<K: Copy, T: Copy>(this: *const Self, key: T, p2: *mut K) -> usize
    where
        HashWithSeed: HashStringHash<T, K>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        <HashWithSeed as HashStringHash<T, K>>::hash(
            rt::zeroed!(HashWithSeed),
            StringHash { _empty: 0 },
            key,
            (*this).seed,
        )
    }
}

impl<K: Copy> HashElement<hash::Hash<K>, true, 0> {
    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy>(this: *const Self, key: T, p2: *const K, p3: *mut U) -> usize
    where
        HashWithSeed: Hash<K, T, hash::Hash<K>>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        <HashWithSeed as Hash<K, T, hash::Hash<K>>>::hash(
            rt::zeroed!(HashWithSeed),
            hash::Hash::<K> { _empty: 0, _of: PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, key: T) -> usize
    where
        HashWithSeed: Hash<K, T, hash::Hash<K>>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        <HashWithSeed as Hash<K, T, hash::Hash<K>>>::hash(
            rt::zeroed!(HashWithSeed),
            hash::Hash::<K> { _empty: 0, _of: PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_ref<T: Copy>(this: *const Self, key: T, p2: *mut K) -> usize
    where
        HashWithSeed: Hash<K, T, hash::Hash<K>>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        <HashWithSeed as Hash<K, T, hash::Hash<K>>>::hash(
            rt::zeroed!(HashWithSeed),
            hash::Hash::<K> { _empty: 0, _of: PhantomData },
            key,
            (*this).seed,
        )
    }
}

impl<K: Copy> HashElement<hashing::hash<K>, false, 8> {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *const K) -> usize
    where
        hashing::hash<K>: hashing::Call<*const K, ()>,
    {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        <hashing::hash<K> as hashing::Call<*const K, ()>>::call(hashing::hash::<K> { _empty: 0, _of: PhantomData }, key)
            ^ (*this).seed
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

#[cfg(feature = "v8")]
pub trait HashStringHash<T, T_2>: Sized {
    unsafe fn hash(this: HashWithSeed, hasher: StringHash, value: T, seed: usize) -> usize;
}

pub trait Hash<T, U, Hasher>: Sized {
    unsafe fn hash(this: HashWithSeed, hasher: Hasher, value: U, seed: usize) -> usize;
}

#[cfg(feature = "v8")]
impl<K: Copy> CallHeapObjectHeader<K, K, usize, *mut K, (), (), ()> for HashElement<HashEqHash<K>, true, 0>
where
    HashEqHash<K>: HashWithSeed_2<K, K>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: K, p2: *mut K) -> usize {
        HashElement::<HashEqHash<K>, true, 0>::call_ptr_ref(this, key, p2)
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, T: Copy> CallWithLhsHeapObjectHeader<K, *const K, T, usize, K, *const K, *mut T, (), ()>
    for HashElement<HashEqHash<K>, true, 0>
where
    HashEqHash<K>: HashWithSeed_2<K, K>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: K, p2: *const K, p3: *mut T) -> usize {
        HashElement::<HashEqHash<K>, true, 0>::call_ptr::<T>(this, key, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl<U: Copy, K: Copy, T: Copy> crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Call<U, K>
    for HashElement<HashEqHash<T>, true, 0>
where
    HashEqHash<T>: HashWithSeed_2<U, K>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: U) -> usize {
        HashElement::<HashEqHash<T>, true, 0>::call::<K, U>(this, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, K: Copy> crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Call<T, K>
    for HashElement<StringHash, true, 0>
where
    HashWithSeed: HashStringHash<T, K>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: T) -> usize { HashElement::<StringHash, true, 0>::call::<K, T>(this, key) }
}

#[cfg(feature = "v8")]
impl<T: Copy, K: Copy, U: Copy> CallWithLhsHeapObjectHeader<T, *const K, U, usize, K, *const K, *mut U, (), ()>
    for HashElement<StringHash, true, 0>
where
    HashWithSeed: HashStringHash<T, K>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: T, p2: *const K, p3: *mut U) -> usize {
        HashElement::<StringHash, true, 0>::call_2::<K, T, U>(this, key, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, K: Copy> CallHeapObjectHeader<T, K, usize, *mut K, (), (), ()> for HashElement<StringHash, true, 0>
where
    HashWithSeed: HashStringHash<T, K>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: T, p2: *mut K) -> usize {
        HashElement::<StringHash, true, 0>::call_ref::<K, T>(this, key, p2)
    }
}

impl<T: Copy, K: Copy, U: Copy> CallWithLhsHeapObjectHeader<T, *const K, U, usize, K, *const K, *mut U, (), ()>
    for HashElement<hash::Hash<K>, true, 0>
where
    HashWithSeed: Hash<K, T, hash::Hash<K>>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: T, p2: *const K, p3: *mut U) -> usize {
        HashElement::<hash::Hash<K>, true, 0>::call_2::<T, U>(this, key, p2, p3)
    }
}

impl<T: Copy, K: Copy> crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Call<T, K>
    for HashElement<hash::Hash<K>, true, 0>
where
    HashWithSeed: Hash<K, T, hash::Hash<K>>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: T) -> usize { HashElement::<hash::Hash<K>, true, 0>::call::<T>(this, key) }
}

impl<T: Copy, K: Copy> CallHeapObjectHeader<T, K, usize, *mut K, (), (), ()> for HashElement<hash::Hash<K>, true, 0>
where
    HashWithSeed: Hash<K, T, hash::Hash<K>>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: T, p2: *mut K) -> usize {
        HashElement::<hash::Hash<K>, true, 0>::call_ref::<T>(this, key, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(HashElement<StateHash, false, 8> as CallHeapObjectHeader<*mut DFAState, *mut DFAState, usize, *mut *mut DFAState, (), (), ()>: call(this: *const Self, key: *mut DFAState, p2: *mut *mut DFAState) -> usize = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<StateHash, false, 8> as CallDfaState<DFAState, *mut DFAState>: call(this: *const Self, key: *mut DFAState) -> usize = Self::call_state_hash);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<PrefilterHash, false, 8> as CallHeapObjectHeader<*mut Prefilter, *mut Prefilter, usize, *mut *mut Prefilter, (), (), ()>: call(this: *const Self, key: *mut Prefilter, p2: *mut *mut Prefilter) -> usize = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<PrefilterHash, false, 8> as CallDfaState<Prefilter, *mut Prefilter>: call(this: *const Self, key: *mut Prefilter) -> usize = Self::call_prefilter_hash);
#[cfg(feature = "v8")]
rt::forward!(HashElement<hashing::hash<*mut BasePage>, false, 8> as CallWithLhsHeapObjectHeader<*mut BasePage, *const *mut BasePage, isize, usize, *mut BasePage, *const *mut BasePage, *mut isize, (), ()>: call(this: *const Self, key: *mut BasePage, p2: *const *mut BasePage, p3: *mut isize) -> usize = Self::call_base_page);
#[cfg(feature = "v8")]
rt::forward!(HashElement<hashing::hash<*mut BasePage>, false, 8> as Call<*mut BasePage>: call(this: *const Self, key: *mut BasePage) -> usize = Self::call_base_page_hash);
#[cfg(feature = "torque_base")]
rt::forward!(HashElementUsize as CallWithLhsHeapObjectHeader<*const pair<usize, *mut Symbol>, *const pair<usize, *mut Symbol>, SetItem, usize, pair<usize, *mut Symbol>, *const pair<usize, *mut Symbol>, *mut SetItem, (), ()>: call(this: *const Self, key: *const pair<usize, *mut Symbol>, p2: *const pair<usize, *mut Symbol>, p3: *mut SetItem) -> usize = Self::call_usize);

impl<K: Copy> Call<*const K> for HashElement<hashing::hash<K>, false, 8>
where
    hashing::hash<K>: hashing::Call<*const K, ()>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const K) -> usize {
        HashElement::<hashing::hash<K>, false, 8>::call(this, key)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashElement<HashMutablePage, false, 8> as CallMutablePage<*mut MutablePage, unique_ptr<TypedSlots, default_delete<TypedSlots>>, usize, *const *mut MutablePage, *mut unique_ptr<TypedSlots, default_delete<TypedSlots>>>: call(this: Self, key: *mut MutablePage, p2: *const *mut MutablePage, p3: *mut unique_ptr<TypedSlots, default_delete<TypedSlots>>) -> usize = Self::call);
#[cfg(feature = "torque_base")]
rt::forward!(HashElement<hashing::hash<Item>, false, 8> as CallHeapObjectHeader<*const Item, Item, usize, *mut Item, (), (), ()>: call(this: *const Self, key: *const Item, p2: *mut Item) -> usize = Self::call_item);

#[cfg(feature = "v8")]
impl<T: Copy> CallCppGcManagedBase<Tagged<T>> for HashElement<ObjectHasher, false, 8> {
    #[inline(always)]
    unsafe fn call(this: Self, key: Tagged<T>) -> usize { HashElement::<ObjectHasher, false, 8>::call::<T>(this, key) }
}

#[cfg(feature = "v8")]
rt::forward!(HashElement<ObjectHasher, false, 8> as CallMutablePage<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>, usize, *const TaggedHeapObject, *mut SmallVector<TaggedHeapObject, 1>>: call(this: Self, key: TaggedHeapObject, p2: *const TaggedHeapObject, p3: *mut SmallVector<TaggedHeapObject, 1>) -> usize = Self::call_heap_object);
#[cfg(feature = "v8")]
rt::forward!(HashElement<ObjectHasher, false, 8> as CallCppGcManagedBase<TaggedHeapObject>: call(this: Self, key: TaggedHeapObject) -> usize = Self::call_object_hasher_heap_object);
#[cfg(feature = "v8")]
rt::forward!(HashElement<ObjectHasher, false, 8> as CallWithLhs<Tagged<String>, usize, *mut Tagged<String>>: call(this: Self, key: Tagged<String>, p2: *mut Tagged<String>) -> usize = Self::call_string);
#[cfg(feature = "v8")]
rt::forward!(HashElement<ObjectHasher, false, 8> as CallWithLhs<TaggedUnion<UnionCppGCManagedBase>, usize, *mut TaggedUnion<UnionCppGCManagedBase>>: call(this: Self, key: TaggedUnion<UnionCppGCManagedBase>, p2: *mut TaggedUnion<UnionCppGCManagedBase>) -> usize = Self::call_js_object);

/// No arguments function hash function for a specific key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey<Hash, Key, const IS_ABSL: bool, const SEED_SHIFT: usize, T = Key> {
    pub key: T,
    pub _of: PhantomData<(Hash, Key)>,
}

#[cfg(feature = "v8")]
pub type HashKeyHeapObjectHeader = HashKey<HashEqHash<*const HeapObjectHeader>, *const HeapObjectHeader, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyHeapObjectHeader_2 = HashKey<HashEqHash<*const HeapObjectHeader>, *mut HeapObjectHeader, true, 0>;

#[cfg(feature = "redline")]
pub type HashKeyBinding = HashKey<HashEqHash<*const Binding>, *mut Binding, true, 0>;

#[cfg(feature = "redline")]
pub type HashKeyNode = HashKey<HashEqHash<*const Node>, *mut Node, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAstRawString = HashKey<HashEqHash<*const AstRawString>, *const AstRawString, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInstruction = HashKey<HashEqHash<*const Instruction>, *const Instruction, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAllocateOp = HashKey<HashEqHash<*const AllocateOp>, *const AllocateOp, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyPackNode = HashKey<HashEqHash<*const PackNode>, *const PackNode, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBasicBlock = HashKey<HashEqHash<*const BasicBlock>, *const BasicBlock, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyNodeBase = HashKey<HashEqHash<*const NodeBase>, *const NodeBase, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyHeapObjectHeader_3 = HashKey<HashEqHash<*mut HeapObjectHeader>, *mut HeapObjectHeader, true, 0>;

#[cfg(feature = "unittests")]
pub type HashKeyDFAState = HashKey<HashEqHash<*mut DFAState>, *mut DFAState, true, 0>;

#[cfg(feature = "unittests")]
pub type HashKeyRegexp = HashKey<HashEqHash<*mut Regexp>, *mut Regexp, true, 0>;

#[cfg(feature = "redline")]
pub type HashKeyBinding_2 = HashKey<HashEqHash<*mut Binding>, *mut Binding, true, 0>;

#[cfg(feature = "redline")]
pub type HashKeyScope = HashKey<HashEqHash<*mut Scope>, *mut Scope, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyIsolate = HashKey<HashEqHash<*mut Isolate>, *mut Isolate, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyNormalPage = HashKey<HashEqHash<*mut NormalPage>, *mut NormalPage, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBlock = HashKey<HashEqHash<*mut Block>, *mut Block, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBasicBlock_2 = HashKey<HashEqHash<*mut BasicBlock>, *mut BasicBlock, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyDeoptFrame = HashKey<HashEqHash<*mut DeoptFrame>, *mut DeoptFrame, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInlinedAllocation = HashKey<HashEqHash<*mut InlinedAllocation>, *mut InlinedAllocation, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadTaggedField = HashKey<HashEqHash<*mut LoadTaggedField>, *mut LoadTaggedField, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAbort = HashKey<HashEqHash<*mut NodeBase>, *mut Abort, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAllocateElementsArray = HashKey<HashEqHash<*mut NodeBase>, *mut AllocateElementsArray, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAllocationBlock = HashKey<HashEqHash<*mut NodeBase>, *mut AllocationBlock, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyArgumentsElements = HashKey<HashEqHash<*mut NodeBase>, *mut ArgumentsElements, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyArgumentsLength = HashKey<HashEqHash<*mut NodeBase>, *mut ArgumentsLength, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAssertInt32 = HashKey<HashEqHash<*mut NodeBase>, *mut AssertInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAssertPeeled = HashKey<HashEqHash<*mut NodeBase>, *mut AssertPeeled, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAssertRangeFloat64 = HashKey<HashEqHash<*mut NodeBase>, *mut AssertRangeFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAssertRangeInt32 = HashKey<HashEqHash<*mut NodeBase>, *mut AssertRangeInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAssumeMap = HashKey<HashEqHash<*mut NodeBase>, *mut AssumeMap, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyAssumeType = HashKey<HashEqHash<*mut NodeBase>, *mut AssumeType, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBigIntBinaryOperation = HashKey<HashEqHash<*mut NodeBase>, *mut BigIntBinaryOperation, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBigIntCompare = HashKey<HashEqHash<*mut NodeBase>, *mut BigIntCompare, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBigIntNegate = HashKey<HashEqHash<*mut NodeBase>, *mut BigIntNegate, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfFloat64Compare = HashKey<HashEqHash<*mut NodeBase>, *mut BranchIfFloat64Compare, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfFloat64IsHole = HashKey<HashEqHash<*mut NodeBase>, *mut BranchIfFloat64IsHole, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfFloat64IsUndefinedOrHole =
    HashKey<HashEqHash<*mut NodeBase>, *mut BranchIfFloat64IsUndefinedOrHole, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfFloat64ToBooleanTrue =
    HashKey<HashEqHash<*mut NodeBase>, *mut BranchIfFloat64ToBooleanTrue, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfHoleyFloat64ToBooleanTrue =
    HashKey<HashEqHash<*mut NodeBase>, *mut BranchIfHoleyFloat64ToBooleanTrue, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfInt32BitwiseAndNonZero =
    HashKey<HashEqHash<*mut NodeBase>, *mut BranchIfInt32BitwiseAndNonZero, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfInt32Compare = HashKey<HashEqHash<*mut NodeBase>, *mut BranchIfInt32Compare, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfInt32ToBooleanTrue =
    HashKey<HashEqHash<*mut NodeBase>, *mut BranchIfInt32ToBooleanTrue, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfIntPtrToBooleanTrue =
    HashKey<HashEqHash<*mut NodeBase>, *mut BranchIfIntPtrToBooleanTrue, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfJSReceiver = HashKey<HashEqHash<*mut NodeBase>, *mut BranchIfJSReceiver, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfReferenceEqual = HashKey<HashEqHash<*mut NodeBase>, *mut BranchIfReferenceEqual, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfRootConstant = HashKey<HashEqHash<*mut NodeBase>, *mut BranchIfRootConstant, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfSmi = HashKey<HashEqHash<*mut NodeBase>, *mut BranchIfSmi, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfToBooleanTrue = HashKey<HashEqHash<*mut NodeBase>, *mut BranchIfToBooleanTrue, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfTypedArrayBounds = HashKey<HashEqHash<*mut NodeBase>, *mut BranchIfTypedArrayBounds, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfUint32Compare = HashKey<HashEqHash<*mut NodeBase>, *mut BranchIfUint32Compare, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfUndefinedOrNull = HashKey<HashEqHash<*mut NodeBase>, *mut BranchIfUndefinedOrNull, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBranchIfUndetectable = HashKey<HashEqHash<*mut NodeBase>, *mut BranchIfUndetectable, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBuiltinStringFromCharCode = HashKey<HashEqHash<*mut NodeBase>, *mut BuiltinStringFromCharCode, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt =
    HashKey<HashEqHash<*mut NodeBase>, *mut BuiltinStringPrototypeCharCodeOrCodePointAt, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCall = HashKey<HashEqHash<*mut NodeBase>, *mut maglev_ir::Call, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCallBuiltin = HashKey<HashEqHash<*mut NodeBase>, *mut CallBuiltin, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCallForwardVarargs = HashKey<HashEqHash<*mut NodeBase>, *mut CallForwardVarargs, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCallKnownApiFunction = HashKey<HashEqHash<*mut NodeBase>, *mut CallKnownApiFunction, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCallKnownBuiltin = HashKey<HashEqHash<*mut NodeBase>, *mut CallKnownBuiltin, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCallKnownJSFunction = HashKey<HashEqHash<*mut NodeBase>, *mut CallKnownJSFunction, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCallRuntime = HashKey<HashEqHash<*mut NodeBase>, *mut CallRuntime, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCallSelf = HashKey<HashEqHash<*mut NodeBase>, *mut CallSelf, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCallWithArrayLike = HashKey<HashEqHash<*mut NodeBase>, *mut CallWithArrayLike, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCallWithSpread = HashKey<HashEqHash<*mut NodeBase>, *mut CallWithSpread, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyChangeFloat64ToHoleyFloat64 =
    HashKey<HashEqHash<*mut NodeBase>, *mut ChangeFloat64ToHoleyFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyChangeInt32ToFloat64 = HashKey<HashEqHash<*mut NodeBase>, *mut ChangeInt32ToFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyChangeInt32ToHoleyFloat64 = HashKey<HashEqHash<*mut NodeBase>, *mut ChangeInt32ToHoleyFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyChangeIntPtrToFloat64 = HashKey<HashEqHash<*mut NodeBase>, *mut ChangeIntPtrToFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyChangeUint32ToFloat64 = HashKey<HashEqHash<*mut NodeBase>, *mut ChangeUint32ToFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyChangeUint32ToHoleyFloat64 =
    HashKey<HashEqHash<*mut NodeBase>, *mut ChangeUint32ToHoleyFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckCacheIndicesNotCleared =
    HashKey<HashEqHash<*mut NodeBase>, *mut CheckCacheIndicesNotCleared, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckConstructResult = HashKey<HashEqHash<*mut NodeBase>, *mut CheckConstructResult, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckDerivedConstructResult =
    HashKey<HashEqHash<*mut NodeBase>, *mut CheckDerivedConstructResult, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckDetectableCallable = HashKey<HashEqHash<*mut NodeBase>, *mut CheckDetectableCallable, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckDynamicValue = HashKey<HashEqHash<*mut NodeBase>, *mut CheckDynamicValue, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckFloat64IsSmi = HashKey<HashEqHash<*mut NodeBase>, *mut CheckFloat64IsSmi, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckFloat64SameValue = HashKey<HashEqHash<*mut NodeBase>, *mut CheckFloat64SameValue, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckHeapObject = HashKey<HashEqHash<*mut NodeBase>, *mut CheckHeapObject, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckHoleyFloat64IsSmi = HashKey<HashEqHash<*mut NodeBase>, *mut CheckHoleyFloat64IsSmi, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckHoleyFloat64NotHoleOrUndefined =
    HashKey<HashEqHash<*mut NodeBase>, *mut CheckHoleyFloat64NotHoleOrUndefined, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckHomomorphicMap = HashKey<HashEqHash<*mut NodeBase>, *mut CheckHomomorphicMap, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckInstanceType = HashKey<HashEqHash<*mut NodeBase>, *mut CheckInstanceType, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckInt32Condition = HashKey<HashEqHash<*mut NodeBase>, *mut CheckInt32Condition, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckInt32IsSmi = HashKey<HashEqHash<*mut NodeBase>, *mut CheckInt32IsSmi, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckIntPtrIsSmi = HashKey<HashEqHash<*mut NodeBase>, *mut CheckIntPtrIsSmi, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckJSDataViewBounds = HashKey<HashEqHash<*mut NodeBase>, *mut CheckJSDataViewBounds, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckJSReceiverOrNullOrUndefined =
    HashKey<HashEqHash<*mut NodeBase>, *mut CheckJSReceiverOrNullOrUndefined, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckMaglevType = HashKey<HashEqHash<*mut NodeBase>, *mut CheckMaglevType, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckMaps = HashKey<HashEqHash<*mut NodeBase>, *mut CheckMaps, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckMapsWithAlreadyLoadedMap =
    HashKey<HashEqHash<*mut NodeBase>, *mut CheckMapsWithAlreadyLoadedMap, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckMapsWithMigration = HashKey<HashEqHash<*mut NodeBase>, *mut CheckMapsWithMigration, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckMapsWithMigrationAndDeopt =
    HashKey<HashEqHash<*mut NodeBase>, *mut CheckMapsWithMigrationAndDeopt, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckNotHole = HashKey<HashEqHash<*mut NodeBase>, *mut CheckNotHole, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckNotUndefined = HashKey<HashEqHash<*mut NodeBase>, *mut CheckNotUndefined, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckNumber = HashKey<HashEqHash<*mut NodeBase>, *mut CheckNumber, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckSmi = HashKey<HashEqHash<*mut NodeBase>, *mut CheckSmi, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckString = HashKey<HashEqHash<*mut NodeBase>, *mut CheckString, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckStringOrOddball = HashKey<HashEqHash<*mut NodeBase>, *mut CheckStringOrOddball, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckStringOrStringWrapper =
    HashKey<HashEqHash<*mut NodeBase>, *mut CheckStringOrStringWrapper, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckSymbol = HashKey<HashEqHash<*mut NodeBase>, *mut CheckSymbol, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckTypedArrayBounds = HashKey<HashEqHash<*mut NodeBase>, *mut CheckTypedArrayBounds, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckTypedArrayValid = HashKey<HashEqHash<*mut NodeBase>, *mut CheckTypedArrayValid, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckUint32IsSmi = HashKey<HashEqHash<*mut NodeBase>, *mut CheckUint32IsSmi, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckValue = HashKey<HashEqHash<*mut NodeBase>, *mut CheckValue, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckValueEqualsInt32 = HashKey<HashEqHash<*mut NodeBase>, *mut CheckValueEqualsInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckValueEqualsString = HashKey<HashEqHash<*mut NodeBase>, *mut CheckValueEqualsString, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedFloat64ToInt32 = HashKey<HashEqHash<*mut NodeBase>, *mut CheckedFloat64ToInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedFloat64ToSmiSizedInt32 =
    HashKey<HashEqHash<*mut NodeBase>, *mut CheckedFloat64ToSmiSizedInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedFloat64ToUint32 = HashKey<HashEqHash<*mut NodeBase>, *mut CheckedFloat64ToUint32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedHoleyFloat64ToFloat64 =
    HashKey<HashEqHash<*mut NodeBase>, *mut CheckedHoleyFloat64ToFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedHoleyFloat64ToInt32 =
    HashKey<HashEqHash<*mut NodeBase>, *mut CheckedHoleyFloat64ToInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedHoleyFloat64ToSmiSizedInt32 =
    HashKey<HashEqHash<*mut NodeBase>, *mut CheckedHoleyFloat64ToSmiSizedInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedHoleyFloat64ToUint32 =
    HashKey<HashEqHash<*mut NodeBase>, *mut CheckedHoleyFloat64ToUint32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedInt32ToUint32 = HashKey<HashEqHash<*mut NodeBase>, *mut CheckedInt32ToUint32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedIntPtrToInt32 = HashKey<HashEqHash<*mut NodeBase>, *mut CheckedIntPtrToInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedIntPtrToUint32 = HashKey<HashEqHash<*mut NodeBase>, *mut CheckedIntPtrToUint32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedInternalizedString = HashKey<HashEqHash<*mut NodeBase>, *mut CheckedInternalizedString, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedNumberOrOddballToFloat64 =
    HashKey<HashEqHash<*mut NodeBase>, *mut CheckedNumberOrOddballToFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedNumberOrOddballToHoleyFloat64 =
    HashKey<HashEqHash<*mut NodeBase>, *mut CheckedNumberOrOddballToHoleyFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedNumberOrOddballToUint8Clamped =
    HashKey<HashEqHash<*mut NodeBase>, *mut CheckedNumberOrOddballToUint8Clamped, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedNumberToFloat64 = HashKey<HashEqHash<*mut NodeBase>, *mut CheckedNumberToFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedNumberToInt32 = HashKey<HashEqHash<*mut NodeBase>, *mut CheckedNumberToInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedObjectToIndex = HashKey<HashEqHash<*mut NodeBase>, *mut CheckedObjectToIndex, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedSmiDecrement = HashKey<HashEqHash<*mut NodeBase>, *mut CheckedSmiDecrement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedSmiIncrement = HashKey<HashEqHash<*mut NodeBase>, *mut CheckedSmiIncrement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedSmiSizedInt32 = HashKey<HashEqHash<*mut NodeBase>, *mut CheckedSmiSizedInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedSmiTagFloat64 = HashKey<HashEqHash<*mut NodeBase>, *mut CheckedSmiTagFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedSmiTagHoleyFloat64 = HashKey<HashEqHash<*mut NodeBase>, *mut CheckedSmiTagHoleyFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedSmiTagInt32 = HashKey<HashEqHash<*mut NodeBase>, *mut CheckedSmiTagInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedSmiTagIntPtr = HashKey<HashEqHash<*mut NodeBase>, *mut CheckedSmiTagIntPtr, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedSmiTagUint32 = HashKey<HashEqHash<*mut NodeBase>, *mut CheckedSmiTagUint32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedSmiUntag = HashKey<HashEqHash<*mut NodeBase>, *mut CheckedSmiUntag, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckedUint32ToInt32 = HashKey<HashEqHash<*mut NodeBase>, *mut CheckedUint32ToInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCheckpointedJump = HashKey<HashEqHash<*mut NodeBase>, *mut CheckpointedJump, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyConsStringMap = HashKey<HashEqHash<*mut NodeBase>, *mut ConsStringMap, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyConstantGapMove = HashKey<HashEqHash<*mut NodeBase>, *mut ConstantGapMove, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyConstruct = HashKey<HashEqHash<*mut NodeBase>, *mut maglev_ir::Construct, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyConstructForwardVarargs = HashKey<HashEqHash<*mut NodeBase>, *mut ConstructForwardVarargs, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyConstructWithSpread = HashKey<HashEqHash<*mut NodeBase>, *mut ConstructWithSpread, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyConvertHoleToUndefined = HashKey<HashEqHash<*mut NodeBase>, *mut ConvertHoleToUndefined, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyConvertReceiver = HashKey<HashEqHash<*mut NodeBase>, *mut ConvertReceiver, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCreateArrayLiteral = HashKey<HashEqHash<*mut NodeBase>, *mut CreateArrayLiteral, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCreateClosure = HashKey<HashEqHash<*mut NodeBase>, *mut CreateClosure, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCreateFastArrayElements = HashKey<HashEqHash<*mut NodeBase>, *mut CreateFastArrayElements, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCreateFunctionContext = HashKey<HashEqHash<*mut NodeBase>, *mut CreateFunctionContext, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCreateObjectLiteral = HashKey<HashEqHash<*mut NodeBase>, *mut CreateObjectLiteral, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCreateRegExpLiteral = HashKey<HashEqHash<*mut NodeBase>, *mut CreateRegExpLiteral, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCreateShallowArrayLiteral = HashKey<HashEqHash<*mut NodeBase>, *mut CreateShallowArrayLiteral, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyCreateShallowObjectLiteral =
    HashKey<HashEqHash<*mut NodeBase>, *mut CreateShallowObjectLiteral, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyDead = HashKey<HashEqHash<*mut NodeBase>, *mut Dead, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyDeadValue = HashKey<HashEqHash<*mut NodeBase>, *mut DeadValue, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyDebugBreak = HashKey<HashEqHash<*mut NodeBase>, *mut DebugBreak, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyDefineKeyedOwnGeneric = HashKey<HashEqHash<*mut NodeBase>, *mut DefineKeyedOwnGeneric, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyDefineNamedOwnGeneric = HashKey<HashEqHash<*mut NodeBase>, *mut DefineNamedOwnGeneric, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyDeleteProperty = HashKey<HashEqHash<*mut NodeBase>, *mut DeleteProperty, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyDeopt = HashKey<HashEqHash<*mut NodeBase>, *mut Deopt, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyEnsureWritableFastElements =
    HashKey<HashEqHash<*mut NodeBase>, *mut EnsureWritableFastElements, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyExtendPropertiesBackingStore =
    HashKey<HashEqHash<*mut NodeBase>, *mut ExtendPropertiesBackingStore, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFastCreateClosure = HashKey<HashEqHash<*mut NodeBase>, *mut FastCreateClosure, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Abs = HashKey<HashEqHash<*mut NodeBase>, *mut Float64Abs, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Add = HashKey<HashEqHash<*mut NodeBase>, *mut Float64Add, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Compare = HashKey<HashEqHash<*mut NodeBase>, *mut Float64Compare, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Constant = HashKey<HashEqHash<*mut NodeBase>, *mut Float64Constant, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64CountLeadingZeros = HashKey<HashEqHash<*mut NodeBase>, *mut Float64CountLeadingZeros, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Divide = HashKey<HashEqHash<*mut NodeBase>, *mut Float64Divide, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Exponentiate = HashKey<HashEqHash<*mut NodeBase>, *mut Float64Exponentiate, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Ieee754Binary = HashKey<HashEqHash<*mut NodeBase>, *mut Float64Ieee754Binary, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Ieee754Unary = HashKey<HashEqHash<*mut NodeBase>, *mut Float64Ieee754Unary, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Max = HashKey<HashEqHash<*mut NodeBase>, *mut Float64Max, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Min = HashKey<HashEqHash<*mut NodeBase>, *mut Float64Min, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Modulus = HashKey<HashEqHash<*mut NodeBase>, *mut Float64Modulus, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Multiply = HashKey<HashEqHash<*mut NodeBase>, *mut Float64Multiply, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Negate = HashKey<HashEqHash<*mut NodeBase>, *mut Float64Negate, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Round = HashKey<HashEqHash<*mut NodeBase>, *mut Float64Round, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64RoundToFloat32 = HashKey<HashEqHash<*mut NodeBase>, *mut Float64RoundToFloat32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64SameValue = HashKey<HashEqHash<*mut NodeBase>, *mut Float64SameValue, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64SpeculateSafeAdd = HashKey<HashEqHash<*mut NodeBase>, *mut Float64SpeculateSafeAdd, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Sqrt = HashKey<HashEqHash<*mut NodeBase>, *mut Float64Sqrt, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64Subtract = HashKey<HashEqHash<*mut NodeBase>, *mut Float64Subtract, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64ToBoolean = HashKey<HashEqHash<*mut NodeBase>, *mut Float64ToBoolean, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64ToSilencedFloat64 = HashKey<HashEqHash<*mut NodeBase>, *mut Float64ToSilencedFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64ToString = HashKey<HashEqHash<*mut NodeBase>, *mut Float64ToString, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64ToTagged = HashKey<HashEqHash<*mut NodeBase>, *mut Float64ToTagged, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFloat64ToUint8Clamped = HashKey<HashEqHash<*mut NodeBase>, *mut Float64ToUint8Clamped, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyForInNext = HashKey<HashEqHash<*mut NodeBase>, *mut ForInNext, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyForInPrepare = HashKey<HashEqHash<*mut NodeBase>, *mut ForInPrepare, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFulfillPromise = HashKey<HashEqHash<*mut NodeBase>, *mut FulfillPromise, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyFunctionEntryStackCheck = HashKey<HashEqHash<*mut NodeBase>, *mut FunctionEntryStackCheck, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGapMove = HashKey<HashEqHash<*mut NodeBase>, *mut GapMove, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGeneratorRestoreRegister = HashKey<HashEqHash<*mut NodeBase>, *mut GeneratorRestoreRegister, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGeneratorStore = HashKey<HashEqHash<*mut NodeBase>, *mut GeneratorStore, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericAdd = HashKey<HashEqHash<*mut NodeBase>, *mut GenericAdd, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericBitwiseAnd = HashKey<HashEqHash<*mut NodeBase>, *mut GenericBitwiseAnd, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericBitwiseNot = HashKey<HashEqHash<*mut NodeBase>, *mut GenericBitwiseNot, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericBitwiseOr = HashKey<HashEqHash<*mut NodeBase>, *mut GenericBitwiseOr, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericBitwiseXor = HashKey<HashEqHash<*mut NodeBase>, *mut GenericBitwiseXor, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericDecrement = HashKey<HashEqHash<*mut NodeBase>, *mut GenericDecrement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericDivide = HashKey<HashEqHash<*mut NodeBase>, *mut GenericDivide, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericEqual = HashKey<HashEqHash<*mut NodeBase>, *mut GenericEqual, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericExponentiate = HashKey<HashEqHash<*mut NodeBase>, *mut GenericExponentiate, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericGreaterThan = HashKey<HashEqHash<*mut NodeBase>, *mut GenericGreaterThan, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericGreaterThanOrEqual = HashKey<HashEqHash<*mut NodeBase>, *mut GenericGreaterThanOrEqual, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericIncrement = HashKey<HashEqHash<*mut NodeBase>, *mut GenericIncrement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericLessThan = HashKey<HashEqHash<*mut NodeBase>, *mut GenericLessThan, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericLessThanOrEqual = HashKey<HashEqHash<*mut NodeBase>, *mut GenericLessThanOrEqual, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericModulus = HashKey<HashEqHash<*mut NodeBase>, *mut GenericModulus, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericMultiply = HashKey<HashEqHash<*mut NodeBase>, *mut GenericMultiply, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericNegate = HashKey<HashEqHash<*mut NodeBase>, *mut GenericNegate, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericShiftLeft = HashKey<HashEqHash<*mut NodeBase>, *mut GenericShiftLeft, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericShiftRight = HashKey<HashEqHash<*mut NodeBase>, *mut GenericShiftRight, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericShiftRightLogical = HashKey<HashEqHash<*mut NodeBase>, *mut GenericShiftRightLogical, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericStrictEqual = HashKey<HashEqHash<*mut NodeBase>, *mut GenericStrictEqual, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGenericSubtract = HashKey<HashEqHash<*mut NodeBase>, *mut GenericSubtract, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGetContinuationPreservedEmbedderData =
    HashKey<HashEqHash<*mut NodeBase>, *mut GetContinuationPreservedEmbedderData, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGetIterator = HashKey<HashEqHash<*mut NodeBase>, *mut GetIterator, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGetKeyedGeneric = HashKey<HashEqHash<*mut NodeBase>, *mut GetKeyedGeneric, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGetSecondReturnedValue = HashKey<HashEqHash<*mut NodeBase>, *mut GetSecondReturnedValue, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyGetTemplateObject = HashKey<HashEqHash<*mut NodeBase>, *mut GetTemplateObject, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyHandleNoHeapWritesInterrupt =
    HashKey<HashEqHash<*mut NodeBase>, *mut HandleNoHeapWritesInterrupt, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyHasInPrototypeChain = HashKey<HashEqHash<*mut NodeBase>, *mut HasInPrototypeChain, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyHeapConstant = HashKey<HashEqHash<*mut NodeBase>, *mut HeapConstant, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyHoleyFloat64Constant = HashKey<HashEqHash<*mut NodeBase>, *mut HoleyFloat64Constant, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyHoleyFloat64IsUndefinedOrHole =
    HashKey<HashEqHash<*mut NodeBase>, *mut HoleyFloat64IsUndefinedOrHole, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyHoleyFloat64ToTagged = HashKey<HashEqHash<*mut NodeBase>, *mut HoleyFloat64ToTagged, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyIdentity = HashKey<HashEqHash<*mut NodeBase>, *mut Identity, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInitialValue = HashKey<HashEqHash<*mut NodeBase>, *mut InitialValue, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32AbsWithOverflow = HashKey<HashEqHash<*mut NodeBase>, *mut Int32AbsWithOverflow, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32Add = HashKey<HashEqHash<*mut NodeBase>, *mut Int32Add, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32AddWithOverflow = HashKey<HashEqHash<*mut NodeBase>, *mut Int32AddWithOverflow, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32BitwiseAnd = HashKey<HashEqHash<*mut NodeBase>, *mut Int32BitwiseAnd, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32BitwiseNot = HashKey<HashEqHash<*mut NodeBase>, *mut Int32BitwiseNot, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32BitwiseOr = HashKey<HashEqHash<*mut NodeBase>, *mut Int32BitwiseOr, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32BitwiseXor = HashKey<HashEqHash<*mut NodeBase>, *mut Int32BitwiseXor, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32Compare = HashKey<HashEqHash<*mut NodeBase>, *mut Int32Compare, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32Constant = HashKey<HashEqHash<*mut NodeBase>, *mut Int32Constant, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32CountLeadingZeros = HashKey<HashEqHash<*mut NodeBase>, *mut Int32CountLeadingZeros, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32Decrement = HashKey<HashEqHash<*mut NodeBase>, *mut Int32Decrement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32DecrementWithOverflow =
    HashKey<HashEqHash<*mut NodeBase>, *mut Int32DecrementWithOverflow, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32Divide = HashKey<HashEqHash<*mut NodeBase>, *mut Int32Divide, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32DivideWithOverflow = HashKey<HashEqHash<*mut NodeBase>, *mut Int32DivideWithOverflow, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32Increment = HashKey<HashEqHash<*mut NodeBase>, *mut Int32Increment, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32IncrementWithOverflow =
    HashKey<HashEqHash<*mut NodeBase>, *mut Int32IncrementWithOverflow, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32ModulusWithOverflow = HashKey<HashEqHash<*mut NodeBase>, *mut Int32ModulusWithOverflow, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32Multiply = HashKey<HashEqHash<*mut NodeBase>, *mut Int32Multiply, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32MultiplyOverflownBits =
    HashKey<HashEqHash<*mut NodeBase>, *mut Int32MultiplyOverflownBits, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32MultiplyWithOverflow = HashKey<HashEqHash<*mut NodeBase>, *mut Int32MultiplyWithOverflow, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32NegateWithOverflow = HashKey<HashEqHash<*mut NodeBase>, *mut Int32NegateWithOverflow, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32ShiftLeft = HashKey<HashEqHash<*mut NodeBase>, *mut Int32ShiftLeft, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32ShiftRight = HashKey<HashEqHash<*mut NodeBase>, *mut Int32ShiftRight, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32ShiftRightLogical = HashKey<HashEqHash<*mut NodeBase>, *mut Int32ShiftRightLogical, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32Subtract = HashKey<HashEqHash<*mut NodeBase>, *mut Int32Subtract, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32SubtractWithOverflow = HashKey<HashEqHash<*mut NodeBase>, *mut Int32SubtractWithOverflow, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32ToBoolean = HashKey<HashEqHash<*mut NodeBase>, *mut Int32ToBoolean, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32ToNumber = HashKey<HashEqHash<*mut NodeBase>, *mut Int32ToNumber, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32ToString = HashKey<HashEqHash<*mut NodeBase>, *mut Int32ToString, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyInt32ToUint8Clamped = HashKey<HashEqHash<*mut NodeBase>, *mut Int32ToUint8Clamped, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyIntPtrConstant = HashKey<HashEqHash<*mut NodeBase>, *mut IntPtrConstant, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyIntPtrToBoolean = HashKey<HashEqHash<*mut NodeBase>, *mut IntPtrToBoolean, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyIntPtrToNumber = HashKey<HashEqHash<*mut NodeBase>, *mut IntPtrToNumber, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyJump = HashKey<HashEqHash<*mut NodeBase>, *mut Jump, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyJumpLoop = HashKey<HashEqHash<*mut NodeBase>, *mut JumpLoop, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadContextSlot = HashKey<HashEqHash<*mut NodeBase>, *mut LoadContextSlot, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadContextSlotNoCells = HashKey<HashEqHash<*mut NodeBase>, *mut LoadContextSlotNoCells, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadDataViewByteLength = HashKey<HashEqHash<*mut NodeBase>, *mut LoadDataViewByteLength, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadDataViewDataPointer = HashKey<HashEqHash<*mut NodeBase>, *mut LoadDataViewDataPointer, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadDictionaryField = HashKey<HashEqHash<*mut NodeBase>, *mut LoadDictionaryField, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadDoubleConstantTypedArrayElement =
    HashKey<HashEqHash<*mut NodeBase>, *mut LoadDoubleConstantTypedArrayElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadDoubleDataViewElement = HashKey<HashEqHash<*mut NodeBase>, *mut LoadDoubleDataViewElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadDoubleTypedArrayElement =
    HashKey<HashEqHash<*mut NodeBase>, *mut LoadDoubleTypedArrayElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadEnumCacheLength = HashKey<HashEqHash<*mut NodeBase>, *mut LoadEnumCacheLength, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadFixedArrayElement = HashKey<HashEqHash<*mut NodeBase>, *mut LoadFixedArrayElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadFixedDoubleArrayElement =
    HashKey<HashEqHash<*mut NodeBase>, *mut LoadFixedDoubleArrayElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadFloat64 = HashKey<HashEqHash<*mut NodeBase>, *mut LoadFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadGlobal = HashKey<HashEqHash<*mut NodeBase>, *mut LoadGlobal, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadHoleyFixedDoubleArrayElement =
    HashKey<HashEqHash<*mut NodeBase>, *mut LoadHoleyFixedDoubleArrayElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadInt32 = HashKey<HashEqHash<*mut NodeBase>, *mut LoadInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadInt32DataViewElement = HashKey<HashEqHash<*mut NodeBase>, *mut LoadInt32DataViewElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadNamedFromSuperGeneric = HashKey<HashEqHash<*mut NodeBase>, *mut LoadNamedFromSuperGeneric, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadNamedGeneric = HashKey<HashEqHash<*mut NodeBase>, *mut LoadNamedGeneric, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadSignedIntConstantTypedArrayElement =
    HashKey<HashEqHash<*mut NodeBase>, *mut LoadSignedIntConstantTypedArrayElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadSignedIntTypedArrayElement =
    HashKey<HashEqHash<*mut NodeBase>, *mut LoadSignedIntTypedArrayElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadTaggedField_2 = HashKey<HashEqHash<*mut NodeBase>, *mut LoadTaggedField, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadTaggedFieldByFieldIndex =
    HashKey<HashEqHash<*mut NodeBase>, *mut LoadTaggedFieldByFieldIndex, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadTypedArrayLength = HashKey<HashEqHash<*mut NodeBase>, *mut LoadTypedArrayLength, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadUint32DataViewElement = HashKey<HashEqHash<*mut NodeBase>, *mut LoadUint32DataViewElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadUnsignedIntConstantTypedArrayElement =
    HashKey<HashEqHash<*mut NodeBase>, *mut LoadUnsignedIntConstantTypedArrayElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLoadUnsignedIntTypedArrayElement =
    HashKey<HashEqHash<*mut NodeBase>, *mut LoadUnsignedIntTypedArrayElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyLogicalNot = HashKey<HashEqHash<*mut NodeBase>, *mut LogicalNot, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyMajorGCForCompilerTesting = HashKey<HashEqHash<*mut NodeBase>, *mut MajorGCForCompilerTesting, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyMapPrototypeGet = HashKey<HashEqHash<*mut NodeBase>, *mut MapPrototypeGet, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyMapPrototypeGetInt32Key = HashKey<HashEqHash<*mut NodeBase>, *mut MapPrototypeGetInt32Key, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyMaybeGrowFastElements = HashKey<HashEqHash<*mut NodeBase>, *mut MaybeGrowFastElements, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyMigrateMapIfNeeded = HashKey<HashEqHash<*mut NodeBase>, *mut MigrateMapIfNeeded, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyNewConsString = HashKey<HashEqHash<*mut NodeBase>, *mut NewConsString, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyNumberToString = HashKey<HashEqHash<*mut NodeBase>, *mut NumberToString, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyObjectIsArray = HashKey<HashEqHash<*mut NodeBase>, *mut ObjectIsArray, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyProcessWasmArgument = HashKey<HashEqHash<*mut NodeBase>, *mut ProcessWasmArgument, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyReduceInterruptBudgetForLoop =
    HashKey<HashEqHash<*mut NodeBase>, *mut ReduceInterruptBudgetForLoop, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyReduceInterruptBudgetForReturn =
    HashKey<HashEqHash<*mut NodeBase>, *mut ReduceInterruptBudgetForReturn, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyRegisterInput = HashKey<HashEqHash<*mut NodeBase>, *mut RegisterInput, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyRestLength = HashKey<HashEqHash<*mut NodeBase>, *mut RestLength, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyRetain = HashKey<HashEqHash<*mut NodeBase>, *mut Retain, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyReturn = HashKey<HashEqHash<*mut NodeBase>, *mut Return, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyReturnedValue = HashKey<HashEqHash<*mut NodeBase>, *mut ReturnedValue, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyRootConstant = HashKey<HashEqHash<*mut NodeBase>, *mut RootConstant, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeySetContinuationPreservedEmbedderData =
    HashKey<HashEqHash<*mut NodeBase>, *mut SetContinuationPreservedEmbedderData, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeySetKeyedGeneric = HashKey<HashEqHash<*mut NodeBase>, *mut SetKeyedGeneric, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeySetNamedGeneric = HashKey<HashEqHash<*mut NodeBase>, *mut SetNamedGeneric, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeySetPendingMessage = HashKey<HashEqHash<*mut NodeBase>, *mut SetPendingMessage, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeySetPrototypeHas = HashKey<HashEqHash<*mut NodeBase>, *mut SetPrototypeHas, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeySmiConstant = HashKey<HashEqHash<*mut NodeBase>, *mut SmiConstant, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeySmiToString = HashKey<HashEqHash<*mut NodeBase>, *mut SmiToString, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreContextSlotWithWriteBarrier =
    HashKey<HashEqHash<*mut NodeBase>, *mut StoreContextSlotWithWriteBarrier, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreDoubleConstantTypedArrayElement =
    HashKey<HashEqHash<*mut NodeBase>, *mut StoreDoubleConstantTypedArrayElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreDoubleDataViewElement =
    HashKey<HashEqHash<*mut NodeBase>, *mut StoreDoubleDataViewElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreDoubleTypedArrayElement =
    HashKey<HashEqHash<*mut NodeBase>, *mut StoreDoubleTypedArrayElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreFixedArrayElementNoWriteBarrier =
    HashKey<HashEqHash<*mut NodeBase>, *mut StoreFixedArrayElementNoWriteBarrier, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreFixedArrayElementWithWriteBarrier =
    HashKey<HashEqHash<*mut NodeBase>, *mut StoreFixedArrayElementWithWriteBarrier, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreFixedDoubleArrayElement =
    HashKey<HashEqHash<*mut NodeBase>, *mut StoreFixedDoubleArrayElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreFixedDoubleArrayHole = HashKey<HashEqHash<*mut NodeBase>, *mut StoreFixedDoubleArrayHole, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreFixedHoleyDoubleArrayElement =
    HashKey<HashEqHash<*mut NodeBase>, *mut StoreFixedHoleyDoubleArrayElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreFloat64 = HashKey<HashEqHash<*mut NodeBase>, *mut StoreFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreFloat64ContextCell = HashKey<HashEqHash<*mut NodeBase>, *mut StoreFloat64ContextCell, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreGlobal = HashKey<HashEqHash<*mut NodeBase>, *mut StoreGlobal, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreInArrayLiteralGeneric =
    HashKey<HashEqHash<*mut NodeBase>, *mut StoreInArrayLiteralGeneric, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreInt32 = HashKey<HashEqHash<*mut NodeBase>, *mut StoreInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreInt32ContextCell = HashKey<HashEqHash<*mut NodeBase>, *mut StoreInt32ContextCell, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreInt32DataViewElement = HashKey<HashEqHash<*mut NodeBase>, *mut StoreInt32DataViewElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreIntConstantTypedArrayElement =
    HashKey<HashEqHash<*mut NodeBase>, *mut StoreIntConstantTypedArrayElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreIntTypedArrayElement = HashKey<HashEqHash<*mut NodeBase>, *mut StoreIntTypedArrayElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreMap = HashKey<HashEqHash<*mut NodeBase>, *mut StoreMap, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreSmiContextCell = HashKey<HashEqHash<*mut NodeBase>, *mut StoreSmiContextCell, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreTaggedFieldNoWriteBarrier =
    HashKey<HashEqHash<*mut NodeBase>, *mut StoreTaggedFieldNoWriteBarrier, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreTaggedFieldWithWriteBarrier =
    HashKey<HashEqHash<*mut NodeBase>, *mut StoreTaggedFieldWithWriteBarrier, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStoreTrustedPointerFieldWithWriteBarrier =
    HashKey<HashEqHash<*mut NodeBase>, *mut StoreTrustedPointerFieldWithWriteBarrier, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStringAt = HashKey<HashEqHash<*mut NodeBase>, *mut StringAt, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStringConcat = HashKey<HashEqHash<*mut NodeBase>, *mut StringConcat, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStringEqual = HashKey<HashEqHash<*mut NodeBase>, *mut StringEqual, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStringIndexOf = HashKey<HashEqHash<*mut NodeBase>, *mut StringIndexOf, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStringLength = HashKey<HashEqHash<*mut NodeBase>, *mut StringLength, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStringLocaleCompareIntl = HashKey<HashEqHash<*mut NodeBase>, *mut StringLocaleCompareIntl, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStringSlice = HashKey<HashEqHash<*mut NodeBase>, *mut StringSlice, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStringSubstring = HashKey<HashEqHash<*mut NodeBase>, *mut StringSubstring, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeySwitch = HashKey<HashEqHash<*mut NodeBase>, *mut Switch, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTaggedCountLeadingZeros = HashKey<HashEqHash<*mut NodeBase>, *mut TaggedCountLeadingZeros, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTaggedEqual = HashKey<HashEqHash<*mut NodeBase>, *mut TaggedEqual, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTaggedIndexConstant = HashKey<HashEqHash<*mut NodeBase>, *mut TaggedIndexConstant, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTaggedNotEqual = HashKey<HashEqHash<*mut NodeBase>, *mut TaggedNotEqual, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTestInstanceOf = HashKey<HashEqHash<*mut NodeBase>, *mut TestInstanceOf, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTestTypeOf = HashKey<HashEqHash<*mut NodeBase>, *mut TestTypeOf, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTestUndetectable = HashKey<HashEqHash<*mut NodeBase>, *mut TestUndetectable, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyThrow = HashKey<HashEqHash<*mut NodeBase>, *mut Throw, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyThrowIfNotCallable = HashKey<HashEqHash<*mut NodeBase>, *mut ThrowIfNotCallable, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyThrowIfNotSuperConstructor =
    HashKey<HashEqHash<*mut NodeBase>, *mut ThrowIfNotSuperConstructor, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyThrowReferenceErrorIfTdzHole =
    HashKey<HashEqHash<*mut NodeBase>, *mut ThrowReferenceErrorIfTdzHole, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyThrowSuperAlreadyCalledIfNotTdzHole =
    HashKey<HashEqHash<*mut NodeBase>, *mut ThrowSuperAlreadyCalledIfNotTdzHole, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyThrowSuperNotCalledIfTdzHole =
    HashKey<HashEqHash<*mut NodeBase>, *mut ThrowSuperNotCalledIfTdzHole, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyToBoolean = HashKey<HashEqHash<*mut NodeBase>, *mut ToBoolean, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyToBooleanLogicalNot = HashKey<HashEqHash<*mut NodeBase>, *mut ToBooleanLogicalNot, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyToName = HashKey<HashEqHash<*mut NodeBase>, *mut ToName, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyToNumberOrNumeric = HashKey<HashEqHash<*mut NodeBase>, *mut ToNumberOrNumeric, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyToObject = HashKey<HashEqHash<*mut NodeBase>, *mut ToObject, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyToString = HashKey<HashEqHash<*mut NodeBase>, *mut ToString, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTransitionAndStoreArrayElement =
    HashKey<HashEqHash<*mut NodeBase>, *mut TransitionAndStoreArrayElement, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTransitionElementsKind = HashKey<HashEqHash<*mut NodeBase>, *mut TransitionElementsKind, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTransitionElementsKindOrCheckMap =
    HashKey<HashEqHash<*mut NodeBase>, *mut TransitionElementsKindOrCheckMap, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTrap = HashKey<HashEqHash<*mut NodeBase>, *mut Trap, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTruncateCheckedNumberAsSafeIntToInt32 =
    HashKey<HashEqHash<*mut NodeBase>, *mut TruncateCheckedNumberAsSafeIntToInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTruncateCheckedNumberOrOddballToInt32 =
    HashKey<HashEqHash<*mut NodeBase>, *mut TruncateCheckedNumberOrOddballToInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTruncateFloat64AsSafeIntToInt32 =
    HashKey<HashEqHash<*mut NodeBase>, *mut TruncateFloat64AsSafeIntToInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTruncateFloat64ToInt32 = HashKey<HashEqHash<*mut NodeBase>, *mut TruncateFloat64ToInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTruncateHoleyFloat64AsSafeIntToInt32 =
    HashKey<HashEqHash<*mut NodeBase>, *mut TruncateHoleyFloat64AsSafeIntToInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTruncateHoleyFloat64ToInt32 =
    HashKey<HashEqHash<*mut NodeBase>, *mut TruncateHoleyFloat64ToInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTruncateUint32ToInt32 = HashKey<HashEqHash<*mut NodeBase>, *mut TruncateUint32ToInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTruncateUnsafeNumberAsSafeIntToInt32 =
    HashKey<HashEqHash<*mut NodeBase>, *mut TruncateUnsafeNumberAsSafeIntToInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTruncateUnsafeNumberOrOddballToInt32 =
    HashKey<HashEqHash<*mut NodeBase>, *mut TruncateUnsafeNumberOrOddballToInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTrustedConstant = HashKey<HashEqHash<*mut NodeBase>, *mut TrustedConstant, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyTurbofanStaticAssert = HashKey<HashEqHash<*mut NodeBase>, *mut TurbofanStaticAssert, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUint32Constant = HashKey<HashEqHash<*mut NodeBase>, *mut Uint32Constant, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUint32ToNumber = HashKey<HashEqHash<*mut NodeBase>, *mut Uint32ToNumber, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUint32ToUint8Clamped = HashKey<HashEqHash<*mut NodeBase>, *mut Uint32ToUint8Clamped, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeFloat64ToHoleyFloat64 =
    HashKey<HashEqHash<*mut NodeBase>, *mut UnsafeFloat64ToHoleyFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeFloat64ToInt32 = HashKey<HashEqHash<*mut NodeBase>, *mut UnsafeFloat64ToInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeHoleyFloat64ToFloat64 =
    HashKey<HashEqHash<*mut NodeBase>, *mut UnsafeHoleyFloat64ToFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeHoleyFloat64ToInt32 = HashKey<HashEqHash<*mut NodeBase>, *mut UnsafeHoleyFloat64ToInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeInt32ToUint32 = HashKey<HashEqHash<*mut NodeBase>, *mut UnsafeInt32ToUint32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeNumberOrOddballToFloat64 =
    HashKey<HashEqHash<*mut NodeBase>, *mut UnsafeNumberOrOddballToFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeNumberOrOddballToHoleyFloat64 =
    HashKey<HashEqHash<*mut NodeBase>, *mut UnsafeNumberOrOddballToHoleyFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeNumberToFloat64 = HashKey<HashEqHash<*mut NodeBase>, *mut UnsafeNumberToFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeSmiTagFloat64 = HashKey<HashEqHash<*mut NodeBase>, *mut UnsafeSmiTagFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeSmiTagHoleyFloat64 = HashKey<HashEqHash<*mut NodeBase>, *mut UnsafeSmiTagHoleyFloat64, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeSmiTagInt32 = HashKey<HashEqHash<*mut NodeBase>, *mut UnsafeSmiTagInt32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeSmiTagIntPtr = HashKey<HashEqHash<*mut NodeBase>, *mut UnsafeSmiTagIntPtr, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeSmiTagUint32 = HashKey<HashEqHash<*mut NodeBase>, *mut UnsafeSmiTagUint32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnsafeSmiUntag = HashKey<HashEqHash<*mut NodeBase>, *mut UnsafeSmiUntag, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUnwrapStringWrapper = HashKey<HashEqHash<*mut NodeBase>, *mut UnwrapStringWrapper, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyUpdateJSArrayLength = HashKey<HashEqHash<*mut NodeBase>, *mut UpdateJSArrayLength, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyVirtualObject = HashKey<HashEqHash<*mut NodeBase>, *mut VirtualObject, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyWeakMapPrototypeGet = HashKey<HashEqHash<*mut NodeBase>, *mut WeakMapPrototypeGet, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyPhi = HashKey<HashEqHash<*mut Phi>, *mut Phi, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyPhi_2 = HashKey<HashEqHash<*mut ValueNode>, *mut Phi, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyValueNode = HashKey<HashEqHash<*mut ValueNode>, *mut ValueNode, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyVirtualObject_2 = HashKey<HashEqHash<*mut VirtualObject>, *mut VirtualObject, true, 0>;

#[cfg(feature = "unittests")]
pub type HashKeyStringBasicString = HashKey<StringHash, string, true, 0, *const string>;

#[cfg(feature = "unittests")]
pub type HashKeyFastTypeIdType = HashKey<hash::Hash<FastTypeIdType>, FastTypeIdType, true, 0>;

#[cfg(feature = "unittests")]
pub type HashKeyStringDictionaryEntry =
    HashKey<hash::Hash<DictionaryEntry<string>>, DictionaryEntry<string>, true, 0, *const DictionaryEntry<string>>;

#[cfg(feature = "unittests")]
pub type HashKeyI32Vector = HashKey<
    HashI32,
    DictionaryEntry<vector<i32, allocator<i32>>>,
    true,
    0,
    *const DictionaryEntry<vector<i32, allocator<i32>>>,
>;

#[cfg(feature = "unittests")]
pub type HashKeyU8Vector = HashKey<
    HashU8,
    DictionaryEntry<vector<u8, allocator<u8>>>,
    true,
    0,
    *const DictionaryEntry<vector<u8, allocator<u8>>>,
>;

#[cfg(feature = "unittests")]
pub type HashKeyU16Vector = HashKey<
    HashU16,
    DictionaryEntry<vector<u16, allocator<u16>>>,
    true,
    0,
    *const DictionaryEntry<vector<u16, allocator<u16>>>,
>;

pub type HashKeyI32I32 = HashKey<hash::Hash<i32>, i32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyOpIndexPair = HashKey<hash::Hash<pair<OpIndex, i32>>, pair<OpIndex, i32>, true, 0>;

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
pub type HashKeyMemoryAddress = HashKey<hash::Hash<MemoryAddress>, MemoryAddress, true, 0, *const MemoryAddress>;

#[cfg(feature = "v8")]
pub type HashKeyOpIndex = HashKey<hash::Hash<OpIndex>, OpIndex, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStringV = HashKey<hash::Hash<V<String>>, V<String>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyNone = HashKey<hash::Hash<V<None_>>, V<None_>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyObjectField = HashKey<hash::Hash<ObjectField>, ObjectField, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBasePage = HashKey<hashing::hash<*mut BasePage>, *mut BasePage, false, 8>;

#[cfg(feature = "torque_base")]
pub type HashKeyUsizePair = HashKey<hashing::hash<pair<usize, *mut Symbol>>, pair<usize, *mut Symbol>, false, 8>;

#[cfg(feature = "torque_base")]
pub type HashKeyItem = HashKey<hashing::hash<Item>, Item, false, 8, *const Item>;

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
impl<T: Copy, Key: Copy> HashKey<HashEqHash<T>, Key, true, 0> {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize
    where
        HashEqHash<T>: HashWithSeed_2<Key, Key>,
    {
        HashElement::<HashEqHash<T>, true, 0>::call::<Key, Key>(
            &HashElement::<HashEqHash<T>, true, 0>::new(HashEqHash::<T> { _empty: 0, _of: PhantomData }, seed),
            (*this).key,
        )
    }
}

#[cfg(feature = "v8")]
impl<Key: Copy, T: Copy> HashKey<StringHash, Key, true, 0, T> {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize
    where
        HashWithSeed: HashStringHash<T, Key>,
    {
        HashElement::<StringHash, true, 0>::call::<Key, _>(
            &HashElement::<StringHash, true, 0>::new(StringHash { _empty: 0 }, seed),
            (*this).key,
        )
    }
}

impl<Key: Copy, T: Copy> HashKey<hash::Hash<Key>, Key, true, 0, T> {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize
    where
        HashWithSeed: Hash<Key, T, hash::Hash<Key>>,
    {
        HashElement::<hash::Hash<Key>, true, 0>::call::<T>(
            &HashElement::<hash::Hash<Key>, true, 0>::new(hash::Hash::<Key> { _empty: 0, _of: PhantomData }, seed),
            (*this).key,
        )
    }
}

impl<Key: Copy, T: Copy> HashKey<hashing::hash<Key>, Key, false, 8, T> {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize
    where
        HashElement<hashing::hash<Key>, false, 8>: Call<T>,
    {
        <HashElement<hashing::hash<Key>, false, 8> as Call<T>>::call(
            &HashElement::<hashing::hash<Key>, false, 8>::new(
                hashing::hash::<Key> { _empty: 0, _of: PhantomData },
                seed,
            ),
            (*this).key,
        )
    }
}

#[cfg(feature = "v8")]
impl<Key: Copy> HashKey<ObjectHasher, Key, false, 8> {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize
    where
        HashElement<ObjectHasher, false, 8>: CallCppGcManagedBase<Key>,
    {
        <HashElement<ObjectHasher, false, 8> as CallCppGcManagedBase<Key>>::call(
            HashElement::<ObjectHasher, false, 8>::new(ObjectHasher { _empty: 0 }, seed),
            (*this).key,
        )
    }
}

pub trait Call<T>: Sized {
    unsafe fn call(this: *const Self, key: T) -> usize;
}

#[cfg(feature = "v8")]
pub trait CallCppGcManagedBase<K>: Sized {
    unsafe fn call(this: HashElement<ObjectHasher, false, 8>, key: K) -> usize;
}

#[cfg(feature = "v8")]
impl<T: Copy, Key: Copy> CallWithSeed<usize, usize, 0, 0> for HashKey<HashEqHash<T>, Key, true, 0>
where
    HashEqHash<T>: HashWithSeed_2<Key, Key>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, seed: usize) -> usize { <HashKey<HashEqHash<T>, Key, true, 0>>::call(this, seed) }
}

#[cfg(feature = "v8")]
impl<Key: Copy, T: Copy> CallWithSeed<usize, usize, 0, 0> for HashKey<StringHash, Key, true, 0, T>
where
    HashWithSeed: HashStringHash<T, Key>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, seed: usize) -> usize { HashKey::<StringHash, Key, true, 0, T>::call(this, seed) }
}

impl<Key: Copy, T: Copy> CallWithSeed<usize, usize, 0, 0> for HashKey<hash::Hash<Key>, Key, true, 0, T>
where
    HashWithSeed: Hash<Key, T, hash::Hash<Key>>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashKey::<hash::Hash<Key>, Key, true, 0, T>::call(this, seed)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(HashKey<StateHash, *mut DFAState, false, 8> as CallWithSeed<usize, usize, 0, 0>: call(this: *const Self, seed: usize) -> usize = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(HashKey<PrefilterHash, *mut Prefilter, false, 8> as CallWithSeed<usize, usize, 0, 0>: call(this: *const Self, seed: usize) -> usize = Self::call);

impl<Key: Copy, T: Copy> CallWithSeed<usize, usize, 0, 0> for HashKey<hashing::hash<Key>, Key, false, 8, T>
where
    HashElement<hashing::hash<Key>, false, 8>: Call<T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashKey::<hashing::hash<Key>, Key, false, 8, T>::call(this, seed)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashKey<HashMutablePage, *mut MutablePage, false, 8> as CallWithSeed<usize, usize, 0, 0>: call(this: *const Self, seed: usize) -> usize = Self::call);

#[cfg(feature = "v8")]
impl<Key: Copy> CallWithSeed<usize, usize, 0, 0> for HashKey<ObjectHasher, Key, false, 8>
where
    HashElement<ObjectHasher, false, 8>: CallCppGcManagedBase<Key>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, seed: usize) -> usize { <HashKey<ObjectHasher, Key, false, 8>>::call(this, seed) }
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
    EqualElement<DictionaryEntry<string>, equal_to<DictionaryEntry<string>>, *const DictionaryEntry<string>>;

#[cfg(feature = "unittests")]
pub type EqualElementI32 = EqualElement<
    DictionaryEntry<vector<i32, allocator<i32>>>,
    EqualToI32,
    *const DictionaryEntry<vector<i32, allocator<i32>>>,
>;

#[cfg(feature = "unittests")]
pub type EqualElementU8 = EqualElement<
    DictionaryEntry<vector<u8, allocator<u8>>>,
    EqualToU8,
    *const DictionaryEntry<vector<u8, allocator<u8>>>,
>;

#[cfg(feature = "unittests")]
pub type EqualElementU16 = EqualElement<
    DictionaryEntry<vector<u16, allocator<u16>>>,
    EqualToU16,
    *const DictionaryEntry<vector<u16, allocator<u16>>>,
>;

#[cfg(feature = "torque_base")]
pub type EqualElementUsize = EqualElement<pair<usize, *mut Symbol>, equal_to<pair<usize, *mut Symbol>>>;

#[cfg(feature = "v8")]
pub type EqualElementOpIndex = EqualElement<pair<OpIndex, i32>, equal_to<pair<OpIndex, i32>>>;

#[cfg(feature = "v8")]
pub type EqualElementString_2 = EqualElement<V<String>, equal_to<V<String>>>;

#[cfg(feature = "v8")]
pub type EqualElementNone = EqualElement<V<None_>, equal_to<V<None_>>>;

impl<K1: Copy> EqualElement<K1, equal_to<K1>> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, lhs: K1, p2: *const K1, p3: *mut T) -> bool
    where
        equal_to<K1>: small_map::Call<K1, K1>,
    {
        return <equal_to<K1> as small_map::Call<K1, K1>>::call(
            equal_to::<K1> { _empty: 0, _of: PhantomData },
            lhs,
            (*this).rhs,
        );
    }
}

#[cfg(feature = "v8")]
impl<K1: Copy, K2: Copy> EqualElement<K1, HashEqEq<K2>> {
    #[inline]
    pub unsafe fn call_ptr(this: *const Self, lhs: K2, p2: *mut K2) -> bool
    where
        HashEqEq<K2>: CallWithValue<K2, K1>,
    {
        return <HashEqEq<K2> as CallWithValue<K2, K1>>::call(
            HashEqEq::<K2> { _empty: 0, _of: PhantomData },
            lhs,
            (*this).rhs,
        );
    }

    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, lhs: K2, p2: *const K2, p3: *mut T) -> bool
    where
        HashEqEq<K2>: CallWithValue<K2, K1>,
    {
        return <HashEqEq<K2> as CallWithValue<K2, K1>>::call(
            HashEqEq::<K2> { _empty: 0, _of: PhantomData },
            lhs,
            (*this).rhs,
        );
    }
}

impl<K1: Copy, T: Copy> EqualElement<K1, equal_to<K1>, T> {
    #[inline]
    pub unsafe fn call_ref(this: *const Self, lhs: T, p2: *mut K1) -> bool
    where
        equal_to<K1>: small_map::Call<T, T>,
    {
        return <equal_to<K1> as small_map::Call<T, T>>::call(
            equal_to::<K1> { _empty: 0, _of: PhantomData },
            lhs,
            (*this).rhs,
        );
    }
}

#[cfg(feature = "v8")]
impl EqualElement<*mut rt::c_void, HashEqEq<*mut Isolate>> {
    #[inline]
    pub unsafe fn call_isolate<T: Copy>(
        this: *const Self,
        lhs: *mut Isolate,
        p2: *const *mut Isolate,
        p3: *mut vector<T, allocator<T>>,
    ) -> bool {
        return HashEqEq::<*mut Isolate> { _empty: 0, _of: PhantomData }.call_mutrtcvoid(lhs, &raw const (*this).rhs);
    }
}

#[cfg(feature = "v8")]
impl EqualElement<string_view, StringEq> {
    #[inline]
    pub unsafe fn call<T: Copy>(self, lhs: *const string, p2: *const string, p3: *mut T) -> bool {
        return StringEq { _empty: 0 }.call(string::to_basic_string_view(lhs), self.rhs);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> EqualElement<Tagged<T>, KeyEqualSafe> {
    #[inline]
    pub unsafe fn call(
        self,
        lhs: TaggedUnion<UnionCppGCManagedBase>,
        p2: *mut TaggedUnion<UnionCppGCManagedBase>,
    ) -> bool {
        return KeyEqualSafe { _empty: 0 }
            .call(TaggedObject::from_tagged_impl(lhs.base.base), TaggedObject::from_tagged_impl(self.rhs.base.base));
    }
}

pub trait CallWithValue<T, B>: Sized {
    unsafe fn call(this: Self, a: T, b: B) -> bool;
}

impl<K1: Copy, T: Copy> CallWithLhsHeapObjectHeader<K1, *const K1, T, bool, K1, *const K1, *mut T, (), ()>
    for EqualElement<K1, equal_to<K1>>
where
    equal_to<K1>: small_map::Call<K1, K1>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: K1, p2: *const K1, p3: *mut T) -> bool {
        <EqualElement<K1, equal_to<K1>>>::call::<T>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(EqualElement<i8, equal_to<u8>> as CallWithLhs<u8, bool, *mut u8>: call(this: Self, lhs: u8, p2: *mut u8) -> bool = Self::call_u8);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*const i8, StringEq> as CallWithLhsString<*mut HeapEntry, *mut *mut HeapEntry>: call(this: Self, lhs: *const string, p2: *const string, p3: *mut *mut HeapEntry) -> bool = Self::call);

#[cfg(feature = "v8")]
impl<K2: Copy, K1: Copy> CallHeapObjectHeader<K2, K2, bool, *mut K2, (), (), ()> for EqualElement<K1, HashEqEq<K2>>
where
    HashEqEq<K2>: CallWithValue<K2, K1>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: K2, p2: *mut K2) -> bool {
        <EqualElement<K1, HashEqEq<K2>>>::call_ptr(this, lhs, p2)
    }
}

#[cfg(feature = "v8")]
impl<K2: Copy, T: Copy, K1: Copy> CallWithLhsHeapObjectHeader<K2, *const K2, T, bool, K2, *const K2, *mut T, (), ()>
    for EqualElement<K1, HashEqEq<K2>>
where
    HashEqEq<K2>: CallWithValue<K2, K1>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: K2, p2: *const K2, p3: *mut T) -> bool {
        <EqualElement<K1, HashEqEq<K2>>>::call::<T>(this, lhs, p2, p3)
    }
}

impl<T: Copy, K1: Copy> CallHeapObjectHeader<T, K1, bool, *mut K1, (), (), ()> for EqualElement<K1, equal_to<K1>, T>
where
    equal_to<K1>: small_map::Call<T, T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: T, p2: *mut K1) -> bool {
        EqualElement::<K1, equal_to<K1>, T>::call_ref(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(EqualElement<i32, equal_to<u32>> as CallWithLhs<u32, bool, *mut u32>: call(this: Self, lhs: u32, p2: *mut u32) -> bool = Self::call_u32);
#[cfg(feature = "unittests")]
rt::forward!(EqualElement<*mut DFAState, StateEqual> as CallWithLhs<*mut DFAState, bool, *mut *mut DFAState>: call(this: Self, lhs: *mut DFAState, p2: *mut *mut DFAState) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(EqualElement<*mut Prefilter, PrefilterEqual> as CallWithLhs<*mut Prefilter, bool, *mut *mut Prefilter>: call(this: Self, lhs: *mut Prefilter, p2: *mut *mut Prefilter) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(EqualElement<string, StringEq, *const string> as CallWithLhsHeapObjectHeader<*const string, *const string, pair<Option<unsafe fn()>, Option<unsafe fn()>>, bool, string, *const string, *mut pair<Option<unsafe fn()>, Option<unsafe fn()>>, (), ()>: call(this: *const Self, lhs: *const string, p2: *const string, p3: *mut pair<Option<unsafe fn()>, Option<unsafe fn()>>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(EqualElement<string, StringEq, *const string> as CallHeapObjectHeader<*const string, string, bool, *mut string, (), (), ()>: call(this: *const Self, lhs: *const string, p2: *mut string) -> bool = Self::call_string);
#[cfg(feature = "redline")]
rt::forward!(EqualElement<string, StringEq, *const string> as CallHeapObjectHeader<string_view, string_view, bool, *mut string_view, (), (), ()>: call(this: *const Self, lhs: string_view, p2: *mut string_view) -> bool = Self::call_string_view_ref);

#[cfg(feature = "v8")]
impl<T: Copy> CallWithLhsString<T, *mut T> for EqualElement<string_view, StringEq> {
    #[inline(always)]
    unsafe fn call(this: Self, lhs: *const string, p2: *const string, p3: *mut T) -> bool {
        <EqualElement<string_view, StringEq>>::call::<T>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "redline")]
rt::forward!(EqualElement<string_view, StringEq> as CallMutablePage<string_view, *mut Binding, bool, *const string_view, *mut *mut Binding>: call(this: Self, lhs: string_view, p2: *const string_view, p3: *mut *mut Binding) -> bool = Self::call_string_view);
#[cfg(feature = "redline")]
rt::forward!(EqualElement<string_view, StringEq> as CallWithLhs<string_view, bool, *mut string_view>: call(this: Self, lhs: string_view, p2: *mut string_view) -> bool = Self::call_string_view_ref);

#[cfg(feature = "v8")]
impl<T: Copy> CallWithLhs<TaggedUnion<UnionCppGCManagedBase>, bool, *mut TaggedUnion<UnionCppGCManagedBase>>
    for EqualElement<Tagged<T>, KeyEqualSafe>
{
    #[inline(always)]
    unsafe fn call(
        this: Self,
        lhs: TaggedUnion<UnionCppGCManagedBase>,
        p2: *mut TaggedUnion<UnionCppGCManagedBase>,
    ) -> bool {
        <EqualElement<Tagged<T>, KeyEqualSafe>>::call(this, lhs, p2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(EqualElement<TaggedHeapObject, KeyEqualSafe> as CallMutablePage<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>, bool, *const TaggedHeapObject, *mut SmallVector<TaggedHeapObject, 1>>: call(this: Self, lhs: TaggedHeapObject, p2: *const TaggedHeapObject, p3: *mut SmallVector<TaggedHeapObject, 1>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<Tagged<String>, KeyEqualSafe> as CallWithLhs<Tagged<String>, bool, *mut Tagged<String>>: call(this: Self, lhs: Tagged<String>, p2: *mut Tagged<String>) -> bool = Self::call_string);

#[cfg(feature = "libv8.so")]
#[path = "../../../../../embed/third_party/abseil_cpp/absl/container/internal/container_memory.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
