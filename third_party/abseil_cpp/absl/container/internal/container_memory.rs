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

use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::algorithm::EqWithX;
use crate::lib::functional::equal_to;
use crate::lib::memory::{AllocatorU32, ConstructAt, allocator, allocator_traits, default_delete, unique_ptr};
use crate::lib::new::launder;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::type_traits::{CallWithSeed, false_type};
use crate::lib::utility::{NewPiecewiseConstructT, pair, piecewise_construct_t};
use crate::lib::vector::vector;
use crate::src::base::lazy_instance;
use crate::src::base::growing_circular_queue::Allocate;
use crate::src::base::hashing::hash;
use crate::src::base::small_vector::SmallVector;
use crate::src::common::globals::WasmCodePointer;
use crate::src::heap::memory_pool::ConstructMove;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    ConstructBasicBlock, DecomposePair, DecomposePairEmplaceDecomposable, Transfer,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::DecomposeValue;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::Element;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{Construct, EmplaceDecomposable};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{
    AbslHashValue, AbslHashValueWithIdx, Hash, HashWithSeed, HashWithSeed_2, MixingHashState,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::container_memory;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{Identifier, Node};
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
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    decompose_value_dfa_state, decompose_value_i32, decompose_value_i8, decompose_value_prefilter,
    decompose_value_string_view,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::FindOrPrepareInsertSmallString;
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashI32, HashU16, HashU8};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::MoveOnlyAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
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
use crate::src::compiler::turboshaft::snapshot_table::{
    Key, SnapshotTableKeyOpIndex, SnapshotTableKeyStoreObservability, SnapshotTableSnapshot,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::ElidedStringPart;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
#[cfg(feature = "v8")]
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    IS_LAYOUT_COMPATIBLE_VALUE, decompose_pair_heap_object, decompose_pair_mutable_page, decompose_pair_object_hasher,
    decompose_pair_str, decompose_value_object_hasher_js_object, decompose_value_object_hasher_string,
    decompose_value_string,
};
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_snapshot::WrapperInfo;
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{PooledPage, PooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::{HashMutablePage, MutablePage};
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::heap::slot_set::TypedSlots;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_register::Register;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertEscapeAnalysisElided,
    AssertInt32, AssertPeeled, AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType, BigIntBinaryOperation,
    BigIntCompare, BigIntNegate, BranchIfFloat64Compare, BranchIfFloat64IsHole, BranchIfFloat64IsUndefinedOrHole,
    BranchIfFloat64ToBooleanTrue, BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32BitwiseAndNonZero,
    BranchIfInt32Compare, BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue, BranchIfJSReceiver,
    BranchIfReferenceEqual, BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue, BranchIfTypedArrayBounds,
    BranchIfUint32Compare, BranchIfUndefinedOrNull, BranchIfUndetectable, BuiltinStringFromCharCode,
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
use crate::src::wasm::turboshaft_graph_interface::BlockPhis;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVector;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::functional::function_ref;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::functional::function_ref::FunctionRef;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::Eq;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::ConstructAtI32Pair;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    EqualTo, Value, raw_hash_set_2, raw_hash_set_iterator,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;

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
    let mut my_mem_alloc = allocator::<U>::new::<T>(*alloc_);
    allocator_traits::<allocator<U>>::deallocate::<U>(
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
    F: CallWith2Args<T, *const T, U, V, T, *const T, *mut U, (), ()>,
{
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    <F as CallWith2Args<T, *const T, U, V, T, *const T, *mut U, (), ()>>::call(
        f,
        *pair_const_first::<T, U>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn decompose_pair<F: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(f: *mut F, p: *mut pair<T, U>) -> V
where
    F: CallWith2Args<*const T, *const T, U, V, T, W, X, (), ()>,
{
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    <F as CallWith2Args<*const T, *const T, U, V, T, W, X, (), ()>>::call(
        f,
        pair_const_first::<T, U>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn decompose_pair_string<T: Copy>(f: EqualElement<string_view, StringEq>, p: *mut pair<string, T>) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    f.call::<T>(pair_const_first::<string, T>(p), &raw const (*p).first, &raw mut (*p).second)
}

pub unsafe fn decompose_pair_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    f: *mut EmplaceDecomposable<T>,
    p: *mut pair<U, V>,
) -> pair<W, bool>
where
    EmplaceDecomposable<T>: CallWith2Args<*const U, *mut U, V, pair<W, bool>, U, U, V, X, Y>,
{
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    <EmplaceDecomposable<T> as CallWith2Args<*const U, *mut U, V, pair<W, bool>, U, U, V, X, Y>>::call(
        f,
        pair_const_first::<U, V>(p),
        &raw mut (*p).first,
        &raw mut (*p).second,
    )
}

pub trait CallWith2Args<T, U, V, W, K, Args0, Args1, X, Y>: Sized {
    unsafe fn call(this: *const Self, key: T, args: U, args_2: *mut V) -> W;
}

impl<T: Copy, U: Copy, V: Copy, F: Copy> DecomposePair<T, U, V, F, *mut pair<T, U>, (), ()> for *mut F
where
    F: CallWith2Args<T, *const T, U, V, T, *const T, *mut U, (), ()>,
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, p: *mut pair<T, U>) -> V { decompose_pair_ref::<F, T, U, V>(f, p) }
}

#[cfg(feature = "v8")]
rt::forward!(EqualElement<*const i8, StringEq> as DecomposePair<string, *mut HeapEntry, bool, EqualElement<*const i8, StringEq>, *mut pair<string, *mut HeapEntry>, (), ()>: decompose_pair(f: Self, p: *mut pair<string, *mut HeapEntry>) -> bool = decompose_pair_str);

#[cfg(feature = "v8")]
impl<T: Copy> DecomposePair<string, T, bool, EqualElement<string_view, StringEq>, *mut pair<string, T>, (), ()>
    for EqualElement<string_view, StringEq>
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, p: *mut pair<string, T>) -> bool { decompose_pair_string::<T>(f, p) }
}

#[cfg(feature = "redline")]
rt::forward!(EqualElement<string_view, StringEq> as DecomposePair<string_view, *mut Binding, bool, EqualElement<string_view, StringEq>, *mut pair<string_view, *mut Binding>, (), ()>: decompose_pair(f: Self, p: *mut pair<string_view, *mut Binding>) -> bool = container_memory::decompose_pair);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<TaggedHeapObject, KeyEqualSafe> as DecomposePair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>, bool, EqualElement<TaggedHeapObject, KeyEqualSafe>, *mut pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>, (), ()>: decompose_pair(f: Self, p: *mut pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>) -> bool = decompose_pair_heap_object);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashMutablePage, false, 8> as DecomposePair<*mut MutablePage, unique_ptr<TypedSlots, default_delete<TypedSlots>>, usize, HashElement<HashMutablePage, false, 8>, *mut PairMutablePage, (), ()>: decompose_pair(f: Self, p: *mut PairMutablePage) -> usize = decompose_pair_mutable_page);
#[cfg(feature = "v8")]
rt::forward!(HashElement<ObjectHasher, false, 8> as DecomposePair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>, usize, HashElement<ObjectHasher, false, 8>, *mut pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>, (), ()>: decompose_pair(f: Self, p: *mut pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>) -> usize = decompose_pair_object_hasher);

impl<U: Copy, V: Copy, W: Copy, T: Copy, X: Copy, Y: Copy>
    DecomposePair<U, V, pair<W, bool>, EmplaceDecomposable<T>, pair<U, V>, X, Y> for *mut EmplaceDecomposable<T>
where
    EmplaceDecomposable<T>: CallWith2Args<*const U, *mut U, V, pair<W, bool>, U, U, V, X, Y>,
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, p: *mut pair<U, V>) -> pair<W, bool> {
        decompose_pair_2::<T, U, V, W, X, Y>(f, p)
    }
}

pub unsafe fn decompose_pair_emplace_decomposable<T: Copy, U: Copy, V: Copy, W: Copy, K: Copy, V_2: Copy, X: Copy>(
    f: *mut EmplaceDecomposable<T>,
    k: *mut U,
    v: *mut V,
) -> pair<W, bool>
where
    EmplaceDecomposable<T>: CallWith2Args<*const U, *mut U, V, pair<W, bool>, U, K, V_2, X, ()>,
{
    let key = k as *const U;
    <EmplaceDecomposable<T> as CallWith2Args<*const U, *mut U, V, pair<W, bool>, U, K, V_2, X, ()>>::call(f, key, k, v)
}

pub unsafe fn decompose_pair_emplace_decomposable_ptr<T: Copy, U: Copy, V: Copy, W: Copy>(
    f: *mut EmplaceDecomposable<T>,
    k: *const *mut U,
    v: *mut V,
) -> pair<W, bool>
where
    EmplaceDecomposable<T>:
        CallWith2Args<*const *mut U, *const *mut U, V, pair<W, bool>, *mut U, *const *mut U, V, (), ()>,
{
    let key = k;
    <EmplaceDecomposable<T> as CallWith2Args<
        *const *mut U,
        *const *mut U,
        V,
        pair<W, bool>,
        *mut U,
        *const *mut U,
        V,
        (),
        (),
    >>::call(f, key, k, v)
}

impl<U: Copy, V: Copy, W: Copy, K: Copy, V_2: Copy, T: Copy, X: Copy>
    DecomposePairEmplaceDecomposable<*mut U, V, W, K, V_2, X> for *mut EmplaceDecomposable<T>
where
    EmplaceDecomposable<T>: CallWith2Args<*const U, *mut U, V, pair<W, bool>, U, K, V_2, X, ()>,
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, k: *mut U, v: *mut V) -> pair<W, bool> {
        decompose_pair_emplace_decomposable::<T, U, V, W, K, V_2, X>(f, k, v)
    }
}

impl<U: Copy, V: Copy, W: Copy, T: Copy> DecomposePairEmplaceDecomposable<*const *mut U, V, W, *const *mut U, V, ()>
    for *mut EmplaceDecomposable<T>
where
    EmplaceDecomposable<T>:
        CallWith2Args<*const *mut U, *const *mut U, V, pair<W, bool>, *mut U, *const *mut U, V, (), ()>,
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, k: *const *mut U, v: *mut V) -> pair<W, bool> {
        decompose_pair_emplace_decomposable_ptr::<T, U, V, W>(f, k, v)
    }
}

#[cfg(not(feature = "libv8.so"))]
/// A helper function for implementing apply() in set policies.
pub unsafe fn decompose_value_ref<F: Copy, T: Copy, U: Copy>(f: *mut F, arg: *mut T) -> U
where
    F: CallWithArgs<T, T, U, *mut T, (), (), (), ()>,
{
    let key = arg as *const T;
    <F as CallWithArgs<T, T, U, *mut T, (), (), (), ()>>::call(f, *key, arg)
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn decompose_value<F: Copy, T: Copy, U: Copy, Arg: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    f: *mut F,
    arg: *mut T,
) -> U
where
    F: CallWithArgs<*const T, T, U, Arg, V, W, X, Y>,
{
    let key = arg as *const T;
    <F as CallWithArgs<*const T, T, U, Arg, V, W, X, Y>>::call(f, key, arg)
}

#[cfg(feature = "v8")]
pub unsafe fn decompose_value_js_object<T: Copy>(
    f: EqualElement<Tagged<T>, KeyEqualSafe>,
    arg: *mut TaggedUnion<UnionCppGCManagedBase>,
) -> bool {
    let key = arg as *const TaggedUnion<UnionCppGCManagedBase>;
    f.call(*key, arg)
}

pub unsafe fn decompose_value_emplace_decomposable<
    T: Copy,
    U: Copy,
    V: Copy,
    Arg: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    f: *mut EmplaceDecomposable<T>,
    arg: *const U,
) -> pair<V, bool>
where
    EmplaceDecomposable<T>: CallWithArgsCopy<U, V, Arg, W, X, Y, Z>,
{
    let key = arg;
    <EmplaceDecomposable<T> as CallWithArgsCopy<U, V, Arg, W, X, Y, Z>>::call(f, key, arg)
}

#[cfg(feature = "unittests")]
pub unsafe fn decompose_value_dictionary_entry<T: Copy>(
    f: *mut EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>>>,
    arg: *const DictionaryEntry<T>,
) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<T>>, DictionaryEntry<T>>, bool>
where
    raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>>: FindOrPrepareInsertSmallString<T>
        + EqualTo<*const DictionaryEntry<T>, DictionaryEntry<T>, DictionaryEntry<T>, (), ()>
        + Construct<DictionaryEntry<T>, *const DictionaryEntry<T>, *const DictionaryEntry<T>>,
    HashElement<Hash<DictionaryEntry<T>>, true, 0>: Call<*const DictionaryEntry<T>, DictionaryEntry<T>>,
    FlatHashSetPolicy<DictionaryEntry<T>>: Value,
    FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<
            *mut HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
            HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
        >,
{
    let key = arg;
    EmplaceDecomposable::<raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>>>::call_2::<
        *const DictionaryEntry<T>,
        (),
        (),
    >(f, key, arg)
}

#[cfg(not(feature = "libv8.so"))]
pub trait CallWithArgs<T, U, V, Args0, W, X, Y, Z>: Sized {
    unsafe fn call(this: *const Self, key: T, args: *mut U) -> V;
}

pub trait CallWithArgsCopy<T, U, Args0, V, W, X, Y>: Sized {
    unsafe fn call(this: *const Self, key: *const T, args: *const T) -> pair<U, bool>;
}

#[cfg(feature = "unittests")]
rt::forward!(EqualElement<i8, equal_to<u8>> as DecomposeValue<*mut u8, bool, EqualElement<i8, equal_to<u8>>, *mut u8, (), (), (), ()>: decompose_value(f: Self, arg: *mut u8) -> bool = decompose_value_i8);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy, F: Copy> DecomposeValue<*mut T, U, F, *mut T, (), (), (), ()> for *mut F
where
    F: CallWithArgs<T, T, U, *mut T, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: *mut T) -> U { decompose_value_ref::<F, T, U>(f, arg) }
}

#[cfg(feature = "unittests")]
rt::forward!(EqualElement<i32, equal_to<u32>> as DecomposeValue<*mut u32, bool, EqualElement<i32, equal_to<u32>>, *mut u32, (), (), (), ()>: decompose_value(f: Self, arg: *mut u32) -> bool = decompose_value_i32);
#[cfg(feature = "unittests")]
rt::forward!(EqualElement<*mut DFAState, StateEqual> as DecomposeValue<*mut *mut DFAState, bool, EqualElement<*mut DFAState, StateEqual>, *mut *mut DFAState, (), (), (), ()>: decompose_value(f: Self, arg: *mut *mut DFAState) -> bool = decompose_value_dfa_state);
#[cfg(feature = "unittests")]
rt::forward!(EqualElement<*mut Prefilter, PrefilterEqual> as DecomposeValue<*mut *mut Prefilter, bool, EqualElement<*mut Prefilter, PrefilterEqual>, *mut *mut Prefilter, (), (), (), ()>: decompose_value(f: Self, arg: *mut *mut Prefilter) -> bool = decompose_value_prefilter);
#[cfg(feature = "unittests")]
rt::forward!(EqualElement<string_view, StringEq> as DecomposeValue<*mut string, bool, EqualElement<string_view, StringEq>, *mut string, (), (), (), ()>: decompose_value(f: Self, arg: *mut string) -> bool = decompose_value_string_view);
#[cfg(feature = "redline")]
rt::forward!(EqualElement<string_view, StringEq> as DecomposeValue<*mut string_view, bool, EqualElement<string_view, StringEq>, *mut string_view, (), (), (), ()>: decompose_value(f: Self, arg: *mut string_view) -> bool = container_memory::decompose_value_string_view);

#[cfg(feature = "v8")]
impl<T: Copy>
    DecomposeValue<
        *mut TaggedUnion<UnionCppGCManagedBase>,
        bool,
        EqualElement<Tagged<T>, KeyEqualSafe>,
        *mut TaggedUnion<UnionCppGCManagedBase>,
        (),
        (),
        (),
        (),
    > for EqualElement<Tagged<T>, KeyEqualSafe>
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: *mut TaggedUnion<UnionCppGCManagedBase>) -> bool {
        decompose_value_js_object::<T>(f, arg)
    }
}

#[cfg(feature = "v8")]
rt::forward!(EqualElement<Tagged<String>, KeyEqualSafe> as DecomposeValue<*mut Tagged<String>, bool, EqualElement<Tagged<String>, KeyEqualSafe>, *mut Tagged<String>, (), (), (), ()>: decompose_value(f: Self, arg: *mut Tagged<String>) -> bool = decompose_value_string);
#[cfg(feature = "v8")]
rt::forward!(HashElement<ObjectHasher, false, 8> as DecomposeValue<*mut Tagged<String>, usize, HashElement<ObjectHasher, false, 8>, *mut Tagged<String>, (), (), (), ()>: decompose_value(f: Self, arg: *mut Tagged<String>) -> usize = decompose_value_object_hasher_string);
#[cfg(feature = "v8")]
rt::forward!(HashElement<ObjectHasher, false, 8> as DecomposeValue<*mut TaggedUnion<UnionCppGCManagedBase>, usize, HashElement<ObjectHasher, false, 8>, *mut TaggedUnion<UnionCppGCManagedBase>, (), (), (), ()>: decompose_value(f: Self, arg: *mut TaggedUnion<UnionCppGCManagedBase>) -> usize = decompose_value_object_hasher_js_object);

impl<U: Copy, V: Copy, T: Copy, Arg: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    DecomposeValue<*const U, pair<V, bool>, EmplaceDecomposable<T>, Arg, W, X, Y, Z> for *mut EmplaceDecomposable<T>
where
    EmplaceDecomposable<T>: CallWithArgsCopy<U, V, Arg, W, X, Y, Z>,
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: *const U) -> pair<V, bool> {
        decompose_value_emplace_decomposable::<T, U, V, Arg, W, X, Y, Z>(f, arg)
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
    pub _of: std::marker::PhantomData<(K, V)>,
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
    pub _of: std::marker::PhantomData<(K, V)>,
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
            allocator_traits::<allocator<pair<K, V>>>::construct_ptr_ref::<
                allocator<pair<K, V>>,
                pair<K, V>,
                T,
                V,
                *const T,
                V,
            >(*alloc_, (*slot).mutable_value(), *args, *args_2);
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_ptr_ref::<
                allocator<pair<K, V>>,
                pair<K, V>,
                T,
                V,
                *const T,
                V,
            >(*alloc_, &raw mut (*slot).value, *args, *args_2);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_ptr_allocator<T: Copy, Args0: Copy, Args1: Copy>(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *mut K,
        args_2: *mut T,
    ) where
        *mut pair<K, V>: ConstructAt<K, T, Args0, Args1> + ConstructAt<K, T, Args0, Args1>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::construct_ptr_ref::<
                allocator<pair<K, V>>,
                pair<K, V>,
                K,
                T,
                Args0,
                Args1,
            >(*alloc_, (*slot).mutable_value(), *args, *args_2);
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_ptr_ref::<
                allocator<pair<K, V>>,
                pair<K, V>,
                K,
                T,
                Args0,
                Args1,
            >(*alloc_, &raw mut (*slot).value, *args, *args_2);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_ptr_zone_allocator<T: Copy, Args0: Copy, Args1: Copy>(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *mut T,
        args_2: *mut V,
    ) where
        *mut pair<K, V>: ConstructAt<T, V, Args0, Args1> + ConstructAt<T, V, Args0, Args1>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_ptr_ref::<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
                T,
                V,
                Args0,
                Args1,
            >(alloc_, (*slot).mutable_value(), *args, *args_2);
        } else {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_ptr_ref::<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
                T,
                V,
                Args0,
                Args1,
            >(alloc_, &raw mut (*slot).value, *args, *args_2);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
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
            allocator_traits::<allocator<pair<K, V>>>::construct_ref_7::<
                allocator<pair<K, V>>,
                pair<K, V>,
                piecewise_construct_t,
                Args1,
                Args2,
                *const piecewise_construct_t,
                Args1,
                Args2,
                T,
                0,
            >(*alloc_, (*slot).mutable_value(), *args, *args_2, *args_3);
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_ref_7::<
                allocator<pair<K, V>>,
                pair<K, V>,
                piecewise_construct_t,
                Args1,
                Args2,
                *const piecewise_construct_t,
                Args1,
                Args2,
                T,
                0,
            >(*alloc_, &raw mut (*slot).value, *args, *args_2, *args_3);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_ptr_zone_allocator_move<Args1: Copy, Args0: Copy>(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *mut K,
        args_2: *mut Args1,
    ) where
        *mut pair<K, V>: ConstructAt<K, *mut Args1, Args0, Args1> + ConstructAt<K, *mut Args1, Args0, Args1>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_ptr_ref::<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
                K,
                *mut Args1,
                Args0,
                Args1,
            >(alloc_, (*slot).mutable_value(), *args, args_2);
        } else {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_ptr_ref::<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
                K,
                *mut Args1,
                Args0,
                Args1,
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
            allocator_traits::<allocator<pair<K, V>>>::construct_ptr_ref::<
                allocator<pair<K, V>>,
                pair<K, V>,
                T,
                *mut V,
                *const T,
                V,
            >(*alloc_, (*slot).mutable_value(), *args, args_2);
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_ptr_ref::<
                allocator<pair<K, V>>,
                pair<K, V>,
                T,
                *mut V,
                *const T,
                V,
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
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_ref_7::<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
                piecewise_construct_t,
                Args1,
                tuple_0,
                *const piecewise_construct_t,
                Args1,
                tuple_0,
                T,
                0,
            >(alloc_, (*slot).mutable_value(), *args, *args_2, *args_3);
        } else {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_ref_7::<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
                piecewise_construct_t,
                Args1,
                tuple_0,
                *const piecewise_construct_t,
                Args1,
                tuple_0,
                T,
                0,
            >(alloc_, &raw mut (*slot).value, *args, *args_2, *args_3);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy<const N: u32>(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
    ) -> false_type
    where
        V: Destroy<(), (), (), 0, 0, N>,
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
        if is_relocatable.to_bool::<true>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder::<*mut pair<K, V>>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<K, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::construct_ref_3::<allocator<pair<K, V>>, pair<K, V>>(
                *alloc_,
                (*new_slot).mutable_value(),
                *(*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_ref_3::<allocator<pair<K, V>>, pair<K, V>>(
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
        if is_relocatable.to_bool::<N>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder::<*mut pair<K, V>>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<K, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<T>>::construct_ref_3::<*mut ZoneAllocator<T>, pair<K, V>>(
                alloc_,
                (*new_slot).mutable_value(),
                *(*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<ZoneAllocator<T>>::construct_ref_3::<*mut ZoneAllocator<T>, pair<K, V>>(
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
        Self: flat_hash_map::Destroy<allocator<T>, map_slot_type<K, V>>,
        V: NewWithZone<*mut V, (), false, (), (), false>,
    {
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
                launder::<*mut pair<K, V>>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<K, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<T>>::construct::<pair<K, V>, *mut pair<K, V>, (), false, (), (), false>(
                *alloc_,
                (*new_slot).mutable_value(),
                (*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator<T>>::construct::<pair<K, V>, *mut pair<K, V>, (), false, (), (), false>(
                *alloc_,
                &raw mut (*new_slot).value,
                &raw mut (*old_slot).value,
            );
        }
        <Self as flat_hash_map::Destroy<allocator<T>, map_slot_type<K, V>>>::destroy(alloc_, old_slot);
        is_relocatable
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_pair_zone_allocator(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> false_type
    where
        V: ConstructMove<*mut V, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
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
                launder::<*mut pair<K, V>>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<K, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_ref_5::<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
                *mut pair<K, V>,
                0,
            >(alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_ref_5::<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
                *mut pair<K, V>,
                0,
            >(alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        is_relocatable
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer<const N: usize>(
        alloc_: *mut allocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> false_type
    where
        V: ConstructMove<*mut V, N, (), (), (), (), (), (), (), (), (), ()> + Destroy<(), (), (), 0, 0, 0>,
    {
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
                launder::<*mut pair<K, V>>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<K, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::construct_ref_5::<
                allocator<pair<K, V>>,
                pair<K, V>,
                *mut pair<K, V>,
                N,
            >(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_ref_5::<
                allocator<pair<K, V>>,
                pair<K, V>,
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
        if is_relocatable.to_bool::<N>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder::<*mut pair<K, V>>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<K, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_ref_4::<*mut ZoneAllocator<pair<K, V>>, pair<K, V>>(
                alloc_,
                (*new_slot).mutable_value(),
                (*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_ref_4::<*mut ZoneAllocator<pair<K, V>>, pair<K, V>>(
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
            allocator_traits::<allocator<pair<*const T, V>>>::construct_ptr_ref::<
                allocator<pair<*const T, V>>,
                pair<*const T, V>,
                *const T,
                *mut V,
                *mut *const T,
                Args1,
            >(*alloc_, (*slot).mutable_value(), *args, args_2);
        } else {
            allocator_traits::<allocator<pair<*const T, V>>>::construct_ptr_ref::<
                allocator<pair<*const T, V>>,
                pair<*const T, V>,
                *const T,
                *mut V,
                *mut *const T,
                Args1,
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
        if is_relocatable.to_bool::<true>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder::<*mut pair<*const T, V>>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<*const T, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<*const T, V>>>::construct_ref_4::<
                allocator<pair<*const T, V>>,
                pair<*const T, V>,
            >(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<allocator<pair<*const T, V>>>::construct_ref_4::<
                allocator<pair<*const T, V>>,
                pair<*const T, V>,
            >(*alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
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
        V: lazy_instance::Construct,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<i32, V>>>::construct_allocator_tuple_pair::<
                i32,
                V,
                tuple_1<*const i32>,
                *const i32,
            >(*alloc_, (*slot).mutable_value(), *args, *args_2, *args_3);
        } else {
            allocator_traits::<allocator<pair<i32, V>>>::construct_allocator_tuple_pair::<
                i32,
                V,
                tuple_1<*const i32>,
                *const i32,
            >(*alloc_, &raw mut (*slot).value, *args, *args_2, *args_3);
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
            allocator_traits::<allocator<pair<K, SmallVector<T, N>>>>::construct_allocator_tuple_pair_2::<
                K,
                SmallVector<T, N>,
                M,
            >(*alloc_, (*slot).mutable_value(), *args, *args_2, *args_3);
        } else {
            allocator_traits::<allocator<pair<K, SmallVector<T, N>>>>::construct_allocator_tuple_pair_2::<
                K,
                SmallVector<T, N>,
                M,
            >(*alloc_, &raw mut (*slot).value, *args, *args_2, *args_3);
        }
    }
}

#[cfg(feature = "v8")]
impl<V: Copy> map_slot_policy<OpIndex, V> {
    #[inline]
    pub unsafe fn construct_ptr_op_index<T: Copy, Args0: Copy, Args1: Copy>(
        alloc_: *mut ZoneAllocator<pair<OpIndex, V>>,
        slot: *mut map_slot_type<OpIndex, V>,
        args: *const OpIndex,
        args_2: *mut T,
    ) where
        *mut pair<OpIndex, V>: ConstructAt<OpIndex, T, Args0, Args1> + ConstructAt<OpIndex, T, Args0, Args1>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<OpIndex, V>>>::construct_ptr_ref::<
                *mut ZoneAllocator<pair<OpIndex, V>>,
                pair<OpIndex, V>,
                OpIndex,
                T,
                Args0,
                Args1,
            >(alloc_, (*slot).mutable_value(), *args, *args_2);
        } else {
            allocator_traits::<ZoneAllocator<pair<OpIndex, V>>>::construct_ptr_ref::<
                *mut ZoneAllocator<pair<OpIndex, V>>,
                pair<OpIndex, V>,
                OpIndex,
                T,
                Args0,
                Args1,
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
            allocator_traits::<ZoneAllocator<pair<K, *mut T>>>::construct_ref_tuple_2::<
                *mut ZoneAllocator<pair<K, *mut T>>,
                K,
                T,
            >(alloc_, (*slot).mutable_value(), *args, *args_2, *args_3);
        } else {
            allocator_traits::<ZoneAllocator<pair<K, *mut T>>>::construct_ref_tuple_2::<
                *mut ZoneAllocator<pair<K, *mut T>>,
                K,
                T,
            >(alloc_, &raw mut (*slot).value, *args, *args_2, *args_3);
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
            allocator_traits::<ZoneAllocator<pair<*mut T, *mut U>>>::construct_ref_tuple_3::<
                *mut ZoneAllocator<pair<*mut T, *mut U>>,
                *mut T,
                U,
            >(alloc_, (*slot).mutable_value(), *args, *args_2, *args_3);
        } else {
            allocator_traits::<ZoneAllocator<pair<*mut T, *mut U>>>::construct_ref_tuple_3::<
                *mut ZoneAllocator<pair<*mut T, *mut U>>,
                *mut T,
                U,
            >(alloc_, &raw mut (*slot).value, *args, *args_2, *args_3);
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
            allocator_traits::<allocator<pair<string, V>>>::destroy_pair_2::<string, V>(
                *alloc_,
                (*slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator<pair<string, V>>>::destroy_pair_2::<string, V>(
                *alloc_,
                &raw mut (*slot).value,
            );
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
        if is_relocatable.to_bool::<false>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder::<*mut pair<string, V>>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<string, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<string, V>>>::construct_string_move_string_pair_2(
                *alloc_,
                (*new_slot).mutable_value(),
                (*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator<pair<string, V>>>::construct_string_move_allocator_ref::<V>(
                *alloc_,
                &raw mut (*new_slot).value,
                &raw mut (*old_slot).value,
            );
        }
        Self::destroy_string_pair(alloc_, old_slot);
        is_relocatable
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> map_slot_policy<*mut Isolate, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_allocator_ptr<U: Copy>(
        alloc_: *mut allocator<U>,
        slot: *mut map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
    ) -> false_type
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<U>>::destroy_pair_4::<*mut Isolate, T>(*alloc_, (*slot).mutable_value());
        } else {
            allocator_traits::<allocator<U>>::destroy_pair_4::<*mut Isolate, T>(*alloc_, &raw mut (*slot).value);
        }
        is_destruction_trivial()
    }
}

#[cfg(feature = "v8")]
rt::forward!(map_slot_policy<u32, SmallVector<u8, 8>> as Element<map_slot_type<u32, SmallVector<u8, 8>>, pair<u32, SmallVector<u8, 8>>>: element(slot: *mut map_slot_type<u32, SmallVector<u8, 8>>) -> *mut pair<u32, SmallVector<u8, 8>> = map_slot_policy::<u32, SmallVector<u8, 8>>::element_mut);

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
        map_slot_policy::<K, V>::construct_ptr_ptr_allocator::<T, Args0, Args1>(alloc_, slot, args, args_2)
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
        map_slot_policy::<K, V>::construct_ptr_ptr_zone_allocator::<T, Args0, Args1>(alloc_, slot, args, args_2)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(map_slot_policy<*const AllocateOp, *const AllocateOp> as ConstructBasicBlock<ZoneAllocator<pair<*const AllocateOp, *const AllocateOp>>, *const AllocateOp, *const AllocateOp, tuple_1_2<*mut *const AllocateOp>, tuple_0, ()>: construct(alloc_: *mut ZoneAllocator<pair<*const AllocateOp, *const AllocateOp>>, slot: *mut map_slot_type<*const AllocateOp, *const AllocateOp>, args: *const piecewise_construct_t, args_2: *mut tuple_1_2<*mut *const AllocateOp>, args_3: *mut tuple_0) = map_slot_policy::<*const AllocateOp, *const AllocateOp>::construct_ptr);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(map_slot_policy<*const AllocateOp, u32> as ConstructBasicBlock<ZoneAllocator<pair<*const AllocateOp, u32>>, *const AllocateOp, u32, tuple_1_2<*mut *const AllocateOp>, tuple_0, ()>: construct(alloc_: *mut ZoneAllocator<pair<*const AllocateOp, u32>>, slot: *mut map_slot_type<*const AllocateOp, u32>, args: *const piecewise_construct_t, args_2: *mut tuple_1_2<*mut *const AllocateOp>, args_3: *mut tuple_0) = map_slot_policy::<*const AllocateOp, u32>::construct_ptr);

#[cfg(not(feature = "libv8.so"))]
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
        map_slot_policy::<OpIndex, V>::construct_ptr_op_index::<T, Args0, Args1>(alloc_, slot, args, args_2)
    }
}

#[cfg(not(feature = "libv8.so"))]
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

#[cfg(not(feature = "libv8.so"))]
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

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(map_slot_policy<*mut InlinedAllocation, CandidateStatus> as ConstructBasicBlock<ZoneAllocator<pair<*mut InlinedAllocation, CandidateStatus>>, *mut InlinedAllocation, CandidateStatus, tuple_1_2<*mut *mut InlinedAllocation>, tuple_0, ()>: construct(alloc_: *mut ZoneAllocator<pair<*mut InlinedAllocation, CandidateStatus>>, slot: *mut map_slot_type<*mut InlinedAllocation, CandidateStatus>, args: *const piecewise_construct_t, args_2: *mut tuple_1_2<*mut *mut InlinedAllocation>, args_3: *mut tuple_0) = map_slot_policy::<*mut InlinedAllocation, CandidateStatus>::construct_ptr);

#[cfg(feature = "v8")]
impl<T: Copy> flat_hash_map::Destroy<allocator<pair<i32, T>>, map_slot_type<i32, T>> for map_slot_policy<i32, T>
where
    T: Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(alloc_: *mut allocator<pair<i32, T>>, slot: *mut map_slot_type<i32, T>) -> false_type {
        map_slot_policy::<i32, T>::destroy::<0>(alloc_, slot)
    }
}

#[cfg(feature = "redline")]
rt::forward!(map_slot_policy<*mut Scope, FlatHashSetStringView> as flat_hash_map::Destroy<allocator<pair<*mut Scope, FlatHashSetStringView>>, map_slot_type<*mut Scope, FlatHashSetStringView>>: destroy(alloc_: *mut allocator<pair<*mut Scope, FlatHashSetStringView>>, slot: *mut map_slot_type<*mut Scope, FlatHashSetStringView>) -> false_type = Self::destroy::<16>);
#[cfg(feature = "v8")]
rt::forward!(map_slot_policy<u32, SmallVector<u8, 8>> as flat_hash_map::Destroy<AllocatorU32, map_slot_type<u32, SmallVector<u8, 8>>>: destroy(alloc_: *mut AllocatorU32, slot: *mut map_slot_type<u32, SmallVector<u8, 8>>) -> false_type = Self::destroy::<0>);
#[cfg(feature = "v8")]
rt::forward!(MapSlotPolicyTypedSlots as flat_hash_map::Destroy<allocator<PairMutablePage>, MapSlotTypeTypedSlots>: destroy(alloc_: *mut allocator<PairMutablePage>, slot: *mut MapSlotTypeTypedSlots) -> false_type = Self::destroy::<0>);
#[cfg(feature = "v8")]
rt::forward!(map_slot_policy<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>> as flat_hash_map::Destroy<AllocatorHeapObjectTagged, map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>: destroy(alloc_: *mut AllocatorHeapObjectTagged, slot: *mut map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>) -> false_type = Self::destroy::<0>);

#[cfg(feature = "v8")]
impl<U: Copy, T: Copy> flat_hash_map::Destroy<allocator<U>, map_slot_type<*mut Isolate, vector<T, allocator<T>>>>
    for map_slot_policy<*mut Isolate, vector<T, allocator<T>>>
where
    T: Destroy<(), (), (), 0, 0, 0>,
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
rt::forward!(map_slot_policy<BlockIndex, OptionalVariable> as flat_hash_map::Destroy<ZoneAllocator<pair<BlockIndex, OptionalVariable>>, map_slot_type<BlockIndex, OptionalVariable>>: destroy(alloc_: *mut ZoneAllocator<pair<BlockIndex, OptionalVariable>>, slot: *mut map_slot_type<BlockIndex, OptionalVariable>) -> false_type = map_slot_policy::<BlockIndex, OptionalVariable>::destroy_block_index);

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
    Self: flat_hash_map::Destroy<allocator<T>, map_slot_type<K, V>>,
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
    pub _of: std::marker::PhantomData<Hash>,
}

#[cfg(feature = "unittests")]
pub type HashElementString = HashElement<Hash<DictionaryEntry<string>>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementOpIndex = HashElement<Hash<pair<OpIndex, i32>>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementString_2 = HashElement<Hash<V<String>>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementNone = HashElement<Hash<V<None_>>, true, 0>;

#[cfg(feature = "torque_base")]
pub type HashElementUsize = HashElement<hash<pair<usize, *mut Symbol>>, false, 8>;

impl<Hash: Copy> HashElement<Hash, true, 0> {
    #[inline]
    pub unsafe fn new(h: Hash, s: usize) -> Self { Self { seed: s, _of: std::marker::PhantomData } }
}

impl<Hash: Copy> HashElement<Hash, false, 8> {
    #[inline]
    pub unsafe fn new(h: Hash, s: usize) -> Self { Self { seed: s >> 8, _of: std::marker::PhantomData } }
}

#[cfg(feature = "v8")]
impl<T: Copy> HashElement<HashEqHash<*const T>, true, 0> {
    #[inline]
    pub unsafe fn call_ptr_ref(this: *const Self, key: *const T, p2: *mut *const T) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_ptr_2::<T>(
            HashEqHash::<*const T> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_ptr_2<U: Copy>(this: *const Self, key: *const T, p2: *const *const T, p3: *mut U) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_ptr_2::<T>(
            HashEqHash::<*const T> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_ptr(this: *const Self, key: *const T) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_ptr_2::<T>(
            HashEqHash::<*const T> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HashElement<HashEqHash<T>, true, 0> {
    #[inline]
    pub unsafe fn call<U: Copy>(this: *const Self, key: *mut U) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_ptr::<T, U>(
            HashEqHash::<T> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HashElement<HashEqHash<*mut T>, true, 0> {
    #[inline]
    pub unsafe fn call_ptr_ref(this: *const Self, key: *mut T, p2: *mut *mut T) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_ptr::<*mut T, T>(
            HashEqHash::<*mut T> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_ptr_2<U: Copy>(this: *const Self, key: *mut T, p2: *const *mut T, p3: *mut U) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_ptr::<*mut T, T>(
            HashEqHash::<*mut T> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_ptr<U: Copy>(this: *const Self, key: *mut U) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_ptr_3::<T, U>(
            HashEqHash::<*mut T> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

#[cfg(feature = "v8")]
impl HashElement<StringHash, true, 0> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, key: *const string, p2: *const string, p3: *mut T) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_string(StringHash { _empty: 0 }, key, (*this).seed)
    }
}

impl<K: Copy> HashElement<Hash<K>, true, 0> {
    #[inline]
    pub unsafe fn call_5<T: Copy, U: Copy>(this: *const Self, key: T, p2: *const K, p3: *mut U) -> usize
    where
        MixingHashState: AbslHashValue<T>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_2::<K, T>(
            Hash::<K> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_3<T: Copy>(this: *const Self, key: T) -> usize
    where
        MixingHashState: AbslHashValue<T>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_2::<K, T>(
            Hash::<K> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_ref<T: Copy>(this: *const Self, key: T, p2: *mut K) -> usize
    where
        MixingHashState: HashWithSeed_2<T, K>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash::<K, T>(
            Hash::<K> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, key: T) -> usize
    where
        MixingHashState: HashWithSeed_2<T, K>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash::<K, T>(
            Hash::<K> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_6<T: Copy>(this: *const Self, key: K, p2: *const K, p3: *mut T) -> usize
    where
        MixingHashState: HashWithSeed_2<K, K>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash::<K, K>(
            Hash::<K> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_4<T: Copy>(this: *const Self, key: K, p2: *const K, p3: *mut T) -> usize
    where
        MixingHashState: AbslHashValueWithIdx<K>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_3::<K>(Hash::<K> { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self, key: K) -> usize
    where
        MixingHashState: AbslHashValueWithIdx<K>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_3::<K>(Hash::<K> { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }
}

impl HashElement<Hash<i32>, true, 0> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_i32<T: Copy>(this: *const Self, key: i32, p2: *const i32, p3: *mut T) -> usize {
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
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_u32_ref<T: Copy>(this: *const Self, key: u32, p2: *const u32, p3: *mut T) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_u32(Hash::<u32> { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }
}

impl HashElement<Hash<usize>, true, 0> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_usize<T: Copy>(this: *const Self, key: usize, p2: *const usize, p3: *mut T) -> usize {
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

#[cfg(feature = "v8")]
impl HashElement<ObjectHasher, false, 8> {
    #[inline]
    pub unsafe fn call<T: Copy>(self, key: Tagged<T>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(key.base.base)) ^ self.seed
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> CallWithArgs<*const T, *const T, usize, *mut *const T, (), (), (), ()>
    for HashElement<HashEqHash<*const T>, true, 0>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const T, p2: *mut *const T) -> usize {
        HashElement::<HashEqHash<*const T>, true, 0>::call_ptr_ref(this, key, p2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> CallWith2Args<*const T, *const *const T, U, usize, *const T, *const *const T, *mut U, (), ()>
    for HashElement<HashEqHash<*const T>, true, 0>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const T, p2: *const *const T, p3: *mut U) -> usize {
        HashElement::<HashEqHash<*const T>, true, 0>::call_ptr_2::<U>(this, key, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Call<*const T, *const T> for HashElement<HashEqHash<*const T>, true, 0> {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const T) -> usize {
        HashElement::<HashEqHash<*const T>, true, 0>::call_ptr(this, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Call<*mut HeapObjectHeader, *mut HeapObjectHeader> for HashElement<HashEqHash<T>, true, 0> {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut HeapObjectHeader) -> usize {
        HashElement::<HashEqHash<T>, true, 0>::call::<HeapObjectHeader>(this, key)
    }
}

#[cfg(feature = "redline")]
impl<T: Copy> Call<*mut Binding, *mut Binding> for HashElement<HashEqHash<T>, true, 0> {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Binding) -> usize {
        HashElement::<HashEqHash<T>, true, 0>::call::<Binding>(this, key)
    }
}

#[cfg(feature = "redline")]
rt::forward!(HashElement<HashEqHash<*const Node>, true, 0> as Call<*mut Node, *mut Node>: call(this: *const Self, key: *mut Node) -> usize = Self::call::<Node>);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<HashEqHash<*mut DFAState>, true, 0> as Call<*mut DFAState, *mut DFAState>: call(this: *const Self, key: *mut DFAState) -> usize = Self::call::<DFAState>);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<HashEqHash<*mut Regexp>, true, 0> as Call<*mut Regexp, *mut Regexp>: call(this: *const Self, key: *mut Regexp) -> usize = Self::call::<Regexp>);
#[cfg(feature = "redline")]
rt::forward!(HashElement<HashEqHash<*mut Scope>, true, 0> as Call<*mut Scope, *mut Scope>: call(this: *const Self, key: *mut Scope) -> usize = Self::call::<Scope>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut Isolate>, true, 0> as Call<*mut Isolate, *mut Isolate>: call(this: *const Self, key: *mut Isolate) -> usize = Self::call::<Isolate>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NormalPage>, true, 0> as Call<*mut NormalPage, *mut NormalPage>: call(this: *const Self, key: *mut NormalPage) -> usize = Self::call::<NormalPage>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut Block>, true, 0> as Call<*mut Block, *mut Block>: call(this: *const Self, key: *mut Block) -> usize = Self::call::<Block>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut BasicBlock>, true, 0> as Call<*mut BasicBlock, *mut BasicBlock>: call(this: *const Self, key: *mut BasicBlock) -> usize = Self::call::<BasicBlock>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut DeoptFrame>, true, 0> as Call<*mut DeoptFrame, *mut DeoptFrame>: call(this: *const Self, key: *mut DeoptFrame) -> usize = Self::call::<DeoptFrame>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut InlinedAllocation>, true, 0> as Call<*mut InlinedAllocation, *mut InlinedAllocation>: call(this: *const Self, key: *mut InlinedAllocation) -> usize = Self::call::<InlinedAllocation>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut LoadTaggedField>, true, 0> as Call<*mut LoadTaggedField, *mut LoadTaggedField>: call(this: *const Self, key: *mut LoadTaggedField) -> usize = Self::call::<LoadTaggedField>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut NodeBase, *mut NodeBase>: call(this: *const Self, key: *mut NodeBase) -> usize = Self::call::<NodeBase>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut Phi>, true, 0> as Call<*mut Phi, *mut Phi>: call(this: *const Self, key: *mut Phi) -> usize = Self::call::<Phi>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut ValueNode>, true, 0> as Call<*mut ValueNode, *mut ValueNode>: call(this: *const Self, key: *mut ValueNode) -> usize = Self::call::<ValueNode>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut VirtualObject>, true, 0> as Call<*mut VirtualObject, *mut VirtualObject>: call(this: *const Self, key: *mut VirtualObject) -> usize = Self::call::<VirtualObject>);
#[cfg(feature = "redline")]
rt::forward!(HashElement<HashEqHash<*const Node>, true, 0> as Call<*mut Identifier, *mut Identifier>: call(this: *const Self, key: *mut Identifier) -> usize = HashElement::<HashEqHash<*const Node>, true, 0>::call_identifier);

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> CallWithArgs<*mut T, *mut T, usize, *mut *mut T, (), (), (), ()>
    for HashElement<HashEqHash<*mut T>, true, 0>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut T, p2: *mut *mut T) -> usize {
        HashElement::<HashEqHash<*mut T>, true, 0>::call_ptr_ref(this, key, p2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> CallWith2Args<*mut T, *const *mut T, U, usize, *mut T, *const *mut T, *mut U, (), ()>
    for HashElement<HashEqHash<*mut T>, true, 0>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut T, p2: *const *mut T, p3: *mut U) -> usize {
        HashElement::<HashEqHash<*mut T>, true, 0>::call_ptr_2::<U>(this, key, p2, p3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut Isolate>, true, 0> as Call<*const *mut rt::c_void, *mut rt::c_void>: call(this: *const Self, key: *const *mut rt::c_void) -> usize = HashElement::<HashEqHash<*mut Isolate>, true, 0>::call_mutrtcvoid);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Abort, *mut Abort>: call(this: *const Self, key: *mut Abort) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_abort);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut AllocateElementsArray, *mut AllocateElementsArray>: call(this: *const Self, key: *mut AllocateElementsArray) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_allocate_elements_array);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut AllocationBlock, *mut AllocationBlock>: call(this: *const Self, key: *mut AllocationBlock) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_allocation_block);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ArgumentsElements, *mut ArgumentsElements>: call(this: *const Self, key: *mut ArgumentsElements) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_arguments_elements);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ArgumentsLength, *mut ArgumentsLength>: call(this: *const Self, key: *mut ArgumentsLength) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_arguments_length);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut AssertEscapeAnalysisElided, *mut AssertEscapeAnalysisElided>: call(this: *const Self, key: *mut AssertEscapeAnalysisElided) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_assert_escape_analysis_elided);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut AssertInt32, *mut AssertInt32>: call(this: *const Self, key: *mut AssertInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_assert_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut AssertPeeled, *mut AssertPeeled>: call(this: *const Self, key: *mut AssertPeeled) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_assert_peeled);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut AssertRangeFloat64, *mut AssertRangeFloat64>: call(this: *const Self, key: *mut AssertRangeFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_assert_range_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut AssertRangeInt32, *mut AssertRangeInt32>: call(this: *const Self, key: *mut AssertRangeInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_assert_range_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut AssumeMap, *mut AssumeMap>: call(this: *const Self, key: *mut AssumeMap) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_assume_map);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut AssumeType, *mut AssumeType>: call(this: *const Self, key: *mut AssumeType) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_assume_type);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BigIntBinaryOperation, *mut BigIntBinaryOperation>: call(this: *const Self, key: *mut BigIntBinaryOperation) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_bigint_binary_operation);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BigIntCompare, *mut BigIntCompare>: call(this: *const Self, key: *mut BigIntCompare) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_bigint_compare);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BigIntNegate, *mut BigIntNegate>: call(this: *const Self, key: *mut BigIntNegate) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_bigint_negate);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BranchIfFloat64Compare, *mut BranchIfFloat64Compare>: call(this: *const Self, key: *mut BranchIfFloat64Compare) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_branch_if_float64_compare);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BranchIfFloat64IsHole, *mut BranchIfFloat64IsHole>: call(this: *const Self, key: *mut BranchIfFloat64IsHole) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_branch_if_float64_is_hole);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BranchIfFloat64IsUndefinedOrHole, *mut BranchIfFloat64IsUndefinedOrHole>: call(this: *const Self, key: *mut BranchIfFloat64IsUndefinedOrHole) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_branch_if_float64_is_undefined_or_hole);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BranchIfFloat64ToBooleanTrue, *mut BranchIfFloat64ToBooleanTrue>: call(this: *const Self, key: *mut BranchIfFloat64ToBooleanTrue) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_branch_if_float64_to_boolean_true);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BranchIfHoleyFloat64ToBooleanTrue, *mut BranchIfHoleyFloat64ToBooleanTrue>: call(this: *const Self, key: *mut BranchIfHoleyFloat64ToBooleanTrue) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_branch_if_holey_float64_to_boolean_true);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BranchIfInt32BitwiseAndNonZero, *mut BranchIfInt32BitwiseAndNonZero>: call(this: *const Self, key: *mut BranchIfInt32BitwiseAndNonZero) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_branch_if_int32_bitwise_and_non_zero);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BranchIfInt32Compare, *mut BranchIfInt32Compare>: call(this: *const Self, key: *mut BranchIfInt32Compare) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_branch_if_int32_compare);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BranchIfInt32ToBooleanTrue, *mut BranchIfInt32ToBooleanTrue>: call(this: *const Self, key: *mut BranchIfInt32ToBooleanTrue) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_branch_if_int32_to_boolean_true);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BranchIfIntPtrToBooleanTrue, *mut BranchIfIntPtrToBooleanTrue>: call(this: *const Self, key: *mut BranchIfIntPtrToBooleanTrue) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_branch_if_int_ptr_to_boolean_true);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BranchIfJSReceiver, *mut BranchIfJSReceiver>: call(this: *const Self, key: *mut BranchIfJSReceiver) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_branch_if_js_receiver);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BranchIfReferenceEqual, *mut BranchIfReferenceEqual>: call(this: *const Self, key: *mut BranchIfReferenceEqual) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_branch_if_reference_equal);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BranchIfRootConstant, *mut BranchIfRootConstant>: call(this: *const Self, key: *mut BranchIfRootConstant) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_branch_if_root_constant);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BranchIfSmi, *mut BranchIfSmi>: call(this: *const Self, key: *mut BranchIfSmi) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_branch_if_smi);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BranchIfToBooleanTrue, *mut BranchIfToBooleanTrue>: call(this: *const Self, key: *mut BranchIfToBooleanTrue) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_branch_if_to_boolean_true);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BranchIfTypedArrayBounds, *mut BranchIfTypedArrayBounds>: call(this: *const Self, key: *mut BranchIfTypedArrayBounds) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_branch_if_typed_array_bounds);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BranchIfUint32Compare, *mut BranchIfUint32Compare>: call(this: *const Self, key: *mut BranchIfUint32Compare) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_branch_if_uint32_compare);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BranchIfUndefinedOrNull, *mut BranchIfUndefinedOrNull>: call(this: *const Self, key: *mut BranchIfUndefinedOrNull) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_branch_if_undefined_or_null);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BranchIfUndetectable, *mut BranchIfUndetectable>: call(this: *const Self, key: *mut BranchIfUndetectable) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_branch_if_undetectable);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BuiltinStringFromCharCode, *mut BuiltinStringFromCharCode>: call(this: *const Self, key: *mut BuiltinStringFromCharCode) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_builtin_string_from_char_code);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut BuiltinStringPrototypeCharCodeOrCodePointAt, *mut BuiltinStringPrototypeCharCodeOrCodePointAt>: call(this: *const Self, key: *mut BuiltinStringPrototypeCharCodeOrCodePointAt) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_builtin_string_prototype_char_code_or_code_point_at);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut maglev_ir::Call, *mut maglev_ir::Call>: call(this: *const Self, key: *mut maglev_ir::Call) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_call);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CallBuiltin, *mut CallBuiltin>: call(this: *const Self, key: *mut CallBuiltin) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_call_builtin);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CallForwardVarargs, *mut CallForwardVarargs>: call(this: *const Self, key: *mut CallForwardVarargs) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_call_forward_varargs);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CallKnownApiFunction, *mut CallKnownApiFunction>: call(this: *const Self, key: *mut CallKnownApiFunction) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_call_known_api_function);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CallKnownBuiltin, *mut CallKnownBuiltin>: call(this: *const Self, key: *mut CallKnownBuiltin) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_call_known_builtin);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CallKnownJSFunction, *mut CallKnownJSFunction>: call(this: *const Self, key: *mut CallKnownJSFunction) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_call_known_js_function);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CallRuntime, *mut CallRuntime>: call(this: *const Self, key: *mut CallRuntime) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_call_runtime);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CallSelf, *mut CallSelf>: call(this: *const Self, key: *mut CallSelf) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_call_self);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CallWithArrayLike, *mut CallWithArrayLike>: call(this: *const Self, key: *mut CallWithArrayLike) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_call_with_array_like);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CallWithSpread, *mut CallWithSpread>: call(this: *const Self, key: *mut CallWithSpread) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_call_with_spread);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ChangeFloat64ToHoleyFloat64, *mut ChangeFloat64ToHoleyFloat64>: call(this: *const Self, key: *mut ChangeFloat64ToHoleyFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_change_float64_to_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ChangeInt32ToFloat64, *mut ChangeInt32ToFloat64>: call(this: *const Self, key: *mut ChangeInt32ToFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_change_int32_to_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ChangeInt32ToHoleyFloat64, *mut ChangeInt32ToHoleyFloat64>: call(this: *const Self, key: *mut ChangeInt32ToHoleyFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_change_int32_to_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ChangeIntPtrToFloat64, *mut ChangeIntPtrToFloat64>: call(this: *const Self, key: *mut ChangeIntPtrToFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_change_int_ptr_to_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ChangeUint32ToFloat64, *mut ChangeUint32ToFloat64>: call(this: *const Self, key: *mut ChangeUint32ToFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_change_uint32_to_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ChangeUint32ToHoleyFloat64, *mut ChangeUint32ToHoleyFloat64>: call(this: *const Self, key: *mut ChangeUint32ToHoleyFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_change_uint32_to_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckCacheIndicesNotCleared, *mut CheckCacheIndicesNotCleared>: call(this: *const Self, key: *mut CheckCacheIndicesNotCleared) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_cache_indices_not_cleared);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckConstructResult, *mut CheckConstructResult>: call(this: *const Self, key: *mut CheckConstructResult) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_construct_result);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckDerivedConstructResult, *mut CheckDerivedConstructResult>: call(this: *const Self, key: *mut CheckDerivedConstructResult) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_derived_construct_result);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckDetectableCallable, *mut CheckDetectableCallable>: call(this: *const Self, key: *mut CheckDetectableCallable) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_detectable_callable);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckDynamicValue, *mut CheckDynamicValue>: call(this: *const Self, key: *mut CheckDynamicValue) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_dynamic_value);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckFloat64IsSmi, *mut CheckFloat64IsSmi>: call(this: *const Self, key: *mut CheckFloat64IsSmi) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_float64_is_smi);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckFloat64SameValue, *mut CheckFloat64SameValue>: call(this: *const Self, key: *mut CheckFloat64SameValue) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_float64_same_value);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckHeapObject, *mut CheckHeapObject>: call(this: *const Self, key: *mut CheckHeapObject) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_heap_object);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckHoleyFloat64IsSmi, *mut CheckHoleyFloat64IsSmi>: call(this: *const Self, key: *mut CheckHoleyFloat64IsSmi) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_holey_float64_is_smi);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckHoleyFloat64NotHoleOrUndefined, *mut CheckHoleyFloat64NotHoleOrUndefined>: call(this: *const Self, key: *mut CheckHoleyFloat64NotHoleOrUndefined) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_holey_float64_not_hole_or_undefined);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckHomomorphicMap, *mut CheckHomomorphicMap>: call(this: *const Self, key: *mut CheckHomomorphicMap) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_homomorphic_map);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckInstanceType, *mut CheckInstanceType>: call(this: *const Self, key: *mut CheckInstanceType) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_instance_type);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckInt32Condition, *mut CheckInt32Condition>: call(this: *const Self, key: *mut CheckInt32Condition) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_int32_condition);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckInt32IsSmi, *mut CheckInt32IsSmi>: call(this: *const Self, key: *mut CheckInt32IsSmi) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_int32_is_smi);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckIntPtrIsSmi, *mut CheckIntPtrIsSmi>: call(this: *const Self, key: *mut CheckIntPtrIsSmi) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_int_ptr_is_smi);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckJSDataViewBounds, *mut CheckJSDataViewBounds>: call(this: *const Self, key: *mut CheckJSDataViewBounds) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_js_data_view_bounds);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckJSReceiverOrNullOrUndefined, *mut CheckJSReceiverOrNullOrUndefined>: call(this: *const Self, key: *mut CheckJSReceiverOrNullOrUndefined) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_js_receiver_or_null_or_undefined);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckMaglevType, *mut CheckMaglevType>: call(this: *const Self, key: *mut CheckMaglevType) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_maglev_type);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckMaps, *mut CheckMaps>: call(this: *const Self, key: *mut CheckMaps) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_maps);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckMapsWithAlreadyLoadedMap, *mut CheckMapsWithAlreadyLoadedMap>: call(this: *const Self, key: *mut CheckMapsWithAlreadyLoadedMap) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_maps_with_already_loaded_map);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckMapsWithMigration, *mut CheckMapsWithMigration>: call(this: *const Self, key: *mut CheckMapsWithMigration) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_maps_with_migration);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckMapsWithMigrationAndDeopt, *mut CheckMapsWithMigrationAndDeopt>: call(this: *const Self, key: *mut CheckMapsWithMigrationAndDeopt) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_maps_with_migration_and_deopt);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckNotHole, *mut CheckNotHole>: call(this: *const Self, key: *mut CheckNotHole) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_not_hole);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckNotUndefined, *mut CheckNotUndefined>: call(this: *const Self, key: *mut CheckNotUndefined) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_not_undefined);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckNumber, *mut CheckNumber>: call(this: *const Self, key: *mut CheckNumber) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_number);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckSmi, *mut CheckSmi>: call(this: *const Self, key: *mut CheckSmi) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_smi);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckString, *mut CheckString>: call(this: *const Self, key: *mut CheckString) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_string);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckStringOrOddball, *mut CheckStringOrOddball>: call(this: *const Self, key: *mut CheckStringOrOddball) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_string_or_oddball);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckStringOrStringWrapper, *mut CheckStringOrStringWrapper>: call(this: *const Self, key: *mut CheckStringOrStringWrapper) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_string_or_string_wrapper);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckSymbol, *mut CheckSymbol>: call(this: *const Self, key: *mut CheckSymbol) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_symbol);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckTypedArrayBounds, *mut CheckTypedArrayBounds>: call(this: *const Self, key: *mut CheckTypedArrayBounds) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_typed_array_bounds);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckTypedArrayValid, *mut CheckTypedArrayValid>: call(this: *const Self, key: *mut CheckTypedArrayValid) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_typed_array_valid);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckUint32IsSmi, *mut CheckUint32IsSmi>: call(this: *const Self, key: *mut CheckUint32IsSmi) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_uint32_is_smi);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckValue, *mut CheckValue>: call(this: *const Self, key: *mut CheckValue) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_value);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckValueEqualsInt32, *mut CheckValueEqualsInt32>: call(this: *const Self, key: *mut CheckValueEqualsInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_value_equals_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckValueEqualsString, *mut CheckValueEqualsString>: call(this: *const Self, key: *mut CheckValueEqualsString) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_check_value_equals_string);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedFloat64ToInt32, *mut CheckedFloat64ToInt32>: call(this: *const Self, key: *mut CheckedFloat64ToInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_float64_to_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedFloat64ToSmiSizedInt32, *mut CheckedFloat64ToSmiSizedInt32>: call(this: *const Self, key: *mut CheckedFloat64ToSmiSizedInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_float64_to_smi_sized_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedFloat64ToUint32, *mut CheckedFloat64ToUint32>: call(this: *const Self, key: *mut CheckedFloat64ToUint32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_float64_to_uint32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedHoleyFloat64ToFloat64, *mut CheckedHoleyFloat64ToFloat64>: call(this: *const Self, key: *mut CheckedHoleyFloat64ToFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_holey_float64_to_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedHoleyFloat64ToInt32, *mut CheckedHoleyFloat64ToInt32>: call(this: *const Self, key: *mut CheckedHoleyFloat64ToInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_holey_float64_to_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedHoleyFloat64ToSmiSizedInt32, *mut CheckedHoleyFloat64ToSmiSizedInt32>: call(this: *const Self, key: *mut CheckedHoleyFloat64ToSmiSizedInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_holey_float64_to_smi_sized_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedHoleyFloat64ToUint32, *mut CheckedHoleyFloat64ToUint32>: call(this: *const Self, key: *mut CheckedHoleyFloat64ToUint32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_holey_float64_to_uint32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedInt32ToUint32, *mut CheckedInt32ToUint32>: call(this: *const Self, key: *mut CheckedInt32ToUint32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_int32_to_uint32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedIntPtrToInt32, *mut CheckedIntPtrToInt32>: call(this: *const Self, key: *mut CheckedIntPtrToInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_int_ptr_to_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedIntPtrToUint32, *mut CheckedIntPtrToUint32>: call(this: *const Self, key: *mut CheckedIntPtrToUint32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_int_ptr_to_uint32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedInternalizedString, *mut CheckedInternalizedString>: call(this: *const Self, key: *mut CheckedInternalizedString) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_internalized_string);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedNumberOrOddballToFloat64, *mut CheckedNumberOrOddballToFloat64>: call(this: *const Self, key: *mut CheckedNumberOrOddballToFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_number_or_oddball_to_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedNumberOrOddballToHoleyFloat64, *mut CheckedNumberOrOddballToHoleyFloat64>: call(this: *const Self, key: *mut CheckedNumberOrOddballToHoleyFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_number_or_oddball_to_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedNumberOrOddballToUint8Clamped, *mut CheckedNumberOrOddballToUint8Clamped>: call(this: *const Self, key: *mut CheckedNumberOrOddballToUint8Clamped) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_number_or_oddball_to_uint8_clamped);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedNumberToFloat64, *mut CheckedNumberToFloat64>: call(this: *const Self, key: *mut CheckedNumberToFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_number_to_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedNumberToInt32, *mut CheckedNumberToInt32>: call(this: *const Self, key: *mut CheckedNumberToInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_number_to_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedObjectToIndex, *mut CheckedObjectToIndex>: call(this: *const Self, key: *mut CheckedObjectToIndex) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_object_to_index);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedSmiDecrement, *mut CheckedSmiDecrement>: call(this: *const Self, key: *mut CheckedSmiDecrement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_smi_decrement);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedSmiIncrement, *mut CheckedSmiIncrement>: call(this: *const Self, key: *mut CheckedSmiIncrement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_smi_increment);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedSmiSizedInt32, *mut CheckedSmiSizedInt32>: call(this: *const Self, key: *mut CheckedSmiSizedInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_smi_sized_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedSmiTagFloat64, *mut CheckedSmiTagFloat64>: call(this: *const Self, key: *mut CheckedSmiTagFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_smi_tag_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedSmiTagHoleyFloat64, *mut CheckedSmiTagHoleyFloat64>: call(this: *const Self, key: *mut CheckedSmiTagHoleyFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_smi_tag_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedSmiTagInt32, *mut CheckedSmiTagInt32>: call(this: *const Self, key: *mut CheckedSmiTagInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_smi_tag_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedSmiTagIntPtr, *mut CheckedSmiTagIntPtr>: call(this: *const Self, key: *mut CheckedSmiTagIntPtr) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_smi_tag_int_ptr);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedSmiTagUint32, *mut CheckedSmiTagUint32>: call(this: *const Self, key: *mut CheckedSmiTagUint32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_smi_tag_uint32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedSmiUntag, *mut CheckedSmiUntag>: call(this: *const Self, key: *mut CheckedSmiUntag) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_smi_untag);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckedUint32ToInt32, *mut CheckedUint32ToInt32>: call(this: *const Self, key: *mut CheckedUint32ToInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checked_uint32_to_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CheckpointedJump, *mut CheckpointedJump>: call(this: *const Self, key: *mut CheckpointedJump) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_checkpointed_jump);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ConsStringMap, *mut ConsStringMap>: call(this: *const Self, key: *mut ConsStringMap) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_cons_string_map);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ConstantGapMove, *mut ConstantGapMove>: call(this: *const Self, key: *mut ConstantGapMove) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_constant_gap_move);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut maglev_ir::Construct, *mut maglev_ir::Construct>: call(this: *const Self, key: *mut maglev_ir::Construct) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_construct);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ConstructForwardVarargs, *mut ConstructForwardVarargs>: call(this: *const Self, key: *mut ConstructForwardVarargs) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_construct_forward_varargs);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ConstructWithSpread, *mut ConstructWithSpread>: call(this: *const Self, key: *mut ConstructWithSpread) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_construct_with_spread);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ConvertHoleToUndefined, *mut ConvertHoleToUndefined>: call(this: *const Self, key: *mut ConvertHoleToUndefined) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_convert_hole_to_undefined);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ConvertReceiver, *mut ConvertReceiver>: call(this: *const Self, key: *mut ConvertReceiver) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_convert_receiver);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CreateArrayLiteral, *mut CreateArrayLiteral>: call(this: *const Self, key: *mut CreateArrayLiteral) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_create_array_literal);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CreateClosure, *mut CreateClosure>: call(this: *const Self, key: *mut CreateClosure) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_create_closure);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CreateFastArrayElements, *mut CreateFastArrayElements>: call(this: *const Self, key: *mut CreateFastArrayElements) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_create_fast_array_elements);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CreateFunctionContext, *mut CreateFunctionContext>: call(this: *const Self, key: *mut CreateFunctionContext) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_create_function_context);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CreateObjectLiteral, *mut CreateObjectLiteral>: call(this: *const Self, key: *mut CreateObjectLiteral) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_create_object_literal);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CreateRegExpLiteral, *mut CreateRegExpLiteral>: call(this: *const Self, key: *mut CreateRegExpLiteral) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_create_regexp_literal);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CreateShallowArrayLiteral, *mut CreateShallowArrayLiteral>: call(this: *const Self, key: *mut CreateShallowArrayLiteral) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_create_shallow_array_literal);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut CreateShallowObjectLiteral, *mut CreateShallowObjectLiteral>: call(this: *const Self, key: *mut CreateShallowObjectLiteral) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_create_shallow_object_literal);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Dead, *mut Dead>: call(this: *const Self, key: *mut Dead) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_dead);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut DeadValue, *mut DeadValue>: call(this: *const Self, key: *mut DeadValue) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_dead_value);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut DebugBreak, *mut DebugBreak>: call(this: *const Self, key: *mut DebugBreak) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_debug_break);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut DefineKeyedOwnGeneric, *mut DefineKeyedOwnGeneric>: call(this: *const Self, key: *mut DefineKeyedOwnGeneric) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_define_keyed_own_generic);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut DefineNamedOwnGeneric, *mut DefineNamedOwnGeneric>: call(this: *const Self, key: *mut DefineNamedOwnGeneric) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_define_named_own_generic);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut DeleteProperty, *mut DeleteProperty>: call(this: *const Self, key: *mut DeleteProperty) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_delete_property);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Deopt, *mut Deopt>: call(this: *const Self, key: *mut Deopt) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_deopt);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut EnsureWritableFastElements, *mut EnsureWritableFastElements>: call(this: *const Self, key: *mut EnsureWritableFastElements) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_ensure_writable_fast_elements);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ExtendPropertiesBackingStore, *mut ExtendPropertiesBackingStore>: call(this: *const Self, key: *mut ExtendPropertiesBackingStore) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_extend_properties_backing_store);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut FastCreateClosure, *mut FastCreateClosure>: call(this: *const Self, key: *mut FastCreateClosure) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_fast_create_closure);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64Abs, *mut Float64Abs>: call(this: *const Self, key: *mut Float64Abs) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_abs);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64Add, *mut Float64Add>: call(this: *const Self, key: *mut Float64Add) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_add);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64Compare, *mut Float64Compare>: call(this: *const Self, key: *mut Float64Compare) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_compare);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64Constant, *mut Float64Constant>: call(this: *const Self, key: *mut Float64Constant) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_constant);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64CountLeadingZeros, *mut Float64CountLeadingZeros>: call(this: *const Self, key: *mut Float64CountLeadingZeros) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_count_leading_zeros);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64Divide, *mut Float64Divide>: call(this: *const Self, key: *mut Float64Divide) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_divide);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64Exponentiate, *mut Float64Exponentiate>: call(this: *const Self, key: *mut Float64Exponentiate) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_exponentiate);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64Ieee754Binary, *mut Float64Ieee754Binary>: call(this: *const Self, key: *mut Float64Ieee754Binary) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_ieee754_binary);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64Ieee754Unary, *mut Float64Ieee754Unary>: call(this: *const Self, key: *mut Float64Ieee754Unary) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_ieee754_unary);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64Max, *mut Float64Max>: call(this: *const Self, key: *mut Float64Max) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_max);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64Min, *mut Float64Min>: call(this: *const Self, key: *mut Float64Min) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_min);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64Modulus, *mut Float64Modulus>: call(this: *const Self, key: *mut Float64Modulus) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_modulus);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64Multiply, *mut Float64Multiply>: call(this: *const Self, key: *mut Float64Multiply) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_multiply);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64Negate, *mut Float64Negate>: call(this: *const Self, key: *mut Float64Negate) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_negate);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64Round, *mut Float64Round>: call(this: *const Self, key: *mut Float64Round) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_round);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64RoundToFloat32, *mut Float64RoundToFloat32>: call(this: *const Self, key: *mut Float64RoundToFloat32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_round_to_float32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64SameValue, *mut Float64SameValue>: call(this: *const Self, key: *mut Float64SameValue) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_same_value);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64SpeculateSafeAdd, *mut Float64SpeculateSafeAdd>: call(this: *const Self, key: *mut Float64SpeculateSafeAdd) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_speculate_safe_add);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64Sqrt, *mut Float64Sqrt>: call(this: *const Self, key: *mut Float64Sqrt) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_sqrt);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64Subtract, *mut Float64Subtract>: call(this: *const Self, key: *mut Float64Subtract) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_subtract);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64ToBoolean, *mut Float64ToBoolean>: call(this: *const Self, key: *mut Float64ToBoolean) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_to_boolean);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64ToSilencedFloat64, *mut Float64ToSilencedFloat64>: call(this: *const Self, key: *mut Float64ToSilencedFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_to_silenced_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64ToString, *mut Float64ToString>: call(this: *const Self, key: *mut Float64ToString) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_to_string);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64ToTagged, *mut Float64ToTagged>: call(this: *const Self, key: *mut Float64ToTagged) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_to_tagged);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Float64ToUint8Clamped, *mut Float64ToUint8Clamped>: call(this: *const Self, key: *mut Float64ToUint8Clamped) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_float64_to_uint8_clamped);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ForInNext, *mut ForInNext>: call(this: *const Self, key: *mut ForInNext) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_for_in_next);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ForInPrepare, *mut ForInPrepare>: call(this: *const Self, key: *mut ForInPrepare) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_for_in_prepare);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut FulfillPromise, *mut FulfillPromise>: call(this: *const Self, key: *mut FulfillPromise) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_fulfill_promise);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut FunctionEntryStackCheck, *mut FunctionEntryStackCheck>: call(this: *const Self, key: *mut FunctionEntryStackCheck) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_function_entry_stack_check);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GapMove, *mut GapMove>: call(this: *const Self, key: *mut GapMove) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_gap_move);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GeneratorRestoreRegister, *mut GeneratorRestoreRegister>: call(this: *const Self, key: *mut GeneratorRestoreRegister) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generator_restore_register);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GeneratorStore, *mut GeneratorStore>: call(this: *const Self, key: *mut GeneratorStore) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generator_store);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericAdd, *mut GenericAdd>: call(this: *const Self, key: *mut GenericAdd) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_add);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericBitwiseAnd, *mut GenericBitwiseAnd>: call(this: *const Self, key: *mut GenericBitwiseAnd) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_bitwise_and);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericBitwiseNot, *mut GenericBitwiseNot>: call(this: *const Self, key: *mut GenericBitwiseNot) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_bitwise_not);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericBitwiseOr, *mut GenericBitwiseOr>: call(this: *const Self, key: *mut GenericBitwiseOr) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_bitwise_or);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericBitwiseXor, *mut GenericBitwiseXor>: call(this: *const Self, key: *mut GenericBitwiseXor) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_bitwise_xor);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericDecrement, *mut GenericDecrement>: call(this: *const Self, key: *mut GenericDecrement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_decrement);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericDivide, *mut GenericDivide>: call(this: *const Self, key: *mut GenericDivide) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_divide);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericEqual, *mut GenericEqual>: call(this: *const Self, key: *mut GenericEqual) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_equal);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericExponentiate, *mut GenericExponentiate>: call(this: *const Self, key: *mut GenericExponentiate) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_exponentiate);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericGreaterThan, *mut GenericGreaterThan>: call(this: *const Self, key: *mut GenericGreaterThan) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_greater_than);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericGreaterThanOrEqual, *mut GenericGreaterThanOrEqual>: call(this: *const Self, key: *mut GenericGreaterThanOrEqual) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_greater_than_or_equal);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericIncrement, *mut GenericIncrement>: call(this: *const Self, key: *mut GenericIncrement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_increment);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericLessThan, *mut GenericLessThan>: call(this: *const Self, key: *mut GenericLessThan) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_less_than);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericLessThanOrEqual, *mut GenericLessThanOrEqual>: call(this: *const Self, key: *mut GenericLessThanOrEqual) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_less_than_or_equal);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericModulus, *mut GenericModulus>: call(this: *const Self, key: *mut GenericModulus) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_modulus);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericMultiply, *mut GenericMultiply>: call(this: *const Self, key: *mut GenericMultiply) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_multiply);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericNegate, *mut GenericNegate>: call(this: *const Self, key: *mut GenericNegate) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_negate);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericShiftLeft, *mut GenericShiftLeft>: call(this: *const Self, key: *mut GenericShiftLeft) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_shift_left);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericShiftRight, *mut GenericShiftRight>: call(this: *const Self, key: *mut GenericShiftRight) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_shift_right);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericShiftRightLogical, *mut GenericShiftRightLogical>: call(this: *const Self, key: *mut GenericShiftRightLogical) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_shift_right_logical);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericStrictEqual, *mut GenericStrictEqual>: call(this: *const Self, key: *mut GenericStrictEqual) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_strict_equal);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GenericSubtract, *mut GenericSubtract>: call(this: *const Self, key: *mut GenericSubtract) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_generic_subtract);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GetContinuationPreservedEmbedderData, *mut GetContinuationPreservedEmbedderData>: call(this: *const Self, key: *mut GetContinuationPreservedEmbedderData) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_get_continuation_preserved_embedder_data);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GetIterator, *mut GetIterator>: call(this: *const Self, key: *mut GetIterator) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_get_iterator);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GetKeyedGeneric, *mut GetKeyedGeneric>: call(this: *const Self, key: *mut GetKeyedGeneric) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_get_keyed_generic);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GetSecondReturnedValue, *mut GetSecondReturnedValue>: call(this: *const Self, key: *mut GetSecondReturnedValue) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_get_second_returned_value);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut GetTemplateObject, *mut GetTemplateObject>: call(this: *const Self, key: *mut GetTemplateObject) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_get_template_object);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut HandleNoHeapWritesInterrupt, *mut HandleNoHeapWritesInterrupt>: call(this: *const Self, key: *mut HandleNoHeapWritesInterrupt) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_handle_no_heap_writes_interrupt);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut HasInPrototypeChain, *mut HasInPrototypeChain>: call(this: *const Self, key: *mut HasInPrototypeChain) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_has_in_prototype_chain);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut HeapConstant, *mut HeapConstant>: call(this: *const Self, key: *mut HeapConstant) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_heap_constant);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut HoleyFloat64Constant, *mut HoleyFloat64Constant>: call(this: *const Self, key: *mut HoleyFloat64Constant) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_holey_float64_constant);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut HoleyFloat64IsUndefinedOrHole, *mut HoleyFloat64IsUndefinedOrHole>: call(this: *const Self, key: *mut HoleyFloat64IsUndefinedOrHole) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_holey_float64_is_undefined_or_hole);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut HoleyFloat64ToTagged, *mut HoleyFloat64ToTagged>: call(this: *const Self, key: *mut HoleyFloat64ToTagged) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_holey_float64_to_tagged);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Identity, *mut Identity>: call(this: *const Self, key: *mut Identity) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_identity);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut InitialValue, *mut InitialValue>: call(this: *const Self, key: *mut InitialValue) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_initial_value);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut InlinedAllocation, *mut InlinedAllocation>: call(this: *const Self, key: *mut InlinedAllocation) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_inlined_allocation);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32AbsWithOverflow, *mut Int32AbsWithOverflow>: call(this: *const Self, key: *mut Int32AbsWithOverflow) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_abs_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32Add, *mut Int32Add>: call(this: *const Self, key: *mut Int32Add) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_add);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32AddWithOverflow, *mut Int32AddWithOverflow>: call(this: *const Self, key: *mut Int32AddWithOverflow) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_add_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32BitwiseAnd, *mut Int32BitwiseAnd>: call(this: *const Self, key: *mut Int32BitwiseAnd) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_bitwise_and);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32BitwiseNot, *mut Int32BitwiseNot>: call(this: *const Self, key: *mut Int32BitwiseNot) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_bitwise_not);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32BitwiseOr, *mut Int32BitwiseOr>: call(this: *const Self, key: *mut Int32BitwiseOr) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_bitwise_or);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32BitwiseXor, *mut Int32BitwiseXor>: call(this: *const Self, key: *mut Int32BitwiseXor) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_bitwise_xor);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32Compare, *mut Int32Compare>: call(this: *const Self, key: *mut Int32Compare) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_compare);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32Constant, *mut Int32Constant>: call(this: *const Self, key: *mut Int32Constant) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_constant);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32CountLeadingZeros, *mut Int32CountLeadingZeros>: call(this: *const Self, key: *mut Int32CountLeadingZeros) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_count_leading_zeros);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32Decrement, *mut Int32Decrement>: call(this: *const Self, key: *mut Int32Decrement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_decrement);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32DecrementWithOverflow, *mut Int32DecrementWithOverflow>: call(this: *const Self, key: *mut Int32DecrementWithOverflow) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_decrement_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32Divide, *mut Int32Divide>: call(this: *const Self, key: *mut Int32Divide) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_divide);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32DivideWithOverflow, *mut Int32DivideWithOverflow>: call(this: *const Self, key: *mut Int32DivideWithOverflow) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_divide_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32Increment, *mut Int32Increment>: call(this: *const Self, key: *mut Int32Increment) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_increment);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32IncrementWithOverflow, *mut Int32IncrementWithOverflow>: call(this: *const Self, key: *mut Int32IncrementWithOverflow) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_increment_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32ModulusWithOverflow, *mut Int32ModulusWithOverflow>: call(this: *const Self, key: *mut Int32ModulusWithOverflow) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_modulus_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32Multiply, *mut Int32Multiply>: call(this: *const Self, key: *mut Int32Multiply) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_multiply);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32MultiplyOverflownBits, *mut Int32MultiplyOverflownBits>: call(this: *const Self, key: *mut Int32MultiplyOverflownBits) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_multiply_overflown_bits);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32MultiplyWithOverflow, *mut Int32MultiplyWithOverflow>: call(this: *const Self, key: *mut Int32MultiplyWithOverflow) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_multiply_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32NegateWithOverflow, *mut Int32NegateWithOverflow>: call(this: *const Self, key: *mut Int32NegateWithOverflow) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_negate_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32ShiftLeft, *mut Int32ShiftLeft>: call(this: *const Self, key: *mut Int32ShiftLeft) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_shift_left);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32ShiftRight, *mut Int32ShiftRight>: call(this: *const Self, key: *mut Int32ShiftRight) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_shift_right);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32ShiftRightLogical, *mut Int32ShiftRightLogical>: call(this: *const Self, key: *mut Int32ShiftRightLogical) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_shift_right_logical);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32Subtract, *mut Int32Subtract>: call(this: *const Self, key: *mut Int32Subtract) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_subtract);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32SubtractWithOverflow, *mut Int32SubtractWithOverflow>: call(this: *const Self, key: *mut Int32SubtractWithOverflow) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_subtract_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32ToBoolean, *mut Int32ToBoolean>: call(this: *const Self, key: *mut Int32ToBoolean) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_to_boolean);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32ToNumber, *mut Int32ToNumber>: call(this: *const Self, key: *mut Int32ToNumber) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_to_number);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32ToString, *mut Int32ToString>: call(this: *const Self, key: *mut Int32ToString) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_to_string);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Int32ToUint8Clamped, *mut Int32ToUint8Clamped>: call(this: *const Self, key: *mut Int32ToUint8Clamped) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int32_to_uint8_clamped);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut IntPtrConstant, *mut IntPtrConstant>: call(this: *const Self, key: *mut IntPtrConstant) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int_ptr_constant);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut IntPtrToBoolean, *mut IntPtrToBoolean>: call(this: *const Self, key: *mut IntPtrToBoolean) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int_ptr_to_boolean);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut IntPtrToNumber, *mut IntPtrToNumber>: call(this: *const Self, key: *mut IntPtrToNumber) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_int_ptr_to_number);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Jump, *mut Jump>: call(this: *const Self, key: *mut Jump) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_jump);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut JumpLoop, *mut JumpLoop>: call(this: *const Self, key: *mut JumpLoop) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_jump_loop);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadContextSlot, *mut LoadContextSlot>: call(this: *const Self, key: *mut LoadContextSlot) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_context_slot);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadContextSlotNoCells, *mut LoadContextSlotNoCells>: call(this: *const Self, key: *mut LoadContextSlotNoCells) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_context_slot_no_cells);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadDataViewByteLength, *mut LoadDataViewByteLength>: call(this: *const Self, key: *mut LoadDataViewByteLength) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_data_view_byte_length);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadDataViewDataPointer, *mut LoadDataViewDataPointer>: call(this: *const Self, key: *mut LoadDataViewDataPointer) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_data_view_data_pointer);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadDictionaryField, *mut LoadDictionaryField>: call(this: *const Self, key: *mut LoadDictionaryField) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_dictionary_field);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadDoubleConstantTypedArrayElement, *mut LoadDoubleConstantTypedArrayElement>: call(this: *const Self, key: *mut LoadDoubleConstantTypedArrayElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_double_constant_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadDoubleDataViewElement, *mut LoadDoubleDataViewElement>: call(this: *const Self, key: *mut LoadDoubleDataViewElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_double_data_view_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadDoubleTypedArrayElement, *mut LoadDoubleTypedArrayElement>: call(this: *const Self, key: *mut LoadDoubleTypedArrayElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_double_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadEnumCacheLength, *mut LoadEnumCacheLength>: call(this: *const Self, key: *mut LoadEnumCacheLength) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_enum_cache_length);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadFixedArrayElement, *mut LoadFixedArrayElement>: call(this: *const Self, key: *mut LoadFixedArrayElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_fixed_array_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadFixedDoubleArrayElement, *mut LoadFixedDoubleArrayElement>: call(this: *const Self, key: *mut LoadFixedDoubleArrayElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_fixed_double_array_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadFloat64, *mut LoadFloat64>: call(this: *const Self, key: *mut LoadFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadGlobal, *mut LoadGlobal>: call(this: *const Self, key: *mut LoadGlobal) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_global);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadHoleyFixedDoubleArrayElement, *mut LoadHoleyFixedDoubleArrayElement>: call(this: *const Self, key: *mut LoadHoleyFixedDoubleArrayElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_holey_fixed_double_array_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadInt32, *mut LoadInt32>: call(this: *const Self, key: *mut LoadInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadInt32DataViewElement, *mut LoadInt32DataViewElement>: call(this: *const Self, key: *mut LoadInt32DataViewElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_int32_data_view_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadNamedFromSuperGeneric, *mut LoadNamedFromSuperGeneric>: call(this: *const Self, key: *mut LoadNamedFromSuperGeneric) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_named_from_super_generic);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadNamedGeneric, *mut LoadNamedGeneric>: call(this: *const Self, key: *mut LoadNamedGeneric) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_named_generic);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadSignedIntConstantTypedArrayElement, *mut LoadSignedIntConstantTypedArrayElement>: call(this: *const Self, key: *mut LoadSignedIntConstantTypedArrayElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_signed_int_constant_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadSignedIntTypedArrayElement, *mut LoadSignedIntTypedArrayElement>: call(this: *const Self, key: *mut LoadSignedIntTypedArrayElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_signed_int_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadTaggedField, *mut LoadTaggedField>: call(this: *const Self, key: *mut LoadTaggedField) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_tagged_field);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadTaggedFieldByFieldIndex, *mut LoadTaggedFieldByFieldIndex>: call(this: *const Self, key: *mut LoadTaggedFieldByFieldIndex) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_tagged_field_by_field_index);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadTypedArrayLength, *mut LoadTypedArrayLength>: call(this: *const Self, key: *mut LoadTypedArrayLength) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_typed_array_length);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadUint32DataViewElement, *mut LoadUint32DataViewElement>: call(this: *const Self, key: *mut LoadUint32DataViewElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_uint32_data_view_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadUnsignedIntConstantTypedArrayElement, *mut LoadUnsignedIntConstantTypedArrayElement>: call(this: *const Self, key: *mut LoadUnsignedIntConstantTypedArrayElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_unsigned_int_constant_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LoadUnsignedIntTypedArrayElement, *mut LoadUnsignedIntTypedArrayElement>: call(this: *const Self, key: *mut LoadUnsignedIntTypedArrayElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_load_unsigned_int_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut LogicalNot, *mut LogicalNot>: call(this: *const Self, key: *mut LogicalNot) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_logical_not);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut MajorGCForCompilerTesting, *mut MajorGCForCompilerTesting>: call(this: *const Self, key: *mut MajorGCForCompilerTesting) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_major_gc_for_compiler_testing);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut MapPrototypeGet, *mut MapPrototypeGet>: call(this: *const Self, key: *mut MapPrototypeGet) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_map_prototype_get);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut MapPrototypeGetInt32Key, *mut MapPrototypeGetInt32Key>: call(this: *const Self, key: *mut MapPrototypeGetInt32Key) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_map_prototype_get_int32_key);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut MaybeGrowFastElements, *mut MaybeGrowFastElements>: call(this: *const Self, key: *mut MaybeGrowFastElements) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_maybe_grow_fast_elements);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut MigrateMapIfNeeded, *mut MigrateMapIfNeeded>: call(this: *const Self, key: *mut MigrateMapIfNeeded) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_migrate_map_if_needed);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut NewConsString, *mut NewConsString>: call(this: *const Self, key: *mut NewConsString) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_new_cons_string);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut NumberToString, *mut NumberToString>: call(this: *const Self, key: *mut NumberToString) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_number_to_string);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ObjectIsArray, *mut ObjectIsArray>: call(this: *const Self, key: *mut ObjectIsArray) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_object_is_array);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Phi, *mut Phi>: call(this: *const Self, key: *mut Phi) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_phi);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ProcessWasmArgument, *mut ProcessWasmArgument>: call(this: *const Self, key: *mut ProcessWasmArgument) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_process_wasm_argument);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ReduceInterruptBudgetForLoop, *mut ReduceInterruptBudgetForLoop>: call(this: *const Self, key: *mut ReduceInterruptBudgetForLoop) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_reduce_interrupt_budget_for_loop);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ReduceInterruptBudgetForReturn, *mut ReduceInterruptBudgetForReturn>: call(this: *const Self, key: *mut ReduceInterruptBudgetForReturn) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_reduce_interrupt_budget_for_return);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut RegisterInput, *mut RegisterInput>: call(this: *const Self, key: *mut RegisterInput) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_register_input);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut RestLength, *mut RestLength>: call(this: *const Self, key: *mut RestLength) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_rest_length);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Retain, *mut Retain>: call(this: *const Self, key: *mut Retain) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_retain);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Return, *mut Return>: call(this: *const Self, key: *mut Return) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_return);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ReturnedValue, *mut ReturnedValue>: call(this: *const Self, key: *mut ReturnedValue) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_returned_value);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut RootConstant, *mut RootConstant>: call(this: *const Self, key: *mut RootConstant) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_root_constant);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut SetContinuationPreservedEmbedderData, *mut SetContinuationPreservedEmbedderData>: call(this: *const Self, key: *mut SetContinuationPreservedEmbedderData) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_set_continuation_preserved_embedder_data);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut SetKeyedGeneric, *mut SetKeyedGeneric>: call(this: *const Self, key: *mut SetKeyedGeneric) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_set_keyed_generic);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut SetNamedGeneric, *mut SetNamedGeneric>: call(this: *const Self, key: *mut SetNamedGeneric) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_set_named_generic);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut SetPendingMessage, *mut SetPendingMessage>: call(this: *const Self, key: *mut SetPendingMessage) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_set_pending_message);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut SetPrototypeHas, *mut SetPrototypeHas>: call(this: *const Self, key: *mut SetPrototypeHas) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_set_prototype_has);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut SmiConstant, *mut SmiConstant>: call(this: *const Self, key: *mut SmiConstant) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_smi_constant);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut SmiToString, *mut SmiToString>: call(this: *const Self, key: *mut SmiToString) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_smi_to_string);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreContextSlotWithWriteBarrier, *mut StoreContextSlotWithWriteBarrier>: call(this: *const Self, key: *mut StoreContextSlotWithWriteBarrier) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_context_slot_with_write_barrier);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreDoubleConstantTypedArrayElement, *mut StoreDoubleConstantTypedArrayElement>: call(this: *const Self, key: *mut StoreDoubleConstantTypedArrayElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_double_constant_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreDoubleDataViewElement, *mut StoreDoubleDataViewElement>: call(this: *const Self, key: *mut StoreDoubleDataViewElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_double_data_view_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreDoubleTypedArrayElement, *mut StoreDoubleTypedArrayElement>: call(this: *const Self, key: *mut StoreDoubleTypedArrayElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_double_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreFixedArrayElementNoWriteBarrier, *mut StoreFixedArrayElementNoWriteBarrier>: call(this: *const Self, key: *mut StoreFixedArrayElementNoWriteBarrier) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_fixed_array_element_no_write_barrier);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreFixedArrayElementWithWriteBarrier, *mut StoreFixedArrayElementWithWriteBarrier>: call(this: *const Self, key: *mut StoreFixedArrayElementWithWriteBarrier) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_fixed_array_element_with_write_barrier);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreFixedDoubleArrayElement, *mut StoreFixedDoubleArrayElement>: call(this: *const Self, key: *mut StoreFixedDoubleArrayElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_fixed_double_array_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreFixedDoubleArrayHole, *mut StoreFixedDoubleArrayHole>: call(this: *const Self, key: *mut StoreFixedDoubleArrayHole) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_fixed_double_array_hole);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreFixedHoleyDoubleArrayElement, *mut StoreFixedHoleyDoubleArrayElement>: call(this: *const Self, key: *mut StoreFixedHoleyDoubleArrayElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_fixed_holey_double_array_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreFloat64, *mut StoreFloat64>: call(this: *const Self, key: *mut StoreFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreFloat64ContextCell, *mut StoreFloat64ContextCell>: call(this: *const Self, key: *mut StoreFloat64ContextCell) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_float64_context_cell);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreGlobal, *mut StoreGlobal>: call(this: *const Self, key: *mut StoreGlobal) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_global);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreInArrayLiteralGeneric, *mut StoreInArrayLiteralGeneric>: call(this: *const Self, key: *mut StoreInArrayLiteralGeneric) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_in_array_literal_generic);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreInt32, *mut StoreInt32>: call(this: *const Self, key: *mut StoreInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreInt32ContextCell, *mut StoreInt32ContextCell>: call(this: *const Self, key: *mut StoreInt32ContextCell) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_int32_context_cell);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreInt32DataViewElement, *mut StoreInt32DataViewElement>: call(this: *const Self, key: *mut StoreInt32DataViewElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_int32_data_view_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreIntConstantTypedArrayElement, *mut StoreIntConstantTypedArrayElement>: call(this: *const Self, key: *mut StoreIntConstantTypedArrayElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_int_constant_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreIntTypedArrayElement, *mut StoreIntTypedArrayElement>: call(this: *const Self, key: *mut StoreIntTypedArrayElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_int_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreMap, *mut StoreMap>: call(this: *const Self, key: *mut StoreMap) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_map);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreSmiContextCell, *mut StoreSmiContextCell>: call(this: *const Self, key: *mut StoreSmiContextCell) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_smi_context_cell);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreTaggedFieldNoWriteBarrier, *mut StoreTaggedFieldNoWriteBarrier>: call(this: *const Self, key: *mut StoreTaggedFieldNoWriteBarrier) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_tagged_field_no_write_barrier);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreTaggedFieldWithWriteBarrier, *mut StoreTaggedFieldWithWriteBarrier>: call(this: *const Self, key: *mut StoreTaggedFieldWithWriteBarrier) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_tagged_field_with_write_barrier);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StoreTrustedPointerFieldWithWriteBarrier, *mut StoreTrustedPointerFieldWithWriteBarrier>: call(this: *const Self, key: *mut StoreTrustedPointerFieldWithWriteBarrier) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_store_trusted_pointer_field_with_write_barrier);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StringAt, *mut StringAt>: call(this: *const Self, key: *mut StringAt) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_string_at);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StringConcat, *mut StringConcat>: call(this: *const Self, key: *mut StringConcat) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_string_concat);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StringEqual, *mut StringEqual>: call(this: *const Self, key: *mut StringEqual) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_string_equal);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StringIndexOf, *mut StringIndexOf>: call(this: *const Self, key: *mut StringIndexOf) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_string_index_of);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StringLength, *mut StringLength>: call(this: *const Self, key: *mut StringLength) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_string_length);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StringLocaleCompareIntl, *mut StringLocaleCompareIntl>: call(this: *const Self, key: *mut StringLocaleCompareIntl) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_string_locale_compare_intl);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StringSlice, *mut StringSlice>: call(this: *const Self, key: *mut StringSlice) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_string_slice);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut StringSubstring, *mut StringSubstring>: call(this: *const Self, key: *mut StringSubstring) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_string_substring);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Switch, *mut Switch>: call(this: *const Self, key: *mut Switch) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_switch);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TaggedCountLeadingZeros, *mut TaggedCountLeadingZeros>: call(this: *const Self, key: *mut TaggedCountLeadingZeros) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_tagged_count_leading_zeros);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TaggedEqual, *mut TaggedEqual>: call(this: *const Self, key: *mut TaggedEqual) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_tagged_equal);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TaggedIndexConstant, *mut TaggedIndexConstant>: call(this: *const Self, key: *mut TaggedIndexConstant) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_tagged_index_constant);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TaggedNotEqual, *mut TaggedNotEqual>: call(this: *const Self, key: *mut TaggedNotEqual) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_tagged_not_equal);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TestInstanceOf, *mut TestInstanceOf>: call(this: *const Self, key: *mut TestInstanceOf) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_test_instance_of);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TestTypeOf, *mut TestTypeOf>: call(this: *const Self, key: *mut TestTypeOf) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_test_type_of);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TestUndetectable, *mut TestUndetectable>: call(this: *const Self, key: *mut TestUndetectable) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_test_undetectable);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Throw, *mut Throw>: call(this: *const Self, key: *mut Throw) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_throw);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ThrowIfNotCallable, *mut ThrowIfNotCallable>: call(this: *const Self, key: *mut ThrowIfNotCallable) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_throw_if_not_callable);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ThrowIfNotSuperConstructor, *mut ThrowIfNotSuperConstructor>: call(this: *const Self, key: *mut ThrowIfNotSuperConstructor) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_throw_if_not_super_constructor);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ThrowReferenceErrorIfTdzHole, *mut ThrowReferenceErrorIfTdzHole>: call(this: *const Self, key: *mut ThrowReferenceErrorIfTdzHole) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_throw_reference_error_if_tdz_hole);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ThrowSuperAlreadyCalledIfNotTdzHole, *mut ThrowSuperAlreadyCalledIfNotTdzHole>: call(this: *const Self, key: *mut ThrowSuperAlreadyCalledIfNotTdzHole) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_throw_super_already_called_if_not_tdz_hole);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ThrowSuperNotCalledIfTdzHole, *mut ThrowSuperNotCalledIfTdzHole>: call(this: *const Self, key: *mut ThrowSuperNotCalledIfTdzHole) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_throw_super_not_called_if_tdz_hole);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ToBoolean, *mut ToBoolean>: call(this: *const Self, key: *mut ToBoolean) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_to_boolean);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ToBooleanLogicalNot, *mut ToBooleanLogicalNot>: call(this: *const Self, key: *mut ToBooleanLogicalNot) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_to_boolean_logical_not);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ToName, *mut ToName>: call(this: *const Self, key: *mut ToName) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_to_name);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ToNumberOrNumeric, *mut ToNumberOrNumeric>: call(this: *const Self, key: *mut ToNumberOrNumeric) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_to_number_or_numeric);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ToObject, *mut ToObject>: call(this: *const Self, key: *mut ToObject) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_to_object);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut ToString, *mut ToString>: call(this: *const Self, key: *mut ToString) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_to_string);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TransitionAndStoreArrayElement, *mut TransitionAndStoreArrayElement>: call(this: *const Self, key: *mut TransitionAndStoreArrayElement) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_transition_and_store_array_element);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TransitionElementsKind, *mut TransitionElementsKind>: call(this: *const Self, key: *mut TransitionElementsKind) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_transition_elements_kind);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TransitionElementsKindOrCheckMap, *mut TransitionElementsKindOrCheckMap>: call(this: *const Self, key: *mut TransitionElementsKindOrCheckMap) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_transition_elements_kind_or_check_map);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Trap, *mut Trap>: call(this: *const Self, key: *mut Trap) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_trap);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TruncateCheckedNumberAsSafeIntToInt32, *mut TruncateCheckedNumberAsSafeIntToInt32>: call(this: *const Self, key: *mut TruncateCheckedNumberAsSafeIntToInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_truncate_checked_number_as_safe_int_to_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TruncateCheckedNumberOrOddballToInt32, *mut TruncateCheckedNumberOrOddballToInt32>: call(this: *const Self, key: *mut TruncateCheckedNumberOrOddballToInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_truncate_checked_number_or_oddball_to_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TruncateFloat64AsSafeIntToInt32, *mut TruncateFloat64AsSafeIntToInt32>: call(this: *const Self, key: *mut TruncateFloat64AsSafeIntToInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_truncate_float64_as_safe_int_to_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TruncateFloat64ToInt32, *mut TruncateFloat64ToInt32>: call(this: *const Self, key: *mut TruncateFloat64ToInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_truncate_float64_to_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TruncateHoleyFloat64AsSafeIntToInt32, *mut TruncateHoleyFloat64AsSafeIntToInt32>: call(this: *const Self, key: *mut TruncateHoleyFloat64AsSafeIntToInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_truncate_holey_float64_as_safe_int_to_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TruncateHoleyFloat64ToInt32, *mut TruncateHoleyFloat64ToInt32>: call(this: *const Self, key: *mut TruncateHoleyFloat64ToInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_truncate_holey_float64_to_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TruncateUint32ToInt32, *mut TruncateUint32ToInt32>: call(this: *const Self, key: *mut TruncateUint32ToInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_truncate_uint32_to_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TruncateUnsafeNumberAsSafeIntToInt32, *mut TruncateUnsafeNumberAsSafeIntToInt32>: call(this: *const Self, key: *mut TruncateUnsafeNumberAsSafeIntToInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_truncate_unsafe_number_as_safe_int_to_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TruncateUnsafeNumberOrOddballToInt32, *mut TruncateUnsafeNumberOrOddballToInt32>: call(this: *const Self, key: *mut TruncateUnsafeNumberOrOddballToInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_truncate_unsafe_number_or_oddball_to_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TrustedConstant, *mut TrustedConstant>: call(this: *const Self, key: *mut TrustedConstant) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_trusted_constant);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut TurbofanStaticAssert, *mut TurbofanStaticAssert>: call(this: *const Self, key: *mut TurbofanStaticAssert) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_turbofan_static_assert);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Uint32Constant, *mut Uint32Constant>: call(this: *const Self, key: *mut Uint32Constant) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_uint32_constant);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Uint32ToNumber, *mut Uint32ToNumber>: call(this: *const Self, key: *mut Uint32ToNumber) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_uint32_to_number);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut Uint32ToUint8Clamped, *mut Uint32ToUint8Clamped>: call(this: *const Self, key: *mut Uint32ToUint8Clamped) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_uint32_to_uint8_clamped);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut UnsafeFloat64ToHoleyFloat64, *mut UnsafeFloat64ToHoleyFloat64>: call(this: *const Self, key: *mut UnsafeFloat64ToHoleyFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_unsafe_float64_to_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut UnsafeFloat64ToInt32, *mut UnsafeFloat64ToInt32>: call(this: *const Self, key: *mut UnsafeFloat64ToInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_unsafe_float64_to_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut UnsafeHoleyFloat64ToFloat64, *mut UnsafeHoleyFloat64ToFloat64>: call(this: *const Self, key: *mut UnsafeHoleyFloat64ToFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_unsafe_holey_float64_to_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut UnsafeHoleyFloat64ToInt32, *mut UnsafeHoleyFloat64ToInt32>: call(this: *const Self, key: *mut UnsafeHoleyFloat64ToInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_unsafe_holey_float64_to_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut UnsafeInt32ToUint32, *mut UnsafeInt32ToUint32>: call(this: *const Self, key: *mut UnsafeInt32ToUint32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_unsafe_int32_to_uint32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut UnsafeNumberOrOddballToFloat64, *mut UnsafeNumberOrOddballToFloat64>: call(this: *const Self, key: *mut UnsafeNumberOrOddballToFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_unsafe_number_or_oddball_to_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut UnsafeNumberOrOddballToHoleyFloat64, *mut UnsafeNumberOrOddballToHoleyFloat64>: call(this: *const Self, key: *mut UnsafeNumberOrOddballToHoleyFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_unsafe_number_or_oddball_to_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut UnsafeNumberToFloat64, *mut UnsafeNumberToFloat64>: call(this: *const Self, key: *mut UnsafeNumberToFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_unsafe_number_to_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut UnsafeSmiTagFloat64, *mut UnsafeSmiTagFloat64>: call(this: *const Self, key: *mut UnsafeSmiTagFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_unsafe_smi_tag_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut UnsafeSmiTagHoleyFloat64, *mut UnsafeSmiTagHoleyFloat64>: call(this: *const Self, key: *mut UnsafeSmiTagHoleyFloat64) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_unsafe_smi_tag_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut UnsafeSmiTagInt32, *mut UnsafeSmiTagInt32>: call(this: *const Self, key: *mut UnsafeSmiTagInt32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_unsafe_smi_tag_int32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut UnsafeSmiTagIntPtr, *mut UnsafeSmiTagIntPtr>: call(this: *const Self, key: *mut UnsafeSmiTagIntPtr) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_unsafe_smi_tag_int_ptr);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut UnsafeSmiTagUint32, *mut UnsafeSmiTagUint32>: call(this: *const Self, key: *mut UnsafeSmiTagUint32) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_unsafe_smi_tag_uint32);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut UnsafeSmiUntag, *mut UnsafeSmiUntag>: call(this: *const Self, key: *mut UnsafeSmiUntag) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_unsafe_smi_untag);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut UnwrapStringWrapper, *mut UnwrapStringWrapper>: call(this: *const Self, key: *mut UnwrapStringWrapper) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_unwrap_string_wrapper);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut UpdateJSArrayLength, *mut UpdateJSArrayLength>: call(this: *const Self, key: *mut UpdateJSArrayLength) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_update_js_array_length);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut VirtualObject, *mut VirtualObject>: call(this: *const Self, key: *mut VirtualObject) -> usize = Self::call_ptr::<VirtualObject>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut ValueNode>, true, 0> as Call<*mut Phi, *mut Phi>: call(this: *const Self, key: *mut Phi) -> usize = Self::call_ptr::<Phi>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<HashEqHash<*mut NodeBase>, true, 0> as Call<*mut WeakMapPrototypeGet, *mut WeakMapPrototypeGet>: call(this: *const Self, key: *mut WeakMapPrototypeGet) -> usize = HashElement::<HashEqHash<*mut NodeBase>, true, 0>::call_weak_map_prototype_get);
#[cfg(feature = "v8")]
rt::forward!(HashElement<StringHash, true, 0> as Call<*const i8, *const i8>: call(this: *const Self, key: *const i8) -> usize = HashElement::<StringHash, true, 0>::call_str);

#[cfg(feature = "v8")]
impl<T: Copy> CallWith2Args<*const string, *const string, T, usize, string, *const string, *mut T, (), ()>
    for HashElement<StringHash, true, 0>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const string, p2: *const string, p3: *mut T) -> usize {
        HashElement::<StringHash, true, 0>::call::<T>(this, key, p2, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(HashElement<StringHash, true, 0> as CallWithArgs<*const string, string, usize, *mut string, (), (), (), ()>: call(this: *const Self, key: *const string, p2: *mut string) -> usize = HashElement::<StringHash, true, 0>::call_0_string);
#[cfg(feature = "v8")]
rt::forward!(HashElement<StringHash, true, 0> as Call<*const string, string>: call(this: *const Self, key: *const string) -> usize = HashElement::<StringHash, true, 0>::call_string);
#[cfg(feature = "redline")]
rt::forward!(HashElement<StringHash, true, 0> as CallWith2Args<string_view, *const string_view, *mut Binding, usize, string_view, *const string_view, *mut *mut Binding, (), ()>: call(this: *const Self, key: string_view, p2: *const string_view, p3: *mut *mut Binding) -> usize = HashElement::<StringHash, true, 0>::call_is_absl);
#[cfg(feature = "redline")]
rt::forward!(HashElement<StringHash, true, 0> as CallWithArgs<string_view, string_view, usize, *mut string_view, (), (), (), ()>: call(this: *const Self, key: string_view, p2: *mut string_view) -> usize = HashElement::<StringHash, true, 0>::call_0_string_view);
#[cfg(feature = "v8")]
rt::forward!(HashElement<StringHash, true, 0> as Call<string_view, string_view>: call(this: *const Self, key: string_view) -> usize = HashElement::<StringHash, true, 0>::call_string_view);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<Hash<FastTypeIdType>, true, 0> as CallWith2Args<FastTypeIdType, *const FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>, usize, FastTypeIdType, *const FastTypeIdType, *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>, (), ()>: call(this: *const Self, key: FastTypeIdType, p2: *const FastTypeIdType, p3: *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>) -> usize = Self::call_5::<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<Hash<WasmCodePointer>, true, 0> as CallWith2Args<WasmCodePointer, *const WasmCodePointer, u32, usize, WasmCodePointer, *const WasmCodePointer, *mut u32, (), ()>: call(this: *const Self, key: WasmCodePointer, p2: *const WasmCodePointer, p3: *mut u32) -> usize = Self::call_5::<WasmCodePointer, u32>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<Hash<MemoryAddress>, true, 0> as CallWith2Args<*const MemoryAddress, *const MemoryAddress, SnapshotTableKeyOpIndex, usize, MemoryAddress, *const MemoryAddress, *mut SnapshotTableKeyOpIndex, (), ()>: call(this: *const Self, key: *const MemoryAddress, p2: *const MemoryAddress, p3: *mut SnapshotTableKeyOpIndex) -> usize = Self::call_5::<*const MemoryAddress, SnapshotTableKeyOpIndex>);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<Hash<FastTypeIdType>, true, 0> as Call<FastTypeIdType, FastTypeIdType>: call(this: *const Self, key: FastTypeIdType) -> usize = Self::call_3::<FastTypeIdType>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<Hash<WasmCodePointer>, true, 0> as Call<WasmCodePointer, WasmCodePointer>: call(this: *const Self, key: WasmCodePointer) -> usize = Self::call_3::<WasmCodePointer>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<Hash<MemoryAddress>, true, 0> as Call<*const MemoryAddress, MemoryAddress>: call(this: *const Self, key: *const MemoryAddress) -> usize = Self::call_3::<*const MemoryAddress>);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, K: Copy> CallWithArgs<T, K, usize, *mut K, (), (), (), ()> for HashElement<Hash<K>, true, 0>
where
    MixingHashState: HashWithSeed_2<T, K>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: T, p2: *mut K) -> usize {
        HashElement::<Hash<K>, true, 0>::call_ref::<T>(this, key, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(HashElementString as Call<*const DictionaryEntry<string>, DictionaryEntry<string>>: call(this: *const Self, key: *const DictionaryEntry<string>) -> usize = Self::call::<*const DictionaryEntry<string>>);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<HashI32, true, 0> as Call<*const DictionaryEntry<vector<i32, allocator<i32>>>, DictionaryEntry<vector<i32, allocator<i32>>>>: call(this: *const Self, key: *const DictionaryEntry<vector<i32, allocator<i32>>>) -> usize = Self::call::<*const DictionaryEntry<vector<i32, allocator<i32>>>>);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<HashU16, true, 0> as Call<*const DictionaryEntry<vector<u16, allocator<u16>>>, DictionaryEntry<vector<u16, allocator<u16>>>>: call(this: *const Self, key: *const DictionaryEntry<vector<u16, allocator<u16>>>) -> usize = Self::call::<*const DictionaryEntry<vector<u16, allocator<u16>>>>);
#[cfg(feature = "v8")]
rt::forward!(HashElementOpIndex as Call<pair<OpIndex, i32>, pair<OpIndex, i32>>: call(this: *const Self, key: pair<OpIndex, i32>) -> usize = Self::call::<pair<OpIndex, i32>>);

#[cfg(feature = "v8")]
impl<T: Copy> Call<V<T>, V<T>> for HashElement<Hash<V<T>>, true, 0> {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: V<T>) -> usize {
        HashElement::<Hash<V<T>>, true, 0>::call::<V<T>>(this, key)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(HashElement<HashU8, true, 0> as Call<*const DictionaryEntry<vector<u8, allocator<u8>>>, DictionaryEntry<vector<u8, allocator<u8>>>>: call(this: *const Self, key: *const DictionaryEntry<vector<u8, allocator<u8>>>) -> usize = HashElement::<HashU8, true, 0>::call_u8_vector);

#[cfg(feature = "v8")]
impl<T: Copy> CallWith2Args<i32, *const i32, T, usize, i32, *const i32, *mut T, (), ()>
    for HashElement<Hash<i32>, true, 0>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: i32, p2: *const i32, p3: *mut T) -> usize {
        HashElement::<Hash<i32>, true, 0>::call_i32::<T>(this, key, p2, p3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashElement<Hash<i32>, true, 0> as Call<i32, i32>: call(this: *const Self, key: i32) -> usize = HashElement::<Hash<i32>, true, 0>::call_i32_hash);
#[cfg(feature = "v8")]
rt::forward!(HashElementOpIndex as CallWith2Args<pair<OpIndex, i32>, *const pair<OpIndex, i32>, SnapshotTableKeyStoreObservability, usize, pair<OpIndex, i32>, *const pair<OpIndex, i32>, *mut SnapshotTableKeyStoreObservability, (), ()>: call(this: *const Self, key: pair<OpIndex, i32>, p2: *const pair<OpIndex, i32>, p3: *mut SnapshotTableKeyStoreObservability) -> usize = Self::call_6::<SnapshotTableKeyStoreObservability>);
#[cfg(feature = "v8")]
rt::forward!(HashElementString_2 as CallWith2Args<V<String>, *const V<String>, pair<ElidedStringPart, ElidedStringPart>, usize, V<String>, *const V<String>, *mut pair<ElidedStringPart, ElidedStringPart>, (), ()>: call(this: *const Self, key: V<String>, p2: *const V<String>, p3: *mut pair<ElidedStringPart, ElidedStringPart>) -> usize = Self::call_6::<pair<ElidedStringPart, ElidedStringPart>>);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<Hash<u8>, true, 0> as Call<i8, i8>: call(this: *const Self, key: i8) -> usize = HashElement::<Hash<u8>, true, 0>::call_u8_i8);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<Hash<u8>, true, 0> as Call<u8, u8>: call(this: *const Self, key: u8) -> usize = HashElement::<Hash<u8>, true, 0>::call_u8_u8);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<Hash<u32>, true, 0> as Call<i32, i32>: call(this: *const Self, key: i32) -> usize = HashElement::<Hash<u32>, true, 0>::call_u32_i32);

#[cfg(feature = "v8")]
impl<T: Copy> CallWith2Args<u32, *const u32, T, usize, u32, *const u32, *mut T, (), ()>
    for HashElement<Hash<u32>, true, 0>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: u32, p2: *const u32, p3: *mut T) -> usize {
        HashElement::<Hash<u32>, true, 0>::call_u32_ref::<T>(this, key, p2, p3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashElement<Hash<u32>, true, 0> as Call<u32, u32>: call(this: *const Self, key: u32) -> usize = HashElement::<Hash<u32>, true, 0>::call_u32_u32);

#[cfg(feature = "v8")]
impl<T: Copy> CallWith2Args<usize, *const usize, T, usize, usize, *const usize, *mut T, (), ()>
    for HashElement<Hash<usize>, true, 0>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: usize, p2: *const usize, p3: *mut T) -> usize {
        HashElement::<Hash<usize>, true, 0>::call_usize::<T>(this, key, p2, p3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashElement<Hash<usize>, true, 0> as Call<usize, usize>: call(this: *const Self, key: usize) -> usize = HashElement::<Hash<usize>, true, 0>::call_usize_hash);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<Hash<u16>, true, 0> as Call<u16, u16>: call(this: *const Self, key: u16) -> usize = HashElement::<Hash<u16>, true, 0>::call_u16);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<Hash<SnapshotScopeId>, true, 0> as CallWith2Args<SnapshotScopeId, *const SnapshotScopeId, *mut SnapshotSourceScopeData, usize, SnapshotScopeId, *const SnapshotScopeId, *mut *mut SnapshotSourceScopeData, (), ()>: call(this: *const Self, key: SnapshotScopeId, p2: *const SnapshotScopeId, p3: *mut *mut SnapshotSourceScopeData) -> usize = Self::call_4::<*mut SnapshotSourceScopeData>);
#[cfg(feature = "v8")]
rt::forward!(HashElement<Hash<BlockIndex>, true, 0> as CallWith2Args<BlockIndex, *const BlockIndex, OptionalVariable, usize, BlockIndex, *const BlockIndex, *mut OptionalVariable, (), ()>: call(this: *const Self, key: BlockIndex, p2: *const BlockIndex, p3: *mut OptionalVariable) -> usize = Self::call_4::<OptionalVariable>);

#[cfg(feature = "v8")]
impl<T: Copy> CallWith2Args<OpIndex, *const OpIndex, T, usize, OpIndex, *const OpIndex, *mut T, (), ()>
    for HashElement<Hash<OpIndex>, true, 0>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: OpIndex, p2: *const OpIndex, p3: *mut T) -> usize {
        HashElement::<Hash<OpIndex>, true, 0>::call_4::<T>(this, key, p2, p3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashElement<Hash<ObjectField>, true, 0> as CallWith2Args<ObjectField, *const ObjectField, Key, usize, ObjectField, *const ObjectField, *mut Key, (), ()>: call(this: *const Self, key: ObjectField, p2: *const ObjectField, p3: *mut Key) -> usize = Self::call_4::<Key>);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<Hash<SnapshotScopeId>, true, 0> as Call<SnapshotScopeId, SnapshotScopeId>: call(this: *const Self, key: SnapshotScopeId) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(HashElement<Hash<BlockIndex>, true, 0> as Call<BlockIndex, BlockIndex>: call(this: *const Self, key: BlockIndex) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(HashElement<Hash<OpIndex>, true, 0> as Call<OpIndex, OpIndex>: call(this: *const Self, key: OpIndex) -> usize = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(HashElement<Hash<ObjectField>, true, 0> as Call<ObjectField, ObjectField>: call(this: *const Self, key: ObjectField) -> usize = Self::call_2);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<StateHash, false, 8> as CallWithArgs<*mut DFAState, *mut DFAState, usize, *mut *mut DFAState, (), (), (), ()>: call(this: *const Self, key: *mut DFAState, p2: *mut *mut DFAState) -> usize = HashElement::<StateHash, false, 8>::call);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<StateHash, false, 8> as raw_hash_set::Call<DFAState, *mut DFAState>: call(this: *const Self, key: *mut DFAState) -> usize = HashElement::<StateHash, false, 8>::call_dfa_state);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<PrefilterHash, false, 8> as CallWithArgs<*mut Prefilter, *mut Prefilter, usize, *mut *mut Prefilter, (), (), (), ()>: call(this: *const Self, key: *mut Prefilter, p2: *mut *mut Prefilter) -> usize = HashElement::<PrefilterHash, false, 8>::call);
#[cfg(feature = "unittests")]
rt::forward!(HashElement<PrefilterHash, false, 8> as raw_hash_set::Call<Prefilter, *mut Prefilter>: call(this: *const Self, key: *mut Prefilter) -> usize = HashElement::<PrefilterHash, false, 8>::call_prefilter);
#[cfg(feature = "v8")]
rt::forward!(HashElement<hash<*mut BasePage>, false, 8> as CallWith2Args<*mut BasePage, *const *mut BasePage, isize, usize, *mut BasePage, *const *mut BasePage, *mut isize, (), ()>: call(this: *const Self, key: *mut BasePage, p2: *const *mut BasePage, p3: *mut isize) -> usize = HashElement::<hash<*mut BasePage>, false, 8>::call);
#[cfg(feature = "v8")]
rt::forward!(HashElement<hash<*mut BasePage>, false, 8> as CallBasePage<*mut BasePage>: call(this: *const Self, key: *mut BasePage) -> usize = HashElement::<hash<*mut BasePage>, false, 8>::call_base_page);
#[cfg(feature = "torque_base")]
rt::forward!(HashElementUsize as CallWith2Args<*const pair<usize, *mut Symbol>, *const pair<usize, *mut Symbol>, SetItem, usize, pair<usize, *mut Symbol>, *const pair<usize, *mut Symbol>, *mut SetItem, (), ()>: call(this: *const Self, key: *const pair<usize, *mut Symbol>, p2: *const pair<usize, *mut Symbol>, p3: *mut SetItem) -> usize = Self::call);
#[cfg(feature = "torque_base")]
rt::forward!(HashElementUsize as CallBasePage<*const pair<usize, *mut Symbol>>: call(this: *const Self, key: *const pair<usize, *mut Symbol>) -> usize = Self::call_usize_pair);
#[cfg(feature = "torque_base")]
rt::forward!(HashElement<hash<Item>, false, 8> as CallWithArgs<*const Item, Item, usize, *mut Item, (), (), (), ()>: call(this: *const Self, key: *const Item, p2: *mut Item) -> usize = HashElement::<hash<Item>, false, 8>::call);
#[cfg(feature = "torque_base")]
rt::forward!(HashElement<hash<Item>, false, 8> as CallBasePage<*const Item>: call(this: *const Self, key: *const Item) -> usize = HashElement::<hash<Item>, false, 8>::call_item);

/// No arguments function hash function for a specific key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey<Hash, Key, const IS_ABSL: bool, const SEED_SHIFT: usize, T = Key> {
    pub key: T,
    pub _of: std::marker::PhantomData<(Hash, Key)>,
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
pub type HashKeyFastTypeIdType = HashKey<Hash<FastTypeIdType>, FastTypeIdType, true, 0>;

#[cfg(feature = "unittests")]
pub type HashKeyStringDictionaryEntry =
    HashKey<Hash<DictionaryEntry<string>>, DictionaryEntry<string>, true, 0, *const DictionaryEntry<string>>;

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

pub type HashKeyI32I32 = HashKey<Hash<i32>, i32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyOpIndexPair = HashKey<Hash<pair<OpIndex, i32>>, pair<OpIndex, i32>, true, 0>;

pub type HashKeyI8 = HashKey<Hash<u8>, i8, true, 0>;

pub type HashKeyU8 = HashKey<Hash<u8>, u8, true, 0>;

pub type HashKeyI32U32 = HashKey<Hash<u32>, i32, true, 0>;

pub type HashKeyU32 = HashKey<Hash<u32>, u32, true, 0>;

pub type HashKeyUsize = HashKey<Hash<usize>, usize, true, 0>;

pub type HashKeyU16 = HashKey<Hash<u16>, u16, true, 0>;

#[cfg(feature = "unittests")]
pub type HashKeySnapshotScopeId = HashKey<Hash<SnapshotScopeId>, SnapshotScopeId, true, 0>;

pub type HashKeyWasmCodePointer = HashKey<Hash<WasmCodePointer>, WasmCodePointer, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBlockIndex = HashKey<Hash<BlockIndex>, BlockIndex, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyMemoryAddress = HashKey<Hash<MemoryAddress>, MemoryAddress, true, 0, *const MemoryAddress>;

#[cfg(feature = "v8")]
pub type HashKeyOpIndex = HashKey<Hash<OpIndex>, OpIndex, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyStringV = HashKey<Hash<V<String>>, V<String>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyNone = HashKey<Hash<V<None_>>, V<None_>, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyObjectField = HashKey<Hash<ObjectField>, ObjectField, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyBasePage = HashKey<hash<*mut BasePage>, *mut BasePage, false, 8>;

#[cfg(feature = "torque_base")]
pub type HashKeyUsizePair = HashKey<hash<pair<usize, *mut Symbol>>, pair<usize, *mut Symbol>, false, 8>;

#[cfg(feature = "torque_base")]
pub type HashKeyItem = HashKey<hash<Item>, Item, false, 8, *const Item>;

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
        HashElement<HashEqHash<T>, true, 0>: Call<Key, Key>,
    {
        <HashElement<HashEqHash<T>, true, 0> as Call<Key, Key>>::call(
            &HashElement::<HashEqHash<T>, true, 0>::new(
                HashEqHash::<T> { _empty: 0, _of: std::marker::PhantomData },
                seed,
            ),
            (*this).key,
        )
    }
}

#[cfg(feature = "v8")]
impl<Key: Copy, T: Copy> HashKey<StringHash, Key, true, 0, T> {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize
    where
        HashElement<StringHash, true, 0>: Call<T, Key>,
    {
        <HashElement<StringHash, true, 0> as Call<T, Key>>::call(
            &HashElement::<StringHash, true, 0>::new(StringHash { _empty: 0 }, seed),
            (*this).key,
        )
    }
}

impl<T: Copy, Key: Copy, U: Copy> HashKey<Hash<T>, Key, true, 0, U> {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize
    where
        HashElement<Hash<T>, true, 0>: Call<U, Key>,
    {
        <HashElement<Hash<T>, true, 0> as Call<U, Key>>::call(
            &HashElement::<Hash<T>, true, 0>::new(Hash::<T> { _empty: 0, _of: std::marker::PhantomData }, seed),
            (*this).key,
        )
    }
}

impl<Key: Copy, T: Copy> HashKey<hash<Key>, Key, false, 8, T> {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize
    where
        HashElement<hash<Key>, false, 8>: CallBasePage<T>,
    {
        <HashElement<hash<Key>, false, 8> as CallBasePage<T>>::call(
            &HashElement::<hash<Key>, false, 8>::new(hash::<Key> { _empty: 0, _of: std::marker::PhantomData }, seed),
            (*this).key,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HashKey<ObjectHasher, Tagged<T>, false, 8> {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashElement::<ObjectHasher, false, 8>::new(ObjectHasher { _empty: 0 }, seed).call::<T>((*this).key)
    }
}

pub trait Call<T, K>: Sized {
    unsafe fn call(this: *const Self, key: T) -> usize;
}

pub trait CallBasePage<T>: Sized {
    unsafe fn call(this: *const Self, key: T) -> usize;
}

#[cfg(feature = "v8")]
impl<T: Copy, Key: Copy> CallWithSeed<usize, usize, 0, 0> for HashKey<HashEqHash<T>, Key, true, 0>
where
    HashElement<HashEqHash<T>, true, 0>: Call<Key, Key>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, seed: usize) -> usize { <HashKey<HashEqHash<T>, Key, true, 0>>::call(this, seed) }
}

#[cfg(feature = "v8")]
impl<Key: Copy, T: Copy> CallWithSeed<usize, usize, 0, 0> for HashKey<StringHash, Key, true, 0, T>
where
    HashElement<StringHash, true, 0>: Call<T, Key>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, seed: usize) -> usize { HashKey::<StringHash, Key, true, 0, T>::call(this, seed) }
}

impl<T: Copy, Key: Copy, U: Copy> CallWithSeed<usize, usize, 0, 0> for HashKey<Hash<T>, Key, true, 0, U>
where
    HashElement<Hash<T>, true, 0>: Call<U, Key>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, seed: usize) -> usize { HashKey::<Hash<T>, Key, true, 0, U>::call(this, seed) }
}

#[cfg(feature = "unittests")]
rt::forward!(HashKey<StateHash, *mut DFAState, false, 8> as CallWithSeed<usize, usize, 0, 0>: call(this: *const Self, seed: usize) -> usize = <HashKey<StateHash, *mut DFAState, false, 8>>::call);
#[cfg(feature = "unittests")]
rt::forward!(HashKey<PrefilterHash, *mut Prefilter, false, 8> as CallWithSeed<usize, usize, 0, 0>: call(this: *const Self, seed: usize) -> usize = <HashKey<PrefilterHash, *mut Prefilter, false, 8>>::call);

impl<Key: Copy, T: Copy> CallWithSeed<usize, usize, 0, 0> for HashKey<hash<Key>, Key, false, 8, T>
where
    HashElement<hash<Key>, false, 8>: CallBasePage<T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, seed: usize) -> usize { HashKey::<hash<Key>, Key, false, 8, T>::call(this, seed) }
}

#[cfg(feature = "v8")]
rt::forward!(HashKey<HashMutablePage, *mut MutablePage, false, 8> as CallWithSeed<usize, usize, 0, 0>: call(this: *const Self, seed: usize) -> usize = <HashKey<HashMutablePage, *mut MutablePage, false, 8>>::call);

#[cfg(feature = "v8")]
impl<T: Copy> CallWithSeed<usize, usize, 0, 0> for HashKey<ObjectHasher, Tagged<T>, false, 8> {
    #[inline(always)]
    unsafe fn call(this: *const Self, seed: usize) -> usize {
        <HashKey<ObjectHasher, Tagged<T>, false, 8>>::call(this, seed)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashKey<ObjectHasher, TaggedHeapObject, false, 8> as CallWithSeed<usize, usize, 0, 0>: call(this: *const Self, seed: usize) -> usize = <HashKey<ObjectHasher, TaggedHeapObject, false, 8>>::call);

/// Variadic arguments equality function that ignore the rest of the arguments.
/// Useful for usage with policy traits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement<K1, KeyEqual, T = K1> {
    pub rhs: T,
    pub _of: std::marker::PhantomData<(K1, KeyEqual)>,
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

#[cfg(feature = "v8")]
impl<T: Copy> EqualElement<*const T, HashEqEq<*const T>> {
    #[inline]
    pub unsafe fn call_ptr_ref(this: *const Self, lhs: *const T, p2: *mut *const T) -> bool {
        return HashEqEq::<*const T> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, (*this).rhs);
    }

    #[inline]
    pub unsafe fn call<U: Copy>(this: *const Self, lhs: *const T, p2: *const *const T, p3: *mut U) -> bool {
        return HashEqEq::<*const T> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, (*this).rhs);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> EqualElement<*mut T, HashEqEq<*mut U>> {
    #[inline]
    pub unsafe fn call<V: Copy>(this: *const Self, lhs: *mut U, p2: *const *mut U, p3: *mut V) -> bool {
        return HashEqEq::<*mut U> { _empty: 0, _of: std::marker::PhantomData }.call::<T>(lhs, (*this).rhs);
    }

    #[inline]
    pub unsafe fn call_ptr_ref(this: *const Self, lhs: *mut U, p2: *mut *mut U) -> bool {
        return HashEqEq::<*mut U> { _empty: 0, _of: std::marker::PhantomData }.call::<T>(lhs, (*this).rhs);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> EqualElement<*mut T, HashEqEq<*const T>> {
    #[inline]
    pub unsafe fn call_ptr_ref(this: *const Self, lhs: *const T, p2: *mut *const T) -> bool {
        return HashEqEq::<*const T> { _empty: 0, _of: std::marker::PhantomData }.call_ptr(lhs, (*this).rhs);
    }

    #[inline]
    pub unsafe fn call<U: Copy>(this: *const Self, lhs: *const T, p2: *const *const T, p3: *mut U) -> bool {
        return HashEqEq::<*const T> { _empty: 0, _of: std::marker::PhantomData }.call_ptr(lhs, (*this).rhs);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> EqualElement<DictionaryEntry<T>, equal_to<DictionaryEntry<T>>, *const DictionaryEntry<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: *const DictionaryEntry<T>, p2: *mut DictionaryEntry<T>) -> bool
    where
        *const DictionaryEntry<T>: Eq<T>,
    {
        return equal_to::<DictionaryEntry<T>> { _empty: 0, _of: std::marker::PhantomData }
            .call_4::<*const DictionaryEntry<T>, T>(lhs, (*this).rhs);
    }
}

impl EqualElement<i32, equal_to<i32>> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, lhs: i32, p2: *const i32, p3: *mut T) -> bool {
        return equal_to::<i32> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, (*this).rhs);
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
        return HashEqEq::<*mut Isolate> { _empty: 0, _of: std::marker::PhantomData }
            .call_mutrtcvoid(lhs, &raw const (*this).rhs);
    }
}

impl<T: Copy, U: Copy> EqualElement<pair<T, U>, equal_to<pair<T, U>>> {
    #[inline]
    pub unsafe fn call<V: Copy>(this: *const Self, lhs: pair<T, U>, p2: *const pair<T, U>, p3: *mut V) -> bool
    where
        pair<T, U>: EqWithX<T, U>,
    {
        return equal_to::<pair<T, U>> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, (*this).rhs);
    }
}

#[cfg(feature = "v8")]
impl EqualElement<string_view, StringEq> {
    #[inline]
    pub unsafe fn call<T: Copy>(self, lhs: *const string, p2: *const string, p3: *mut T) -> bool {
        return StringEq { _empty: 0 }.call(string::to_string_view(lhs), self.rhs);
    }
}

impl EqualElement<u32, equal_to<u32>> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, lhs: u32, p2: *const u32, p3: *mut T) -> bool {
        return equal_to::<u32> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, (*this).rhs);
    }
}

impl EqualElement<usize, equal_to<usize>> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, lhs: usize, p2: *const usize, p3: *mut T) -> bool {
        return equal_to::<usize> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, (*this).rhs);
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

#[cfg(feature = "v8")]
impl EqualElement<OpIndex, equal_to<OpIndex>> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, lhs: OpIndex, p2: *const OpIndex, p3: *mut T) -> bool {
        return equal_to::<OpIndex> { _empty: 0, _of: std::marker::PhantomData }.call(lhs, (*this).rhs);
    }
}

#[cfg(feature = "unittests")]
rt::forward!(EqualElement<FastTypeIdType, equal_to<FastTypeIdType>> as CallWith2Args<FastTypeIdType, *const FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>, bool, FastTypeIdType, *const FastTypeIdType, *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>, (), ()>: call(this: *const Self, lhs: FastTypeIdType, p2: *const FastTypeIdType, p3: *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>) -> bool = <EqualElement<FastTypeIdType, equal_to<FastTypeIdType>>>::call);

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> CallWithArgs<*const T, *const T, bool, *mut *const T, (), (), (), ()>
    for EqualElement<*const T, HashEqEq<*const T>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *const T, p2: *mut *const T) -> bool {
        <EqualElement<*const T, HashEqEq<*const T>>>::call_ptr_ref(this, lhs, p2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> CallWith2Args<*const T, *const *const T, U, bool, *const T, *const *const T, *mut U, (), ()>
    for EqualElement<*const T, HashEqEq<*const T>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *const T, p2: *const *const T, p3: *mut U) -> bool {
        <EqualElement<*const T, HashEqEq<*const T>>>::call::<U>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BasePage, HashEqEq<*mut BasePage>> as CallWith2Args<*mut BasePage, *const *mut BasePage, isize, bool, *mut BasePage, *const *mut BasePage, *mut isize, (), ()>: call(this: *const Self, lhs: *mut BasePage, p2: *const *mut BasePage, p3: *mut isize) -> bool = <EqualElement<*mut BasePage, HashEqEq<*mut BasePage>>>::call::<isize>);
#[cfg(feature = "unittests")]
rt::forward!(EqualElement<*mut DFAState, HashEqEq<*mut DFAState>> as CallWith2Args<*mut DFAState, *const *mut DFAState, i32, bool, *mut DFAState, *const *mut DFAState, *mut i32, (), ()>: call(this: *const Self, lhs: *mut DFAState, p2: *const *mut DFAState, p3: *mut i32) -> bool = <EqualElement<*mut DFAState, HashEqEq<*mut DFAState>>>::call::<i32>);
#[cfg(feature = "unittests")]
rt::forward!(EqualElement<*mut Regexp, HashEqEq<*mut Regexp>> as CallWith2Args<*mut Regexp, *const *mut Regexp, i32, bool, *mut Regexp, *const *mut Regexp, *mut i32, (), ()>: call(this: *const Self, lhs: *mut Regexp, p2: *const *mut Regexp, p3: *mut i32) -> bool = <EqualElement<*mut Regexp, HashEqEq<*mut Regexp>>>::call::<i32>);
#[cfg(feature = "redline")]
rt::forward!(EqualElement<*mut Scope, HashEqEq<*mut Scope>> as CallWith2Args<*mut Scope, *const *mut Scope, FlatHashSetStringView, bool, *mut Scope, *const *mut Scope, *mut FlatHashSetStringView, (), ()>: call(this: *const Self, lhs: *mut Scope, p2: *const *mut Scope, p3: *mut FlatHashSetStringView) -> bool = <EqualElement<*mut Scope, HashEqEq<*mut Scope>>>::call::<FlatHashSetStringView>);

#[cfg(feature = "v8")]
impl<T: Copy>
    CallWith2Args<
        *mut Isolate,
        *const *mut Isolate,
        vector<T, allocator<T>>,
        bool,
        *mut Isolate,
        *const *mut Isolate,
        *mut vector<T, allocator<T>>,
        (),
        (),
    > for EqualElement<*mut Isolate, HashEqEq<*mut Isolate>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut Isolate,
        p2: *const *mut Isolate,
        p3: *mut vector<T, allocator<T>>,
    ) -> bool {
        <EqualElement<*mut Isolate, HashEqEq<*mut Isolate>>>::call::<vector<T, allocator<T>>>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut MutablePage, HashEqEq<*mut MutablePage>> as CallWith2Args<*mut MutablePage, *const *mut MutablePage, unique_ptr<TypedSlots, default_delete<TypedSlots>>, bool, *mut MutablePage, *const *mut MutablePage, *mut unique_ptr<TypedSlots, default_delete<TypedSlots>>, (), ()>: call(this: *const Self, lhs: *mut MutablePage, p2: *const *mut MutablePage, p3: *mut unique_ptr<TypedSlots, default_delete<TypedSlots>>) -> bool = <EqualElement<*mut MutablePage, HashEqEq<*mut MutablePage>>>::call::<unique_ptr<TypedSlots, default_delete<TypedSlots>>>);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Block, HashEqEq<*mut Block>> as CallWith2Args<*mut Block, *const *mut Block, BlockPhis, bool, *mut Block, *const *mut Block, *mut BlockPhis, (), ()>: call(this: *const Self, lhs: *mut Block, p2: *const *mut Block, p3: *mut BlockPhis) -> bool = <EqualElement<*mut Block, HashEqEq<*mut Block>>>::call::<BlockPhis>);

#[cfg(feature = "v8")]
impl<T: Copy>
    CallWith2Args<
        *mut BasicBlock,
        *const *mut BasicBlock,
        T,
        bool,
        *mut BasicBlock,
        *const *mut BasicBlock,
        *mut T,
        (),
        (),
    > for EqualElement<*mut BasicBlock, HashEqEq<*mut BasicBlock>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *mut BasicBlock, p2: *const *mut BasicBlock, p3: *mut T) -> bool {
        <EqualElement<*mut BasicBlock, HashEqEq<*mut BasicBlock>>>::call::<T>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut DeoptFrame, HashEqEq<*mut DeoptFrame>> as CallWith2Args<*mut DeoptFrame, *const *mut DeoptFrame, pair<Register, i32>, bool, *mut DeoptFrame, *const *mut DeoptFrame, *mut pair<Register, i32>, (), ()>: call(this: *const Self, lhs: *mut DeoptFrame, p2: *const *mut DeoptFrame, p3: *mut pair<Register, i32>) -> bool = <EqualElement<*mut DeoptFrame, HashEqEq<*mut DeoptFrame>>>::call::<pair<Register, i32>>);

#[cfg(feature = "v8")]
impl<T: Copy>
    CallWith2Args<
        *mut InlinedAllocation,
        *const *mut InlinedAllocation,
        T,
        bool,
        *mut InlinedAllocation,
        *const *mut InlinedAllocation,
        *mut T,
        (),
        (),
    > for EqualElement<*mut InlinedAllocation, HashEqEq<*mut InlinedAllocation>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut InlinedAllocation,
        p2: *const *mut InlinedAllocation,
        p3: *mut T,
    ) -> bool {
        <EqualElement<*mut InlinedAllocation, HashEqEq<*mut InlinedAllocation>>>::call::<T>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadTaggedField, HashEqEq<*mut LoadTaggedField>> as CallWith2Args<*mut LoadTaggedField, *const *mut LoadTaggedField, *mut ValueNode, bool, *mut LoadTaggedField, *const *mut LoadTaggedField, *mut *mut ValueNode, (), ()>: call(this: *const Self, lhs: *mut LoadTaggedField, p2: *const *mut LoadTaggedField, p3: *mut *mut ValueNode) -> bool = <EqualElement<*mut LoadTaggedField, HashEqEq<*mut LoadTaggedField>>>::call::<*mut ValueNode>);

#[cfg(feature = "v8")]
impl<T: Copy> CallWith2Args<*mut Phi, *const *mut Phi, T, bool, *mut Phi, *const *mut Phi, *mut T, (), ()>
    for EqualElement<*mut Phi, HashEqEq<*mut Phi>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *mut Phi, p2: *const *mut Phi, p3: *mut T) -> bool {
        <EqualElement<*mut Phi, HashEqEq<*mut Phi>>>::call::<T>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Phi, HashEqEq<*mut ValueNode>> as CallWith2Args<*mut ValueNode, *const *mut ValueNode, *mut ValueNode, bool, *mut ValueNode, *const *mut ValueNode, *mut *mut ValueNode, (), ()>: call(this: *const Self, lhs: *mut ValueNode, p2: *const *mut ValueNode, p3: *mut *mut ValueNode) -> bool = <EqualElement<*mut Phi, HashEqEq<*mut ValueNode>>>::call::<*mut ValueNode>);

#[cfg(feature = "v8")]
impl<T: Copy>
    CallWith2Args<*mut ValueNode, *const *mut ValueNode, T, bool, *mut ValueNode, *const *mut ValueNode, *mut T, (), ()>
    for EqualElement<*mut ValueNode, HashEqEq<*mut ValueNode>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *mut ValueNode, p2: *const *mut ValueNode, p3: *mut T) -> bool {
        <EqualElement<*mut ValueNode, HashEqEq<*mut ValueNode>>>::call::<T>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut VirtualObject, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut VirtualObject, HashEqEq<*mut NodeBase>>>::call::<SnapshotTableSnapshot<*mut ValueNode, ObjectField>>);

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> CallWithArgs<*const T, *const T, bool, *mut *const T, (), (), (), ()>
    for EqualElement<*mut T, HashEqEq<*const T>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *const T, p2: *mut *const T) -> bool {
        <EqualElement<*mut T, HashEqEq<*const T>>>::call_ptr_ref(this, lhs, p2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut HeapObjectHeader, HashEqEq<*const HeapObjectHeader>> as CallWith2Args<*const HeapObjectHeader, *const *const HeapObjectHeader, WrapperInfo, bool, *const HeapObjectHeader, *const *const HeapObjectHeader, *mut WrapperInfo, (), ()>: call(this: *const Self, lhs: *const HeapObjectHeader, p2: *const *const HeapObjectHeader, p3: *mut WrapperInfo) -> bool = <EqualElement<*mut HeapObjectHeader, HashEqEq<*const HeapObjectHeader>>>::call::<WrapperInfo>);
#[cfg(feature = "redline")]
rt::forward!(EqualElement<*mut Node, HashEqEq<*const Node>> as CallWith2Args<*const Node, *const *const Node, *mut Node, bool, *const Node, *const *const Node, *mut *mut Node, (), ()>: call(this: *const Self, lhs: *const Node, p2: *const *const Node, p3: *mut *mut Node) -> bool = <EqualElement<*mut Node, HashEqEq<*const Node>>>::call::<*mut Node>);

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<U: Copy, T: Copy> CallWithArgs<*mut U, *mut U, bool, *mut *mut U, (), (), (), ()>
    for EqualElement<*mut T, HashEqEq<*mut U>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *mut U, p2: *mut *mut U) -> bool {
        <EqualElement<*mut T, HashEqEq<*mut U>>>::call_ptr_ref(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CallWithArgs<*const DictionaryEntry<T>, DictionaryEntry<T>, bool, *mut DictionaryEntry<T>, (), (), (), ()>
    for EqualElement<DictionaryEntry<T>, equal_to<DictionaryEntry<T>>, *const DictionaryEntry<T>>
where
    *const DictionaryEntry<T>: Eq<T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *const DictionaryEntry<T>, p2: *mut DictionaryEntry<T>) -> bool {
        EqualElement::<DictionaryEntry<T>, equal_to<DictionaryEntry<T>>, *const DictionaryEntry<T>>::call(this, lhs, p2)
    }
}

impl<T: Copy> CallWith2Args<i32, *const i32, T, bool, i32, *const i32, *mut T, (), ()>
    for EqualElement<i32, equal_to<i32>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: i32, p2: *const i32, p3: *mut T) -> bool {
        <EqualElement<i32, equal_to<i32>>>::call::<T>(this, lhs, p2, p3)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(EqualElement<i32, equal_to<i32>> as CallWithArgs<i32, i32, bool, *mut i32, (), (), (), ()>: call(this: *const Self, lhs: i32, p2: *mut i32) -> bool = <EqualElement<i32, equal_to<i32>>>::call_i32);
#[cfg(feature = "redline")]
rt::forward!(EqualElement<*mut Identifier, HashEqEq<*const Node>> as CallWith2Args<*const Node, *const *const Node, *mut Node, bool, *const Node, *const *const Node, *mut *mut Node, (), ()>: call(this: *const Self, lhs: *const Node, p2: *const *const Node, p3: *mut *mut Node) -> bool = <EqualElement<*mut Identifier, HashEqEq<*const Node>>>::call_identifier);

#[cfg(feature = "v8")]
impl<T: Copy>
    CallWith2Args<
        *mut Isolate,
        *const *mut Isolate,
        vector<T, allocator<T>>,
        bool,
        *mut Isolate,
        *const *mut Isolate,
        *mut vector<T, allocator<T>>,
        (),
        (),
    > for EqualElement<*mut rt::c_void, HashEqEq<*mut Isolate>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut Isolate,
        p2: *const *mut Isolate,
        p3: *mut vector<T, allocator<T>>,
    ) -> bool {
        <EqualElement<*mut rt::c_void, HashEqEq<*mut Isolate>>>::call_isolate::<T>(this, lhs, p2, p3)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    CallWith2Args<pair<T, U>, *const pair<T, U>, V, bool, pair<T, U>, *const pair<T, U>, *mut V, (), ()>
    for EqualElement<pair<T, U>, equal_to<pair<T, U>>>
where
    pair<T, U>: EqWithX<T, U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: pair<T, U>, p2: *const pair<T, U>, p3: *mut V) -> bool {
        <EqualElement<pair<T, U>, equal_to<pair<T, U>>>>::call::<V>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(EqualElement<string, StringEq, *const string> as CallWith2Args<*const string, *const string, pair<Option<unsafe fn()>, Option<unsafe fn()>>, bool, string, *const string, *mut pair<Option<unsafe fn()>, Option<unsafe fn()>>, (), ()>: call(this: *const Self, lhs: *const string, p2: *const string, p3: *mut pair<Option<unsafe fn()>, Option<unsafe fn()>>) -> bool = EqualElement::<string, StringEq, *const string>::call);
#[cfg(feature = "unittests")]
rt::forward!(EqualElement<string, StringEq, *const string> as CallWithArgs<*const string, string, bool, *mut string, (), (), (), ()>: call(this: *const Self, lhs: *const string, p2: *mut string) -> bool = EqualElement::<string, StringEq, *const string>::call_string_eq_i8_string);
#[cfg(feature = "redline")]
rt::forward!(EqualElement<string, StringEq, *const string> as CallWithArgs<string_view, string_view, bool, *mut string_view, (), (), (), ()>: call(this: *const Self, lhs: string_view, p2: *mut string_view) -> bool = EqualElement::<string, StringEq, *const string>::call_string_eq_i8_string_view);
#[cfg(feature = "unittests")]
rt::forward!(EqualElement<u8, equal_to<u8>> as CallWithArgs<u8, u8, bool, *mut u8, (), (), (), ()>: call(this: *const Self, lhs: u8, p2: *mut u8) -> bool = <EqualElement<u8, equal_to<u8>>>::call);

impl<T: Copy> CallWith2Args<u32, *const u32, T, bool, u32, *const u32, *mut T, (), ()>
    for EqualElement<u32, equal_to<u32>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: u32, p2: *const u32, p3: *mut T) -> bool {
        <EqualElement<u32, equal_to<u32>>>::call::<T>(this, lhs, p2, p3)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(EqualElement<u32, equal_to<u32>> as CallWithArgs<u32, u32, bool, *mut u32, (), (), (), ()>: call(this: *const Self, lhs: u32, p2: *mut u32) -> bool = <EqualElement<u32, equal_to<u32>>>::call_u32);

impl<T: Copy> CallWith2Args<usize, *const usize, T, bool, usize, *const usize, *mut T, (), ()>
    for EqualElement<usize, equal_to<usize>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: usize, p2: *const usize, p3: *mut T) -> bool {
        <EqualElement<usize, equal_to<usize>>>::call::<T>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(EqualElement<u16, equal_to<u16>> as CallWithArgs<u16, u16, bool, *mut u16, (), (), (), ()>: call(this: *const Self, lhs: u16, p2: *mut u16) -> bool = <EqualElement<u16, equal_to<u16>>>::call);
#[cfg(feature = "unittests")]
rt::forward!(EqualElement<SnapshotScopeId, equal_to<SnapshotScopeId>> as CallWith2Args<SnapshotScopeId, *const SnapshotScopeId, *mut SnapshotSourceScopeData, bool, SnapshotScopeId, *const SnapshotScopeId, *mut *mut SnapshotSourceScopeData, (), ()>: call(this: *const Self, lhs: SnapshotScopeId, p2: *const SnapshotScopeId, p3: *mut *mut SnapshotSourceScopeData) -> bool = <EqualElement<SnapshotScopeId, equal_to<SnapshotScopeId>>>::call);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<WasmCodePointer, equal_to<WasmCodePointer>> as CallWith2Args<WasmCodePointer, *const WasmCodePointer, u32, bool, WasmCodePointer, *const WasmCodePointer, *mut u32, (), ()>: call(this: *const Self, lhs: WasmCodePointer, p2: *const WasmCodePointer, p3: *mut u32) -> bool = <EqualElement<WasmCodePointer, equal_to<WasmCodePointer>>>::call);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<BlockIndex, equal_to<BlockIndex>> as CallWith2Args<BlockIndex, *const BlockIndex, OptionalVariable, bool, BlockIndex, *const BlockIndex, *mut OptionalVariable, (), ()>: call(this: *const Self, lhs: BlockIndex, p2: *const BlockIndex, p3: *mut OptionalVariable) -> bool = <EqualElement<BlockIndex, equal_to<BlockIndex>>>::call);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<MemoryAddress, equal_to<MemoryAddress>, *const MemoryAddress> as CallWith2Args<MemoryAddress, *const MemoryAddress, SnapshotTableKeyOpIndex, bool, MemoryAddress, *const MemoryAddress, *mut SnapshotTableKeyOpIndex, (), ()>: call(this: *const Self, lhs: MemoryAddress, p2: *const MemoryAddress, p3: *mut SnapshotTableKeyOpIndex) -> bool = EqualElement::<MemoryAddress, equal_to<MemoryAddress>, *const MemoryAddress>::call);

#[cfg(feature = "v8")]
impl<T: Copy> CallWith2Args<OpIndex, *const OpIndex, T, bool, OpIndex, *const OpIndex, *mut T, (), ()>
    for EqualElement<OpIndex, equal_to<OpIndex>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: OpIndex, p2: *const OpIndex, p3: *mut T) -> bool {
        <EqualElement<OpIndex, equal_to<OpIndex>>>::call::<T>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(EqualElementString_2 as CallWith2Args<V<String>, *const V<String>, pair<ElidedStringPart, ElidedStringPart>, bool, V<String>, *const V<String>, *mut pair<ElidedStringPart, ElidedStringPart>, (), ()>: call(this: *const Self, lhs: V<String>, p2: *const V<String>, p3: *mut pair<ElidedStringPart, ElidedStringPart>) -> bool = Self::call);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(EqualElementNone as CallWithArgs<V<None_>, V<None_>, bool, *mut V<None_>, (), (), (), ()>: call(this: *const Self, lhs: V<None_>, p2: *mut V<None_>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Abort, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Abort, HashEqEq<*mut NodeBase>>>::call_abort);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut AllocateElementsArray, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut AllocateElementsArray, HashEqEq<*mut NodeBase>>>::call_allocate_elements_array);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut AllocationBlock, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut AllocationBlock, HashEqEq<*mut NodeBase>>>::call_allocation_block);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ArgumentsElements, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ArgumentsElements, HashEqEq<*mut NodeBase>>>::call_arguments_elements);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ArgumentsLength, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ArgumentsLength, HashEqEq<*mut NodeBase>>>::call_arguments_length);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut AssertEscapeAnalysisElided, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut AssertEscapeAnalysisElided, HashEqEq<*mut NodeBase>>>::call_assert_escape_analysis_elided);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut AssertInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut AssertInt32, HashEqEq<*mut NodeBase>>>::call_assert_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut AssertPeeled, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut AssertPeeled, HashEqEq<*mut NodeBase>>>::call_assert_peeled);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut AssertRangeFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut AssertRangeFloat64, HashEqEq<*mut NodeBase>>>::call_assert_range_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut AssertRangeInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut AssertRangeInt32, HashEqEq<*mut NodeBase>>>::call_assert_range_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut AssumeMap, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut AssumeMap, HashEqEq<*mut NodeBase>>>::call_assume_map);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut AssumeType, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut AssumeType, HashEqEq<*mut NodeBase>>>::call_assume_type);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BigIntBinaryOperation, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BigIntBinaryOperation, HashEqEq<*mut NodeBase>>>::call_bigint_binary_operation);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BigIntCompare, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BigIntCompare, HashEqEq<*mut NodeBase>>>::call_bigint_compare);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BigIntNegate, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BigIntNegate, HashEqEq<*mut NodeBase>>>::call_bigint_negate);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BranchIfFloat64Compare, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BranchIfFloat64Compare, HashEqEq<*mut NodeBase>>>::call_branch_if_float64_compare);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BranchIfFloat64IsHole, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BranchIfFloat64IsHole, HashEqEq<*mut NodeBase>>>::call_branch_if_float64_is_hole);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BranchIfFloat64IsUndefinedOrHole, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BranchIfFloat64IsUndefinedOrHole, HashEqEq<*mut NodeBase>>>::call_branch_if_float64_is_undefined_or_hole);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BranchIfFloat64ToBooleanTrue, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BranchIfFloat64ToBooleanTrue, HashEqEq<*mut NodeBase>>>::call_branch_if_float64_to_boolean_true);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BranchIfHoleyFloat64ToBooleanTrue, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BranchIfHoleyFloat64ToBooleanTrue, HashEqEq<*mut NodeBase>>>::call_branch_if_holey_float64_to_boolean_true);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BranchIfInt32BitwiseAndNonZero, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BranchIfInt32BitwiseAndNonZero, HashEqEq<*mut NodeBase>>>::call_branch_if_int32_bitwise_and_non_zero);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BranchIfInt32Compare, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BranchIfInt32Compare, HashEqEq<*mut NodeBase>>>::call_branch_if_int32_compare);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BranchIfInt32ToBooleanTrue, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BranchIfInt32ToBooleanTrue, HashEqEq<*mut NodeBase>>>::call_branch_if_int32_to_boolean_true);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BranchIfIntPtrToBooleanTrue, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BranchIfIntPtrToBooleanTrue, HashEqEq<*mut NodeBase>>>::call_branch_if_int_ptr_to_boolean_true);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BranchIfJSReceiver, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BranchIfJSReceiver, HashEqEq<*mut NodeBase>>>::call_branch_if_js_receiver);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BranchIfReferenceEqual, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BranchIfReferenceEqual, HashEqEq<*mut NodeBase>>>::call_branch_if_reference_equal);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BranchIfRootConstant, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BranchIfRootConstant, HashEqEq<*mut NodeBase>>>::call_branch_if_root_constant);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BranchIfSmi, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BranchIfSmi, HashEqEq<*mut NodeBase>>>::call_branch_if_smi);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BranchIfToBooleanTrue, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BranchIfToBooleanTrue, HashEqEq<*mut NodeBase>>>::call_branch_if_to_boolean_true);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BranchIfTypedArrayBounds, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BranchIfTypedArrayBounds, HashEqEq<*mut NodeBase>>>::call_branch_if_typed_array_bounds);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BranchIfUint32Compare, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BranchIfUint32Compare, HashEqEq<*mut NodeBase>>>::call_branch_if_uint32_compare);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BranchIfUndefinedOrNull, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BranchIfUndefinedOrNull, HashEqEq<*mut NodeBase>>>::call_branch_if_undefined_or_null);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BranchIfUndetectable, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BranchIfUndetectable, HashEqEq<*mut NodeBase>>>::call_branch_if_undetectable);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BuiltinStringFromCharCode, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BuiltinStringFromCharCode, HashEqEq<*mut NodeBase>>>::call_builtin_string_from_char_code);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut BuiltinStringPrototypeCharCodeOrCodePointAt, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut BuiltinStringPrototypeCharCodeOrCodePointAt, HashEqEq<*mut NodeBase>>>::call_builtin_string_prototype_char_code_or_code_point_at);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut maglev_ir::Call, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut maglev_ir::Call, HashEqEq<*mut NodeBase>>>::call_call);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CallBuiltin, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CallBuiltin, HashEqEq<*mut NodeBase>>>::call_call_builtin);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CallForwardVarargs, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CallForwardVarargs, HashEqEq<*mut NodeBase>>>::call_call_forward_varargs);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CallKnownApiFunction, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CallKnownApiFunction, HashEqEq<*mut NodeBase>>>::call_call_known_api_function);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CallKnownBuiltin, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CallKnownBuiltin, HashEqEq<*mut NodeBase>>>::call_call_known_builtin);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CallKnownJSFunction, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CallKnownJSFunction, HashEqEq<*mut NodeBase>>>::call_call_known_js_function);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CallRuntime, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CallRuntime, HashEqEq<*mut NodeBase>>>::call_call_runtime);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CallSelf, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CallSelf, HashEqEq<*mut NodeBase>>>::call_call_self);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CallWithArrayLike, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CallWithArrayLike, HashEqEq<*mut NodeBase>>>::call_call_with_array_like);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CallWithSpread, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CallWithSpread, HashEqEq<*mut NodeBase>>>::call_call_with_spread);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ChangeFloat64ToHoleyFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ChangeFloat64ToHoleyFloat64, HashEqEq<*mut NodeBase>>>::call_change_float64_to_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ChangeInt32ToFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ChangeInt32ToFloat64, HashEqEq<*mut NodeBase>>>::call_change_int32_to_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ChangeInt32ToHoleyFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ChangeInt32ToHoleyFloat64, HashEqEq<*mut NodeBase>>>::call_change_int32_to_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ChangeIntPtrToFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ChangeIntPtrToFloat64, HashEqEq<*mut NodeBase>>>::call_change_int_ptr_to_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ChangeUint32ToFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ChangeUint32ToFloat64, HashEqEq<*mut NodeBase>>>::call_change_uint32_to_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ChangeUint32ToHoleyFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ChangeUint32ToHoleyFloat64, HashEqEq<*mut NodeBase>>>::call_change_uint32_to_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckCacheIndicesNotCleared, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckCacheIndicesNotCleared, HashEqEq<*mut NodeBase>>>::call_check_cache_indices_not_cleared);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckConstructResult, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckConstructResult, HashEqEq<*mut NodeBase>>>::call_check_construct_result);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckDerivedConstructResult, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckDerivedConstructResult, HashEqEq<*mut NodeBase>>>::call_check_derived_construct_result);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckDetectableCallable, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckDetectableCallable, HashEqEq<*mut NodeBase>>>::call_check_detectable_callable);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckDynamicValue, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckDynamicValue, HashEqEq<*mut NodeBase>>>::call_check_dynamic_value);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckFloat64IsSmi, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckFloat64IsSmi, HashEqEq<*mut NodeBase>>>::call_check_float64_is_smi);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckFloat64SameValue, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckFloat64SameValue, HashEqEq<*mut NodeBase>>>::call_check_float64_same_value);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckHeapObject, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckHeapObject, HashEqEq<*mut NodeBase>>>::call_check_heap_object);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckHoleyFloat64IsSmi, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckHoleyFloat64IsSmi, HashEqEq<*mut NodeBase>>>::call_check_holey_float64_is_smi);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckHoleyFloat64NotHoleOrUndefined, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckHoleyFloat64NotHoleOrUndefined, HashEqEq<*mut NodeBase>>>::call_check_holey_float64_not_hole_or_undefined);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckHomomorphicMap, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckHomomorphicMap, HashEqEq<*mut NodeBase>>>::call_check_homomorphic_map);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckInstanceType, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckInstanceType, HashEqEq<*mut NodeBase>>>::call_check_instance_type);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckInt32Condition, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckInt32Condition, HashEqEq<*mut NodeBase>>>::call_check_int32_condition);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckInt32IsSmi, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckInt32IsSmi, HashEqEq<*mut NodeBase>>>::call_check_int32_is_smi);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckIntPtrIsSmi, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckIntPtrIsSmi, HashEqEq<*mut NodeBase>>>::call_check_int_ptr_is_smi);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckJSDataViewBounds, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckJSDataViewBounds, HashEqEq<*mut NodeBase>>>::call_check_js_data_view_bounds);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckJSReceiverOrNullOrUndefined, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckJSReceiverOrNullOrUndefined, HashEqEq<*mut NodeBase>>>::call_check_js_receiver_or_null_or_undefined);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckMaglevType, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckMaglevType, HashEqEq<*mut NodeBase>>>::call_check_maglev_type);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckMaps, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckMaps, HashEqEq<*mut NodeBase>>>::call_check_maps);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckMapsWithAlreadyLoadedMap, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckMapsWithAlreadyLoadedMap, HashEqEq<*mut NodeBase>>>::call_check_maps_with_already_loaded_map);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckMapsWithMigration, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckMapsWithMigration, HashEqEq<*mut NodeBase>>>::call_check_maps_with_migration);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckMapsWithMigrationAndDeopt, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckMapsWithMigrationAndDeopt, HashEqEq<*mut NodeBase>>>::call_check_maps_with_migration_and_deopt);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckNotHole, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckNotHole, HashEqEq<*mut NodeBase>>>::call_check_not_hole);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckNotUndefined, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckNotUndefined, HashEqEq<*mut NodeBase>>>::call_check_not_undefined);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckNumber, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckNumber, HashEqEq<*mut NodeBase>>>::call_check_number);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckSmi, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckSmi, HashEqEq<*mut NodeBase>>>::call_check_smi);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckString, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckString, HashEqEq<*mut NodeBase>>>::call_check_string);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckStringOrOddball, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckStringOrOddball, HashEqEq<*mut NodeBase>>>::call_check_string_or_oddball);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckStringOrStringWrapper, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckStringOrStringWrapper, HashEqEq<*mut NodeBase>>>::call_check_string_or_string_wrapper);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckSymbol, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckSymbol, HashEqEq<*mut NodeBase>>>::call_check_symbol);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckTypedArrayBounds, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckTypedArrayBounds, HashEqEq<*mut NodeBase>>>::call_check_typed_array_bounds);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckTypedArrayValid, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckTypedArrayValid, HashEqEq<*mut NodeBase>>>::call_check_typed_array_valid);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckUint32IsSmi, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckUint32IsSmi, HashEqEq<*mut NodeBase>>>::call_check_uint32_is_smi);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckValue, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckValue, HashEqEq<*mut NodeBase>>>::call_check_value);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckValueEqualsInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckValueEqualsInt32, HashEqEq<*mut NodeBase>>>::call_check_value_equals_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckValueEqualsString, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckValueEqualsString, HashEqEq<*mut NodeBase>>>::call_check_value_equals_string);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedFloat64ToInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedFloat64ToInt32, HashEqEq<*mut NodeBase>>>::call_checked_float64_to_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedFloat64ToSmiSizedInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedFloat64ToSmiSizedInt32, HashEqEq<*mut NodeBase>>>::call_checked_float64_to_smi_sized_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedFloat64ToUint32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedFloat64ToUint32, HashEqEq<*mut NodeBase>>>::call_checked_float64_to_uint32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedHoleyFloat64ToFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedHoleyFloat64ToFloat64, HashEqEq<*mut NodeBase>>>::call_checked_holey_float64_to_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedHoleyFloat64ToInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedHoleyFloat64ToInt32, HashEqEq<*mut NodeBase>>>::call_checked_holey_float64_to_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedHoleyFloat64ToSmiSizedInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedHoleyFloat64ToSmiSizedInt32, HashEqEq<*mut NodeBase>>>::call_checked_holey_float64_to_smi_sized_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedHoleyFloat64ToUint32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedHoleyFloat64ToUint32, HashEqEq<*mut NodeBase>>>::call_checked_holey_float64_to_uint32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedInt32ToUint32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedInt32ToUint32, HashEqEq<*mut NodeBase>>>::call_checked_int32_to_uint32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedIntPtrToInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedIntPtrToInt32, HashEqEq<*mut NodeBase>>>::call_checked_int_ptr_to_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedIntPtrToUint32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedIntPtrToUint32, HashEqEq<*mut NodeBase>>>::call_checked_int_ptr_to_uint32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedInternalizedString, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedInternalizedString, HashEqEq<*mut NodeBase>>>::call_checked_internalized_string);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedNumberOrOddballToFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedNumberOrOddballToFloat64, HashEqEq<*mut NodeBase>>>::call_checked_number_or_oddball_to_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedNumberOrOddballToHoleyFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedNumberOrOddballToHoleyFloat64, HashEqEq<*mut NodeBase>>>::call_checked_number_or_oddball_to_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedNumberOrOddballToUint8Clamped, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedNumberOrOddballToUint8Clamped, HashEqEq<*mut NodeBase>>>::call_checked_number_or_oddball_to_uint8_clamped);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedNumberToFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedNumberToFloat64, HashEqEq<*mut NodeBase>>>::call_checked_number_to_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedNumberToInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedNumberToInt32, HashEqEq<*mut NodeBase>>>::call_checked_number_to_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedObjectToIndex, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedObjectToIndex, HashEqEq<*mut NodeBase>>>::call_checked_object_to_index);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedSmiDecrement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedSmiDecrement, HashEqEq<*mut NodeBase>>>::call_checked_smi_decrement);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedSmiIncrement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedSmiIncrement, HashEqEq<*mut NodeBase>>>::call_checked_smi_increment);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedSmiSizedInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedSmiSizedInt32, HashEqEq<*mut NodeBase>>>::call_checked_smi_sized_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedSmiTagFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedSmiTagFloat64, HashEqEq<*mut NodeBase>>>::call_checked_smi_tag_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedSmiTagHoleyFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedSmiTagHoleyFloat64, HashEqEq<*mut NodeBase>>>::call_checked_smi_tag_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedSmiTagInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedSmiTagInt32, HashEqEq<*mut NodeBase>>>::call_checked_smi_tag_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedSmiTagIntPtr, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedSmiTagIntPtr, HashEqEq<*mut NodeBase>>>::call_checked_smi_tag_int_ptr);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedSmiTagUint32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedSmiTagUint32, HashEqEq<*mut NodeBase>>>::call_checked_smi_tag_uint32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedSmiUntag, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedSmiUntag, HashEqEq<*mut NodeBase>>>::call_checked_smi_untag);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckedUint32ToInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckedUint32ToInt32, HashEqEq<*mut NodeBase>>>::call_checked_uint32_to_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CheckpointedJump, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CheckpointedJump, HashEqEq<*mut NodeBase>>>::call_checkpointed_jump);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ConsStringMap, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ConsStringMap, HashEqEq<*mut NodeBase>>>::call_cons_string_map);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ConstantGapMove, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ConstantGapMove, HashEqEq<*mut NodeBase>>>::call_constant_gap_move);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut maglev_ir::Construct, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut maglev_ir::Construct, HashEqEq<*mut NodeBase>>>::call_construct);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ConstructForwardVarargs, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ConstructForwardVarargs, HashEqEq<*mut NodeBase>>>::call_construct_forward_varargs);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ConstructWithSpread, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ConstructWithSpread, HashEqEq<*mut NodeBase>>>::call_construct_with_spread);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ConvertHoleToUndefined, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ConvertHoleToUndefined, HashEqEq<*mut NodeBase>>>::call_convert_hole_to_undefined);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ConvertReceiver, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ConvertReceiver, HashEqEq<*mut NodeBase>>>::call_convert_receiver);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CreateArrayLiteral, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CreateArrayLiteral, HashEqEq<*mut NodeBase>>>::call_create_array_literal);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CreateClosure, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CreateClosure, HashEqEq<*mut NodeBase>>>::call_create_closure);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CreateFastArrayElements, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CreateFastArrayElements, HashEqEq<*mut NodeBase>>>::call_create_fast_array_elements);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CreateFunctionContext, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CreateFunctionContext, HashEqEq<*mut NodeBase>>>::call_create_function_context);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CreateObjectLiteral, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CreateObjectLiteral, HashEqEq<*mut NodeBase>>>::call_create_object_literal);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CreateRegExpLiteral, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CreateRegExpLiteral, HashEqEq<*mut NodeBase>>>::call_create_regexp_literal);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CreateShallowArrayLiteral, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CreateShallowArrayLiteral, HashEqEq<*mut NodeBase>>>::call_create_shallow_array_literal);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut CreateShallowObjectLiteral, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut CreateShallowObjectLiteral, HashEqEq<*mut NodeBase>>>::call_create_shallow_object_literal);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Dead, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Dead, HashEqEq<*mut NodeBase>>>::call_dead);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut DeadValue, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut DeadValue, HashEqEq<*mut NodeBase>>>::call_dead_value);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut DebugBreak, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut DebugBreak, HashEqEq<*mut NodeBase>>>::call_debug_break);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut DefineKeyedOwnGeneric, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut DefineKeyedOwnGeneric, HashEqEq<*mut NodeBase>>>::call_define_keyed_own_generic);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut DefineNamedOwnGeneric, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut DefineNamedOwnGeneric, HashEqEq<*mut NodeBase>>>::call_define_named_own_generic);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut DeleteProperty, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut DeleteProperty, HashEqEq<*mut NodeBase>>>::call_delete_property);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Deopt, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Deopt, HashEqEq<*mut NodeBase>>>::call_deopt);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut EnsureWritableFastElements, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut EnsureWritableFastElements, HashEqEq<*mut NodeBase>>>::call_ensure_writable_fast_elements);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ExtendPropertiesBackingStore, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ExtendPropertiesBackingStore, HashEqEq<*mut NodeBase>>>::call_extend_properties_backing_store);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut FastCreateClosure, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut FastCreateClosure, HashEqEq<*mut NodeBase>>>::call_fast_create_closure);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64Abs, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64Abs, HashEqEq<*mut NodeBase>>>::call_float64_abs);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64Add, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64Add, HashEqEq<*mut NodeBase>>>::call_float64_add);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64Compare, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64Compare, HashEqEq<*mut NodeBase>>>::call_float64_compare);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64Constant, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64Constant, HashEqEq<*mut NodeBase>>>::call_float64_constant);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64CountLeadingZeros, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64CountLeadingZeros, HashEqEq<*mut NodeBase>>>::call_float64_count_leading_zeros);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64Divide, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64Divide, HashEqEq<*mut NodeBase>>>::call_float64_divide);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64Exponentiate, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64Exponentiate, HashEqEq<*mut NodeBase>>>::call_float64_exponentiate);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64Ieee754Binary, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64Ieee754Binary, HashEqEq<*mut NodeBase>>>::call_float64_ieee754_binary);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64Ieee754Unary, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64Ieee754Unary, HashEqEq<*mut NodeBase>>>::call_float64_ieee754_unary);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64Max, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64Max, HashEqEq<*mut NodeBase>>>::call_float64_max);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64Min, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64Min, HashEqEq<*mut NodeBase>>>::call_float64_min);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64Modulus, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64Modulus, HashEqEq<*mut NodeBase>>>::call_float64_modulus);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64Multiply, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64Multiply, HashEqEq<*mut NodeBase>>>::call_float64_multiply);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64Negate, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64Negate, HashEqEq<*mut NodeBase>>>::call_float64_negate);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64Round, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64Round, HashEqEq<*mut NodeBase>>>::call_float64_round);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64RoundToFloat32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64RoundToFloat32, HashEqEq<*mut NodeBase>>>::call_float64_round_to_float32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64SameValue, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64SameValue, HashEqEq<*mut NodeBase>>>::call_float64_same_value);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64SpeculateSafeAdd, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64SpeculateSafeAdd, HashEqEq<*mut NodeBase>>>::call_float64_speculate_safe_add);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64Sqrt, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64Sqrt, HashEqEq<*mut NodeBase>>>::call_float64_sqrt);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64Subtract, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64Subtract, HashEqEq<*mut NodeBase>>>::call_float64_subtract);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64ToBoolean, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64ToBoolean, HashEqEq<*mut NodeBase>>>::call_float64_to_boolean);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64ToSilencedFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64ToSilencedFloat64, HashEqEq<*mut NodeBase>>>::call_float64_to_silenced_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64ToString, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64ToString, HashEqEq<*mut NodeBase>>>::call_float64_to_string);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64ToTagged, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64ToTagged, HashEqEq<*mut NodeBase>>>::call_float64_to_tagged);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Float64ToUint8Clamped, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Float64ToUint8Clamped, HashEqEq<*mut NodeBase>>>::call_float64_to_uint8_clamped);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ForInNext, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ForInNext, HashEqEq<*mut NodeBase>>>::call_for_in_next);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ForInPrepare, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ForInPrepare, HashEqEq<*mut NodeBase>>>::call_for_in_prepare);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut FulfillPromise, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut FulfillPromise, HashEqEq<*mut NodeBase>>>::call_fulfill_promise);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut FunctionEntryStackCheck, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut FunctionEntryStackCheck, HashEqEq<*mut NodeBase>>>::call_function_entry_stack_check);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GapMove, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GapMove, HashEqEq<*mut NodeBase>>>::call_gap_move);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GeneratorRestoreRegister, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GeneratorRestoreRegister, HashEqEq<*mut NodeBase>>>::call_generator_restore_register);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GeneratorStore, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GeneratorStore, HashEqEq<*mut NodeBase>>>::call_generator_store);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericAdd, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericAdd, HashEqEq<*mut NodeBase>>>::call_generic_add);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericBitwiseAnd, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericBitwiseAnd, HashEqEq<*mut NodeBase>>>::call_generic_bitwise_and);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericBitwiseNot, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericBitwiseNot, HashEqEq<*mut NodeBase>>>::call_generic_bitwise_not);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericBitwiseOr, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericBitwiseOr, HashEqEq<*mut NodeBase>>>::call_generic_bitwise_or);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericBitwiseXor, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericBitwiseXor, HashEqEq<*mut NodeBase>>>::call_generic_bitwise_xor);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericDecrement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericDecrement, HashEqEq<*mut NodeBase>>>::call_generic_decrement);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericDivide, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericDivide, HashEqEq<*mut NodeBase>>>::call_generic_divide);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericEqual, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericEqual, HashEqEq<*mut NodeBase>>>::call_generic_equal);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericExponentiate, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericExponentiate, HashEqEq<*mut NodeBase>>>::call_generic_exponentiate);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericGreaterThan, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericGreaterThan, HashEqEq<*mut NodeBase>>>::call_generic_greater_than);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericGreaterThanOrEqual, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericGreaterThanOrEqual, HashEqEq<*mut NodeBase>>>::call_generic_greater_than_or_equal);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericIncrement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericIncrement, HashEqEq<*mut NodeBase>>>::call_generic_increment);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericLessThan, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericLessThan, HashEqEq<*mut NodeBase>>>::call_generic_less_than);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericLessThanOrEqual, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericLessThanOrEqual, HashEqEq<*mut NodeBase>>>::call_generic_less_than_or_equal);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericModulus, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericModulus, HashEqEq<*mut NodeBase>>>::call_generic_modulus);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericMultiply, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericMultiply, HashEqEq<*mut NodeBase>>>::call_generic_multiply);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericNegate, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericNegate, HashEqEq<*mut NodeBase>>>::call_generic_negate);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericShiftLeft, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericShiftLeft, HashEqEq<*mut NodeBase>>>::call_generic_shift_left);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericShiftRight, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericShiftRight, HashEqEq<*mut NodeBase>>>::call_generic_shift_right);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericShiftRightLogical, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericShiftRightLogical, HashEqEq<*mut NodeBase>>>::call_generic_shift_right_logical);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericStrictEqual, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericStrictEqual, HashEqEq<*mut NodeBase>>>::call_generic_strict_equal);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GenericSubtract, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GenericSubtract, HashEqEq<*mut NodeBase>>>::call_generic_subtract);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GetContinuationPreservedEmbedderData, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GetContinuationPreservedEmbedderData, HashEqEq<*mut NodeBase>>>::call_get_continuation_preserved_embedder_data);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GetIterator, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GetIterator, HashEqEq<*mut NodeBase>>>::call_get_iterator);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GetKeyedGeneric, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GetKeyedGeneric, HashEqEq<*mut NodeBase>>>::call_get_keyed_generic);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GetSecondReturnedValue, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GetSecondReturnedValue, HashEqEq<*mut NodeBase>>>::call_get_second_returned_value);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut GetTemplateObject, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut GetTemplateObject, HashEqEq<*mut NodeBase>>>::call_get_template_object);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut HandleNoHeapWritesInterrupt, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut HandleNoHeapWritesInterrupt, HashEqEq<*mut NodeBase>>>::call_handle_no_heap_writes_interrupt);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut HasInPrototypeChain, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut HasInPrototypeChain, HashEqEq<*mut NodeBase>>>::call_has_in_prototype_chain);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut HeapConstant, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut HeapConstant, HashEqEq<*mut NodeBase>>>::call_heap_constant);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut HoleyFloat64Constant, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut HoleyFloat64Constant, HashEqEq<*mut NodeBase>>>::call_holey_float64_constant);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut HoleyFloat64IsUndefinedOrHole, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut HoleyFloat64IsUndefinedOrHole, HashEqEq<*mut NodeBase>>>::call_holey_float64_is_undefined_or_hole);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut HoleyFloat64ToTagged, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut HoleyFloat64ToTagged, HashEqEq<*mut NodeBase>>>::call_holey_float64_to_tagged);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Identity, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Identity, HashEqEq<*mut NodeBase>>>::call_identity);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut InitialValue, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut InitialValue, HashEqEq<*mut NodeBase>>>::call_initial_value);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut InlinedAllocation, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut InlinedAllocation, HashEqEq<*mut NodeBase>>>::call_inlined_allocation);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32AbsWithOverflow, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32AbsWithOverflow, HashEqEq<*mut NodeBase>>>::call_int32_abs_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32Add, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32Add, HashEqEq<*mut NodeBase>>>::call_int32_add);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32AddWithOverflow, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32AddWithOverflow, HashEqEq<*mut NodeBase>>>::call_int32_add_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32BitwiseAnd, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32BitwiseAnd, HashEqEq<*mut NodeBase>>>::call_int32_bitwise_and);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32BitwiseNot, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32BitwiseNot, HashEqEq<*mut NodeBase>>>::call_int32_bitwise_not);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32BitwiseOr, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32BitwiseOr, HashEqEq<*mut NodeBase>>>::call_int32_bitwise_or);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32BitwiseXor, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32BitwiseXor, HashEqEq<*mut NodeBase>>>::call_int32_bitwise_xor);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32Compare, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32Compare, HashEqEq<*mut NodeBase>>>::call_int32_compare);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32Constant, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32Constant, HashEqEq<*mut NodeBase>>>::call_int32_constant);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32CountLeadingZeros, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32CountLeadingZeros, HashEqEq<*mut NodeBase>>>::call_int32_count_leading_zeros);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32Decrement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32Decrement, HashEqEq<*mut NodeBase>>>::call_int32_decrement);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32DecrementWithOverflow, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32DecrementWithOverflow, HashEqEq<*mut NodeBase>>>::call_int32_decrement_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32Divide, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32Divide, HashEqEq<*mut NodeBase>>>::call_int32_divide);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32DivideWithOverflow, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32DivideWithOverflow, HashEqEq<*mut NodeBase>>>::call_int32_divide_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32Increment, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32Increment, HashEqEq<*mut NodeBase>>>::call_int32_increment);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32IncrementWithOverflow, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32IncrementWithOverflow, HashEqEq<*mut NodeBase>>>::call_int32_increment_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32ModulusWithOverflow, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32ModulusWithOverflow, HashEqEq<*mut NodeBase>>>::call_int32_modulus_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32Multiply, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32Multiply, HashEqEq<*mut NodeBase>>>::call_int32_multiply);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32MultiplyOverflownBits, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32MultiplyOverflownBits, HashEqEq<*mut NodeBase>>>::call_int32_multiply_overflown_bits);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32MultiplyWithOverflow, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32MultiplyWithOverflow, HashEqEq<*mut NodeBase>>>::call_int32_multiply_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32NegateWithOverflow, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32NegateWithOverflow, HashEqEq<*mut NodeBase>>>::call_int32_negate_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32ShiftLeft, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32ShiftLeft, HashEqEq<*mut NodeBase>>>::call_int32_shift_left);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32ShiftRight, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32ShiftRight, HashEqEq<*mut NodeBase>>>::call_int32_shift_right);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32ShiftRightLogical, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32ShiftRightLogical, HashEqEq<*mut NodeBase>>>::call_int32_shift_right_logical);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32Subtract, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32Subtract, HashEqEq<*mut NodeBase>>>::call_int32_subtract);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32SubtractWithOverflow, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32SubtractWithOverflow, HashEqEq<*mut NodeBase>>>::call_int32_subtract_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32ToBoolean, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32ToBoolean, HashEqEq<*mut NodeBase>>>::call_int32_to_boolean);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32ToNumber, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32ToNumber, HashEqEq<*mut NodeBase>>>::call_int32_to_number);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32ToString, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32ToString, HashEqEq<*mut NodeBase>>>::call_int32_to_string);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Int32ToUint8Clamped, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Int32ToUint8Clamped, HashEqEq<*mut NodeBase>>>::call_int32_to_uint8_clamped);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut IntPtrConstant, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut IntPtrConstant, HashEqEq<*mut NodeBase>>>::call_int_ptr_constant);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut IntPtrToBoolean, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut IntPtrToBoolean, HashEqEq<*mut NodeBase>>>::call_int_ptr_to_boolean);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut IntPtrToNumber, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut IntPtrToNumber, HashEqEq<*mut NodeBase>>>::call_int_ptr_to_number);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Jump, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Jump, HashEqEq<*mut NodeBase>>>::call_jump);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut JumpLoop, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut JumpLoop, HashEqEq<*mut NodeBase>>>::call_jump_loop);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadContextSlot, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadContextSlot, HashEqEq<*mut NodeBase>>>::call_load_context_slot);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadContextSlotNoCells, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadContextSlotNoCells, HashEqEq<*mut NodeBase>>>::call_load_context_slot_no_cells);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadDataViewByteLength, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadDataViewByteLength, HashEqEq<*mut NodeBase>>>::call_load_data_view_byte_length);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadDataViewDataPointer, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadDataViewDataPointer, HashEqEq<*mut NodeBase>>>::call_load_data_view_data_pointer);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadDictionaryField, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadDictionaryField, HashEqEq<*mut NodeBase>>>::call_load_dictionary_field);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadDoubleConstantTypedArrayElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadDoubleConstantTypedArrayElement, HashEqEq<*mut NodeBase>>>::call_load_double_constant_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadDoubleDataViewElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadDoubleDataViewElement, HashEqEq<*mut NodeBase>>>::call_load_double_data_view_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadDoubleTypedArrayElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadDoubleTypedArrayElement, HashEqEq<*mut NodeBase>>>::call_load_double_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadEnumCacheLength, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadEnumCacheLength, HashEqEq<*mut NodeBase>>>::call_load_enum_cache_length);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadFixedArrayElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadFixedArrayElement, HashEqEq<*mut NodeBase>>>::call_load_fixed_array_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadFixedDoubleArrayElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadFixedDoubleArrayElement, HashEqEq<*mut NodeBase>>>::call_load_fixed_double_array_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadFloat64, HashEqEq<*mut NodeBase>>>::call_load_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadGlobal, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadGlobal, HashEqEq<*mut NodeBase>>>::call_load_global);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadHoleyFixedDoubleArrayElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadHoleyFixedDoubleArrayElement, HashEqEq<*mut NodeBase>>>::call_load_holey_fixed_double_array_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadInt32, HashEqEq<*mut NodeBase>>>::call_load_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadInt32DataViewElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadInt32DataViewElement, HashEqEq<*mut NodeBase>>>::call_load_int32_data_view_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadNamedFromSuperGeneric, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadNamedFromSuperGeneric, HashEqEq<*mut NodeBase>>>::call_load_named_from_super_generic);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadNamedGeneric, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadNamedGeneric, HashEqEq<*mut NodeBase>>>::call_load_named_generic);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadSignedIntConstantTypedArrayElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadSignedIntConstantTypedArrayElement, HashEqEq<*mut NodeBase>>>::call_load_signed_int_constant_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadSignedIntTypedArrayElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadSignedIntTypedArrayElement, HashEqEq<*mut NodeBase>>>::call_load_signed_int_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadTaggedField, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadTaggedField, HashEqEq<*mut NodeBase>>>::call_load_tagged_field);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadTaggedFieldByFieldIndex, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadTaggedFieldByFieldIndex, HashEqEq<*mut NodeBase>>>::call_load_tagged_field_by_field_index);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadTypedArrayLength, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadTypedArrayLength, HashEqEq<*mut NodeBase>>>::call_load_typed_array_length);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadUint32DataViewElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadUint32DataViewElement, HashEqEq<*mut NodeBase>>>::call_load_uint32_data_view_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadUnsignedIntConstantTypedArrayElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadUnsignedIntConstantTypedArrayElement, HashEqEq<*mut NodeBase>>>::call_load_unsigned_int_constant_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LoadUnsignedIntTypedArrayElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LoadUnsignedIntTypedArrayElement, HashEqEq<*mut NodeBase>>>::call_load_unsigned_int_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut LogicalNot, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut LogicalNot, HashEqEq<*mut NodeBase>>>::call_logical_not);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut MajorGCForCompilerTesting, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut MajorGCForCompilerTesting, HashEqEq<*mut NodeBase>>>::call_major_gc_for_compiler_testing);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut MapPrototypeGet, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut MapPrototypeGet, HashEqEq<*mut NodeBase>>>::call_map_prototype_get);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut MapPrototypeGetInt32Key, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut MapPrototypeGetInt32Key, HashEqEq<*mut NodeBase>>>::call_map_prototype_get_int32_key);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut MaybeGrowFastElements, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut MaybeGrowFastElements, HashEqEq<*mut NodeBase>>>::call_maybe_grow_fast_elements);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut MigrateMapIfNeeded, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut MigrateMapIfNeeded, HashEqEq<*mut NodeBase>>>::call_migrate_map_if_needed);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut NewConsString, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut NewConsString, HashEqEq<*mut NodeBase>>>::call_new_cons_string);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut NumberToString, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut NumberToString, HashEqEq<*mut NodeBase>>>::call_number_to_string);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<ObjectField, equal_to<ObjectField>> as CallWith2Args<ObjectField, *const ObjectField, Key, bool, ObjectField, *const ObjectField, *mut Key, (), ()>: call(this: *const Self, lhs: ObjectField, p2: *const ObjectField, p3: *mut Key) -> bool = <EqualElement<ObjectField, equal_to<ObjectField>>>::call);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ObjectIsArray, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ObjectIsArray, HashEqEq<*mut NodeBase>>>::call_object_is_array);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Phi, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Phi, HashEqEq<*mut NodeBase>>>::call_phi);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ProcessWasmArgument, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ProcessWasmArgument, HashEqEq<*mut NodeBase>>>::call_process_wasm_argument);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ReduceInterruptBudgetForLoop, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ReduceInterruptBudgetForLoop, HashEqEq<*mut NodeBase>>>::call_reduce_interrupt_budget_for_loop);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ReduceInterruptBudgetForReturn, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ReduceInterruptBudgetForReturn, HashEqEq<*mut NodeBase>>>::call_reduce_interrupt_budget_for_return);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut RegisterInput, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut RegisterInput, HashEqEq<*mut NodeBase>>>::call_register_input);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut RestLength, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut RestLength, HashEqEq<*mut NodeBase>>>::call_rest_length);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Retain, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Retain, HashEqEq<*mut NodeBase>>>::call_retain);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Return, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Return, HashEqEq<*mut NodeBase>>>::call_return);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ReturnedValue, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ReturnedValue, HashEqEq<*mut NodeBase>>>::call_returned_value);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut RootConstant, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut RootConstant, HashEqEq<*mut NodeBase>>>::call_root_constant);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut SetContinuationPreservedEmbedderData, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut SetContinuationPreservedEmbedderData, HashEqEq<*mut NodeBase>>>::call_set_continuation_preserved_embedder_data);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut SetKeyedGeneric, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut SetKeyedGeneric, HashEqEq<*mut NodeBase>>>::call_set_keyed_generic);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut SetNamedGeneric, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut SetNamedGeneric, HashEqEq<*mut NodeBase>>>::call_set_named_generic);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut SetPendingMessage, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut SetPendingMessage, HashEqEq<*mut NodeBase>>>::call_set_pending_message);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut SetPrototypeHas, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut SetPrototypeHas, HashEqEq<*mut NodeBase>>>::call_set_prototype_has);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut SmiConstant, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut SmiConstant, HashEqEq<*mut NodeBase>>>::call_smi_constant);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut SmiToString, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut SmiToString, HashEqEq<*mut NodeBase>>>::call_smi_to_string);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreContextSlotWithWriteBarrier, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreContextSlotWithWriteBarrier, HashEqEq<*mut NodeBase>>>::call_store_context_slot_with_write_barrier);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreDoubleConstantTypedArrayElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreDoubleConstantTypedArrayElement, HashEqEq<*mut NodeBase>>>::call_store_double_constant_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreDoubleDataViewElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreDoubleDataViewElement, HashEqEq<*mut NodeBase>>>::call_store_double_data_view_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreDoubleTypedArrayElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreDoubleTypedArrayElement, HashEqEq<*mut NodeBase>>>::call_store_double_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreFixedArrayElementNoWriteBarrier, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreFixedArrayElementNoWriteBarrier, HashEqEq<*mut NodeBase>>>::call_store_fixed_array_element_no_write_barrier);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreFixedArrayElementWithWriteBarrier, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreFixedArrayElementWithWriteBarrier, HashEqEq<*mut NodeBase>>>::call_store_fixed_array_element_with_write_barrier);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreFixedDoubleArrayElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreFixedDoubleArrayElement, HashEqEq<*mut NodeBase>>>::call_store_fixed_double_array_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreFixedDoubleArrayHole, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreFixedDoubleArrayHole, HashEqEq<*mut NodeBase>>>::call_store_fixed_double_array_hole);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreFixedHoleyDoubleArrayElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreFixedHoleyDoubleArrayElement, HashEqEq<*mut NodeBase>>>::call_store_fixed_holey_double_array_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreFloat64, HashEqEq<*mut NodeBase>>>::call_store_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreFloat64ContextCell, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreFloat64ContextCell, HashEqEq<*mut NodeBase>>>::call_store_float64_context_cell);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreGlobal, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreGlobal, HashEqEq<*mut NodeBase>>>::call_store_global);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreInArrayLiteralGeneric, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreInArrayLiteralGeneric, HashEqEq<*mut NodeBase>>>::call_store_in_array_literal_generic);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreInt32, HashEqEq<*mut NodeBase>>>::call_store_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreInt32ContextCell, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreInt32ContextCell, HashEqEq<*mut NodeBase>>>::call_store_int32_context_cell);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreInt32DataViewElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreInt32DataViewElement, HashEqEq<*mut NodeBase>>>::call_store_int32_data_view_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreIntConstantTypedArrayElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreIntConstantTypedArrayElement, HashEqEq<*mut NodeBase>>>::call_store_int_constant_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreIntTypedArrayElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreIntTypedArrayElement, HashEqEq<*mut NodeBase>>>::call_store_int_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreMap, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreMap, HashEqEq<*mut NodeBase>>>::call_store_map);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreSmiContextCell, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreSmiContextCell, HashEqEq<*mut NodeBase>>>::call_store_smi_context_cell);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreTaggedFieldNoWriteBarrier, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreTaggedFieldNoWriteBarrier, HashEqEq<*mut NodeBase>>>::call_store_tagged_field_no_write_barrier);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreTaggedFieldWithWriteBarrier, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreTaggedFieldWithWriteBarrier, HashEqEq<*mut NodeBase>>>::call_store_tagged_field_with_write_barrier);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StoreTrustedPointerFieldWithWriteBarrier, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StoreTrustedPointerFieldWithWriteBarrier, HashEqEq<*mut NodeBase>>>::call_store_trusted_pointer_field_with_write_barrier);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StringAt, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StringAt, HashEqEq<*mut NodeBase>>>::call_string_at);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StringConcat, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StringConcat, HashEqEq<*mut NodeBase>>>::call_string_concat);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StringEqual, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StringEqual, HashEqEq<*mut NodeBase>>>::call_string_equal);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StringIndexOf, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StringIndexOf, HashEqEq<*mut NodeBase>>>::call_string_index_of);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StringLength, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StringLength, HashEqEq<*mut NodeBase>>>::call_string_length);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StringLocaleCompareIntl, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StringLocaleCompareIntl, HashEqEq<*mut NodeBase>>>::call_string_locale_compare_intl);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StringSlice, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StringSlice, HashEqEq<*mut NodeBase>>>::call_string_slice);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut StringSubstring, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut StringSubstring, HashEqEq<*mut NodeBase>>>::call_string_substring);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Switch, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Switch, HashEqEq<*mut NodeBase>>>::call_switch);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TaggedCountLeadingZeros, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TaggedCountLeadingZeros, HashEqEq<*mut NodeBase>>>::call_tagged_count_leading_zeros);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TaggedEqual, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TaggedEqual, HashEqEq<*mut NodeBase>>>::call_tagged_equal);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TaggedIndexConstant, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TaggedIndexConstant, HashEqEq<*mut NodeBase>>>::call_tagged_index_constant);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TaggedNotEqual, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TaggedNotEqual, HashEqEq<*mut NodeBase>>>::call_tagged_not_equal);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TestInstanceOf, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TestInstanceOf, HashEqEq<*mut NodeBase>>>::call_test_instance_of);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TestTypeOf, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TestTypeOf, HashEqEq<*mut NodeBase>>>::call_test_type_of);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TestUndetectable, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TestUndetectable, HashEqEq<*mut NodeBase>>>::call_test_undetectable);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Throw, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Throw, HashEqEq<*mut NodeBase>>>::call_throw);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ThrowIfNotCallable, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ThrowIfNotCallable, HashEqEq<*mut NodeBase>>>::call_throw_if_not_callable);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ThrowIfNotSuperConstructor, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ThrowIfNotSuperConstructor, HashEqEq<*mut NodeBase>>>::call_throw_if_not_super_constructor);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ThrowReferenceErrorIfTdzHole, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ThrowReferenceErrorIfTdzHole, HashEqEq<*mut NodeBase>>>::call_throw_reference_error_if_tdz_hole);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ThrowSuperAlreadyCalledIfNotTdzHole, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ThrowSuperAlreadyCalledIfNotTdzHole, HashEqEq<*mut NodeBase>>>::call_throw_super_already_called_if_not_tdz_hole);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ThrowSuperNotCalledIfTdzHole, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ThrowSuperNotCalledIfTdzHole, HashEqEq<*mut NodeBase>>>::call_throw_super_not_called_if_tdz_hole);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ToBoolean, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ToBoolean, HashEqEq<*mut NodeBase>>>::call_to_boolean);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ToBooleanLogicalNot, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ToBooleanLogicalNot, HashEqEq<*mut NodeBase>>>::call_to_boolean_logical_not);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ToName, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ToName, HashEqEq<*mut NodeBase>>>::call_to_name);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ToNumberOrNumeric, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ToNumberOrNumeric, HashEqEq<*mut NodeBase>>>::call_to_number_or_numeric);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ToObject, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ToObject, HashEqEq<*mut NodeBase>>>::call_to_object);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut ToString, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut ToString, HashEqEq<*mut NodeBase>>>::call_to_string);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TransitionAndStoreArrayElement, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TransitionAndStoreArrayElement, HashEqEq<*mut NodeBase>>>::call_transition_and_store_array_element);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TransitionElementsKind, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TransitionElementsKind, HashEqEq<*mut NodeBase>>>::call_transition_elements_kind);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TransitionElementsKindOrCheckMap, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TransitionElementsKindOrCheckMap, HashEqEq<*mut NodeBase>>>::call_transition_elements_kind_or_check_map);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Trap, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Trap, HashEqEq<*mut NodeBase>>>::call_trap);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TruncateCheckedNumberAsSafeIntToInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TruncateCheckedNumberAsSafeIntToInt32, HashEqEq<*mut NodeBase>>>::call_truncate_checked_number_as_safe_int_to_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TruncateCheckedNumberOrOddballToInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TruncateCheckedNumberOrOddballToInt32, HashEqEq<*mut NodeBase>>>::call_truncate_checked_number_or_oddball_to_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TruncateFloat64AsSafeIntToInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TruncateFloat64AsSafeIntToInt32, HashEqEq<*mut NodeBase>>>::call_truncate_float64_as_safe_int_to_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TruncateFloat64ToInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TruncateFloat64ToInt32, HashEqEq<*mut NodeBase>>>::call_truncate_float64_to_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TruncateHoleyFloat64AsSafeIntToInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TruncateHoleyFloat64AsSafeIntToInt32, HashEqEq<*mut NodeBase>>>::call_truncate_holey_float64_as_safe_int_to_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TruncateHoleyFloat64ToInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TruncateHoleyFloat64ToInt32, HashEqEq<*mut NodeBase>>>::call_truncate_holey_float64_to_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TruncateUint32ToInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TruncateUint32ToInt32, HashEqEq<*mut NodeBase>>>::call_truncate_uint32_to_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TruncateUnsafeNumberAsSafeIntToInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TruncateUnsafeNumberAsSafeIntToInt32, HashEqEq<*mut NodeBase>>>::call_truncate_unsafe_number_as_safe_int_to_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TruncateUnsafeNumberOrOddballToInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TruncateUnsafeNumberOrOddballToInt32, HashEqEq<*mut NodeBase>>>::call_truncate_unsafe_number_or_oddball_to_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TrustedConstant, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TrustedConstant, HashEqEq<*mut NodeBase>>>::call_trusted_constant);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut TurbofanStaticAssert, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut TurbofanStaticAssert, HashEqEq<*mut NodeBase>>>::call_turbofan_static_assert);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Uint32Constant, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Uint32Constant, HashEqEq<*mut NodeBase>>>::call_uint32_constant);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Uint32ToNumber, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Uint32ToNumber, HashEqEq<*mut NodeBase>>>::call_uint32_to_number);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut Uint32ToUint8Clamped, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut Uint32ToUint8Clamped, HashEqEq<*mut NodeBase>>>::call_uint32_to_uint8_clamped);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut UnsafeFloat64ToHoleyFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut UnsafeFloat64ToHoleyFloat64, HashEqEq<*mut NodeBase>>>::call_unsafe_float64_to_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut UnsafeFloat64ToInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut UnsafeFloat64ToInt32, HashEqEq<*mut NodeBase>>>::call_unsafe_float64_to_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut UnsafeHoleyFloat64ToFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut UnsafeHoleyFloat64ToFloat64, HashEqEq<*mut NodeBase>>>::call_unsafe_holey_float64_to_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut UnsafeHoleyFloat64ToInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut UnsafeHoleyFloat64ToInt32, HashEqEq<*mut NodeBase>>>::call_unsafe_holey_float64_to_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut UnsafeInt32ToUint32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut UnsafeInt32ToUint32, HashEqEq<*mut NodeBase>>>::call_unsafe_int32_to_uint32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut UnsafeNumberOrOddballToFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut UnsafeNumberOrOddballToFloat64, HashEqEq<*mut NodeBase>>>::call_unsafe_number_or_oddball_to_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut UnsafeNumberOrOddballToHoleyFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut UnsafeNumberOrOddballToHoleyFloat64, HashEqEq<*mut NodeBase>>>::call_unsafe_number_or_oddball_to_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut UnsafeNumberToFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut UnsafeNumberToFloat64, HashEqEq<*mut NodeBase>>>::call_unsafe_number_to_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut UnsafeSmiTagFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut UnsafeSmiTagFloat64, HashEqEq<*mut NodeBase>>>::call_unsafe_smi_tag_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut UnsafeSmiTagHoleyFloat64, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut UnsafeSmiTagHoleyFloat64, HashEqEq<*mut NodeBase>>>::call_unsafe_smi_tag_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut UnsafeSmiTagInt32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut UnsafeSmiTagInt32, HashEqEq<*mut NodeBase>>>::call_unsafe_smi_tag_int32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut UnsafeSmiTagIntPtr, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut UnsafeSmiTagIntPtr, HashEqEq<*mut NodeBase>>>::call_unsafe_smi_tag_int_ptr);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut UnsafeSmiTagUint32, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut UnsafeSmiTagUint32, HashEqEq<*mut NodeBase>>>::call_unsafe_smi_tag_uint32);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut UnsafeSmiUntag, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut UnsafeSmiUntag, HashEqEq<*mut NodeBase>>>::call_unsafe_smi_untag);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut UnwrapStringWrapper, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut UnwrapStringWrapper, HashEqEq<*mut NodeBase>>>::call_unwrap_string_wrapper);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut UpdateJSArrayLength, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut UpdateJSArrayLength, HashEqEq<*mut NodeBase>>>::call_update_js_array_length);
#[cfg(feature = "v8")]
rt::forward!(EqualElement<*mut WeakMapPrototypeGet, HashEqEq<*mut NodeBase>> as CallWith2Args<*mut NodeBase, *const *mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>, bool, *mut NodeBase, *const *mut NodeBase, *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>, (), ()>: call(this: *const Self, lhs: *mut NodeBase, p2: *const *mut NodeBase, p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> bool = <EqualElement<*mut WeakMapPrototypeGet, HashEqEq<*mut NodeBase>>>::call_weak_map_prototype_get);
#[cfg(feature = "torque_base")]
rt::forward!(EqualElement<Item, equal_to<Item>, *const Item> as CallWithArgs<*const Item, Item, bool, *mut Item, (), (), (), ()>: call(this: *const Self, lhs: *const Item, p2: *mut Item) -> bool = EqualElement::<Item, equal_to<Item>, *const Item>::call);

#[cfg(feature = "libv8.so")]
#[path = "../../../../../embed/third_party/abseil_cpp/absl/container/internal/container_memory.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
