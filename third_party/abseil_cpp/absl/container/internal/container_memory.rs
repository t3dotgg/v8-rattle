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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::commands::minimize_command;
use crate::experimental::redline::fast::scope;
use crate::lib::{memory, utility};
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::function_ref::FunctionRef_4;
use crate::lib::functional::equal_to;
use crate::lib::memory::{ConstructAt, allocator, allocator_traits};
use crate::lib::new::launder;
use crate::lib::optional::optional_2;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{TupleStringViewMove, tuple, tuple_2, tuple_5};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{PairStringBasicStringConstFn, PairU32ConstU8, pair, piecewise_construct_t};
use crate::lib::vector::{VectorI32Allocator, VectorU16Allocator, VectorWasmType, vector};
use crate::src::base::small_vector;
use crate::src::base::hashing::hash;
use crate::src::base::small_vector::SmallVector;
use crate::src::common::code_memory_access::{Allocate, New};
use crate::src::common::globals::{AbslHashValue, WasmCodePointer};
use crate::src::handles::handles::Handle;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::Element;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    EqualTo, RawHashSetEmplaceDecomposable, Value, raw_hash_set_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashWithSeed, HashWithSeed_2, MixingHashState};
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::container_memory;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{Identifier, Node};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{Binding, Scope};
#[cfg(feature = "redline")]
use crate::lib::memory::AllocatorScopeStringView;
#[cfg(feature = "redline")]
use crate::lib::utility::PairStringViewBasicStringViewConstBinding;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetStringView;
#[cfg(feature = "torque_base")]
use crate::lib::functional::EqualToUsize;
#[cfg(feature = "torque_base")]
use crate::lib::set::SetItem;
#[cfg(feature = "torque_base")]
use crate::src::base::hashing::HashUsizeSymbol;
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::{Item, Symbol};
#[cfg(feature = "unittests")]
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::lib::functional::EqualToString;
#[cfg(feature = "unittests")]
use crate::lib::memory::UniquePtrMoveOnlyAny;
#[cfg(feature = "unittests")]
use crate::lib::utility::PairStringBasicStringConstMoveOnlyAny;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    decompose_value_dfa_state, decompose_value_i32, decompose_value_i8, decompose_value_prefilter,
    decompose_value_string_view,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::FindOrPrepareInsertSmall_2;
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashString;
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
use crate::lib::functional::EqualToOpIndex;
#[cfg(feature = "v8")]
use crate::lib::memory::{AllocatorMutablePageTypedSlots, UniquePtrTypedSlots};
#[cfg(feature = "v8")]
use crate::lib::optional::OptionalMoveBaseVariablePairZoneVector;
#[cfg(feature = "v8")]
use crate::lib::utility::{PairBlockIndex, PairHeapObjectTaggedConstHeapObject, PairStringBasicStringConstHeapEntry};
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::Instruction;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{MapMaskAndOr, MemoryAddress, OffsetListTraits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::AllocateOp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    MaybeSnapshot, NoKeyData, SnapshotTableKey, SnapshotTableKeyKeyDataOpIndex,
    SnapshotTableKeyMaybeRedundantStoresKeyData, SnapshotTableKeyObjectField, SnapshotTableSnapshot,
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
use crate::src::heap::mutable_page::{HashMutablePage, MutablePage};
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_register;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::GapMoveTargets;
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
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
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
use crate::src::objects::union::UnionCppHeapExternalObject;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface::BlockPhis;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::Eq;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{ZoneVector, ZoneVectorVariable};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashOpIndex;
#[cfg(feature = "v8")]
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;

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
pub unsafe fn is_destruction_trivial() -> integral_constant<bool> { rt::zeroed!(integral_constant<bool>) }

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
pub unsafe fn decompose_pair_pair_ref<F: Copy, T: Copy, U: Copy, V: Copy>(f: *mut F, p: *mut pair<T, U>) -> V
where
    F: Call_2<T, *const T, U, V, T, *const T, *mut U>,
{
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    <F as Call_2<T, *const T, U, V, T, *const T, *mut U>>::call(
        f,
        *pair_const_first::<T, U>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub trait DecomposePair<T, U, V, F, Pair>: Sized {
    unsafe fn decompose_pair(f: Self, p: *mut pair<T, U>) -> V;
}

pub unsafe fn decompose_pair<F: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(f: *mut F, p: *mut pair<T, U>) -> V
where
    F: Call_2<*const T, *const T, U, V, T, W, X>,
{
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    <F as Call_2<*const T, *const T, U, V, T, W, X>>::call(
        f,
        pair_const_first::<T, U>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn decompose_pair_string<T: Copy>(f: EqualElementStringView, p: *mut pair<basic_string<i8>, T>) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    f.call_string::<T>(pair_const_first::<basic_string<i8>, T>(p), &raw const (*p).first, &raw mut (*p).second)
}

pub unsafe fn decompose_pair_pair<F: Copy, T: Copy, U: Copy, V: Copy>(f: *mut F, p: *mut pair<T, U>) -> pair<V, bool>
where
    F: Call_2<*const T, *mut T, U, pair<V, bool>, T, T, U>,
{
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    <F as Call_2<*const T, *mut T, U, pair<V, bool>, T, T, U>>::call(
        f,
        pair_const_first::<T, U>(p),
        &raw mut (*p).first,
        &raw mut (*p).second,
    )
}

impl<T: Copy, U: Copy, V: Copy, F: Copy> DecomposePair<T, U, V, F, *mut pair<T, U>> for *mut F
where
    F: Call_2<T, *const T, U, V, T, *const T, *mut U>,
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, p: *mut pair<T, U>) -> V { decompose_pair_pair_ref::<F, T, U, V>(f, p) }
}

#[cfg(feature = "v8")]
impl
    DecomposePair<
        basic_string<i8>,
        *mut HeapEntry,
        bool,
        EqualElement<*const i8, StringEq>,
        *mut PairStringBasicStringConstHeapEntry,
    > for EqualElement<*const i8, StringEq>
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, p: *mut PairStringBasicStringConstHeapEntry) -> bool { decompose_pair_str(f, p) }
}

#[cfg(feature = "v8")]
impl<T: Copy> DecomposePair<basic_string<i8>, T, bool, EqualElementStringView, *mut pair<basic_string<i8>, T>>
    for EqualElementStringView
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, p: *mut pair<basic_string<i8>, T>) -> bool { decompose_pair_string::<T>(f, p) }
}

#[cfg(feature = "redline")]
impl
    DecomposePair<
        basic_string_view<i8, CharTraitsI8>,
        *mut Binding,
        bool,
        EqualElementStringView,
        *mut PairStringViewBasicStringViewConstBinding,
    > for EqualElementStringView
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, p: *mut PairStringViewBasicStringViewConstBinding) -> bool {
        container_memory::decompose_pair(f, p)
    }
}

#[cfg(feature = "v8")]
impl
    DecomposePair<
        TaggedHeapObject,
        SmallVector<TaggedHeapObject, 1>,
        bool,
        EqualElement<TaggedHeapObject, KeyEqualSafe>,
        *mut PairHeapObjectTaggedConstHeapObject,
    > for EqualElement<TaggedHeapObject, KeyEqualSafe>
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, p: *mut PairHeapObjectTaggedConstHeapObject) -> bool {
        decompose_pair_heap_object(f, p)
    }
}

#[cfg(feature = "v8")]
impl
    DecomposePair<
        *mut MutablePage,
        UniquePtrTypedSlots,
        usize,
        HashElementMutablePage,
        *mut pair<*mut MutablePage, UniquePtrTypedSlots>,
    > for HashElementMutablePage
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, p: *mut pair<*mut MutablePage, UniquePtrTypedSlots>) -> usize {
        decompose_pair_mutable_page(f, p)
    }
}

#[cfg(feature = "v8")]
impl
    DecomposePair<
        TaggedHeapObject,
        SmallVector<TaggedHeapObject, 1>,
        usize,
        HashElementObjectHasher,
        *mut PairHeapObjectTaggedConstHeapObject,
    > for HashElementObjectHasher
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, p: *mut PairHeapObjectTaggedConstHeapObject) -> usize {
        decompose_pair_object_hasher(f, p)
    }
}

impl<T: Copy, U: Copy, V: Copy, F: Copy> DecomposePair<T, U, pair<V, bool>, F, pair<T, U>> for *mut F
where
    F: Call_2<*const T, *mut T, U, pair<V, bool>, T, T, U>,
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, p: *mut pair<T, U>) -> pair<V, bool> { decompose_pair_pair::<F, T, U, V>(f, p) }
}

pub unsafe fn decompose_pair_emplace_decomposable<F: Copy, T: Copy, U: Copy, V: Copy, K: Copy, V_2: Copy>(
    f: *mut F,
    k: *mut T,
    v: *mut U,
) -> pair<V, bool>
where
    F: Call_2<*const T, *mut T, U, pair<V, bool>, T, K, V_2>,
{
    let key = k as *const T;
    <F as Call_2<*const T, *mut T, U, pair<V, bool>, T, K, V_2>>::call(f, key, k, v)
}

pub trait DecomposePair_2<T, U, V, K, V_2>: Sized {
    unsafe fn decompose_pair(f: Self, k: T, v: *mut U) -> pair<V, bool>;
}

pub unsafe fn decompose_pair_emplace_decomposable_ptr<F: Copy, T: Copy, V: Copy, U: Copy>(
    f: *mut F,
    k: *const *mut T,
    v: *mut V,
) -> pair<U, bool>
where
    F: raw_hash_set::Call_2<T, V, U, *mut T, *const *mut T>,
{
    let key = k;
    <F as raw_hash_set::Call_2<T, V, U, *mut T, *const *mut T>>::call(f, key, k, v)
}

impl<T: Copy, U: Copy, V: Copy, K: Copy, V_2: Copy, F: Copy> DecomposePair_2<*mut T, U, V, K, V_2> for *mut F
where
    F: Call_2<*const T, *mut T, U, pair<V, bool>, T, K, V_2>,
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, k: *mut T, v: *mut U) -> pair<V, bool> {
        decompose_pair_emplace_decomposable::<F, T, U, V, K, V_2>(f, k, v)
    }
}

impl<T: Copy, V: Copy, U: Copy, F: Copy> DecomposePair_2<*const *mut T, V, U, *const *mut T, V> for *mut F
where
    F: raw_hash_set::Call_2<T, V, U, *mut T, *const *mut T>,
{
    #[inline(always)]
    unsafe fn decompose_pair(f: Self, k: *const *mut T, v: *mut V) -> pair<U, bool> {
        decompose_pair_emplace_decomposable_ptr::<F, T, V, U>(f, k, v)
    }
}

pub trait DecomposeValue<T, U, F, Arg>: Sized {
    unsafe fn decompose_value(f: Self, arg: T) -> U;
}

/// A helper function for implementing apply() in set policies.
pub unsafe fn decompose_value_ref<F: Copy, T: Copy, U: Copy>(f: *mut F, arg: *mut T) -> U
where
    F: Call_3<T, T, U, *mut T, (), ()>,
{
    let key = arg as *const T;
    <F as Call_3<T, T, U, *mut T, (), ()>>::call(f, *key, arg)
}

pub unsafe fn decompose_value<F: Copy, T: Copy, U: Copy, Arg: Copy, V: Copy, W: Copy, X: Copy>(
    f: *mut F,
    arg: *mut T,
) -> U
where
    F: Call_3<*const T, T, U, Arg, X, W>,
{
    let key = arg as *const T;
    <F as Call_3<*const T, T, U, Arg, X, W>>::call(f, key, arg)
}

#[cfg(feature = "v8")]
pub unsafe fn decompose_value_js_object<T: Copy>(
    f: EqualElement<Tagged<T>, KeyEqualSafe>,
    arg: *mut TaggedUnion<UnionCppHeapExternalObject>,
) -> bool {
    let key = arg as *const TaggedUnion<UnionCppHeapExternalObject>;
    f.call_js_object(*key, arg)
}

pub unsafe fn decompose_value_emplace_decomposable<F: Copy, T: Copy, U: Copy, Arg: Copy>(
    f: *mut F,
    arg: *const T,
) -> pair<U, bool>
where
    F: raw_hash_set::Call<T, U, Arg>,
{
    let key = arg;
    <F as raw_hash_set::Call<T, U, Arg>>::call(f, key, arg)
}

#[cfg(feature = "unittests")]
pub unsafe fn decompose_value_dictionary_entry<T: Copy>(
    f: *mut RawHashSetEmplaceDecomposable<FlatHashSetPolicy<DictionaryEntry<T>>>,
    arg: *const DictionaryEntry<T>,
) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<T>>, DictionaryEntry<T>>, bool>
where
    raw_hash_set::raw_hash_set<FlatHashSetPolicy<DictionaryEntry<T>>>: FindOrPrepareInsertSmall_2<T>
        + EqualTo<*const DictionaryEntry<T>, DictionaryEntry<T>, DictionaryEntry<T>, (), ()>,
    HashElement<Hash<DictionaryEntry<T>>, true, 0>: Call<*const DictionaryEntry<T>, DictionaryEntry<T>>,
    FlatHashSetPolicy<DictionaryEntry<T>>: Value,
    FunctionRef_4: function_ref::New<
            *mut HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
            HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
        >,
    T: ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    let key = arg;
    RawHashSetEmplaceDecomposable::<FlatHashSetPolicy<DictionaryEntry<T>>>::call_3::<*const DictionaryEntry<T>, (), ()>(
        f, key, arg,
    )
}

#[cfg(feature = "unittests")]
impl DecomposeValue<*mut u8, bool, EqualElementI8, *mut u8> for EqualElementI8 {
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: *mut u8) -> bool { decompose_value_i8(f, arg) }
}

impl<T: Copy, U: Copy, F: Copy> DecomposeValue<*mut T, U, F, *mut T> for *mut F
where
    F: Call_3<T, T, U, *mut T, (), ()>,
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: *mut T) -> U { decompose_value_ref::<F, T, U>(f, arg) }
}

#[cfg(feature = "unittests")]
impl DecomposeValue<*mut u32, bool, EqualElementI32U32, *mut u32> for EqualElementI32U32 {
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: *mut u32) -> bool { decompose_value_i32(f, arg) }
}

#[cfg(feature = "unittests")]
impl DecomposeValue<*mut *mut DFAState, bool, EqualElement<*mut DFAState, StateEqual>, *mut *mut DFAState>
    for EqualElement<*mut DFAState, StateEqual>
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: *mut *mut DFAState) -> bool { decompose_value_dfa_state(f, arg) }
}

#[cfg(feature = "unittests")]
impl DecomposeValue<*mut *mut Prefilter, bool, EqualElement<*mut Prefilter, PrefilterEqual>, *mut *mut Prefilter>
    for EqualElement<*mut Prefilter, PrefilterEqual>
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: *mut *mut Prefilter) -> bool { decompose_value_prefilter(f, arg) }
}

#[cfg(feature = "unittests")]
impl DecomposeValue<*mut basic_string<i8>, bool, EqualElementStringView, *mut basic_string<i8>>
    for EqualElementStringView
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: *mut basic_string<i8>) -> bool { decompose_value_string_view(f, arg) }
}

#[cfg(feature = "redline")]
impl
    DecomposeValue<
        *mut basic_string_view<i8, CharTraitsI8>,
        bool,
        EqualElementStringView,
        *mut basic_string_view<i8, CharTraitsI8>,
    > for EqualElementStringView
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: *mut basic_string_view<i8, CharTraitsI8>) -> bool {
        container_memory::decompose_value_string_view(f, arg)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    DecomposeValue<
        *mut TaggedUnion<UnionCppHeapExternalObject>,
        bool,
        EqualElement<Tagged<T>, KeyEqualSafe>,
        *mut TaggedUnion<UnionCppHeapExternalObject>,
    > for EqualElement<Tagged<T>, KeyEqualSafe>
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: *mut TaggedUnion<UnionCppHeapExternalObject>) -> bool {
        decompose_value_js_object::<T>(f, arg)
    }
}

#[cfg(feature = "v8")]
impl DecomposeValue<*mut Tagged<String>, bool, EqualElementStringTagged, *mut Tagged<String>>
    for EqualElementStringTagged
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: *mut Tagged<String>) -> bool { decompose_value_string(f, arg) }
}

#[cfg(feature = "v8")]
impl DecomposeValue<*mut Tagged<String>, usize, HashElementObjectHasher, *mut Tagged<String>>
    for HashElementObjectHasher
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: *mut Tagged<String>) -> usize {
        decompose_value_object_hasher_string(f, arg)
    }
}

#[cfg(feature = "v8")]
impl
    DecomposeValue<
        *mut TaggedUnion<UnionCppHeapExternalObject>,
        usize,
        HashElementObjectHasher,
        *mut TaggedUnion<UnionCppHeapExternalObject>,
    > for HashElementObjectHasher
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: *mut TaggedUnion<UnionCppHeapExternalObject>) -> usize {
        decompose_value_object_hasher_js_object(f, arg)
    }
}

impl<T: Copy, U: Copy, F: Copy, Arg: Copy> DecomposeValue<*const T, pair<U, bool>, F, Arg> for *mut F
where
    F: raw_hash_set::Call<T, U, Arg>,
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: *const T) -> pair<U, bool> {
        decompose_value_emplace_decomposable::<F, T, U, Arg>(f, arg)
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
pub type IsLayoutCompatibleFn =
    IsLayoutCompatible<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleOpIndexSnapshotTableKeyDoublyThreadedList =
    IsLayoutCompatible<i32, DoublyThreadedList<SnapshotTableKeyKeyDataOpIndex, OffsetListTraits>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleGapMoveTargets = IsLayoutCompatible<i32, GapMoveTargets<Register>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleGapMoveTargets_2 = IsLayoutCompatible<i32, GapMoveTargets<XMMRegister>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleStoreObservability =
    IsLayoutCompatible<pair<OpIndex, i32>, SnapshotTableKeyMaybeRedundantStoresKeyData>;

pub type IsLayoutCompatibleFnPair =
    IsLayoutCompatible<basic_string<i8>, pair<Option<unsafe fn()>, Option<unsafe fn()>>>;

#[cfg(feature = "unittests")]
pub type IsLayoutCompatibleMoveOnlyAny = IsLayoutCompatible<basic_string<i8>, UniquePtrMoveOnlyAny>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleHeapEntry = IsLayoutCompatible<basic_string<i8>, *mut HeapEntry>;

#[cfg(feature = "redline")]
pub type IsLayoutCompatibleBinding = IsLayoutCompatible<basic_string_view<i8, CharTraitsI8>, *mut Binding>;

pub type IsLayoutCompatibleU8 = IsLayoutCompatible<u32, SmallVector<u8, 8>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleSnapshotTableSnapshotU32 = IsLayoutCompatible<u32, SnapshotTableSnapshot<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleHeapNumber = IsLayoutCompatible<usize, Handle<HeapNumber>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleHeapObject = IsLayoutCompatible<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleVariable =
    IsLayoutCompatible<BlockIndex, optional_2<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleOpIndexZoneVector = IsLayoutCompatible<OpIndex, ZoneVector<OpIndex>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleBool = IsLayoutCompatible<OpIndex, SnapshotTableKey<bool, NoKeyData>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleMapMaskAndOr = IsLayoutCompatible<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleValueType = IsLayoutCompatible<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleElidedStringPart = IsLayoutCompatible<V<String>, pair<ElidedStringPart, ElidedStringPart>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleMaybeSnapshot =
    IsLayoutCompatible<*mut BasicBlock, MaybeSnapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleRegister = IsLayoutCompatible<*mut DeoptFrame, pair<bytecode_register::Register, i32>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleSnapshotTableSnapshotNodeBase =
    IsLayoutCompatible<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatibleValueNode = IsLayoutCompatible<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>;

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
pub type MapSlotTypeFn =
    map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeOpIndexSnapshotTableKeyDoublyThreadedList =
    map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyKeyDataOpIndex, OffsetListTraits>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeGapMoveTargets = map_slot_type<i32, GapMoveTargets<Register>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeGapMoveTargets_2 = map_slot_type<i32, GapMoveTargets<XMMRegister>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeStoreObservability = map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyMaybeRedundantStoresKeyData>;

pub type MapSlotTypeFnPair = map_slot_type<basic_string<i8>, pair<Option<unsafe fn()>, Option<unsafe fn()>>>;

pub type MapSlotTypeString = map_slot_type<basic_string<i8>, basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type MapSlotTypeMoveOnlyAny = map_slot_type<basic_string<i8>, UniquePtrMoveOnlyAny>;

#[cfg(feature = "v8")]
pub type MapSlotTypeHeapEntry = map_slot_type<basic_string<i8>, *mut HeapEntry>;

#[cfg(feature = "redline")]
pub type MapSlotTypeBinding = map_slot_type<basic_string_view<i8, CharTraitsI8>, *mut Binding>;

pub type MapSlotTypeU8 = map_slot_type<u32, SmallVector<u8, 8>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeSnapshotTableSnapshotU32 = map_slot_type<u32, SnapshotTableSnapshot<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeHeapNumber = map_slot_type<usize, Handle<HeapNumber>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeHeapObject = map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeVariable =
    map_slot_type<BlockIndex, optional_2<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeOpIndexZoneVector = map_slot_type<OpIndex, ZoneVector<OpIndex>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeBool = map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeMapMaskAndOr = map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeValueType = map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeElidedStringPart = map_slot_type<V<String>, pair<ElidedStringPart, ElidedStringPart>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeMaybeSnapshot = map_slot_type<*mut BasicBlock, MaybeSnapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeRegister = map_slot_type<*mut DeoptFrame, pair<bytecode_register::Register, i32>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeSnapshotTableSnapshotNodeBase =
    map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type MapSlotTypeValueNode = map_slot_type<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>;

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
pub type MapSlotPolicyFn =
    map_slot_policy<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyOpIndexSnapshotTableKeyDoublyThreadedList =
    map_slot_policy<i32, DoublyThreadedList<SnapshotTableKeyKeyDataOpIndex, OffsetListTraits>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyGapMoveTargets = map_slot_policy<i32, GapMoveTargets<Register>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyGapMoveTargets_2 = map_slot_policy<i32, GapMoveTargets<XMMRegister>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyStoreObservability =
    map_slot_policy<pair<OpIndex, i32>, SnapshotTableKeyMaybeRedundantStoresKeyData>;

pub type MapSlotPolicyFnPair = map_slot_policy<basic_string<i8>, pair<Option<unsafe fn()>, Option<unsafe fn()>>>;

#[cfg(feature = "unittests")]
pub type MapSlotPolicyMoveOnlyAny = map_slot_policy<basic_string<i8>, UniquePtrMoveOnlyAny>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyHeapEntry = map_slot_policy<basic_string<i8>, *mut HeapEntry>;

#[cfg(feature = "redline")]
pub type MapSlotPolicyBinding = map_slot_policy<basic_string_view<i8, CharTraitsI8>, *mut Binding>;

pub type MapSlotPolicyU8 = map_slot_policy<u32, SmallVector<u8, 8>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicySnapshotTableSnapshotU32 = map_slot_policy<u32, SnapshotTableSnapshot<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyHeapNumber = map_slot_policy<usize, Handle<HeapNumber>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyHeapObject = map_slot_policy<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyVariable =
    map_slot_policy<BlockIndex, optional_2<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyOpIndexZoneVector = map_slot_policy<OpIndex, ZoneVector<OpIndex>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyBool = map_slot_policy<OpIndex, SnapshotTableKey<bool, NoKeyData>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyMapMaskAndOr = map_slot_policy<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyValueType = map_slot_policy<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyElidedStringPart = map_slot_policy<V<String>, pair<ElidedStringPart, ElidedStringPart>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyMaybeSnapshot = map_slot_policy<*mut BasicBlock, MaybeSnapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyRegister = map_slot_policy<*mut DeoptFrame, pair<bytecode_register::Register, i32>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicySnapshotTableSnapshotNodeBase =
    map_slot_policy<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type MapSlotPolicyValueNode = map_slot_policy<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>;

impl<K: Copy, V: Copy> map_slot_policy<K, V> {
    #[inline]
    pub unsafe fn emplace(slot: *mut map_slot_type<K, V>) {
        // The construction of union doesn't do anything at runtime but it allows us
        // to access its members without violating aliasing rules.
        rt::new_at(slot, map_slot_type::<K, V>::new());
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_map_slot_type_ptr_pair_allocator_move<T: Copy>(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *const T,
        args_4: *mut V,
    ) where
        *mut pair<K, V>: ConstructAt<T, V, *const T, V> + ConstructAt<T, V, *const T, V>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::construct::<allocator<pair<K, V>>, pair<K, V>, T, V, *const T, V>(
                *alloc_,
                (*slot).mutable_value(),
                *args,
                *args_4,
            );
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct::<allocator<pair<K, V>>, pair<K, V>, T, V, *const T, V>(
                *alloc_,
                &raw mut (*slot).value,
                *args,
                *args_4,
            );
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_map_slot_type_ptr_pair_allocator<T: Copy, Args0: Copy, Args1: Copy>(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *mut K,
        args_4: *mut T,
    ) where
        *mut pair<K, V>: ConstructAt<K, T, Args0, Args1> + ConstructAt<K, T, Args0, Args1>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::construct::<allocator<pair<K, V>>, pair<K, V>, K, T, Args0, Args1>(
                *alloc_,
                (*slot).mutable_value(),
                *args,
                *args_4,
            );
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct::<allocator<pair<K, V>>, pair<K, V>, K, T, Args0, Args1>(
                *alloc_,
                &raw mut (*slot).value,
                *args,
                *args_4,
            );
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_map_slot_type_ptr_pair_zone_allocator<T: Copy, Args0: Copy, Args1: Copy>(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *mut T,
        args_4: *mut V,
    ) where
        *mut pair<K, V>: ConstructAt<T, V, Args0, Args1> + ConstructAt<T, V, Args0, Args1>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct::<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
                T,
                V,
                Args0,
                Args1,
            >(alloc_, (*slot).mutable_value(), *args, *args_4);
        } else {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct::<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
                T,
                V,
                Args0,
                Args1,
            >(alloc_, &raw mut (*slot).value, *args, *args_4);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_pair_zone_allocator_ptr<T: Copy>(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<T>,
        args_5: *mut tuple_5,
    ) where
        allocator_traits<ZoneAllocator<pair<K, V>>>: memory::Construct_2<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
                piecewise_construct_t,
                tuple<T>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<T>,
                tuple_5,
            > + memory::Construct_2<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
                piecewise_construct_t,
                tuple<T>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<T>,
                tuple_5,
            >,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            <allocator_traits<ZoneAllocator<pair<K, V>>> as memory::Construct_2<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
                piecewise_construct_t,
                tuple<T>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<T>,
                tuple_5,
            >>::construct(alloc_, (*slot).mutable_value(), *args, *args_4, *args_5);
        } else {
            <allocator_traits<ZoneAllocator<pair<K, V>>> as memory::Construct_2<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
                piecewise_construct_t,
                tuple<T>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<T>,
                tuple_5,
            >>::construct(alloc_, &raw mut (*slot).value, *args, *args_4, *args_5);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_pair_allocator_ptr(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<*const K>,
        args_5: *mut tuple_5,
    ) where
        V: scope::New,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::construct_ref_8::<
                allocator<pair<K, V>>,
                pair<K, V>,
                piecewise_construct_t,
                tuple<*const K>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*const K>,
                tuple_5,
            >(*alloc_, (*slot).mutable_value(), *args, *args_4, *args_5);
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_ref_8::<
                allocator<pair<K, V>>,
                pair<K, V>,
                piecewise_construct_t,
                tuple<*const K>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*const K>,
                tuple_5,
            >(*alloc_, &raw mut (*slot).value, *args, *args_4, *args_5);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_map_slot_type_ptr_pair_zone_allocator_move<Args1: Copy, Args0: Copy>(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *mut K,
        args_4: *mut Args1,
    ) where
        allocator_traits<ZoneAllocator<pair<K, V>>>: memory::Construct<*mut ZoneAllocator<pair<K, V>>, pair<K, V>, K, *mut Args1, Args0, Args1>
            + memory::Construct<*mut ZoneAllocator<pair<K, V>>, pair<K, V>, K, *mut Args1, Args0, Args1>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            <allocator_traits<ZoneAllocator<pair<K, V>>> as memory::Construct<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
                K,
                *mut Args1,
                Args0,
                Args1,
            >>::construct(alloc_, (*slot).mutable_value(), *args, args_4);
        } else {
            <allocator_traits<ZoneAllocator<pair<K, V>>> as memory::Construct<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
                K,
                *mut Args1,
                Args0,
                Args1,
            >>::construct(alloc_, &raw mut (*slot).value, *args, args_4);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_map_slot_type_ptr_pair_allocator_move_2<T: Copy>(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *const T,
        args_4: *mut V,
    ) where
        allocator_traits<allocator<pair<K, V>>>: memory::Construct<allocator<pair<K, V>>, pair<K, V>, T, *mut V, *const T, V>
            + memory::Construct<allocator<pair<K, V>>, pair<K, V>, T, *mut V, *const T, V>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            <allocator_traits<allocator<pair<K, V>>> as memory::Construct<
                allocator<pair<K, V>>,
                pair<K, V>,
                T,
                *mut V,
                *const T,
                V,
            >>::construct(*alloc_, (*slot).mutable_value(), *args, args_4);
        } else {
            <allocator_traits<allocator<pair<K, V>>> as memory::Construct<
                allocator<pair<K, V>>,
                pair<K, V>,
                T,
                *mut V,
                *const T,
                V,
            >>::construct(*alloc_, &raw mut (*slot).value, *args, args_4);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy<const N: u32>(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
    ) -> integral_constant<bool>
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
    pub unsafe fn transfer_pair_allocator_ptr(
        alloc_: *mut allocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> integral_constant<bool> {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: integral_constant<bool> = rt::zeroed!(integral_constant<bool>);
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
    pub unsafe fn transfer_zone_allocator_ptr<T: Copy, const N: bool>(
        alloc_: *mut ZoneAllocator<T>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> integral_constant<bool> {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: integral_constant<bool> = rt::zeroed!(integral_constant<bool>);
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
    pub unsafe fn transfer_allocator_ptr<T: Copy>(
        alloc_: *mut allocator<T>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> integral_constant<bool>
    where
        pair<K, V>: modules_fuzztest::New<*mut pair<K, V>, false, (), (), (), false>
            + modules_fuzztest::New<*mut pair<K, V>, false, (), (), (), false>,
        Self: flat_hash_map::Destroy<allocator<T>, map_slot_type<K, V>>,
    {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: integral_constant<bool> = rt::zeroed!(integral_constant<bool>);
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
            allocator_traits::<allocator<T>>::construct_allocator_ref_6::<pair<K, V>, *mut pair<K, V>, false>(
                *alloc_,
                (*new_slot).mutable_value(),
                (*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator<T>>::construct_allocator_ref_6::<pair<K, V>, *mut pair<K, V>, false>(
                *alloc_,
                &raw mut (*new_slot).value,
                &raw mut (*old_slot).value,
            );
        }
        <Self as flat_hash_map::Destroy<allocator<T>, map_slot_type<K, V>>>::destroy(alloc_, old_slot);
        is_relocatable
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_pair_zone_allocator_ptr(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> integral_constant<bool>
    where
        pair<K, V>: ConstructCopy<*mut pair<K, V>, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + ConstructCopy<*mut pair<K, V>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: integral_constant<bool> = rt::zeroed!(integral_constant<bool>);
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
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_ref_4::<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
                *mut pair<K, V>,
                0,
                0,
            >(alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_ref_4::<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
                *mut pair<K, V>,
                0,
                0,
            >(alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        is_relocatable
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer<const N: usize, const M: usize>(
        alloc_: *mut allocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> integral_constant<bool>
    where
        pair<K, V>: ConstructCopy<*mut pair<K, V>, N, (), (), (), (), (), (), (), (), (), (), M>
            + ConstructCopy<*mut pair<K, V>, N, (), (), (), (), (), (), (), (), (), (), M>,
        V: Destroy<(), (), (), 0, 0, 0>,
    {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: integral_constant<bool> = rt::zeroed!(integral_constant<bool>);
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
            allocator_traits::<allocator<pair<K, V>>>::construct_ref_4::<
                allocator<pair<K, V>>,
                pair<K, V>,
                *mut pair<K, V>,
                N,
                M,
            >(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_ref_4::<
                allocator<pair<K, V>>,
                pair<K, V>,
                *mut pair<K, V>,
                N,
                M,
            >(*alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        Self::destroy::<0>(alloc_, old_slot);
        is_relocatable
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_pair_zone_allocator_ptr_2<const N: bool>(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> integral_constant<bool> {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: integral_constant<bool> = rt::zeroed!(integral_constant<bool>);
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
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_ref_5::<*mut ZoneAllocator<pair<K, V>>, pair<K, V>>(
                alloc_,
                (*new_slot).mutable_value(),
                (*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_ref_5::<*mut ZoneAllocator<pair<K, V>>, pair<K, V>>(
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
    pub unsafe fn construct_ptr_ptr_map_slot_type_ptr<Args1: Copy>(
        alloc_: *mut allocator<pair<*const T, V>>,
        slot: *mut map_slot_type<*const T, V>,
        args: *mut *const T,
        args_4: *mut V,
    ) where
        *mut pair<*const T, V>:
            ConstructAt<*const T, *mut V, *mut *const T, Args1> + ConstructAt<*const T, *mut V, *mut *const T, Args1>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<*const T, V>>>::construct::<
                allocator<pair<*const T, V>>,
                pair<*const T, V>,
                *const T,
                *mut V,
                *mut *const T,
                Args1,
            >(*alloc_, (*slot).mutable_value(), *args, args_4);
        } else {
            allocator_traits::<allocator<pair<*const T, V>>>::construct::<
                allocator<pair<*const T, V>>,
                pair<*const T, V>,
                *const T,
                *mut V,
                *mut *const T,
                Args1,
            >(*alloc_, &raw mut (*slot).value, *args, args_4);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_ptr_pair_allocator_ptr(
        alloc_: *mut allocator<pair<*const T, V>>,
        new_slot: *mut map_slot_type<*const T, V>,
        old_slot: *mut map_slot_type<*const T, V>,
    ) -> integral_constant<bool> {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: integral_constant<bool> = rt::zeroed!(integral_constant<bool>);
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
            allocator_traits::<allocator<pair<*const T, V>>>::construct_ref_5::<
                allocator<pair<*const T, V>>,
                pair<*const T, V>,
            >(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<allocator<pair<*const T, V>>>::construct_ref_5::<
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
        args_4: *mut tuple<*const i32>,
        args_5: *mut tuple_5,
    ) where
        V: json_parser::Construct,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<i32, V>>>::construct_allocator_ref_tuple_pair::<i32, V, *const i32>(
                *alloc_,
                (*slot).mutable_value(),
                *args,
                *args_4,
                *args_5,
            );
        } else {
            allocator_traits::<allocator<pair<i32, V>>>::construct_allocator_ref_tuple_pair::<i32, V, *const i32>(
                *alloc_,
                &raw mut (*slot).value,
                *args,
                *args_4,
                *args_5,
            );
        }
    }
}

impl<K: Copy, T: Copy, const N: usize> map_slot_policy<K, SmallVector<T, N>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr(
        alloc_: *mut allocator<pair<K, SmallVector<T, N>>>,
        slot: *mut map_slot_type<K, SmallVector<T, N>>,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<*const K>,
        args_5: *mut tuple_5,
    ) where
        SmallVector<T, N>: small_vector::Construct_2,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, SmallVector<T, N>>>>::construct_allocator_ref_tuple_pair_2::<
                K,
                SmallVector<T, N>,
            >(*alloc_, (*slot).mutable_value(), *args, *args_4, *args_5);
        } else {
            allocator_traits::<allocator<pair<K, SmallVector<T, N>>>>::construct_allocator_ref_tuple_pair_2::<
                K,
                SmallVector<T, N>,
            >(*alloc_, &raw mut (*slot).value, *args, *args_4, *args_5);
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
        args_4: *mut T,
    ) where
        *mut pair<OpIndex, V>: ConstructAt<OpIndex, T, Args0, Args1> + ConstructAt<OpIndex, T, Args0, Args1>,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<OpIndex, V>>>::construct::<
                *mut ZoneAllocator<pair<OpIndex, V>>,
                pair<OpIndex, V>,
                OpIndex,
                T,
                Args0,
                Args1,
            >(alloc_, (*slot).mutable_value(), *args, *args_4);
        } else {
            allocator_traits::<ZoneAllocator<pair<OpIndex, V>>>::construct::<
                *mut ZoneAllocator<pair<OpIndex, V>>,
                pair<OpIndex, V>,
                OpIndex,
                T,
                Args0,
                Args1,
            >(alloc_, &raw mut (*slot).value, *args, *args_4);
        }
    }
}

impl<V: Copy> map_slot_policy<basic_string<i8>, V> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_string_pair_allocator_ptr(
        alloc_: *mut allocator<pair<basic_string<i8>, V>>,
        slot: *mut map_slot_type<basic_string<i8>, V>,
    ) -> integral_constant<bool> {
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<basic_string<i8>, V>>>::destroy_pair_4::<basic_string<i8>, V>(
                *alloc_,
                (*slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator<pair<basic_string<i8>, V>>>::destroy_pair_4::<basic_string<i8>, V>(
                *alloc_,
                &raw mut (*slot).value,
            );
        }
        is_destruction_trivial()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_string_pair_allocator_ptr(
        alloc_: *mut allocator<pair<basic_string<i8>, V>>,
        new_slot: *mut map_slot_type<basic_string<i8>, V>,
        old_slot: *mut map_slot_type<basic_string<i8>, V>,
    ) -> integral_constant<bool>
    where
        pair<basic_string<i8>, V>:
            ConstructCopy<*mut pair<basic_string<i8>, V>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: integral_constant<bool> = rt::zeroed!(integral_constant<bool>);
        Self::emplace(new_slot);
        if is_relocatable.to_bool::<false>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder::<*mut pair<basic_string<i8>, V>>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<basic_string<i8>, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<basic_string<i8>, V>>>::construct_ref_4::<
                allocator<pair<basic_string<i8>, V>>,
                pair<basic_string<i8>, V>,
                *mut pair<basic_string<i8>, V>,
                0,
                0,
            >(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<allocator<pair<basic_string<i8>, V>>>::construct_string_pair_move_allocator_ref::<V>(
                *alloc_,
                &raw mut (*new_slot).value,
                &raw mut (*old_slot).value,
            );
        }
        Self::destroy_string_pair_allocator_ptr(alloc_, old_slot);
        is_relocatable
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> map_slot_policy<*mut Isolate, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_allocator_ptr<U: Copy>(
        alloc_: *mut allocator<U>,
        slot: *mut map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
    ) -> integral_constant<bool>
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<U>>::destroy_pair::<*mut Isolate, T>(*alloc_, (*slot).mutable_value());
        } else {
            allocator_traits::<allocator<U>>::destroy_pair::<*mut Isolate, T>(*alloc_, &raw mut (*slot).value);
        }
        is_destruction_trivial()
    }
}

#[cfg(feature = "v8")]
impl Element<MapSlotTypeU8, PairU32ConstU8> for MapSlotPolicyU8 {
    #[inline(always)]
    unsafe fn element(slot: *mut MapSlotTypeU8) -> *mut PairU32ConstU8 { MapSlotPolicyU8::element(slot) }
}

pub trait Construct<Allocator, K, V, T, U, Args0, Args1>: Sized {
    unsafe fn construct(alloc_: *mut Allocator, slot: *mut map_slot_type<K, V>, args: T, args_4: *mut U);
}

pub trait Construct_2<Allocator, K, V, T, Args2, Args1>: Sized {
    unsafe fn construct(
        alloc_: *mut Allocator,
        slot: *mut map_slot_type<K, V>,
        args: *const piecewise_construct_t,
        args_4: *mut Args1,
        args_5: *mut Args2,
    );
}

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, T: Copy> Construct<allocator<pair<K, V>>, K, V, *const T, V, *const T, V>
    for map_slot_policy<K, V>
where
    *mut pair<K, V>: ConstructAt<T, V, *const T, V> + ConstructAt<T, V, *const T, V>,
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *const T,
        args_4: *mut V,
    ) {
        map_slot_policy::<K, V>::construct_ptr_map_slot_type_ptr_pair_allocator_move::<T>(alloc_, slot, args, args_4)
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, T: Copy, Args0: Copy, Args1: Copy>
    Construct<allocator<pair<K, V>>, K, V, *mut K, T, Args0, Args1> for map_slot_policy<K, V>
where
    *mut pair<K, V>: ConstructAt<K, T, Args0, Args1> + ConstructAt<K, T, Args0, Args1>,
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *mut K,
        args_4: *mut T,
    ) {
        map_slot_policy::<K, V>::construct_ptr_map_slot_type_ptr_pair_allocator::<T, Args0, Args1>(
            alloc_, slot, args, args_4,
        )
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, T: Copy, Args0: Copy, Args1: Copy>
    Construct<ZoneAllocator<pair<K, V>>, K, V, *mut T, V, Args0, Args1> for map_slot_policy<K, V>
where
    *mut pair<K, V>: ConstructAt<T, V, Args0, Args1> + ConstructAt<T, V, Args0, Args1>,
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *mut T,
        args_4: *mut V,
    ) {
        map_slot_policy::<K, V>::construct_ptr_map_slot_type_ptr_pair_zone_allocator::<T, Args0, Args1>(
            alloc_, slot, args, args_4,
        )
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, T: Copy> Construct_2<ZoneAllocator<pair<K, V>>, K, V, T, tuple_5, tuple<T>>
    for map_slot_policy<K, V>
where
    allocator_traits<ZoneAllocator<pair<K, V>>>: memory::Construct_2<
            *mut ZoneAllocator<pair<K, V>>,
            pair<K, V>,
            piecewise_construct_t,
            tuple<T>,
            tuple_5,
            *const piecewise_construct_t,
            tuple<T>,
            tuple_5,
        > + memory::Construct_2<
            *mut ZoneAllocator<pair<K, V>>,
            pair<K, V>,
            piecewise_construct_t,
            tuple<T>,
            tuple_5,
            *const piecewise_construct_t,
            tuple<T>,
            tuple_5,
        >,
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<T>,
        args_5: *mut tuple_5,
    ) {
        map_slot_policy::<K, V>::construct_ptr_pair_zone_allocator_ptr::<T>(alloc_, slot, args, args_4, args_5)
    }
}

#[cfg(feature = "v8")]
impl<V: Copy> Construct_2<allocator<pair<i32, V>>, i32, V, *const i32, tuple_5, tuple<*const i32>>
    for map_slot_policy<i32, V>
where
    V: json_parser::Construct,
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut allocator<pair<i32, V>>,
        slot: *mut map_slot_type<i32, V>,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<*const i32>,
        args_5: *mut tuple_5,
    ) {
        map_slot_policy::<i32, V>::construct_ptr_i32(alloc_, slot, args, args_4, args_5)
    }
}

#[cfg(feature = "unittests")]
impl
    Construct_2<
        allocator<PairStringBasicStringConstFn>,
        basic_string<i8>,
        pair<Option<unsafe fn()>, Option<unsafe fn()>>,
        *mut basic_string<i8>,
        tuple_2<*mut Option<unsafe fn()>, *mut Option<unsafe fn()>>,
        tuple<*mut basic_string<i8>>,
    > for MapSlotPolicyFnPair
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut allocator<PairStringBasicStringConstFn>,
        slot: *mut MapSlotTypeFnPair,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<*mut basic_string<i8>>,
        args_5: *mut tuple_2<*mut Option<unsafe fn()>, *mut Option<unsafe fn()>>,
    ) {
        MapSlotPolicyFnPair::construct_ptr_string(alloc_, slot, args, args_4, args_5)
    }
}

#[cfg(feature = "unittests")]
impl
    Construct_2<
        allocator<PairStringBasicStringConstMoveOnlyAny>,
        basic_string<i8>,
        UniquePtrMoveOnlyAny,
        *mut basic_string_view<i8, CharTraitsI8>,
        tuple_5,
        TupleStringViewMove,
    > for MapSlotPolicyMoveOnlyAny
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut allocator<PairStringBasicStringConstMoveOnlyAny>,
        slot: *mut MapSlotTypeMoveOnlyAny,
        args: *const piecewise_construct_t,
        args_4: *mut TupleStringViewMove,
        args_5: *mut tuple_5,
    ) {
        MapSlotPolicyMoveOnlyAny::construct_ptr_string(alloc_, slot, args, args_4, args_5)
    }
}

#[cfg(feature = "v8")]
impl
    flat_hash_map::Construct<
        allocator<PairU32ConstU8>,
        MapSlotTypeU8,
        *const piecewise_construct_t,
        *mut tuple<*mut u32>,
        *mut tuple_5,
        tuple<*mut u32>,
        tuple_5,
    > for MapSlotPolicyU8
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut allocator<PairU32ConstU8>,
        slot: *mut MapSlotTypeU8,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<*mut u32>,
        args_5: *mut tuple_5,
    ) {
        MapSlotPolicyU8::construct_ptr_u32(alloc_, slot, args, args_4, args_5)
    }
}

#[cfg(feature = "v8")]
impl<V: Copy, T: Copy, Args0: Copy, Args1: Copy>
    Construct<ZoneAllocator<pair<OpIndex, V>>, OpIndex, V, *const OpIndex, T, Args0, Args1>
    for map_slot_policy<OpIndex, V>
where
    *mut pair<OpIndex, V>: ConstructAt<OpIndex, T, Args0, Args1> + ConstructAt<OpIndex, T, Args0, Args1>,
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut ZoneAllocator<pair<OpIndex, V>>,
        slot: *mut map_slot_type<OpIndex, V>,
        args: *const OpIndex,
        args_4: *mut T,
    ) {
        map_slot_policy::<OpIndex, V>::construct_ptr_op_index::<T, Args0, Args1>(alloc_, slot, args, args_4)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> flat_hash_map::Destroy<allocator<pair<i32, T>>, map_slot_type<i32, T>> for map_slot_policy<i32, T>
where
    T: Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(
        alloc_: *mut allocator<pair<i32, T>>,
        slot: *mut map_slot_type<i32, T>,
    ) -> integral_constant<bool> {
        map_slot_policy::<i32, T>::destroy::<0>(alloc_, slot)
    }
}

#[cfg(feature = "redline")]
impl flat_hash_map::Destroy<AllocatorScopeStringView, map_slot_type<*mut Scope, FlatHashSetStringView>>
    for map_slot_policy<*mut Scope, FlatHashSetStringView>
{
    #[inline(always)]
    unsafe fn destroy(
        alloc_: *mut AllocatorScopeStringView,
        slot: *mut map_slot_type<*mut Scope, FlatHashSetStringView>,
    ) -> integral_constant<bool> {
        map_slot_policy::<*mut Scope, FlatHashSetStringView>::destroy::<16>(alloc_, slot)
    }
}

#[cfg(feature = "v8")]
impl flat_hash_map::Destroy<allocator<PairU32ConstU8>, MapSlotTypeU8> for MapSlotPolicyU8 {
    #[inline(always)]
    unsafe fn destroy(alloc_: *mut allocator<PairU32ConstU8>, slot: *mut MapSlotTypeU8) -> integral_constant<bool> {
        MapSlotPolicyU8::destroy::<0>(alloc_, slot)
    }
}

#[cfg(feature = "v8")]
impl flat_hash_map::Destroy<AllocatorMutablePageTypedSlots, map_slot_type<*mut MutablePage, UniquePtrTypedSlots>>
    for map_slot_policy<*mut MutablePage, UniquePtrTypedSlots>
{
    #[inline(always)]
    unsafe fn destroy(
        alloc_: *mut AllocatorMutablePageTypedSlots,
        slot: *mut map_slot_type<*mut MutablePage, UniquePtrTypedSlots>,
    ) -> integral_constant<bool> {
        map_slot_policy::<*mut MutablePage, UniquePtrTypedSlots>::destroy::<0>(alloc_, slot)
    }
}

#[cfg(feature = "v8")]
impl flat_hash_map::Destroy<allocator<PairHeapObjectTaggedConstHeapObject>, MapSlotTypeHeapObject>
    for MapSlotPolicyHeapObject
{
    #[inline(always)]
    unsafe fn destroy(
        alloc_: *mut allocator<PairHeapObjectTaggedConstHeapObject>,
        slot: *mut MapSlotTypeHeapObject,
    ) -> integral_constant<bool> {
        MapSlotPolicyHeapObject::destroy::<0>(alloc_, slot)
    }
}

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
    ) -> integral_constant<bool> {
        map_slot_policy::<*mut Isolate, vector<T, allocator<T>>>::destroy_allocator_ptr::<U>(alloc_, slot)
    }
}

#[cfg(feature = "v8")]
impl flat_hash_map::Destroy<ZoneAllocator<PairBlockIndex>, MapSlotTypeVariable> for MapSlotPolicyVariable {
    #[inline(always)]
    unsafe fn destroy(
        alloc_: *mut ZoneAllocator<PairBlockIndex>,
        slot: *mut MapSlotTypeVariable,
    ) -> integral_constant<bool> {
        MapSlotPolicyVariable::destroy_block_index(alloc_, slot)
    }
}

pub trait Transfer<Allocator, K, V, const N: bool>: Sized {
    unsafe fn transfer(
        alloc_: *mut Allocator,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> integral_constant<bool>;
}

#[cfg(feature = "v8")]
impl<T: Copy, K: Copy, V: Copy, const N: bool> Transfer<ZoneAllocator<T>, K, V, N> for map_slot_policy<K, V> {
    #[inline(always)]
    unsafe fn transfer(
        alloc_: *mut ZoneAllocator<T>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> integral_constant<bool> {
        map_slot_policy::<K, V>::transfer_zone_allocator_ptr::<T, N>(alloc_, new_slot, old_slot)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, K: Copy, V: Copy> Transfer<allocator<T>, K, V, false> for map_slot_policy<K, V>
where
    pair<K, V>: modules_fuzztest::New<*mut pair<K, V>, false, (), (), (), false>
        + modules_fuzztest::New<*mut pair<K, V>, false, (), (), (), false>,
    Self: flat_hash_map::Destroy<allocator<T>, map_slot_type<K, V>>,
{
    #[inline(always)]
    unsafe fn transfer(
        alloc_: *mut allocator<T>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> integral_constant<bool> {
        map_slot_policy::<K, V>::transfer_allocator_ptr::<T>(alloc_, new_slot, old_slot)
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

#[cfg(feature = "v8")]
pub type HashElementHashEqHash = HashElement<HashEqHash<*const HeapObjectHeader>, true, 0>;

#[cfg(feature = "redline")]
pub type HashElementHashEqHash_2 = HashElement<HashEqHash<*const Binding>, true, 0>;

#[cfg(feature = "redline")]
pub type HashElementHashEqHash_3 = HashElement<HashEqHash<*const Node>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementHashEqHash_4 = HashElement<HashEqHash<*const AstRawString>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementHashEqHash_5 = HashElement<HashEqHash<*const Instruction>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementHashEqHash_6 = HashElement<HashEqHash<*const AllocateOp>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementHashEqHash_7 = HashElement<HashEqHash<*const PackNode>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementHashEqHash_8 = HashElement<HashEqHash<*const BasicBlock>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementHashEqHash_9 = HashElement<HashEqHash<*const NodeBase>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementHashEqHash_10 = HashElement<HashEqHash<*mut HeapObjectHeader>, true, 0>;

#[cfg(feature = "unittests")]
pub type HashElementHashEqHash_11 = HashElement<HashEqHash<*mut DFAState>, true, 0>;

#[cfg(feature = "unittests")]
pub type HashElementHashEqHash_12 = HashElement<HashEqHash<*mut Regexp>, true, 0>;

#[cfg(feature = "redline")]
pub type HashElementHashEqHash_13 = HashElement<HashEqHash<*mut Binding>, true, 0>;

#[cfg(feature = "redline")]
pub type HashElementHashEqHash_14 = HashElement<HashEqHash<*mut Scope>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementHashEqHash_15 = HashElement<HashEqHash<*mut Isolate>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementHashEqHash_16 = HashElement<HashEqHash<*mut NormalPage>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementHashEqHash_17 = HashElement<HashEqHash<*mut Block>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementHashEqHash_18 = HashElement<HashEqHash<*mut BasicBlock>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementHashEqHash_19 = HashElement<HashEqHash<*mut DeoptFrame>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementHashEqHash_20 = HashElement<HashEqHash<*mut InlinedAllocation>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementHashEqHash_21 = HashElement<HashEqHash<*mut LoadTaggedField>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementHashEqHash_22 = HashElement<HashEqHash<*mut NodeBase>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementHashEqHash_23 = HashElement<HashEqHash<*mut Phi>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementHashEqHash_24 = HashElement<HashEqHash<*mut ValueNode>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementHashEqHash_25 = HashElement<HashEqHash<*mut VirtualObject>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementStringHash = HashElement<StringHash, true, 0>;

#[cfg(feature = "unittests")]
pub type HashElementFastTypeIdType = HashElement<Hash<FastTypeIdType>, true, 0>;

#[cfg(feature = "unittests")]
pub type HashElementString = HashElement<HashString, true, 0>;

#[cfg(feature = "unittests")]
pub type HashElementI32VectorDictionaryEntryHash = HashElement<Hash<DictionaryEntry<VectorI32Allocator>>, true, 0>;

#[cfg(feature = "unittests")]
pub type HashElementU8VectorDictionaryEntryHash = HashElement<Hash<DictionaryEntry<VectorWasmType>>, true, 0>;

#[cfg(feature = "unittests")]
pub type HashElementU16VectorDictionaryEntryHash = HashElement<Hash<DictionaryEntry<VectorU16Allocator>>, true, 0>;

pub type HashElementI32Hash = HashElement<Hash<i32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementOpIndexPairHash = HashElement<HashOpIndex, true, 0>;

pub type HashElementU8Hash = HashElement<Hash<u8>, true, 0>;

pub type HashElementU32 = HashElement<Hash<u32>, true, 0>;

pub type HashElementUsizeHash = HashElement<Hash<usize>, true, 0>;

pub type HashElementU16Hash = HashElement<Hash<u16>, true, 0>;

#[cfg(feature = "unittests")]
pub type HashElementSnapshotScopeId = HashElement<Hash<SnapshotScopeId>, true, 0>;

pub type HashElementWasmCodePointer = HashElement<Hash<WasmCodePointer>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementBlockIndex = HashElement<Hash<BlockIndex>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementMemoryAddress = HashElement<Hash<MemoryAddress>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementOpIndexHash = HashElement<Hash<OpIndex>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementString_2 = HashElement<Hash<V<String>>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementNone = HashElement<Hash<V<None_>>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElementObjectField = HashElement<Hash<ObjectField>, true, 0>;

#[cfg(feature = "unittests")]
pub type HashElementStateHash = HashElement<StateHash, false, 8>;

#[cfg(feature = "unittests")]
pub type HashElementPrefilterHash = HashElement<PrefilterHash, false, 8>;

#[cfg(feature = "v8")]
pub type HashElementBasePage = HashElement<hash<*mut BasePage>, false, 8>;

#[cfg(feature = "torque_base")]
pub type HashElementUsizePairHash = HashElement<HashUsizeSymbol, false, 8>;

#[cfg(feature = "v8")]
pub type HashElementMutablePage = HashElement<HashMutablePage, false, 8>;

#[cfg(feature = "torque_base")]
pub type HashElementItem = HashElement<hash<Item>, false, 8>;

#[cfg(feature = "v8")]
pub type HashElementObjectHasher = HashElement<ObjectHasher, false, 8>;

impl<Hash: Copy> HashElement<Hash, true, 0> {
    #[inline]
    pub unsafe fn new(h: Hash, s: usize) -> Self { Self { seed: s, _of: std::marker::PhantomData } }
}

impl<Hash: Copy> HashElement<Hash, false, 8> {
    #[inline]
    pub unsafe fn new_2(h: Hash, s: usize) -> Self { Self { seed: s >> 8, _of: std::marker::PhantomData } }
}

#[cfg(feature = "v8")]
impl<T: Copy> HashElement<HashEqHash<*const T>, true, 0> {
    #[inline]
    pub unsafe fn call_ptr_ptr(this: *const Self, key: *const T, p2: *mut *const T) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_ptr::<T>(
            HashEqHash::<*const T> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_ptr_ref<U: Copy>(this: *const Self, key: *const T, p2: *const *const T, p3: *mut U) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_ptr::<T>(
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
        rt::zeroed!(HashWithSeed).hash_ptr::<T>(
            HashEqHash::<*const T> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HashElement<HashEqHash<T>, true, 0> {
    #[inline]
    pub unsafe fn call_ptr_2<U: Copy>(this: *const Self, key: *mut U) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_ptr_2::<T, U>(
            HashEqHash::<T> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HashElement<HashEqHash<*mut T>, true, 0> {
    #[inline]
    pub unsafe fn call_ptr_ptr_2(this: *const Self, key: *mut T, p2: *mut *mut T) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_ptr_2::<*mut T, T>(
            HashEqHash::<*mut T> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_ptr_ref_2<U: Copy>(this: *const Self, key: *mut T, p2: *const *mut T, p3: *mut U) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_ptr_2::<*mut T, T>(
            HashEqHash::<*mut T> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_ptr_3<U: Copy>(this: *const Self, key: *mut U) -> usize {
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
impl HashElementStringHash {
    #[inline]
    pub unsafe fn call_string_string<T: Copy>(
        this: *const Self,
        key: *const basic_string<i8>,
        p2: *const basic_string<i8>,
        p3: *mut T,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_string(StringHash { _empty: 0 }, key, (*this).seed)
    }
}

impl<K: Copy> HashElement<Hash<K>, true, 0> {
    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy>(this: *const Self, key: T, p2: *const K, p3: *mut U) -> usize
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
    pub unsafe fn call_5<T: Copy>(this: *const Self, key: T) -> usize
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
    pub unsafe fn call_3<T: Copy>(this: *const Self, key: K, p2: *const K, p3: *mut T) -> usize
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

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_4<T: Copy>(this: *const Self, key: K, p2: *const K, p3: *mut T) -> usize
    where
        MixingHashState: index::AbslHashValue<K>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_3::<K>(Hash::<K> { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_6(this: *const Self, key: K) -> usize
    where
        MixingHashState: index::AbslHashValue<K>,
    {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_3::<K>(Hash::<K> { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }
}

impl HashElementI32Hash {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_i32_i32<T: Copy>(this: *const Self, key: i32, p2: *const i32, p3: *mut T) -> usize {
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

impl HashElementU32 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_u32_u32<T: Copy>(this: *const Self, key: u32, p2: *const u32, p3: *mut T) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_u32(Hash::<u32> { _empty: 0, _of: std::marker::PhantomData }, key, (*this).seed)
    }
}

impl HashElementUsizeHash {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_usize_usize<T: Copy>(this: *const Self, key: usize, p2: *const usize, p3: *mut T) -> usize {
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
impl HashElementObjectHasher {
    #[inline]
    pub unsafe fn call_tagged<T: Copy>(self, key: Tagged<T>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(key.base.base)) ^ self.seed
    }
}

pub trait Call_3<T, U, V, Args0, W, X>: Sized {
    unsafe fn call(this: *const Self, key: T, args: *mut U) -> V;
}

pub trait Call_2<T, U, V, W, K2, Args0, Args1>: Sized {
    unsafe fn call(this: *const Self, lhs: T, p2: U, p3: *mut V) -> W;
}

pub trait Call<T, K>: Sized {
    unsafe fn call(this: *const Self, key: T) -> usize;
}

pub trait Call_5<T, K>: Sized {
    unsafe fn call(this: *const Self, key: K) -> usize;
}

pub trait Call_4<T>: Sized {
    unsafe fn call(this: *const Self, key: T) -> usize;
}

#[cfg(feature = "v8")]
impl<T: Copy> Call_3<*const T, *const T, usize, *mut *const T, (), ()> for HashElement<HashEqHash<*const T>, true, 0> {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const T, p2: *mut *const T) -> usize {
        HashElement::<HashEqHash<*const T>, true, 0>::call_ptr_ptr(this, key, p2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> Call_2<*const T, *const *const T, U, usize, *const T, *const *const T, *mut U>
    for HashElement<HashEqHash<*const T>, true, 0>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const T, p2: *const *const T, p3: *mut U) -> usize {
        HashElement::<HashEqHash<*const T>, true, 0>::call_ptr_ref::<U>(this, key, p2, p3)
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
        HashElement::<HashEqHash<T>, true, 0>::call_ptr_2::<HeapObjectHeader>(this, key)
    }
}

#[cfg(feature = "redline")]
impl<T: Copy> Call<*mut Binding, *mut Binding> for HashElement<HashEqHash<T>, true, 0> {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Binding) -> usize {
        HashElement::<HashEqHash<T>, true, 0>::call_ptr_2::<Binding>(this, key)
    }
}

#[cfg(feature = "redline")]
impl Call<*mut Node, *mut Node> for HashElementHashEqHash_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Node) -> usize {
        HashElementHashEqHash_3::call_ptr_2::<Node>(this, key)
    }
}

#[cfg(feature = "unittests")]
impl Call<*mut DFAState, *mut DFAState> for HashElementHashEqHash_11 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut DFAState) -> usize {
        HashElementHashEqHash_11::call_ptr_2::<DFAState>(this, key)
    }
}

#[cfg(feature = "unittests")]
impl Call<*mut Regexp, *mut Regexp> for HashElementHashEqHash_12 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Regexp) -> usize {
        HashElementHashEqHash_12::call_ptr_2::<Regexp>(this, key)
    }
}

#[cfg(feature = "redline")]
impl Call<*mut Scope, *mut Scope> for HashElementHashEqHash_14 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Scope) -> usize {
        HashElementHashEqHash_14::call_ptr_2::<Scope>(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Isolate, *mut Isolate> for HashElementHashEqHash_15 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Isolate) -> usize {
        HashElementHashEqHash_15::call_ptr_2::<Isolate>(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut NormalPage, *mut NormalPage> for HashElementHashEqHash_16 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut NormalPage) -> usize {
        HashElementHashEqHash_16::call_ptr_2::<NormalPage>(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Block, *mut Block> for HashElementHashEqHash_17 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Block) -> usize {
        HashElementHashEqHash_17::call_ptr_2::<Block>(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BasicBlock, *mut BasicBlock> for HashElementHashEqHash_18 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BasicBlock) -> usize {
        HashElementHashEqHash_18::call_ptr_2::<BasicBlock>(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut DeoptFrame, *mut DeoptFrame> for HashElementHashEqHash_19 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut DeoptFrame) -> usize {
        HashElementHashEqHash_19::call_ptr_2::<DeoptFrame>(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut InlinedAllocation, *mut InlinedAllocation> for HashElementHashEqHash_20 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut InlinedAllocation) -> usize {
        HashElementHashEqHash_20::call_ptr_2::<InlinedAllocation>(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadTaggedField, *mut LoadTaggedField> for HashElementHashEqHash_21 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadTaggedField) -> usize {
        HashElementHashEqHash_21::call_ptr_2::<LoadTaggedField>(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut NodeBase, *mut NodeBase> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut NodeBase) -> usize {
        HashElementHashEqHash_22::call_ptr_2::<NodeBase>(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Phi, *mut Phi> for HashElementHashEqHash_23 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Phi) -> usize { HashElementHashEqHash_23::call_ptr_2::<Phi>(this, key) }
}

#[cfg(feature = "v8")]
impl Call<*mut ValueNode, *mut ValueNode> for HashElementHashEqHash_24 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ValueNode) -> usize {
        HashElementHashEqHash_24::call_ptr_2::<ValueNode>(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut VirtualObject, *mut VirtualObject> for HashElementHashEqHash_25 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut VirtualObject) -> usize {
        HashElementHashEqHash_25::call_ptr_2::<VirtualObject>(this, key)
    }
}

#[cfg(feature = "redline")]
impl Call<*mut Identifier, *mut Identifier> for HashElementHashEqHash_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Identifier) -> usize {
        HashElementHashEqHash_3::call_identifier(this, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Call_3<*mut T, *mut T, usize, *mut *mut T, (), ()> for HashElement<HashEqHash<*mut T>, true, 0> {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut T, p2: *mut *mut T) -> usize {
        HashElement::<HashEqHash<*mut T>, true, 0>::call_ptr_ptr_2(this, key, p2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> Call_2<*mut T, *const *mut T, U, usize, *mut T, *const *mut T, *mut U>
    for HashElement<HashEqHash<*mut T>, true, 0>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut T, p2: *const *mut T, p3: *mut U) -> usize {
        HashElement::<HashEqHash<*mut T>, true, 0>::call_ptr_ref_2::<U>(this, key, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl Call<*const *mut rt::c_void, *mut rt::c_void> for HashElementHashEqHash_15 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const *mut rt::c_void) -> usize {
        HashElementHashEqHash_15::call_mutrtcvoid(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Abort, *mut Abort> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Abort) -> usize { HashElementHashEqHash_22::call_abort(this, key) }
}

#[cfg(feature = "v8")]
impl Call<*mut AllocateElementsArray, *mut AllocateElementsArray> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut AllocateElementsArray) -> usize {
        HashElementHashEqHash_22::call_allocate_elements_array(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut AllocationBlock, *mut AllocationBlock> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut AllocationBlock) -> usize {
        HashElementHashEqHash_22::call_allocation_block(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ArgumentsElements, *mut ArgumentsElements> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ArgumentsElements) -> usize {
        HashElementHashEqHash_22::call_arguments_elements(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ArgumentsLength, *mut ArgumentsLength> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ArgumentsLength) -> usize {
        HashElementHashEqHash_22::call_arguments_length(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut AssertEscapeAnalysisElided, *mut AssertEscapeAnalysisElided> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut AssertEscapeAnalysisElided) -> usize {
        HashElementHashEqHash_22::call_assert_escape_analysis_elided(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut AssertInt32, *mut AssertInt32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut AssertInt32) -> usize {
        HashElementHashEqHash_22::call_assert_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut AssertPeeled, *mut AssertPeeled> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut AssertPeeled) -> usize {
        HashElementHashEqHash_22::call_assert_peeled(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut AssertRangeFloat64, *mut AssertRangeFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut AssertRangeFloat64) -> usize {
        HashElementHashEqHash_22::call_assert_range_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut AssertRangeInt32, *mut AssertRangeInt32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut AssertRangeInt32) -> usize {
        HashElementHashEqHash_22::call_assert_range_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut AssumeMap, *mut AssumeMap> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut AssumeMap) -> usize {
        HashElementHashEqHash_22::call_assume_map(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut AssumeType, *mut AssumeType> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut AssumeType) -> usize {
        HashElementHashEqHash_22::call_assume_type(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BigIntBinaryOperation, *mut BigIntBinaryOperation> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BigIntBinaryOperation) -> usize {
        HashElementHashEqHash_22::call_bigint_binary_operation(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BigIntCompare, *mut BigIntCompare> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BigIntCompare) -> usize {
        HashElementHashEqHash_22::call_bigint_compare(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BigIntNegate, *mut BigIntNegate> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BigIntNegate) -> usize {
        HashElementHashEqHash_22::call_bigint_negate(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BranchIfFloat64Compare, *mut BranchIfFloat64Compare> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BranchIfFloat64Compare) -> usize {
        HashElementHashEqHash_22::call_branch_if_float64_compare(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BranchIfFloat64IsHole, *mut BranchIfFloat64IsHole> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BranchIfFloat64IsHole) -> usize {
        HashElementHashEqHash_22::call_branch_if_float64_is_hole(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BranchIfFloat64IsUndefinedOrHole, *mut BranchIfFloat64IsUndefinedOrHole> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BranchIfFloat64IsUndefinedOrHole) -> usize {
        HashElementHashEqHash_22::call_branch_if_float64_is_undefined_or_hole(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BranchIfFloat64ToBooleanTrue, *mut BranchIfFloat64ToBooleanTrue> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BranchIfFloat64ToBooleanTrue) -> usize {
        HashElementHashEqHash_22::call_branch_if_float64_to_boolean_true(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BranchIfHoleyFloat64ToBooleanTrue, *mut BranchIfHoleyFloat64ToBooleanTrue> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BranchIfHoleyFloat64ToBooleanTrue) -> usize {
        HashElementHashEqHash_22::call_branch_if_holey_float64_to_boolean_true(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BranchIfInt32BitwiseAndNonZero, *mut BranchIfInt32BitwiseAndNonZero> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BranchIfInt32BitwiseAndNonZero) -> usize {
        HashElementHashEqHash_22::call_branch_if_int32_bitwise_and_non_zero(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BranchIfInt32Compare, *mut BranchIfInt32Compare> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BranchIfInt32Compare) -> usize {
        HashElementHashEqHash_22::call_branch_if_int32_compare(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BranchIfInt32ToBooleanTrue, *mut BranchIfInt32ToBooleanTrue> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BranchIfInt32ToBooleanTrue) -> usize {
        HashElementHashEqHash_22::call_branch_if_int32_to_boolean_true(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BranchIfIntPtrToBooleanTrue, *mut BranchIfIntPtrToBooleanTrue> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BranchIfIntPtrToBooleanTrue) -> usize {
        HashElementHashEqHash_22::call_branch_if_int_ptr_to_boolean_true(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BranchIfJSReceiver, *mut BranchIfJSReceiver> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BranchIfJSReceiver) -> usize {
        HashElementHashEqHash_22::call_branch_if_js_receiver(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BranchIfReferenceEqual, *mut BranchIfReferenceEqual> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BranchIfReferenceEqual) -> usize {
        HashElementHashEqHash_22::call_branch_if_reference_equal(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BranchIfRootConstant, *mut BranchIfRootConstant> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BranchIfRootConstant) -> usize {
        HashElementHashEqHash_22::call_branch_if_root_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BranchIfSmi, *mut BranchIfSmi> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BranchIfSmi) -> usize {
        HashElementHashEqHash_22::call_branch_if_smi(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BranchIfToBooleanTrue, *mut BranchIfToBooleanTrue> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BranchIfToBooleanTrue) -> usize {
        HashElementHashEqHash_22::call_branch_if_to_boolean_true(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BranchIfTypedArrayBounds, *mut BranchIfTypedArrayBounds> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BranchIfTypedArrayBounds) -> usize {
        HashElementHashEqHash_22::call_branch_if_typed_array_bounds(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BranchIfUint32Compare, *mut BranchIfUint32Compare> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BranchIfUint32Compare) -> usize {
        HashElementHashEqHash_22::call_branch_if_uint32_compare(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BranchIfUndefinedOrNull, *mut BranchIfUndefinedOrNull> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BranchIfUndefinedOrNull) -> usize {
        HashElementHashEqHash_22::call_branch_if_undefined_or_null(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BranchIfUndetectable, *mut BranchIfUndetectable> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BranchIfUndetectable) -> usize {
        HashElementHashEqHash_22::call_branch_if_undetectable(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BuiltinStringFromCharCode, *mut BuiltinStringFromCharCode> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BuiltinStringFromCharCode) -> usize {
        HashElementHashEqHash_22::call_builtin_string_from_char_code(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut BuiltinStringPrototypeCharCodeOrCodePointAt, *mut BuiltinStringPrototypeCharCodeOrCodePointAt>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BuiltinStringPrototypeCharCodeOrCodePointAt) -> usize {
        HashElementHashEqHash_22::call_builtin_string_prototype_char_code_or_code_point_at(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut maglev_ir::Call, *mut maglev_ir::Call> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut maglev_ir::Call) -> usize {
        HashElementHashEqHash_22::call_call(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CallBuiltin, *mut CallBuiltin> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CallBuiltin) -> usize {
        HashElementHashEqHash_22::call_call_builtin(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CallForwardVarargs, *mut CallForwardVarargs> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CallForwardVarargs) -> usize {
        HashElementHashEqHash_22::call_call_forward_varargs(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CallKnownApiFunction, *mut CallKnownApiFunction> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CallKnownApiFunction) -> usize {
        HashElementHashEqHash_22::call_call_known_api_function(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CallKnownBuiltin, *mut CallKnownBuiltin> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CallKnownBuiltin) -> usize {
        HashElementHashEqHash_22::call_call_known_builtin(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CallKnownJSFunction, *mut CallKnownJSFunction> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CallKnownJSFunction) -> usize {
        HashElementHashEqHash_22::call_call_known_js_function(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CallRuntime, *mut CallRuntime> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CallRuntime) -> usize {
        HashElementHashEqHash_22::call_call_runtime(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CallSelf, *mut CallSelf> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CallSelf) -> usize {
        HashElementHashEqHash_22::call_call_self(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CallWithArrayLike, *mut CallWithArrayLike> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CallWithArrayLike) -> usize {
        HashElementHashEqHash_22::call_call_with_array_like(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CallWithSpread, *mut CallWithSpread> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CallWithSpread) -> usize {
        HashElementHashEqHash_22::call_call_with_spread(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ChangeFloat64ToHoleyFloat64, *mut ChangeFloat64ToHoleyFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ChangeFloat64ToHoleyFloat64) -> usize {
        HashElementHashEqHash_22::call_change_float64_to_holey_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ChangeInt32ToFloat64, *mut ChangeInt32ToFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ChangeInt32ToFloat64) -> usize {
        HashElementHashEqHash_22::call_change_int32_to_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ChangeInt32ToHoleyFloat64, *mut ChangeInt32ToHoleyFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ChangeInt32ToHoleyFloat64) -> usize {
        HashElementHashEqHash_22::call_change_int32_to_holey_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ChangeIntPtrToFloat64, *mut ChangeIntPtrToFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ChangeIntPtrToFloat64) -> usize {
        HashElementHashEqHash_22::call_change_int_ptr_to_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ChangeUint32ToFloat64, *mut ChangeUint32ToFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ChangeUint32ToFloat64) -> usize {
        HashElementHashEqHash_22::call_change_uint32_to_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ChangeUint32ToHoleyFloat64, *mut ChangeUint32ToHoleyFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ChangeUint32ToHoleyFloat64) -> usize {
        HashElementHashEqHash_22::call_change_uint32_to_holey_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckCacheIndicesNotCleared, *mut CheckCacheIndicesNotCleared> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckCacheIndicesNotCleared) -> usize {
        HashElementHashEqHash_22::call_check_cache_indices_not_cleared(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckConstructResult, *mut CheckConstructResult> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckConstructResult) -> usize {
        HashElementHashEqHash_22::call_check_construct_result(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckDerivedConstructResult, *mut CheckDerivedConstructResult> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckDerivedConstructResult) -> usize {
        HashElementHashEqHash_22::call_check_derived_construct_result(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckDetectableCallable, *mut CheckDetectableCallable> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckDetectableCallable) -> usize {
        HashElementHashEqHash_22::call_check_detectable_callable(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckDynamicValue, *mut CheckDynamicValue> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckDynamicValue) -> usize {
        HashElementHashEqHash_22::call_check_dynamic_value(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckFloat64IsSmi, *mut CheckFloat64IsSmi> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckFloat64IsSmi) -> usize {
        HashElementHashEqHash_22::call_check_float64_is_smi(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckFloat64SameValue, *mut CheckFloat64SameValue> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckFloat64SameValue) -> usize {
        HashElementHashEqHash_22::call_check_float64_same_value(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckHeapObject, *mut CheckHeapObject> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckHeapObject) -> usize {
        HashElementHashEqHash_22::call_check_heap_object(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckHoleyFloat64IsSmi, *mut CheckHoleyFloat64IsSmi> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckHoleyFloat64IsSmi) -> usize {
        HashElementHashEqHash_22::call_check_holey_float64_is_smi(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckHoleyFloat64NotHoleOrUndefined, *mut CheckHoleyFloat64NotHoleOrUndefined>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckHoleyFloat64NotHoleOrUndefined) -> usize {
        HashElementHashEqHash_22::call_check_holey_float64_not_hole_or_undefined(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckHomomorphicMap, *mut CheckHomomorphicMap> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckHomomorphicMap) -> usize {
        HashElementHashEqHash_22::call_check_homomorphic_map(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckInstanceType, *mut CheckInstanceType> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckInstanceType) -> usize {
        HashElementHashEqHash_22::call_check_instance_type(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckInt32Condition, *mut CheckInt32Condition> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckInt32Condition) -> usize {
        HashElementHashEqHash_22::call_check_int32_condition(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckInt32IsSmi, *mut CheckInt32IsSmi> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckInt32IsSmi) -> usize {
        HashElementHashEqHash_22::call_check_int32_is_smi(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckIntPtrIsSmi, *mut CheckIntPtrIsSmi> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckIntPtrIsSmi) -> usize {
        HashElementHashEqHash_22::call_check_int_ptr_is_smi(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckJSDataViewBounds, *mut CheckJSDataViewBounds> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckJSDataViewBounds) -> usize {
        HashElementHashEqHash_22::call_check_js_data_view_bounds(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckJSReceiverOrNullOrUndefined, *mut CheckJSReceiverOrNullOrUndefined> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckJSReceiverOrNullOrUndefined) -> usize {
        HashElementHashEqHash_22::call_check_js_receiver_or_null_or_undefined(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckMaglevType, *mut CheckMaglevType> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckMaglevType) -> usize {
        HashElementHashEqHash_22::call_check_maglev_type(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckMaps, *mut CheckMaps> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckMaps) -> usize {
        HashElementHashEqHash_22::call_check_maps(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckMapsWithAlreadyLoadedMap, *mut CheckMapsWithAlreadyLoadedMap> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckMapsWithAlreadyLoadedMap) -> usize {
        HashElementHashEqHash_22::call_check_maps_with_already_loaded_map(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckMapsWithMigration, *mut CheckMapsWithMigration> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckMapsWithMigration) -> usize {
        HashElementHashEqHash_22::call_check_maps_with_migration(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckMapsWithMigrationAndDeopt, *mut CheckMapsWithMigrationAndDeopt> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckMapsWithMigrationAndDeopt) -> usize {
        HashElementHashEqHash_22::call_check_maps_with_migration_and_deopt(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckNotHole, *mut CheckNotHole> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckNotHole) -> usize {
        HashElementHashEqHash_22::call_check_not_hole(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckNotUndefined, *mut CheckNotUndefined> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckNotUndefined) -> usize {
        HashElementHashEqHash_22::call_check_not_undefined(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckNumber, *mut CheckNumber> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckNumber) -> usize {
        HashElementHashEqHash_22::call_check_number(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckSmi, *mut CheckSmi> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckSmi) -> usize {
        HashElementHashEqHash_22::call_check_smi(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckString, *mut CheckString> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckString) -> usize {
        HashElementHashEqHash_22::call_check_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckStringOrOddball, *mut CheckStringOrOddball> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckStringOrOddball) -> usize {
        HashElementHashEqHash_22::call_check_string_or_oddball(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckStringOrStringWrapper, *mut CheckStringOrStringWrapper> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckStringOrStringWrapper) -> usize {
        HashElementHashEqHash_22::call_check_string_or_string_wrapper(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckSymbol, *mut CheckSymbol> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckSymbol) -> usize {
        HashElementHashEqHash_22::call_check_symbol(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckTypedArrayBounds, *mut CheckTypedArrayBounds> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckTypedArrayBounds) -> usize {
        HashElementHashEqHash_22::call_check_typed_array_bounds(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckTypedArrayValid, *mut CheckTypedArrayValid> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckTypedArrayValid) -> usize {
        HashElementHashEqHash_22::call_check_typed_array_valid(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckUint32IsSmi, *mut CheckUint32IsSmi> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckUint32IsSmi) -> usize {
        HashElementHashEqHash_22::call_check_uint32_is_smi(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckValue, *mut CheckValue> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckValue) -> usize {
        HashElementHashEqHash_22::call_check_value(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckValueEqualsInt32, *mut CheckValueEqualsInt32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckValueEqualsInt32) -> usize {
        HashElementHashEqHash_22::call_check_value_equals_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckValueEqualsString, *mut CheckValueEqualsString> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckValueEqualsString) -> usize {
        HashElementHashEqHash_22::call_check_value_equals_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedFloat64ToInt32, *mut CheckedFloat64ToInt32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedFloat64ToInt32) -> usize {
        HashElementHashEqHash_22::call_checked_float64_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedFloat64ToSmiSizedInt32, *mut CheckedFloat64ToSmiSizedInt32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedFloat64ToSmiSizedInt32) -> usize {
        HashElementHashEqHash_22::call_checked_float64_to_smi_sized_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedFloat64ToUint32, *mut CheckedFloat64ToUint32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedFloat64ToUint32) -> usize {
        HashElementHashEqHash_22::call_checked_float64_to_uint32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedHoleyFloat64ToFloat64, *mut CheckedHoleyFloat64ToFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedHoleyFloat64ToFloat64) -> usize {
        HashElementHashEqHash_22::call_checked_holey_float64_to_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedHoleyFloat64ToInt32, *mut CheckedHoleyFloat64ToInt32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedHoleyFloat64ToInt32) -> usize {
        HashElementHashEqHash_22::call_checked_holey_float64_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedHoleyFloat64ToSmiSizedInt32, *mut CheckedHoleyFloat64ToSmiSizedInt32>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedHoleyFloat64ToSmiSizedInt32) -> usize {
        HashElementHashEqHash_22::call_checked_holey_float64_to_smi_sized_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedHoleyFloat64ToUint32, *mut CheckedHoleyFloat64ToUint32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedHoleyFloat64ToUint32) -> usize {
        HashElementHashEqHash_22::call_checked_holey_float64_to_uint32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedInt32ToUint32, *mut CheckedInt32ToUint32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedInt32ToUint32) -> usize {
        HashElementHashEqHash_22::call_checked_int32_to_uint32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedIntPtrToInt32, *mut CheckedIntPtrToInt32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedIntPtrToInt32) -> usize {
        HashElementHashEqHash_22::call_checked_int_ptr_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedIntPtrToUint32, *mut CheckedIntPtrToUint32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedIntPtrToUint32) -> usize {
        HashElementHashEqHash_22::call_checked_int_ptr_to_uint32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedInternalizedString, *mut CheckedInternalizedString> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedInternalizedString) -> usize {
        HashElementHashEqHash_22::call_checked_internalized_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedNumberOrOddballToFloat64, *mut CheckedNumberOrOddballToFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedNumberOrOddballToFloat64) -> usize {
        HashElementHashEqHash_22::call_checked_number_or_oddball_to_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedNumberOrOddballToHoleyFloat64, *mut CheckedNumberOrOddballToHoleyFloat64>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedNumberOrOddballToHoleyFloat64) -> usize {
        HashElementHashEqHash_22::call_checked_number_or_oddball_to_holey_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedNumberOrOddballToUint8Clamped, *mut CheckedNumberOrOddballToUint8Clamped>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedNumberOrOddballToUint8Clamped) -> usize {
        HashElementHashEqHash_22::call_checked_number_or_oddball_to_uint8_clamped(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedNumberToFloat64, *mut CheckedNumberToFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedNumberToFloat64) -> usize {
        HashElementHashEqHash_22::call_checked_number_to_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedNumberToInt32, *mut CheckedNumberToInt32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedNumberToInt32) -> usize {
        HashElementHashEqHash_22::call_checked_number_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedObjectToIndex, *mut CheckedObjectToIndex> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedObjectToIndex) -> usize {
        HashElementHashEqHash_22::call_checked_object_to_index(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedSmiDecrement, *mut CheckedSmiDecrement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedSmiDecrement) -> usize {
        HashElementHashEqHash_22::call_checked_smi_decrement(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedSmiIncrement, *mut CheckedSmiIncrement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedSmiIncrement) -> usize {
        HashElementHashEqHash_22::call_checked_smi_increment(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedSmiSizedInt32, *mut CheckedSmiSizedInt32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedSmiSizedInt32) -> usize {
        HashElementHashEqHash_22::call_checked_smi_sized_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedSmiTagFloat64, *mut CheckedSmiTagFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedSmiTagFloat64) -> usize {
        HashElementHashEqHash_22::call_checked_smi_tag_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedSmiTagHoleyFloat64, *mut CheckedSmiTagHoleyFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedSmiTagHoleyFloat64) -> usize {
        HashElementHashEqHash_22::call_checked_smi_tag_holey_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedSmiTagInt32, *mut CheckedSmiTagInt32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedSmiTagInt32) -> usize {
        HashElementHashEqHash_22::call_checked_smi_tag_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedSmiTagIntPtr, *mut CheckedSmiTagIntPtr> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedSmiTagIntPtr) -> usize {
        HashElementHashEqHash_22::call_checked_smi_tag_int_ptr(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedSmiTagUint32, *mut CheckedSmiTagUint32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedSmiTagUint32) -> usize {
        HashElementHashEqHash_22::call_checked_smi_tag_uint32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedSmiUntag, *mut CheckedSmiUntag> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedSmiUntag) -> usize {
        HashElementHashEqHash_22::call_checked_smi_untag(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckedUint32ToInt32, *mut CheckedUint32ToInt32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckedUint32ToInt32) -> usize {
        HashElementHashEqHash_22::call_checked_uint32_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CheckpointedJump, *mut CheckpointedJump> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CheckpointedJump) -> usize {
        HashElementHashEqHash_22::call_checkpointed_jump(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ConsStringMap, *mut ConsStringMap> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ConsStringMap) -> usize {
        HashElementHashEqHash_22::call_cons_string_map(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ConstantGapMove, *mut ConstantGapMove> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ConstantGapMove) -> usize {
        HashElementHashEqHash_22::call_constant_gap_move(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut maglev_ir::Construct, *mut maglev_ir::Construct> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut maglev_ir::Construct) -> usize {
        HashElementHashEqHash_22::call_construct(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ConstructForwardVarargs, *mut ConstructForwardVarargs> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ConstructForwardVarargs) -> usize {
        HashElementHashEqHash_22::call_construct_forward_varargs(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ConstructWithSpread, *mut ConstructWithSpread> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ConstructWithSpread) -> usize {
        HashElementHashEqHash_22::call_construct_with_spread(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ConvertHoleToUndefined, *mut ConvertHoleToUndefined> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ConvertHoleToUndefined) -> usize {
        HashElementHashEqHash_22::call_convert_hole_to_undefined(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ConvertReceiver, *mut ConvertReceiver> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ConvertReceiver) -> usize {
        HashElementHashEqHash_22::call_convert_receiver(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CreateArrayLiteral, *mut CreateArrayLiteral> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CreateArrayLiteral) -> usize {
        HashElementHashEqHash_22::call_create_array_literal(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CreateClosure, *mut CreateClosure> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CreateClosure) -> usize {
        HashElementHashEqHash_22::call_create_closure(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CreateFastArrayElements, *mut CreateFastArrayElements> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CreateFastArrayElements) -> usize {
        HashElementHashEqHash_22::call_create_fast_array_elements(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CreateFunctionContext, *mut CreateFunctionContext> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CreateFunctionContext) -> usize {
        HashElementHashEqHash_22::call_create_function_context(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CreateObjectLiteral, *mut CreateObjectLiteral> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CreateObjectLiteral) -> usize {
        HashElementHashEqHash_22::call_create_object_literal(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CreateRegExpLiteral, *mut CreateRegExpLiteral> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CreateRegExpLiteral) -> usize {
        HashElementHashEqHash_22::call_create_regexp_literal(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CreateShallowArrayLiteral, *mut CreateShallowArrayLiteral> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CreateShallowArrayLiteral) -> usize {
        HashElementHashEqHash_22::call_create_shallow_array_literal(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut CreateShallowObjectLiteral, *mut CreateShallowObjectLiteral> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut CreateShallowObjectLiteral) -> usize {
        HashElementHashEqHash_22::call_create_shallow_object_literal(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Dead, *mut Dead> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Dead) -> usize { HashElementHashEqHash_22::call_dead(this, key) }
}

#[cfg(feature = "v8")]
impl Call<*mut DeadValue, *mut DeadValue> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut DeadValue) -> usize {
        HashElementHashEqHash_22::call_dead_value(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut DebugBreak, *mut DebugBreak> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut DebugBreak) -> usize {
        HashElementHashEqHash_22::call_debug_break(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut DefineKeyedOwnGeneric, *mut DefineKeyedOwnGeneric> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut DefineKeyedOwnGeneric) -> usize {
        HashElementHashEqHash_22::call_define_keyed_own_generic(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut DefineNamedOwnGeneric, *mut DefineNamedOwnGeneric> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut DefineNamedOwnGeneric) -> usize {
        HashElementHashEqHash_22::call_define_named_own_generic(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut DeleteProperty, *mut DeleteProperty> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut DeleteProperty) -> usize {
        HashElementHashEqHash_22::call_delete_property(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Deopt, *mut Deopt> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Deopt) -> usize { HashElementHashEqHash_22::call_deopt(this, key) }
}

#[cfg(feature = "v8")]
impl Call<*mut EnsureWritableFastElements, *mut EnsureWritableFastElements> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut EnsureWritableFastElements) -> usize {
        HashElementHashEqHash_22::call_ensure_writable_fast_elements(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ExtendPropertiesBackingStore, *mut ExtendPropertiesBackingStore> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ExtendPropertiesBackingStore) -> usize {
        HashElementHashEqHash_22::call_extend_properties_backing_store(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut FastCreateClosure, *mut FastCreateClosure> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut FastCreateClosure) -> usize {
        HashElementHashEqHash_22::call_fast_create_closure(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64Abs, *mut Float64Abs> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64Abs) -> usize {
        HashElementHashEqHash_22::call_float64_abs(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64Add, *mut Float64Add> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64Add) -> usize {
        HashElementHashEqHash_22::call_float64_add(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64Compare, *mut Float64Compare> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64Compare) -> usize {
        HashElementHashEqHash_22::call_float64_compare(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64Constant, *mut Float64Constant> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64Constant) -> usize {
        HashElementHashEqHash_22::call_float64_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64CountLeadingZeros, *mut Float64CountLeadingZeros> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64CountLeadingZeros) -> usize {
        HashElementHashEqHash_22::call_float64_count_leading_zeros(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64Divide, *mut Float64Divide> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64Divide) -> usize {
        HashElementHashEqHash_22::call_float64_divide(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64Exponentiate, *mut Float64Exponentiate> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64Exponentiate) -> usize {
        HashElementHashEqHash_22::call_float64_exponentiate(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64Ieee754Binary, *mut Float64Ieee754Binary> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64Ieee754Binary) -> usize {
        HashElementHashEqHash_22::call_float64_ieee754_binary(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64Ieee754Unary, *mut Float64Ieee754Unary> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64Ieee754Unary) -> usize {
        HashElementHashEqHash_22::call_float64_ieee754_unary(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64Max, *mut Float64Max> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64Max) -> usize {
        HashElementHashEqHash_22::call_float64_max(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64Min, *mut Float64Min> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64Min) -> usize {
        HashElementHashEqHash_22::call_float64_min(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64Modulus, *mut Float64Modulus> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64Modulus) -> usize {
        HashElementHashEqHash_22::call_float64_modulus(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64Multiply, *mut Float64Multiply> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64Multiply) -> usize {
        HashElementHashEqHash_22::call_float64_multiply(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64Negate, *mut Float64Negate> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64Negate) -> usize {
        HashElementHashEqHash_22::call_float64_negate(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64Round, *mut Float64Round> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64Round) -> usize {
        HashElementHashEqHash_22::call_float64_round(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64RoundToFloat32, *mut Float64RoundToFloat32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64RoundToFloat32) -> usize {
        HashElementHashEqHash_22::call_float64_round_to_float32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64SameValue, *mut Float64SameValue> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64SameValue) -> usize {
        HashElementHashEqHash_22::call_float64_same_value(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64SpeculateSafeAdd, *mut Float64SpeculateSafeAdd> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64SpeculateSafeAdd) -> usize {
        HashElementHashEqHash_22::call_float64_speculate_safe_add(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64Sqrt, *mut Float64Sqrt> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64Sqrt) -> usize {
        HashElementHashEqHash_22::call_float64_sqrt(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64Subtract, *mut Float64Subtract> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64Subtract) -> usize {
        HashElementHashEqHash_22::call_float64_subtract(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64ToBoolean, *mut Float64ToBoolean> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64ToBoolean) -> usize {
        HashElementHashEqHash_22::call_float64_to_boolean(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64ToSilencedFloat64, *mut Float64ToSilencedFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64ToSilencedFloat64) -> usize {
        HashElementHashEqHash_22::call_float64_to_silenced_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64ToString, *mut Float64ToString> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64ToString) -> usize {
        HashElementHashEqHash_22::call_float64_to_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64ToTagged, *mut Float64ToTagged> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64ToTagged) -> usize {
        HashElementHashEqHash_22::call_float64_to_tagged(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Float64ToUint8Clamped, *mut Float64ToUint8Clamped> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Float64ToUint8Clamped) -> usize {
        HashElementHashEqHash_22::call_float64_to_uint8_clamped(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ForInNext, *mut ForInNext> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ForInNext) -> usize {
        HashElementHashEqHash_22::call_for_in_next(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ForInPrepare, *mut ForInPrepare> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ForInPrepare) -> usize {
        HashElementHashEqHash_22::call_for_in_prepare(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut FulfillPromise, *mut FulfillPromise> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut FulfillPromise) -> usize {
        HashElementHashEqHash_22::call_fulfill_promise(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut FunctionEntryStackCheck, *mut FunctionEntryStackCheck> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut FunctionEntryStackCheck) -> usize {
        HashElementHashEqHash_22::call_function_entry_stack_check(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GapMove, *mut GapMove> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GapMove) -> usize { HashElementHashEqHash_22::call_gap_move(this, key) }
}

#[cfg(feature = "v8")]
impl Call<*mut GeneratorRestoreRegister, *mut GeneratorRestoreRegister> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GeneratorRestoreRegister) -> usize {
        HashElementHashEqHash_22::call_generator_restore_register(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GeneratorStore, *mut GeneratorStore> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GeneratorStore) -> usize {
        HashElementHashEqHash_22::call_generator_store(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericAdd, *mut GenericAdd> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericAdd) -> usize {
        HashElementHashEqHash_22::call_generic_add(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericBitwiseAnd, *mut GenericBitwiseAnd> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericBitwiseAnd) -> usize {
        HashElementHashEqHash_22::call_generic_bitwise_and(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericBitwiseNot, *mut GenericBitwiseNot> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericBitwiseNot) -> usize {
        HashElementHashEqHash_22::call_generic_bitwise_not(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericBitwiseOr, *mut GenericBitwiseOr> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericBitwiseOr) -> usize {
        HashElementHashEqHash_22::call_generic_bitwise_or(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericBitwiseXor, *mut GenericBitwiseXor> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericBitwiseXor) -> usize {
        HashElementHashEqHash_22::call_generic_bitwise_xor(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericDecrement, *mut GenericDecrement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericDecrement) -> usize {
        HashElementHashEqHash_22::call_generic_decrement(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericDivide, *mut GenericDivide> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericDivide) -> usize {
        HashElementHashEqHash_22::call_generic_divide(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericEqual, *mut GenericEqual> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericEqual) -> usize {
        HashElementHashEqHash_22::call_generic_equal(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericExponentiate, *mut GenericExponentiate> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericExponentiate) -> usize {
        HashElementHashEqHash_22::call_generic_exponentiate(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericGreaterThan, *mut GenericGreaterThan> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericGreaterThan) -> usize {
        HashElementHashEqHash_22::call_generic_greater_than(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericGreaterThanOrEqual, *mut GenericGreaterThanOrEqual> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericGreaterThanOrEqual) -> usize {
        HashElementHashEqHash_22::call_generic_greater_than_or_equal(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericIncrement, *mut GenericIncrement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericIncrement) -> usize {
        HashElementHashEqHash_22::call_generic_increment(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericLessThan, *mut GenericLessThan> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericLessThan) -> usize {
        HashElementHashEqHash_22::call_generic_less_than(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericLessThanOrEqual, *mut GenericLessThanOrEqual> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericLessThanOrEqual) -> usize {
        HashElementHashEqHash_22::call_generic_less_than_or_equal(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericModulus, *mut GenericModulus> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericModulus) -> usize {
        HashElementHashEqHash_22::call_generic_modulus(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericMultiply, *mut GenericMultiply> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericMultiply) -> usize {
        HashElementHashEqHash_22::call_generic_multiply(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericNegate, *mut GenericNegate> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericNegate) -> usize {
        HashElementHashEqHash_22::call_generic_negate(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericShiftLeft, *mut GenericShiftLeft> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericShiftLeft) -> usize {
        HashElementHashEqHash_22::call_generic_shift_left(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericShiftRight, *mut GenericShiftRight> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericShiftRight) -> usize {
        HashElementHashEqHash_22::call_generic_shift_right(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericShiftRightLogical, *mut GenericShiftRightLogical> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericShiftRightLogical) -> usize {
        HashElementHashEqHash_22::call_generic_shift_right_logical(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericStrictEqual, *mut GenericStrictEqual> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericStrictEqual) -> usize {
        HashElementHashEqHash_22::call_generic_strict_equal(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GenericSubtract, *mut GenericSubtract> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GenericSubtract) -> usize {
        HashElementHashEqHash_22::call_generic_subtract(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GetContinuationPreservedEmbedderData, *mut GetContinuationPreservedEmbedderData>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GetContinuationPreservedEmbedderData) -> usize {
        HashElementHashEqHash_22::call_get_continuation_preserved_embedder_data(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GetIterator, *mut GetIterator> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GetIterator) -> usize {
        HashElementHashEqHash_22::call_get_iterator(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GetKeyedGeneric, *mut GetKeyedGeneric> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GetKeyedGeneric) -> usize {
        HashElementHashEqHash_22::call_get_keyed_generic(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GetSecondReturnedValue, *mut GetSecondReturnedValue> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GetSecondReturnedValue) -> usize {
        HashElementHashEqHash_22::call_get_second_returned_value(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut GetTemplateObject, *mut GetTemplateObject> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut GetTemplateObject) -> usize {
        HashElementHashEqHash_22::call_get_template_object(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut HandleNoHeapWritesInterrupt, *mut HandleNoHeapWritesInterrupt> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut HandleNoHeapWritesInterrupt) -> usize {
        HashElementHashEqHash_22::call_handle_no_heap_writes_interrupt(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut HasInPrototypeChain, *mut HasInPrototypeChain> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut HasInPrototypeChain) -> usize {
        HashElementHashEqHash_22::call_has_in_prototype_chain(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut HeapConstant, *mut HeapConstant> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut HeapConstant) -> usize {
        HashElementHashEqHash_22::call_heap_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut HoleyFloat64Constant, *mut HoleyFloat64Constant> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut HoleyFloat64Constant) -> usize {
        HashElementHashEqHash_22::call_holey_float64_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut HoleyFloat64IsUndefinedOrHole, *mut HoleyFloat64IsUndefinedOrHole> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut HoleyFloat64IsUndefinedOrHole) -> usize {
        HashElementHashEqHash_22::call_holey_float64_is_undefined_or_hole(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut HoleyFloat64ToTagged, *mut HoleyFloat64ToTagged> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut HoleyFloat64ToTagged) -> usize {
        HashElementHashEqHash_22::call_holey_float64_to_tagged(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Identity, *mut Identity> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Identity) -> usize {
        HashElementHashEqHash_22::call_identity(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut InitialValue, *mut InitialValue> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut InitialValue) -> usize {
        HashElementHashEqHash_22::call_initial_value(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut InlinedAllocation, *mut InlinedAllocation> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut InlinedAllocation) -> usize {
        HashElementHashEqHash_22::call_inlined_allocation(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32AbsWithOverflow, *mut Int32AbsWithOverflow> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32AbsWithOverflow) -> usize {
        HashElementHashEqHash_22::call_int32_abs_with_overflow(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32Add, *mut Int32Add> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32Add) -> usize {
        HashElementHashEqHash_22::call_int32_add(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32AddWithOverflow, *mut Int32AddWithOverflow> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32AddWithOverflow) -> usize {
        HashElementHashEqHash_22::call_int32_add_with_overflow(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32BitwiseAnd, *mut Int32BitwiseAnd> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32BitwiseAnd) -> usize {
        HashElementHashEqHash_22::call_int32_bitwise_and(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32BitwiseNot, *mut Int32BitwiseNot> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32BitwiseNot) -> usize {
        HashElementHashEqHash_22::call_int32_bitwise_not(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32BitwiseOr, *mut Int32BitwiseOr> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32BitwiseOr) -> usize {
        HashElementHashEqHash_22::call_int32_bitwise_or(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32BitwiseXor, *mut Int32BitwiseXor> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32BitwiseXor) -> usize {
        HashElementHashEqHash_22::call_int32_bitwise_xor(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32Compare, *mut Int32Compare> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32Compare) -> usize {
        HashElementHashEqHash_22::call_int32_compare(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32Constant, *mut Int32Constant> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32Constant) -> usize {
        HashElementHashEqHash_22::call_int32_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32CountLeadingZeros, *mut Int32CountLeadingZeros> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32CountLeadingZeros) -> usize {
        HashElementHashEqHash_22::call_int32_count_leading_zeros(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32Decrement, *mut Int32Decrement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32Decrement) -> usize {
        HashElementHashEqHash_22::call_int32_decrement(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32DecrementWithOverflow, *mut Int32DecrementWithOverflow> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32DecrementWithOverflow) -> usize {
        HashElementHashEqHash_22::call_int32_decrement_with_overflow(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32Divide, *mut Int32Divide> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32Divide) -> usize {
        HashElementHashEqHash_22::call_int32_divide(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32DivideWithOverflow, *mut Int32DivideWithOverflow> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32DivideWithOverflow) -> usize {
        HashElementHashEqHash_22::call_int32_divide_with_overflow(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32Increment, *mut Int32Increment> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32Increment) -> usize {
        HashElementHashEqHash_22::call_int32_increment(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32IncrementWithOverflow, *mut Int32IncrementWithOverflow> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32IncrementWithOverflow) -> usize {
        HashElementHashEqHash_22::call_int32_increment_with_overflow(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32ModulusWithOverflow, *mut Int32ModulusWithOverflow> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32ModulusWithOverflow) -> usize {
        HashElementHashEqHash_22::call_int32_modulus_with_overflow(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32Multiply, *mut Int32Multiply> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32Multiply) -> usize {
        HashElementHashEqHash_22::call_int32_multiply(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32MultiplyOverflownBits, *mut Int32MultiplyOverflownBits> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32MultiplyOverflownBits) -> usize {
        HashElementHashEqHash_22::call_int32_multiply_overflown_bits(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32MultiplyWithOverflow, *mut Int32MultiplyWithOverflow> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32MultiplyWithOverflow) -> usize {
        HashElementHashEqHash_22::call_int32_multiply_with_overflow(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32NegateWithOverflow, *mut Int32NegateWithOverflow> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32NegateWithOverflow) -> usize {
        HashElementHashEqHash_22::call_int32_negate_with_overflow(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32ShiftLeft, *mut Int32ShiftLeft> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32ShiftLeft) -> usize {
        HashElementHashEqHash_22::call_int32_shift_left(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32ShiftRight, *mut Int32ShiftRight> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32ShiftRight) -> usize {
        HashElementHashEqHash_22::call_int32_shift_right(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32ShiftRightLogical, *mut Int32ShiftRightLogical> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32ShiftRightLogical) -> usize {
        HashElementHashEqHash_22::call_int32_shift_right_logical(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32Subtract, *mut Int32Subtract> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32Subtract) -> usize {
        HashElementHashEqHash_22::call_int32_subtract(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32SubtractWithOverflow, *mut Int32SubtractWithOverflow> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32SubtractWithOverflow) -> usize {
        HashElementHashEqHash_22::call_int32_subtract_with_overflow(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32ToBoolean, *mut Int32ToBoolean> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32ToBoolean) -> usize {
        HashElementHashEqHash_22::call_int32_to_boolean(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32ToNumber, *mut Int32ToNumber> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32ToNumber) -> usize {
        HashElementHashEqHash_22::call_int32_to_number(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32ToString, *mut Int32ToString> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32ToString) -> usize {
        HashElementHashEqHash_22::call_int32_to_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Int32ToUint8Clamped, *mut Int32ToUint8Clamped> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Int32ToUint8Clamped) -> usize {
        HashElementHashEqHash_22::call_int32_to_uint8_clamped(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut IntPtrConstant, *mut IntPtrConstant> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut IntPtrConstant) -> usize {
        HashElementHashEqHash_22::call_int_ptr_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut IntPtrToBoolean, *mut IntPtrToBoolean> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut IntPtrToBoolean) -> usize {
        HashElementHashEqHash_22::call_int_ptr_to_boolean(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut IntPtrToNumber, *mut IntPtrToNumber> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut IntPtrToNumber) -> usize {
        HashElementHashEqHash_22::call_int_ptr_to_number(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Jump, *mut Jump> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Jump) -> usize { HashElementHashEqHash_22::call_jump(this, key) }
}

#[cfg(feature = "v8")]
impl Call<*mut JumpLoop, *mut JumpLoop> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut JumpLoop) -> usize {
        HashElementHashEqHash_22::call_jump_loop(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadContextSlot, *mut LoadContextSlot> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadContextSlot) -> usize {
        HashElementHashEqHash_22::call_load_context_slot(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadContextSlotNoCells, *mut LoadContextSlotNoCells> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadContextSlotNoCells) -> usize {
        HashElementHashEqHash_22::call_load_context_slot_no_cells(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadDataViewByteLength, *mut LoadDataViewByteLength> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadDataViewByteLength) -> usize {
        HashElementHashEqHash_22::call_load_data_view_byte_length(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadDataViewDataPointer, *mut LoadDataViewDataPointer> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadDataViewDataPointer) -> usize {
        HashElementHashEqHash_22::call_load_data_view_data_pointer(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadDictionaryField, *mut LoadDictionaryField> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadDictionaryField) -> usize {
        HashElementHashEqHash_22::call_load_dictionary_field(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadDoubleConstantTypedArrayElement, *mut LoadDoubleConstantTypedArrayElement>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadDoubleConstantTypedArrayElement) -> usize {
        HashElementHashEqHash_22::call_load_double_constant_typed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadDoubleDataViewElement, *mut LoadDoubleDataViewElement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadDoubleDataViewElement) -> usize {
        HashElementHashEqHash_22::call_load_double_data_view_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadDoubleTypedArrayElement, *mut LoadDoubleTypedArrayElement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadDoubleTypedArrayElement) -> usize {
        HashElementHashEqHash_22::call_load_double_typed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadEnumCacheLength, *mut LoadEnumCacheLength> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadEnumCacheLength) -> usize {
        HashElementHashEqHash_22::call_load_enum_cache_length(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadFixedArrayElement, *mut LoadFixedArrayElement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadFixedArrayElement) -> usize {
        HashElementHashEqHash_22::call_load_fixed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadFixedDoubleArrayElement, *mut LoadFixedDoubleArrayElement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadFixedDoubleArrayElement) -> usize {
        HashElementHashEqHash_22::call_load_fixed_double_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadFloat64, *mut LoadFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadFloat64) -> usize {
        HashElementHashEqHash_22::call_load_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadGlobal, *mut LoadGlobal> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadGlobal) -> usize {
        HashElementHashEqHash_22::call_load_global(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadHoleyFixedDoubleArrayElement, *mut LoadHoleyFixedDoubleArrayElement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadHoleyFixedDoubleArrayElement) -> usize {
        HashElementHashEqHash_22::call_load_holey_fixed_double_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadInt32, *mut LoadInt32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadInt32) -> usize {
        HashElementHashEqHash_22::call_load_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadInt32DataViewElement, *mut LoadInt32DataViewElement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadInt32DataViewElement) -> usize {
        HashElementHashEqHash_22::call_load_int32_data_view_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadNamedFromSuperGeneric, *mut LoadNamedFromSuperGeneric> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadNamedFromSuperGeneric) -> usize {
        HashElementHashEqHash_22::call_load_named_from_super_generic(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadNamedGeneric, *mut LoadNamedGeneric> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadNamedGeneric) -> usize {
        HashElementHashEqHash_22::call_load_named_generic(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadSignedIntConstantTypedArrayElement, *mut LoadSignedIntConstantTypedArrayElement>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadSignedIntConstantTypedArrayElement) -> usize {
        HashElementHashEqHash_22::call_load_signed_int_constant_typed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadSignedIntTypedArrayElement, *mut LoadSignedIntTypedArrayElement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadSignedIntTypedArrayElement) -> usize {
        HashElementHashEqHash_22::call_load_signed_int_typed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadTaggedField, *mut LoadTaggedField> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadTaggedField) -> usize {
        HashElementHashEqHash_22::call_load_tagged_field(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadTaggedFieldByFieldIndex, *mut LoadTaggedFieldByFieldIndex> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadTaggedFieldByFieldIndex) -> usize {
        HashElementHashEqHash_22::call_load_tagged_field_by_field_index(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadTypedArrayLength, *mut LoadTypedArrayLength> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadTypedArrayLength) -> usize {
        HashElementHashEqHash_22::call_load_typed_array_length(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadUint32DataViewElement, *mut LoadUint32DataViewElement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadUint32DataViewElement) -> usize {
        HashElementHashEqHash_22::call_load_uint32_data_view_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadUnsignedIntConstantTypedArrayElement, *mut LoadUnsignedIntConstantTypedArrayElement>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadUnsignedIntConstantTypedArrayElement) -> usize {
        HashElementHashEqHash_22::call_load_unsigned_int_constant_typed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LoadUnsignedIntTypedArrayElement, *mut LoadUnsignedIntTypedArrayElement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LoadUnsignedIntTypedArrayElement) -> usize {
        HashElementHashEqHash_22::call_load_unsigned_int_typed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut LogicalNot, *mut LogicalNot> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut LogicalNot) -> usize {
        HashElementHashEqHash_22::call_logical_not(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut MajorGCForCompilerTesting, *mut MajorGCForCompilerTesting> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut MajorGCForCompilerTesting) -> usize {
        HashElementHashEqHash_22::call_major_gc_for_compiler_testing(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut MapPrototypeGet, *mut MapPrototypeGet> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut MapPrototypeGet) -> usize {
        HashElementHashEqHash_22::call_map_prototype_get(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut MapPrototypeGetInt32Key, *mut MapPrototypeGetInt32Key> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut MapPrototypeGetInt32Key) -> usize {
        HashElementHashEqHash_22::call_map_prototype_get_int32_key(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut MaybeGrowFastElements, *mut MaybeGrowFastElements> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut MaybeGrowFastElements) -> usize {
        HashElementHashEqHash_22::call_maybe_grow_fast_elements(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut MigrateMapIfNeeded, *mut MigrateMapIfNeeded> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut MigrateMapIfNeeded) -> usize {
        HashElementHashEqHash_22::call_migrate_map_if_needed(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut NewConsString, *mut NewConsString> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut NewConsString) -> usize {
        HashElementHashEqHash_22::call_new_cons_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut NumberToString, *mut NumberToString> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut NumberToString) -> usize {
        HashElementHashEqHash_22::call_number_to_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ObjectIsArray, *mut ObjectIsArray> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ObjectIsArray) -> usize {
        HashElementHashEqHash_22::call_object_is_array(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Phi, *mut Phi> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Phi) -> usize { HashElementHashEqHash_22::call_phi(this, key) }
}

#[cfg(feature = "v8")]
impl Call<*mut ProcessWasmArgument, *mut ProcessWasmArgument> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ProcessWasmArgument) -> usize {
        HashElementHashEqHash_22::call_process_wasm_argument(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ReduceInterruptBudgetForLoop, *mut ReduceInterruptBudgetForLoop> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ReduceInterruptBudgetForLoop) -> usize {
        HashElementHashEqHash_22::call_reduce_interrupt_budget_for_loop(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ReduceInterruptBudgetForReturn, *mut ReduceInterruptBudgetForReturn> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ReduceInterruptBudgetForReturn) -> usize {
        HashElementHashEqHash_22::call_reduce_interrupt_budget_for_return(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut RegisterInput, *mut RegisterInput> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut RegisterInput) -> usize {
        HashElementHashEqHash_22::call_register_input(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut RestLength, *mut RestLength> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut RestLength) -> usize {
        HashElementHashEqHash_22::call_rest_length(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Retain, *mut Retain> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Retain) -> usize { HashElementHashEqHash_22::call_retain(this, key) }
}

#[cfg(feature = "v8")]
impl Call<*mut Return, *mut Return> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Return) -> usize { HashElementHashEqHash_22::call_return(this, key) }
}

#[cfg(feature = "v8")]
impl Call<*mut ReturnedValue, *mut ReturnedValue> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ReturnedValue) -> usize {
        HashElementHashEqHash_22::call_returned_value(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut RootConstant, *mut RootConstant> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut RootConstant) -> usize {
        HashElementHashEqHash_22::call_root_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut SetContinuationPreservedEmbedderData, *mut SetContinuationPreservedEmbedderData>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut SetContinuationPreservedEmbedderData) -> usize {
        HashElementHashEqHash_22::call_set_continuation_preserved_embedder_data(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut SetKeyedGeneric, *mut SetKeyedGeneric> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut SetKeyedGeneric) -> usize {
        HashElementHashEqHash_22::call_set_keyed_generic(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut SetNamedGeneric, *mut SetNamedGeneric> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut SetNamedGeneric) -> usize {
        HashElementHashEqHash_22::call_set_named_generic(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut SetPendingMessage, *mut SetPendingMessage> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut SetPendingMessage) -> usize {
        HashElementHashEqHash_22::call_set_pending_message(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut SetPrototypeHas, *mut SetPrototypeHas> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut SetPrototypeHas) -> usize {
        HashElementHashEqHash_22::call_set_prototype_has(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut SmiConstant, *mut SmiConstant> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut SmiConstant) -> usize {
        HashElementHashEqHash_22::call_smi_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut SmiToString, *mut SmiToString> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut SmiToString) -> usize {
        HashElementHashEqHash_22::call_smi_to_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreContextSlotWithWriteBarrier, *mut StoreContextSlotWithWriteBarrier> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreContextSlotWithWriteBarrier) -> usize {
        HashElementHashEqHash_22::call_store_context_slot_with_write_barrier(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreDoubleConstantTypedArrayElement, *mut StoreDoubleConstantTypedArrayElement>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreDoubleConstantTypedArrayElement) -> usize {
        HashElementHashEqHash_22::call_store_double_constant_typed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreDoubleDataViewElement, *mut StoreDoubleDataViewElement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreDoubleDataViewElement) -> usize {
        HashElementHashEqHash_22::call_store_double_data_view_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreDoubleTypedArrayElement, *mut StoreDoubleTypedArrayElement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreDoubleTypedArrayElement) -> usize {
        HashElementHashEqHash_22::call_store_double_typed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreFixedArrayElementNoWriteBarrier, *mut StoreFixedArrayElementNoWriteBarrier>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreFixedArrayElementNoWriteBarrier) -> usize {
        HashElementHashEqHash_22::call_store_fixed_array_element_no_write_barrier(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreFixedArrayElementWithWriteBarrier, *mut StoreFixedArrayElementWithWriteBarrier>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreFixedArrayElementWithWriteBarrier) -> usize {
        HashElementHashEqHash_22::call_store_fixed_array_element_with_write_barrier(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreFixedDoubleArrayElement, *mut StoreFixedDoubleArrayElement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreFixedDoubleArrayElement) -> usize {
        HashElementHashEqHash_22::call_store_fixed_double_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreFixedDoubleArrayHole, *mut StoreFixedDoubleArrayHole> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreFixedDoubleArrayHole) -> usize {
        HashElementHashEqHash_22::call_store_fixed_double_array_hole(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreFixedHoleyDoubleArrayElement, *mut StoreFixedHoleyDoubleArrayElement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreFixedHoleyDoubleArrayElement) -> usize {
        HashElementHashEqHash_22::call_store_fixed_holey_double_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreFloat64, *mut StoreFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreFloat64) -> usize {
        HashElementHashEqHash_22::call_store_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreFloat64ContextCell, *mut StoreFloat64ContextCell> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreFloat64ContextCell) -> usize {
        HashElementHashEqHash_22::call_store_float64_context_cell(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreGlobal, *mut StoreGlobal> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreGlobal) -> usize {
        HashElementHashEqHash_22::call_store_global(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreInArrayLiteralGeneric, *mut StoreInArrayLiteralGeneric> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreInArrayLiteralGeneric) -> usize {
        HashElementHashEqHash_22::call_store_in_array_literal_generic(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreInt32, *mut StoreInt32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreInt32) -> usize {
        HashElementHashEqHash_22::call_store_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreInt32ContextCell, *mut StoreInt32ContextCell> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreInt32ContextCell) -> usize {
        HashElementHashEqHash_22::call_store_int32_context_cell(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreInt32DataViewElement, *mut StoreInt32DataViewElement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreInt32DataViewElement) -> usize {
        HashElementHashEqHash_22::call_store_int32_data_view_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreIntConstantTypedArrayElement, *mut StoreIntConstantTypedArrayElement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreIntConstantTypedArrayElement) -> usize {
        HashElementHashEqHash_22::call_store_int_constant_typed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreIntTypedArrayElement, *mut StoreIntTypedArrayElement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreIntTypedArrayElement) -> usize {
        HashElementHashEqHash_22::call_store_int_typed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreMap, *mut StoreMap> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreMap) -> usize {
        HashElementHashEqHash_22::call_store_map(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreSmiContextCell, *mut StoreSmiContextCell> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreSmiContextCell) -> usize {
        HashElementHashEqHash_22::call_store_smi_context_cell(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreTaggedFieldNoWriteBarrier, *mut StoreTaggedFieldNoWriteBarrier> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreTaggedFieldNoWriteBarrier) -> usize {
        HashElementHashEqHash_22::call_store_tagged_field_no_write_barrier(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreTaggedFieldWithWriteBarrier, *mut StoreTaggedFieldWithWriteBarrier> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreTaggedFieldWithWriteBarrier) -> usize {
        HashElementHashEqHash_22::call_store_tagged_field_with_write_barrier(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StoreTrustedPointerFieldWithWriteBarrier, *mut StoreTrustedPointerFieldWithWriteBarrier>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StoreTrustedPointerFieldWithWriteBarrier) -> usize {
        HashElementHashEqHash_22::call_store_trusted_pointer_field_with_write_barrier(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StringAt, *mut StringAt> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StringAt) -> usize {
        HashElementHashEqHash_22::call_string_at(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StringConcat, *mut StringConcat> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StringConcat) -> usize {
        HashElementHashEqHash_22::call_string_concat(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StringEqual, *mut StringEqual> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StringEqual) -> usize {
        HashElementHashEqHash_22::call_string_equal(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StringIndexOf, *mut StringIndexOf> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StringIndexOf) -> usize {
        HashElementHashEqHash_22::call_string_index_of(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StringLength, *mut StringLength> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StringLength) -> usize {
        HashElementHashEqHash_22::call_string_length(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StringLocaleCompareIntl, *mut StringLocaleCompareIntl> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StringLocaleCompareIntl) -> usize {
        HashElementHashEqHash_22::call_string_locale_compare_intl(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StringSlice, *mut StringSlice> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StringSlice) -> usize {
        HashElementHashEqHash_22::call_string_slice(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut StringSubstring, *mut StringSubstring> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut StringSubstring) -> usize {
        HashElementHashEqHash_22::call_string_substring(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Switch, *mut Switch> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Switch) -> usize { HashElementHashEqHash_22::call_switch(this, key) }
}

#[cfg(feature = "v8")]
impl Call<*mut TaggedCountLeadingZeros, *mut TaggedCountLeadingZeros> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TaggedCountLeadingZeros) -> usize {
        HashElementHashEqHash_22::call_tagged_count_leading_zeros(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut TaggedEqual, *mut TaggedEqual> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TaggedEqual) -> usize {
        HashElementHashEqHash_22::call_tagged_equal(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut TaggedIndexConstant, *mut TaggedIndexConstant> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TaggedIndexConstant) -> usize {
        HashElementHashEqHash_22::call_tagged_index_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut TaggedNotEqual, *mut TaggedNotEqual> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TaggedNotEqual) -> usize {
        HashElementHashEqHash_22::call_tagged_not_equal(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut TestInstanceOf, *mut TestInstanceOf> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TestInstanceOf) -> usize {
        HashElementHashEqHash_22::call_test_instance_of(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut TestTypeOf, *mut TestTypeOf> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TestTypeOf) -> usize {
        HashElementHashEqHash_22::call_test_type_of(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut TestUndetectable, *mut TestUndetectable> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TestUndetectable) -> usize {
        HashElementHashEqHash_22::call_test_undetectable(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Throw, *mut Throw> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Throw) -> usize { HashElementHashEqHash_22::call_throw(this, key) }
}

#[cfg(feature = "v8")]
impl Call<*mut ThrowIfNotCallable, *mut ThrowIfNotCallable> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ThrowIfNotCallable) -> usize {
        HashElementHashEqHash_22::call_throw_if_not_callable(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ThrowIfNotSuperConstructor, *mut ThrowIfNotSuperConstructor> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ThrowIfNotSuperConstructor) -> usize {
        HashElementHashEqHash_22::call_throw_if_not_super_constructor(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ThrowReferenceErrorIfTdzHole, *mut ThrowReferenceErrorIfTdzHole> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ThrowReferenceErrorIfTdzHole) -> usize {
        HashElementHashEqHash_22::call_throw_reference_error_if_tdz_hole(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ThrowSuperAlreadyCalledIfNotTdzHole, *mut ThrowSuperAlreadyCalledIfNotTdzHole>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ThrowSuperAlreadyCalledIfNotTdzHole) -> usize {
        HashElementHashEqHash_22::call_throw_super_already_called_if_not_tdz_hole(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ThrowSuperNotCalledIfTdzHole, *mut ThrowSuperNotCalledIfTdzHole> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ThrowSuperNotCalledIfTdzHole) -> usize {
        HashElementHashEqHash_22::call_throw_super_not_called_if_tdz_hole(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ToBoolean, *mut ToBoolean> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ToBoolean) -> usize {
        HashElementHashEqHash_22::call_to_boolean(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ToBooleanLogicalNot, *mut ToBooleanLogicalNot> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ToBooleanLogicalNot) -> usize {
        HashElementHashEqHash_22::call_to_boolean_logical_not(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ToName, *mut ToName> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ToName) -> usize { HashElementHashEqHash_22::call_to_name(this, key) }
}

#[cfg(feature = "v8")]
impl Call<*mut ToNumberOrNumeric, *mut ToNumberOrNumeric> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ToNumberOrNumeric) -> usize {
        HashElementHashEqHash_22::call_to_number_or_numeric(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ToObject, *mut ToObject> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ToObject) -> usize {
        HashElementHashEqHash_22::call_to_object(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut ToString, *mut ToString> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut ToString) -> usize {
        HashElementHashEqHash_22::call_to_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut TransitionAndStoreArrayElement, *mut TransitionAndStoreArrayElement> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TransitionAndStoreArrayElement) -> usize {
        HashElementHashEqHash_22::call_transition_and_store_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut TransitionElementsKind, *mut TransitionElementsKind> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TransitionElementsKind) -> usize {
        HashElementHashEqHash_22::call_transition_elements_kind(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut TransitionElementsKindOrCheckMap, *mut TransitionElementsKindOrCheckMap> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TransitionElementsKindOrCheckMap) -> usize {
        HashElementHashEqHash_22::call_transition_elements_kind_or_check_map(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Trap, *mut Trap> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Trap) -> usize { HashElementHashEqHash_22::call_trap(this, key) }
}

#[cfg(feature = "v8")]
impl Call<*mut TruncateCheckedNumberAsSafeIntToInt32, *mut TruncateCheckedNumberAsSafeIntToInt32>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TruncateCheckedNumberAsSafeIntToInt32) -> usize {
        HashElementHashEqHash_22::call_truncate_checked_number_as_safe_int_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut TruncateCheckedNumberOrOddballToInt32, *mut TruncateCheckedNumberOrOddballToInt32>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TruncateCheckedNumberOrOddballToInt32) -> usize {
        HashElementHashEqHash_22::call_truncate_checked_number_or_oddball_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut TruncateFloat64AsSafeIntToInt32, *mut TruncateFloat64AsSafeIntToInt32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TruncateFloat64AsSafeIntToInt32) -> usize {
        HashElementHashEqHash_22::call_truncate_float64_as_safe_int_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut TruncateFloat64ToInt32, *mut TruncateFloat64ToInt32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TruncateFloat64ToInt32) -> usize {
        HashElementHashEqHash_22::call_truncate_float64_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut TruncateHoleyFloat64AsSafeIntToInt32, *mut TruncateHoleyFloat64AsSafeIntToInt32>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TruncateHoleyFloat64AsSafeIntToInt32) -> usize {
        HashElementHashEqHash_22::call_truncate_holey_float64_as_safe_int_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut TruncateHoleyFloat64ToInt32, *mut TruncateHoleyFloat64ToInt32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TruncateHoleyFloat64ToInt32) -> usize {
        HashElementHashEqHash_22::call_truncate_holey_float64_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut TruncateUint32ToInt32, *mut TruncateUint32ToInt32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TruncateUint32ToInt32) -> usize {
        HashElementHashEqHash_22::call_truncate_uint32_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut TruncateUnsafeNumberAsSafeIntToInt32, *mut TruncateUnsafeNumberAsSafeIntToInt32>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TruncateUnsafeNumberAsSafeIntToInt32) -> usize {
        HashElementHashEqHash_22::call_truncate_unsafe_number_as_safe_int_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut TruncateUnsafeNumberOrOddballToInt32, *mut TruncateUnsafeNumberOrOddballToInt32>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TruncateUnsafeNumberOrOddballToInt32) -> usize {
        HashElementHashEqHash_22::call_truncate_unsafe_number_or_oddball_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut TrustedConstant, *mut TrustedConstant> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TrustedConstant) -> usize {
        HashElementHashEqHash_22::call_trusted_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut TurbofanStaticAssert, *mut TurbofanStaticAssert> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut TurbofanStaticAssert) -> usize {
        HashElementHashEqHash_22::call_turbofan_static_assert(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Uint32Constant, *mut Uint32Constant> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Uint32Constant) -> usize {
        HashElementHashEqHash_22::call_uint32_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Uint32ToNumber, *mut Uint32ToNumber> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Uint32ToNumber) -> usize {
        HashElementHashEqHash_22::call_uint32_to_number(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Uint32ToUint8Clamped, *mut Uint32ToUint8Clamped> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Uint32ToUint8Clamped) -> usize {
        HashElementHashEqHash_22::call_uint32_to_uint8_clamped(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut UnsafeFloat64ToHoleyFloat64, *mut UnsafeFloat64ToHoleyFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut UnsafeFloat64ToHoleyFloat64) -> usize {
        HashElementHashEqHash_22::call_unsafe_float64_to_holey_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut UnsafeFloat64ToInt32, *mut UnsafeFloat64ToInt32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut UnsafeFloat64ToInt32) -> usize {
        HashElementHashEqHash_22::call_unsafe_float64_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut UnsafeHoleyFloat64ToFloat64, *mut UnsafeHoleyFloat64ToFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut UnsafeHoleyFloat64ToFloat64) -> usize {
        HashElementHashEqHash_22::call_unsafe_holey_float64_to_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut UnsafeHoleyFloat64ToInt32, *mut UnsafeHoleyFloat64ToInt32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut UnsafeHoleyFloat64ToInt32) -> usize {
        HashElementHashEqHash_22::call_unsafe_holey_float64_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut UnsafeInt32ToUint32, *mut UnsafeInt32ToUint32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut UnsafeInt32ToUint32) -> usize {
        HashElementHashEqHash_22::call_unsafe_int32_to_uint32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut UnsafeNumberOrOddballToFloat64, *mut UnsafeNumberOrOddballToFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut UnsafeNumberOrOddballToFloat64) -> usize {
        HashElementHashEqHash_22::call_unsafe_number_or_oddball_to_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut UnsafeNumberOrOddballToHoleyFloat64, *mut UnsafeNumberOrOddballToHoleyFloat64>
    for HashElementHashEqHash_22
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut UnsafeNumberOrOddballToHoleyFloat64) -> usize {
        HashElementHashEqHash_22::call_unsafe_number_or_oddball_to_holey_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut UnsafeNumberToFloat64, *mut UnsafeNumberToFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut UnsafeNumberToFloat64) -> usize {
        HashElementHashEqHash_22::call_unsafe_number_to_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut UnsafeSmiTagFloat64, *mut UnsafeSmiTagFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut UnsafeSmiTagFloat64) -> usize {
        HashElementHashEqHash_22::call_unsafe_smi_tag_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut UnsafeSmiTagHoleyFloat64, *mut UnsafeSmiTagHoleyFloat64> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut UnsafeSmiTagHoleyFloat64) -> usize {
        HashElementHashEqHash_22::call_unsafe_smi_tag_holey_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut UnsafeSmiTagInt32, *mut UnsafeSmiTagInt32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut UnsafeSmiTagInt32) -> usize {
        HashElementHashEqHash_22::call_unsafe_smi_tag_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut UnsafeSmiTagIntPtr, *mut UnsafeSmiTagIntPtr> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut UnsafeSmiTagIntPtr) -> usize {
        HashElementHashEqHash_22::call_unsafe_smi_tag_int_ptr(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut UnsafeSmiTagUint32, *mut UnsafeSmiTagUint32> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut UnsafeSmiTagUint32) -> usize {
        HashElementHashEqHash_22::call_unsafe_smi_tag_uint32(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut UnsafeSmiUntag, *mut UnsafeSmiUntag> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut UnsafeSmiUntag) -> usize {
        HashElementHashEqHash_22::call_unsafe_smi_untag(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut UnwrapStringWrapper, *mut UnwrapStringWrapper> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut UnwrapStringWrapper) -> usize {
        HashElementHashEqHash_22::call_unwrap_string_wrapper(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut UpdateJSArrayLength, *mut UpdateJSArrayLength> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut UpdateJSArrayLength) -> usize {
        HashElementHashEqHash_22::call_update_js_array_length(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut VirtualObject, *mut VirtualObject> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut VirtualObject) -> usize {
        HashElementHashEqHash_22::call_ptr_3::<VirtualObject>(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*mut Phi, *mut Phi> for HashElementHashEqHash_24 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Phi) -> usize { HashElementHashEqHash_24::call_ptr_3::<Phi>(this, key) }
}

#[cfg(feature = "v8")]
impl Call<*mut WeakMapPrototypeGet, *mut WeakMapPrototypeGet> for HashElementHashEqHash_22 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut WeakMapPrototypeGet) -> usize {
        HashElementHashEqHash_22::call_weak_map_prototype_get(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*const i8, *const i8> for HashElementStringHash {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const i8) -> usize { HashElementStringHash::call_str(this, key) }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    Call_2<
        *const basic_string<i8>,
        *const basic_string<i8>,
        T,
        usize,
        basic_string<i8>,
        *const basic_string<i8>,
        *mut T,
    > for HashElementStringHash
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const basic_string<i8>, p2: *const basic_string<i8>, p3: *mut T) -> usize {
        HashElementStringHash::call_string_string::<T>(this, key, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl Call_3<*const basic_string<i8>, basic_string<i8>, usize, *mut basic_string<i8>, (), ()> for HashElementStringHash {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const basic_string<i8>, p2: *mut basic_string<i8>) -> usize {
        HashElementStringHash::call_string_string_ref(this, key, p2)
    }
}

#[cfg(feature = "v8")]
impl Call<*const basic_string<i8>, basic_string<i8>> for HashElementStringHash {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const basic_string<i8>) -> usize {
        HashElementStringHash::call_string_string_hash(this, key)
    }
}

#[cfg(feature = "redline")]
impl
    Call_2<
        basic_string_view<i8, CharTraitsI8>,
        *const basic_string_view<i8, CharTraitsI8>,
        *mut Binding,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        *const basic_string_view<i8, CharTraitsI8>,
        *mut *mut Binding,
    > for HashElementStringHash
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: basic_string_view<i8, CharTraitsI8>,
        p2: *const basic_string_view<i8, CharTraitsI8>,
        p3: *mut *mut Binding,
    ) -> usize {
        HashElementStringHash::call_string_view_string_view(this, key, p2, p3)
    }
}

#[cfg(feature = "redline")]
impl
    Call_3<
        basic_string_view<i8, CharTraitsI8>,
        basic_string_view<i8, CharTraitsI8>,
        usize,
        *mut basic_string_view<i8, CharTraitsI8>,
        (),
        (),
    > for HashElementStringHash
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: basic_string_view<i8, CharTraitsI8>,
        p2: *mut basic_string_view<i8, CharTraitsI8>,
    ) -> usize {
        HashElementStringHash::call_string_view_string_view_ref(this, key, p2)
    }
}

#[cfg(feature = "v8")]
impl Call<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>> for HashElementStringHash {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: basic_string_view<i8, CharTraitsI8>) -> usize {
        HashElementStringHash::call_string_view_string_hash(this, key)
    }
}

#[cfg(feature = "unittests")]
impl
    Call_2<
        FastTypeIdType,
        *const FastTypeIdType,
        Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
        usize,
        FastTypeIdType,
        *const FastTypeIdType,
        *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    > for HashElementFastTypeIdType
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: FastTypeIdType,
        p2: *const FastTypeIdType,
        p3: *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    ) -> usize {
        HashElementFastTypeIdType::call_2::<
            FastTypeIdType,
            Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
        >(this, key, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl Call_2<WasmCodePointer, *const WasmCodePointer, u32, usize, WasmCodePointer, *const WasmCodePointer, *mut u32>
    for HashElementWasmCodePointer
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: WasmCodePointer, p2: *const WasmCodePointer, p3: *mut u32) -> usize {
        HashElementWasmCodePointer::call_2::<WasmCodePointer, u32>(this, key, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *const MemoryAddress,
        *const MemoryAddress,
        SnapshotTableKeyKeyDataOpIndex,
        usize,
        MemoryAddress,
        *const MemoryAddress,
        *mut SnapshotTableKeyKeyDataOpIndex,
    > for HashElementMemoryAddress
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const MemoryAddress,
        p2: *const MemoryAddress,
        p3: *mut SnapshotTableKeyKeyDataOpIndex,
    ) -> usize {
        HashElementMemoryAddress::call_2::<*const MemoryAddress, SnapshotTableKeyKeyDataOpIndex>(this, key, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl Call<FastTypeIdType, FastTypeIdType> for HashElementFastTypeIdType {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: FastTypeIdType) -> usize {
        HashElementFastTypeIdType::call_5::<FastTypeIdType>(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<WasmCodePointer, WasmCodePointer> for HashElementWasmCodePointer {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: WasmCodePointer) -> usize {
        HashElementWasmCodePointer::call_5::<WasmCodePointer>(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<*const MemoryAddress, MemoryAddress> for HashElementMemoryAddress {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const MemoryAddress) -> usize {
        HashElementMemoryAddress::call_5::<*const MemoryAddress>(this, key)
    }
}

impl<T: Copy, K: Copy> Call_3<T, K, usize, *mut K, (), ()> for HashElement<Hash<K>, true, 0>
where
    MixingHashState: HashWithSeed_2<T, K>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: T, p2: *mut K) -> usize {
        HashElement::<Hash<K>, true, 0>::call_ref::<T>(this, key, p2)
    }
}

#[cfg(feature = "unittests")]
impl Call<*const DictionaryEntry<basic_string<i8>>, DictionaryEntry<basic_string<i8>>> for HashElementString {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const DictionaryEntry<basic_string<i8>>) -> usize {
        HashElementString::call::<*const DictionaryEntry<basic_string<i8>>>(this, key)
    }
}

#[cfg(feature = "unittests")]
impl Call<*const DictionaryEntry<VectorI32Allocator>, DictionaryEntry<VectorI32Allocator>>
    for HashElementI32VectorDictionaryEntryHash
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const DictionaryEntry<VectorI32Allocator>) -> usize {
        HashElementI32VectorDictionaryEntryHash::call::<*const DictionaryEntry<VectorI32Allocator>>(this, key)
    }
}

#[cfg(feature = "unittests")]
impl Call<*const DictionaryEntry<VectorU16Allocator>, DictionaryEntry<VectorU16Allocator>>
    for HashElementU16VectorDictionaryEntryHash
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const DictionaryEntry<VectorU16Allocator>) -> usize {
        HashElementU16VectorDictionaryEntryHash::call::<*const DictionaryEntry<VectorU16Allocator>>(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call<pair<OpIndex, i32>, pair<OpIndex, i32>> for HashElementOpIndexPairHash {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: pair<OpIndex, i32>) -> usize {
        HashElementOpIndexPairHash::call::<pair<OpIndex, i32>>(this, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Call<V<T>, V<T>> for HashElement<Hash<V<T>>, true, 0> {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: V<T>) -> usize {
        HashElement::<Hash<V<T>>, true, 0>::call::<V<T>>(this, key)
    }
}

#[cfg(feature = "unittests")]
impl Call<*const DictionaryEntry<VectorWasmType>, DictionaryEntry<VectorWasmType>>
    for HashElementU8VectorDictionaryEntryHash
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const DictionaryEntry<VectorWasmType>) -> usize {
        HashElementU8VectorDictionaryEntryHash::call_u8_vector_dictionary_entry_u8_vector_dictionary_entry_hash(
            this, key,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Call_2<i32, *const i32, T, usize, i32, *const i32, *mut T> for HashElementI32Hash {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: i32, p2: *const i32, p3: *mut T) -> usize {
        HashElementI32Hash::call_i32_i32::<T>(this, key, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl Call<i32, i32> for HashElementI32Hash {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: i32) -> usize { HashElementI32Hash::call_i32_i32_hash(this, key) }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        pair<OpIndex, i32>,
        *const pair<OpIndex, i32>,
        SnapshotTableKeyMaybeRedundantStoresKeyData,
        usize,
        pair<OpIndex, i32>,
        *const pair<OpIndex, i32>,
        *mut SnapshotTableKeyMaybeRedundantStoresKeyData,
    > for HashElementOpIndexPairHash
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: pair<OpIndex, i32>,
        p2: *const pair<OpIndex, i32>,
        p3: *mut SnapshotTableKeyMaybeRedundantStoresKeyData,
    ) -> usize {
        HashElementOpIndexPairHash::call_3::<SnapshotTableKeyMaybeRedundantStoresKeyData>(this, key, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        V<String>,
        *const V<String>,
        pair<ElidedStringPart, ElidedStringPart>,
        usize,
        V<String>,
        *const V<String>,
        *mut pair<ElidedStringPart, ElidedStringPart>,
    > for HashElementString_2
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: V<String>,
        p2: *const V<String>,
        p3: *mut pair<ElidedStringPart, ElidedStringPart>,
    ) -> usize {
        HashElementString_2::call_3::<pair<ElidedStringPart, ElidedStringPart>>(this, key, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl Call<i8, i8> for HashElementU8Hash {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: i8) -> usize { HashElementU8Hash::call_i8(this, key) }
}

#[cfg(feature = "unittests")]
impl Call<u8, u8> for HashElementU8Hash {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: u8) -> usize { HashElementU8Hash::call_u8_u8_hash(this, key) }
}

#[cfg(feature = "unittests")]
impl Call<i32, i32> for HashElementU32 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: i32) -> usize { HashElementU32::call_i32_u32(this, key) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Call_2<u32, *const u32, T, usize, u32, *const u32, *mut T> for HashElementU32 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: u32, p2: *const u32, p3: *mut T) -> usize {
        HashElementU32::call_u32_u32::<T>(this, key, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl Call<u32, u32> for HashElementU32 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: u32) -> usize { HashElementU32::call_u32_u32_hash(this, key) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Call_2<usize, *const usize, T, usize, usize, *const usize, *mut T> for HashElementUsizeHash {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: usize, p2: *const usize, p3: *mut T) -> usize {
        HashElementUsizeHash::call_usize_usize::<T>(this, key, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl Call<usize, usize> for HashElementUsizeHash {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: usize) -> usize { HashElementUsizeHash::call_usize_usize_hash(this, key) }
}

#[cfg(feature = "unittests")]
impl Call<u16, u16> for HashElementU16Hash {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: u16) -> usize { HashElementU16Hash::call_u16_u16_hash(this, key) }
}

#[cfg(feature = "unittests")]
impl
    Call_2<
        SnapshotScopeId,
        *const SnapshotScopeId,
        *mut SnapshotSourceScopeData,
        usize,
        SnapshotScopeId,
        *const SnapshotScopeId,
        *mut *mut SnapshotSourceScopeData,
    > for HashElementSnapshotScopeId
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: SnapshotScopeId,
        p2: *const SnapshotScopeId,
        p3: *mut *mut SnapshotSourceScopeData,
    ) -> usize {
        HashElementSnapshotScopeId::call_4::<*mut SnapshotSourceScopeData>(this, key, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        BlockIndex,
        *const BlockIndex,
        optional_2<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>,
        usize,
        BlockIndex,
        *const BlockIndex,
        *mut optional_2<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>,
    > for HashElementBlockIndex
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: BlockIndex,
        p2: *const BlockIndex,
        p3: *mut optional_2<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>,
    ) -> usize {
        HashElementBlockIndex::call_4::<optional_2<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>>(
            this, key, p2, p3,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Call_2<OpIndex, *const OpIndex, T, usize, OpIndex, *const OpIndex, *mut T> for HashElementOpIndexHash {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: OpIndex, p2: *const OpIndex, p3: *mut T) -> usize {
        HashElementOpIndexHash::call_4::<T>(this, key, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        ObjectField,
        *const ObjectField,
        SnapshotTableKeyObjectField,
        usize,
        ObjectField,
        *const ObjectField,
        *mut SnapshotTableKeyObjectField,
    > for HashElementObjectField
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: ObjectField,
        p2: *const ObjectField,
        p3: *mut SnapshotTableKeyObjectField,
    ) -> usize {
        HashElementObjectField::call_4::<SnapshotTableKeyObjectField>(this, key, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl Call<SnapshotScopeId, SnapshotScopeId> for HashElementSnapshotScopeId {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: SnapshotScopeId) -> usize { HashElementSnapshotScopeId::call_6(this, key) }
}

#[cfg(feature = "v8")]
impl Call<BlockIndex, BlockIndex> for HashElementBlockIndex {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: BlockIndex) -> usize { HashElementBlockIndex::call_6(this, key) }
}

#[cfg(feature = "v8")]
impl Call<OpIndex, OpIndex> for HashElementOpIndexHash {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: OpIndex) -> usize { HashElementOpIndexHash::call_6(this, key) }
}

#[cfg(feature = "v8")]
impl Call<ObjectField, ObjectField> for HashElementObjectField {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: ObjectField) -> usize { HashElementObjectField::call_6(this, key) }
}

#[cfg(feature = "unittests")]
impl Call_3<*mut DFAState, *mut DFAState, usize, *mut *mut DFAState, (), ()> for HashElementStateHash {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut DFAState, p2: *mut *mut DFAState) -> usize {
        HashElementStateHash::call_dfa_state_dfa_state(this, key, p2)
    }
}

#[cfg(feature = "unittests")]
impl Call_5<DFAState, *mut DFAState> for HashElementStateHash {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut DFAState) -> usize {
        HashElementStateHash::call_dfa_state_state_hash(this, key)
    }
}

#[cfg(feature = "unittests")]
impl Call_3<*mut Prefilter, *mut Prefilter, usize, *mut *mut Prefilter, (), ()> for HashElementPrefilterHash {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Prefilter, p2: *mut *mut Prefilter) -> usize {
        HashElementPrefilterHash::call_prefilter_prefilter(this, key, p2)
    }
}

#[cfg(feature = "unittests")]
impl Call_5<Prefilter, *mut Prefilter> for HashElementPrefilterHash {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut Prefilter) -> usize {
        HashElementPrefilterHash::call_prefilter_prefilter_hash(this, key)
    }
}

#[cfg(feature = "v8")]
impl Call_2<*mut BasePage, *const *mut BasePage, isize, usize, *mut BasePage, *const *mut BasePage, *mut isize>
    for HashElementBasePage
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BasePage, p2: *const *mut BasePage, p3: *mut isize) -> usize {
        HashElementBasePage::call_base_page_base_page_ptr(this, key, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl Call_4<*mut BasePage> for HashElementBasePage {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut BasePage) -> usize {
        HashElementBasePage::call_base_page_base_page_ptr_hash(this, key)
    }
}

#[cfg(feature = "torque_base")]
impl
    Call_2<
        *const pair<usize, *mut Symbol>,
        *const pair<usize, *mut Symbol>,
        SetItem,
        usize,
        pair<usize, *mut Symbol>,
        *const pair<usize, *mut Symbol>,
        *mut SetItem,
    > for HashElementUsizePairHash
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const pair<usize, *mut Symbol>,
        p2: *const pair<usize, *mut Symbol>,
        p3: *mut SetItem,
    ) -> usize {
        HashElementUsizePairHash::call_usize_pair_usize_pair(this, key, p2, p3)
    }
}

#[cfg(feature = "torque_base")]
impl Call_4<*const pair<usize, *mut Symbol>> for HashElementUsizePairHash {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const pair<usize, *mut Symbol>) -> usize {
        HashElementUsizePairHash::call_usize_pair_usize_pair_hash(this, key)
    }
}

#[cfg(feature = "torque_base")]
impl Call_3<*const Item, Item, usize, *mut Item, (), ()> for HashElementItem {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const Item, p2: *mut Item) -> usize {
        HashElementItem::call_item_item_ref(this, key, p2)
    }
}

#[cfg(feature = "torque_base")]
impl Call_4<*const Item> for HashElementItem {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const Item) -> usize { HashElementItem::call_item_item_hash(this, key) }
}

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
pub type HashKeyDFAStateHashEqHash = HashKey<HashEqHash<*mut DFAState>, *mut DFAState, true, 0>;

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

#[cfg(feature = "v8")]
pub type HashKeyStr = HashKey<StringHash, *const i8, true, 0>;

#[cfg(feature = "unittests")]
pub type HashKeyStringBasicString = HashKey<StringHash, basic_string<i8>, true, 0, *const basic_string<i8>>;

#[cfg(feature = "v8")]
pub type HashKeyStringView = HashKey<StringHash, basic_string_view<i8, CharTraitsI8>, true, 0>;

#[cfg(feature = "unittests")]
pub type HashKeyFastTypeIdType = HashKey<Hash<FastTypeIdType>, FastTypeIdType, true, 0>;

#[cfg(feature = "unittests")]
pub type HashKeyStringDictionaryEntry =
    HashKey<HashString, DictionaryEntry<basic_string<i8>>, true, 0, *const DictionaryEntry<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type HashKeyI32VectorDictionaryEntry = HashKey<
    Hash<DictionaryEntry<VectorI32Allocator>>,
    DictionaryEntry<VectorI32Allocator>,
    true,
    0,
    *const DictionaryEntry<VectorI32Allocator>,
>;

#[cfg(feature = "unittests")]
pub type HashKeyU8VectorDictionaryEntry = HashKey<
    Hash<DictionaryEntry<VectorWasmType>>,
    DictionaryEntry<VectorWasmType>,
    true,
    0,
    *const DictionaryEntry<VectorWasmType>,
>;

#[cfg(feature = "unittests")]
pub type HashKeyU16VectorDictionaryEntry = HashKey<
    Hash<DictionaryEntry<VectorU16Allocator>>,
    DictionaryEntry<VectorU16Allocator>,
    true,
    0,
    *const DictionaryEntry<VectorU16Allocator>,
>;

pub type HashKeyI32I32 = HashKey<Hash<i32>, i32, true, 0>;

#[cfg(feature = "v8")]
pub type HashKeyOpIndexPair = HashKey<HashOpIndex, pair<OpIndex, i32>, true, 0>;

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

#[cfg(feature = "unittests")]
pub type HashKeyDFAStateStateHash = HashKey<StateHash, *mut DFAState, false, 8>;

#[cfg(feature = "unittests")]
pub type HashKeyPrefilter = HashKey<PrefilterHash, *mut Prefilter, false, 8>;

#[cfg(feature = "v8")]
pub type HashKeyBasePage = HashKey<hash<*mut BasePage>, *mut BasePage, false, 8>;

#[cfg(feature = "torque_base")]
pub type HashKeyUsizePair = HashKey<HashUsizeSymbol, pair<usize, *mut Symbol>, false, 8>;

#[cfg(feature = "v8")]
pub type HashKeyMutablePage = HashKey<HashMutablePage, *mut MutablePage, false, 8>;

#[cfg(feature = "torque_base")]
pub type HashKeyItem = HashKey<hash<Item>, Item, false, 8, *const Item>;

#[cfg(feature = "v8")]
pub type HashKeyCppGCManagedBase = HashKey<ObjectHasher, Tagged<CppGCManagedBase>, false, 8>;

#[cfg(feature = "v8")]
pub type HashKeyCppHeapExternalObject = HashKey<ObjectHasher, Tagged<CppHeapExternalObject>, false, 8>;

#[cfg(feature = "v8")]
pub type HashKeyExternalString = HashKey<ObjectHasher, Tagged<ExternalString>, false, 8>;

#[cfg(feature = "v8")]
pub type HashKeyHeapObject = HashKey<ObjectHasher, TaggedHeapObject, false, 8>;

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
    pub unsafe fn call_usize(this: *const Self, seed: usize) -> usize
    where
        HashElementStringHash: Call<T, Key>,
    {
        <HashElementStringHash as Call<T, Key>>::call(
            &HashElementStringHash::new(StringHash { _empty: 0 }, seed),
            (*this).key,
        )
    }
}

impl<T: Copy, Key: Copy, U: Copy> HashKey<Hash<T>, Key, true, 0, U> {
    #[inline]
    pub unsafe fn call_usize_2(this: *const Self, seed: usize) -> usize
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
    pub unsafe fn call_usize_3(this: *const Self, seed: usize) -> usize
    where
        HashElement<hash<Key>, false, 8>: Call_4<T>,
    {
        <HashElement<hash<Key>, false, 8> as Call_4<T>>::call(
            &HashElement::<hash<Key>, false, 8>::new_2(hash::<Key> { _empty: 0, _of: std::marker::PhantomData }, seed),
            (*this).key,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HashKey<ObjectHasher, Tagged<T>, false, 8> {
    #[inline]
    pub unsafe fn call_usize_4(this: *const Self, seed: usize) -> usize {
        HashElementObjectHasher::new_2(ObjectHasher { _empty: 0 }, seed).call_tagged::<T>((*this).key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, Key: Copy> minimize_command::Call<usize, usize, 0, (), 0> for HashKey<HashEqHash<T>, Key, true, 0>
where
    HashElement<HashEqHash<T>, true, 0>: Call<Key, Key>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, seed: usize) -> usize { <HashKey<HashEqHash<T>, Key, true, 0>>::call(this, seed) }
}

#[cfg(feature = "v8")]
impl<Key: Copy, T: Copy> minimize_command::Call<usize, usize, 0, (), 0> for HashKey<StringHash, Key, true, 0, T>
where
    HashElementStringHash: Call<T, Key>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashKey::<StringHash, Key, true, 0, T>::call_usize(this, seed)
    }
}

impl<T: Copy, Key: Copy, U: Copy> minimize_command::Call<usize, usize, 0, (), 0> for HashKey<Hash<T>, Key, true, 0, U>
where
    HashElement<Hash<T>, true, 0>: Call<U, Key>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashKey::<Hash<T>, Key, true, 0, U>::call_usize_2(this, seed)
    }
}

#[cfg(feature = "unittests")]
impl minimize_command::Call<usize, usize, 0, (), 0> for HashKeyDFAStateStateHash {
    #[inline(always)]
    unsafe fn call(this: *const Self, seed: usize) -> usize { HashKeyDFAStateStateHash::call_state_hash(this, seed) }
}

#[cfg(feature = "unittests")]
impl minimize_command::Call<usize, usize, 0, (), 0> for HashKeyPrefilter {
    #[inline(always)]
    unsafe fn call(this: *const Self, seed: usize) -> usize { HashKeyPrefilter::call_prefilter_hash(this, seed) }
}

impl<Key: Copy, T: Copy> minimize_command::Call<usize, usize, 0, (), 0> for HashKey<hash<Key>, Key, false, 8, T>
where
    HashElement<hash<Key>, false, 8>: Call_4<T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashKey::<hash<Key>, Key, false, 8, T>::call_usize_3(this, seed)
    }
}

#[cfg(feature = "v8")]
impl minimize_command::Call<usize, usize, 0, (), 0> for HashKeyMutablePage {
    #[inline(always)]
    unsafe fn call(this: *const Self, seed: usize) -> usize { HashKeyMutablePage::call_mutable_page(this, seed) }
}

#[cfg(feature = "v8")]
impl<T: Copy> minimize_command::Call<usize, usize, 0, (), 0> for HashKey<ObjectHasher, Tagged<T>, false, 8> {
    #[inline(always)]
    unsafe fn call(this: *const Self, seed: usize) -> usize {
        <HashKey<ObjectHasher, Tagged<T>, false, 8>>::call_usize_4(this, seed)
    }
}

#[cfg(feature = "v8")]
impl minimize_command::Call<usize, usize, 0, (), 0> for HashKeyHeapObject {
    #[inline(always)]
    unsafe fn call(this: *const Self, seed: usize) -> usize { HashKeyHeapObject::call_object_hasher(this, seed) }
}

/// Variadic arguments equality function that ignore the rest of the arguments.
/// Useful for usage with policy traits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement<K1, KeyEqual, T = K1> {
    pub rhs: T,
    pub _of: std::marker::PhantomData<(K1, KeyEqual)>,
}

#[cfg(feature = "unittests")]
pub type EqualElementFastTypeIdType = EqualElement<FastTypeIdType, equal_to<FastTypeIdType>>;

pub type EqualElementI8 = EqualElement<i8, equal_to<u8>>;

#[cfg(feature = "v8")]
pub type EqualElementHeapObjectHeader = EqualElement<*const HeapObjectHeader, HashEqEq<*const HeapObjectHeader>>;

#[cfg(feature = "v8")]
pub type EqualElementAstRawString = EqualElement<*const AstRawString, HashEqEq<*const AstRawString>>;

#[cfg(feature = "v8")]
pub type EqualElementInstruction = EqualElement<*const Instruction, HashEqEq<*const Instruction>>;

#[cfg(feature = "v8")]
pub type EqualElementAllocateOp = EqualElement<*const AllocateOp, HashEqEq<*const AllocateOp>>;

#[cfg(feature = "v8")]
pub type EqualElementPackNode = EqualElement<*const PackNode, HashEqEq<*const PackNode>>;

#[cfg(feature = "v8")]
pub type EqualElementBasicBlock = EqualElement<*const BasicBlock, HashEqEq<*const BasicBlock>>;

#[cfg(feature = "v8")]
pub type EqualElementNodeBase = EqualElement<*const NodeBase, HashEqEq<*const NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBasePage = EqualElement<*mut BasePage, HashEqEq<*mut BasePage>>;

#[cfg(feature = "v8")]
pub type EqualElementHeapObjectHeader_2 = EqualElement<*mut HeapObjectHeader, HashEqEq<*const HeapObjectHeader>>;

#[cfg(feature = "v8")]
pub type EqualElementHeapObjectHeader_3 = EqualElement<*mut HeapObjectHeader, HashEqEq<*mut HeapObjectHeader>>;

#[cfg(feature = "unittests")]
pub type EqualElementStringDictionaryEntry =
    EqualElement<DictionaryEntry<basic_string<i8>>, EqualToString, *const DictionaryEntry<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type EqualElementI32VectorDictionaryEntry = EqualElement<
    DictionaryEntry<VectorI32Allocator>,
    equal_to<DictionaryEntry<VectorI32Allocator>>,
    *const DictionaryEntry<VectorI32Allocator>,
>;

#[cfg(feature = "unittests")]
pub type EqualElementU8VectorDictionaryEntry = EqualElement<
    DictionaryEntry<VectorWasmType>,
    equal_to<DictionaryEntry<VectorWasmType>>,
    *const DictionaryEntry<VectorWasmType>,
>;

#[cfg(feature = "unittests")]
pub type EqualElementU16VectorDictionaryEntry = EqualElement<
    DictionaryEntry<VectorU16Allocator>,
    equal_to<DictionaryEntry<VectorU16Allocator>>,
    *const DictionaryEntry<VectorU16Allocator>,
>;

pub type EqualElementI32I32 = EqualElement<i32, equal_to<i32>>;

pub type EqualElementI32U32 = EqualElement<i32, equal_to<u32>>;

#[cfg(feature = "unittests")]
pub type EqualElementDFAState = EqualElement<*mut DFAState, HashEqEq<*mut DFAState>>;

#[cfg(feature = "unittests")]
pub type EqualElementRegexp = EqualElement<*mut Regexp, HashEqEq<*mut Regexp>>;

#[cfg(feature = "redline")]
pub type EqualElementBinding = EqualElement<*mut Binding, HashEqEq<*const Binding>>;

#[cfg(feature = "redline")]
pub type EqualElementBinding_2 = EqualElement<*mut Binding, HashEqEq<*mut Binding>>;

#[cfg(feature = "redline")]
pub type EqualElementIdentifier = EqualElement<*mut Identifier, HashEqEq<*const Node>>;

#[cfg(feature = "redline")]
pub type EqualElementNode = EqualElement<*mut Node, HashEqEq<*const Node>>;

#[cfg(feature = "redline")]
pub type EqualElementScope = EqualElement<*mut Scope, HashEqEq<*mut Scope>>;

#[cfg(feature = "v8")]
pub type EqualElementMutrtcvoid = EqualElement<*mut rt::c_void, HashEqEq<*mut Isolate>>;

#[cfg(feature = "torque_base")]
pub type EqualElementUsizePair = EqualElement<pair<usize, *mut Symbol>, EqualToUsize>;

#[cfg(feature = "v8")]
pub type EqualElementOpIndexPair = EqualElement<pair<OpIndex, i32>, EqualToOpIndex>;

#[cfg(feature = "v8")]
pub type EqualElementStringBasicString = EqualElement<basic_string<i8>, StringEq, *const basic_string<i8>>;

#[cfg(feature = "v8")]
pub type EqualElementStringView = EqualElement<basic_string_view<i8, CharTraitsI8>, StringEq>;

pub type EqualElementU8 = EqualElement<u8, equal_to<u8>>;

pub type EqualElementU32 = EqualElement<u32, equal_to<u32>>;

pub type EqualElementUsize = EqualElement<usize, equal_to<usize>>;

pub type EqualElementU16 = EqualElement<u16, equal_to<u16>>;

#[cfg(feature = "unittests")]
pub type EqualElementSnapshotScopeId = EqualElement<SnapshotScopeId, equal_to<SnapshotScopeId>>;

#[cfg(feature = "v8")]
pub type EqualElementIsolate = EqualElement<*mut Isolate, HashEqEq<*mut Isolate>>;

#[cfg(feature = "v8")]
pub type EqualElementMutablePage = EqualElement<*mut MutablePage, HashEqEq<*mut MutablePage>>;

#[cfg(feature = "v8")]
pub type EqualElementNormalPage = EqualElement<*mut NormalPage, HashEqEq<*mut NormalPage>>;

#[cfg(feature = "v8")]
pub type EqualElementCppGCManagedBase = EqualElement<Tagged<CppGCManagedBase>, KeyEqualSafe>;

#[cfg(feature = "v8")]
pub type EqualElementCppHeapExternalObject = EqualElement<Tagged<CppHeapExternalObject>, KeyEqualSafe>;

#[cfg(feature = "v8")]
pub type EqualElementExternalString = EqualElement<Tagged<ExternalString>, KeyEqualSafe>;

#[cfg(feature = "v8")]
pub type EqualElementJSObject = EqualElement<Tagged<JSObject>, KeyEqualSafe>;

#[cfg(feature = "v8")]
pub type EqualElementStringTagged = EqualElement<Tagged<String>, KeyEqualSafe>;

pub type EqualElementWasmCodePointer = EqualElement<WasmCodePointer, equal_to<WasmCodePointer>>;

#[cfg(feature = "v8")]
pub type EqualElementBlock = EqualElement<*mut Block, HashEqEq<*mut Block>>;

#[cfg(feature = "v8")]
pub type EqualElementBlockIndex = EqualElement<BlockIndex, equal_to<BlockIndex>>;

#[cfg(feature = "v8")]
pub type EqualElementMemoryAddress = EqualElement<MemoryAddress, equal_to<MemoryAddress>, *const MemoryAddress>;

#[cfg(feature = "v8")]
pub type EqualElementOpIndex = EqualElement<OpIndex, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type EqualElementStringV = EqualElement<V<String>, equal_to<V<String>>>;

#[cfg(feature = "v8")]
pub type EqualElementNone = EqualElement<V<None_>, equal_to<V<None_>>>;

#[cfg(feature = "v8")]
pub type EqualElementAbort = EqualElement<*mut Abort, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementAllocateElementsArray = EqualElement<*mut AllocateElementsArray, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementAllocationBlock = EqualElement<*mut AllocationBlock, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementArgumentsElements = EqualElement<*mut ArgumentsElements, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementArgumentsLength = EqualElement<*mut ArgumentsLength, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementAssertEscapeAnalysisElided =
    EqualElement<*mut AssertEscapeAnalysisElided, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementAssertInt32 = EqualElement<*mut AssertInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementAssertPeeled = EqualElement<*mut AssertPeeled, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementAssertRangeFloat64 = EqualElement<*mut AssertRangeFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementAssertRangeInt32 = EqualElement<*mut AssertRangeInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementAssumeMap = EqualElement<*mut AssumeMap, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementAssumeType = EqualElement<*mut AssumeType, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBasicBlock_2 = EqualElement<*mut BasicBlock, HashEqEq<*mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type EqualElementBigIntBinaryOperation = EqualElement<*mut BigIntBinaryOperation, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBigIntCompare = EqualElement<*mut BigIntCompare, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBigIntNegate = EqualElement<*mut BigIntNegate, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBranchIfFloat64Compare = EqualElement<*mut BranchIfFloat64Compare, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBranchIfFloat64IsHole = EqualElement<*mut BranchIfFloat64IsHole, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBranchIfFloat64IsUndefinedOrHole =
    EqualElement<*mut BranchIfFloat64IsUndefinedOrHole, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBranchIfFloat64ToBooleanTrue =
    EqualElement<*mut BranchIfFloat64ToBooleanTrue, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBranchIfHoleyFloat64ToBooleanTrue =
    EqualElement<*mut BranchIfHoleyFloat64ToBooleanTrue, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBranchIfInt32BitwiseAndNonZero =
    EqualElement<*mut BranchIfInt32BitwiseAndNonZero, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBranchIfInt32Compare = EqualElement<*mut BranchIfInt32Compare, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBranchIfInt32ToBooleanTrue =
    EqualElement<*mut BranchIfInt32ToBooleanTrue, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBranchIfIntPtrToBooleanTrue =
    EqualElement<*mut BranchIfIntPtrToBooleanTrue, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBranchIfJSReceiver = EqualElement<*mut BranchIfJSReceiver, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBranchIfReferenceEqual = EqualElement<*mut BranchIfReferenceEqual, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBranchIfRootConstant = EqualElement<*mut BranchIfRootConstant, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBranchIfSmi = EqualElement<*mut BranchIfSmi, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBranchIfToBooleanTrue = EqualElement<*mut BranchIfToBooleanTrue, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBranchIfTypedArrayBounds = EqualElement<*mut BranchIfTypedArrayBounds, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBranchIfUint32Compare = EqualElement<*mut BranchIfUint32Compare, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBranchIfUndefinedOrNull = EqualElement<*mut BranchIfUndefinedOrNull, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBranchIfUndetectable = EqualElement<*mut BranchIfUndetectable, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBuiltinStringFromCharCode = EqualElement<*mut BuiltinStringFromCharCode, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementBuiltinStringPrototypeCharCodeOrCodePointAt =
    EqualElement<*mut BuiltinStringPrototypeCharCodeOrCodePointAt, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCall = EqualElement<*mut maglev_ir::Call, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCallBuiltin = EqualElement<*mut CallBuiltin, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCallForwardVarargs = EqualElement<*mut CallForwardVarargs, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCallKnownApiFunction = EqualElement<*mut CallKnownApiFunction, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCallKnownBuiltin = EqualElement<*mut CallKnownBuiltin, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCallKnownJSFunction = EqualElement<*mut CallKnownJSFunction, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCallRuntime = EqualElement<*mut CallRuntime, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCallSelf = EqualElement<*mut CallSelf, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCallWithArrayLike = EqualElement<*mut CallWithArrayLike, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCallWithSpread = EqualElement<*mut CallWithSpread, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementChangeFloat64ToHoleyFloat64 =
    EqualElement<*mut ChangeFloat64ToHoleyFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementChangeInt32ToFloat64 = EqualElement<*mut ChangeInt32ToFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementChangeInt32ToHoleyFloat64 = EqualElement<*mut ChangeInt32ToHoleyFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementChangeIntPtrToFloat64 = EqualElement<*mut ChangeIntPtrToFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementChangeUint32ToFloat64 = EqualElement<*mut ChangeUint32ToFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementChangeUint32ToHoleyFloat64 =
    EqualElement<*mut ChangeUint32ToHoleyFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckCacheIndicesNotCleared =
    EqualElement<*mut CheckCacheIndicesNotCleared, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckConstructResult = EqualElement<*mut CheckConstructResult, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckDerivedConstructResult =
    EqualElement<*mut CheckDerivedConstructResult, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckDetectableCallable = EqualElement<*mut CheckDetectableCallable, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckDynamicValue = EqualElement<*mut CheckDynamicValue, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckFloat64IsSmi = EqualElement<*mut CheckFloat64IsSmi, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckFloat64SameValue = EqualElement<*mut CheckFloat64SameValue, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckHeapObject = EqualElement<*mut CheckHeapObject, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckHoleyFloat64IsSmi = EqualElement<*mut CheckHoleyFloat64IsSmi, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckHoleyFloat64NotHoleOrUndefined =
    EqualElement<*mut CheckHoleyFloat64NotHoleOrUndefined, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckHomomorphicMap = EqualElement<*mut CheckHomomorphicMap, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckInstanceType = EqualElement<*mut CheckInstanceType, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckInt32Condition = EqualElement<*mut CheckInt32Condition, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckInt32IsSmi = EqualElement<*mut CheckInt32IsSmi, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckIntPtrIsSmi = EqualElement<*mut CheckIntPtrIsSmi, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckJSDataViewBounds = EqualElement<*mut CheckJSDataViewBounds, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckJSReceiverOrNullOrUndefined =
    EqualElement<*mut CheckJSReceiverOrNullOrUndefined, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckMaglevType = EqualElement<*mut CheckMaglevType, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckMaps = EqualElement<*mut CheckMaps, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckMapsWithAlreadyLoadedMap =
    EqualElement<*mut CheckMapsWithAlreadyLoadedMap, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckMapsWithMigration = EqualElement<*mut CheckMapsWithMigration, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckMapsWithMigrationAndDeopt =
    EqualElement<*mut CheckMapsWithMigrationAndDeopt, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckNotHole = EqualElement<*mut CheckNotHole, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckNotUndefined = EqualElement<*mut CheckNotUndefined, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckNumber = EqualElement<*mut CheckNumber, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckSmi = EqualElement<*mut CheckSmi, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckString = EqualElement<*mut CheckString, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckStringOrOddball = EqualElement<*mut CheckStringOrOddball, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckStringOrStringWrapper =
    EqualElement<*mut CheckStringOrStringWrapper, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckSymbol = EqualElement<*mut CheckSymbol, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckTypedArrayBounds = EqualElement<*mut CheckTypedArrayBounds, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckTypedArrayValid = EqualElement<*mut CheckTypedArrayValid, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckUint32IsSmi = EqualElement<*mut CheckUint32IsSmi, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckValue = EqualElement<*mut CheckValue, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckValueEqualsInt32 = EqualElement<*mut CheckValueEqualsInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckValueEqualsString = EqualElement<*mut CheckValueEqualsString, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedFloat64ToInt32 = EqualElement<*mut CheckedFloat64ToInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedFloat64ToSmiSizedInt32 =
    EqualElement<*mut CheckedFloat64ToSmiSizedInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedFloat64ToUint32 = EqualElement<*mut CheckedFloat64ToUint32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedHoleyFloat64ToFloat64 =
    EqualElement<*mut CheckedHoleyFloat64ToFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedHoleyFloat64ToInt32 =
    EqualElement<*mut CheckedHoleyFloat64ToInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedHoleyFloat64ToSmiSizedInt32 =
    EqualElement<*mut CheckedHoleyFloat64ToSmiSizedInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedHoleyFloat64ToUint32 =
    EqualElement<*mut CheckedHoleyFloat64ToUint32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedInt32ToUint32 = EqualElement<*mut CheckedInt32ToUint32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedIntPtrToInt32 = EqualElement<*mut CheckedIntPtrToInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedIntPtrToUint32 = EqualElement<*mut CheckedIntPtrToUint32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedInternalizedString = EqualElement<*mut CheckedInternalizedString, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedNumberOrOddballToFloat64 =
    EqualElement<*mut CheckedNumberOrOddballToFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedNumberOrOddballToHoleyFloat64 =
    EqualElement<*mut CheckedNumberOrOddballToHoleyFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedNumberOrOddballToUint8Clamped =
    EqualElement<*mut CheckedNumberOrOddballToUint8Clamped, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedNumberToFloat64 = EqualElement<*mut CheckedNumberToFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedNumberToInt32 = EqualElement<*mut CheckedNumberToInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedObjectToIndex = EqualElement<*mut CheckedObjectToIndex, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedSmiDecrement = EqualElement<*mut CheckedSmiDecrement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedSmiIncrement = EqualElement<*mut CheckedSmiIncrement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedSmiSizedInt32 = EqualElement<*mut CheckedSmiSizedInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedSmiTagFloat64 = EqualElement<*mut CheckedSmiTagFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedSmiTagHoleyFloat64 = EqualElement<*mut CheckedSmiTagHoleyFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedSmiTagInt32 = EqualElement<*mut CheckedSmiTagInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedSmiTagIntPtr = EqualElement<*mut CheckedSmiTagIntPtr, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedSmiTagUint32 = EqualElement<*mut CheckedSmiTagUint32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedSmiUntag = EqualElement<*mut CheckedSmiUntag, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckedUint32ToInt32 = EqualElement<*mut CheckedUint32ToInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCheckpointedJump = EqualElement<*mut CheckpointedJump, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementConsStringMap = EqualElement<*mut ConsStringMap, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementConstantGapMove = EqualElement<*mut ConstantGapMove, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementConstruct = EqualElement<*mut maglev_ir::Construct, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementConstructForwardVarargs = EqualElement<*mut ConstructForwardVarargs, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementConstructWithSpread = EqualElement<*mut ConstructWithSpread, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementConvertHoleToUndefined = EqualElement<*mut ConvertHoleToUndefined, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementConvertReceiver = EqualElement<*mut ConvertReceiver, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCreateArrayLiteral = EqualElement<*mut CreateArrayLiteral, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCreateClosure = EqualElement<*mut CreateClosure, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCreateFastArrayElements = EqualElement<*mut CreateFastArrayElements, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCreateFunctionContext = EqualElement<*mut CreateFunctionContext, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCreateObjectLiteral = EqualElement<*mut CreateObjectLiteral, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCreateRegExpLiteral = EqualElement<*mut CreateRegExpLiteral, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCreateShallowArrayLiteral = EqualElement<*mut CreateShallowArrayLiteral, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementCreateShallowObjectLiteral =
    EqualElement<*mut CreateShallowObjectLiteral, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementDead = EqualElement<*mut Dead, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementDeadValue = EqualElement<*mut DeadValue, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementDebugBreak = EqualElement<*mut DebugBreak, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementDefineKeyedOwnGeneric = EqualElement<*mut DefineKeyedOwnGeneric, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementDefineNamedOwnGeneric = EqualElement<*mut DefineNamedOwnGeneric, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementDeleteProperty = EqualElement<*mut DeleteProperty, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementDeopt = EqualElement<*mut Deopt, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementDeoptFrame = EqualElement<*mut DeoptFrame, HashEqEq<*mut DeoptFrame>>;

#[cfg(feature = "v8")]
pub type EqualElementEnsureWritableFastElements =
    EqualElement<*mut EnsureWritableFastElements, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementExtendPropertiesBackingStore =
    EqualElement<*mut ExtendPropertiesBackingStore, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFastCreateClosure = EqualElement<*mut FastCreateClosure, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64Abs = EqualElement<*mut Float64Abs, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64Add = EqualElement<*mut Float64Add, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64Compare = EqualElement<*mut Float64Compare, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64Constant = EqualElement<*mut Float64Constant, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64CountLeadingZeros = EqualElement<*mut Float64CountLeadingZeros, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64Divide = EqualElement<*mut Float64Divide, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64Exponentiate = EqualElement<*mut Float64Exponentiate, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64Ieee754Binary = EqualElement<*mut Float64Ieee754Binary, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64Ieee754Unary = EqualElement<*mut Float64Ieee754Unary, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64Max = EqualElement<*mut Float64Max, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64Min = EqualElement<*mut Float64Min, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64Modulus = EqualElement<*mut Float64Modulus, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64Multiply = EqualElement<*mut Float64Multiply, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64Negate = EqualElement<*mut Float64Negate, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64Round = EqualElement<*mut Float64Round, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64RoundToFloat32 = EqualElement<*mut Float64RoundToFloat32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64SameValue = EqualElement<*mut Float64SameValue, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64SpeculateSafeAdd = EqualElement<*mut Float64SpeculateSafeAdd, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64Sqrt = EqualElement<*mut Float64Sqrt, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64Subtract = EqualElement<*mut Float64Subtract, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64ToBoolean = EqualElement<*mut Float64ToBoolean, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64ToSilencedFloat64 = EqualElement<*mut Float64ToSilencedFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64ToString = EqualElement<*mut Float64ToString, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64ToTagged = EqualElement<*mut Float64ToTagged, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFloat64ToUint8Clamped = EqualElement<*mut Float64ToUint8Clamped, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementForInNext = EqualElement<*mut ForInNext, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementForInPrepare = EqualElement<*mut ForInPrepare, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFulfillPromise = EqualElement<*mut FulfillPromise, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementFunctionEntryStackCheck = EqualElement<*mut FunctionEntryStackCheck, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGapMove = EqualElement<*mut GapMove, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGeneratorRestoreRegister = EqualElement<*mut GeneratorRestoreRegister, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGeneratorStore = EqualElement<*mut GeneratorStore, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericAdd = EqualElement<*mut GenericAdd, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericBitwiseAnd = EqualElement<*mut GenericBitwiseAnd, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericBitwiseNot = EqualElement<*mut GenericBitwiseNot, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericBitwiseOr = EqualElement<*mut GenericBitwiseOr, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericBitwiseXor = EqualElement<*mut GenericBitwiseXor, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericDecrement = EqualElement<*mut GenericDecrement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericDivide = EqualElement<*mut GenericDivide, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericEqual = EqualElement<*mut GenericEqual, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericExponentiate = EqualElement<*mut GenericExponentiate, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericGreaterThan = EqualElement<*mut GenericGreaterThan, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericGreaterThanOrEqual = EqualElement<*mut GenericGreaterThanOrEqual, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericIncrement = EqualElement<*mut GenericIncrement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericLessThan = EqualElement<*mut GenericLessThan, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericLessThanOrEqual = EqualElement<*mut GenericLessThanOrEqual, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericModulus = EqualElement<*mut GenericModulus, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericMultiply = EqualElement<*mut GenericMultiply, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericNegate = EqualElement<*mut GenericNegate, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericShiftLeft = EqualElement<*mut GenericShiftLeft, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericShiftRight = EqualElement<*mut GenericShiftRight, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericShiftRightLogical = EqualElement<*mut GenericShiftRightLogical, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericStrictEqual = EqualElement<*mut GenericStrictEqual, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGenericSubtract = EqualElement<*mut GenericSubtract, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGetContinuationPreservedEmbedderData =
    EqualElement<*mut GetContinuationPreservedEmbedderData, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGetIterator = EqualElement<*mut GetIterator, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGetKeyedGeneric = EqualElement<*mut GetKeyedGeneric, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGetSecondReturnedValue = EqualElement<*mut GetSecondReturnedValue, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementGetTemplateObject = EqualElement<*mut GetTemplateObject, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementHandleNoHeapWritesInterrupt =
    EqualElement<*mut HandleNoHeapWritesInterrupt, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementHasInPrototypeChain = EqualElement<*mut HasInPrototypeChain, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementHeapConstant = EqualElement<*mut HeapConstant, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementHoleyFloat64Constant = EqualElement<*mut HoleyFloat64Constant, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementHoleyFloat64IsUndefinedOrHole =
    EqualElement<*mut HoleyFloat64IsUndefinedOrHole, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementHoleyFloat64ToTagged = EqualElement<*mut HoleyFloat64ToTagged, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementIdentity = EqualElement<*mut Identity, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInitialValue = EqualElement<*mut InitialValue, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInlinedAllocation = EqualElement<*mut InlinedAllocation, HashEqEq<*mut InlinedAllocation>>;

#[cfg(feature = "v8")]
pub type EqualElementInlinedAllocation_2 = EqualElement<*mut InlinedAllocation, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32AbsWithOverflow = EqualElement<*mut Int32AbsWithOverflow, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32Add = EqualElement<*mut Int32Add, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32AddWithOverflow = EqualElement<*mut Int32AddWithOverflow, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32BitwiseAnd = EqualElement<*mut Int32BitwiseAnd, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32BitwiseNot = EqualElement<*mut Int32BitwiseNot, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32BitwiseOr = EqualElement<*mut Int32BitwiseOr, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32BitwiseXor = EqualElement<*mut Int32BitwiseXor, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32Compare = EqualElement<*mut Int32Compare, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32Constant = EqualElement<*mut Int32Constant, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32CountLeadingZeros = EqualElement<*mut Int32CountLeadingZeros, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32Decrement = EqualElement<*mut Int32Decrement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32DecrementWithOverflow =
    EqualElement<*mut Int32DecrementWithOverflow, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32Divide = EqualElement<*mut Int32Divide, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32DivideWithOverflow = EqualElement<*mut Int32DivideWithOverflow, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32Increment = EqualElement<*mut Int32Increment, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32IncrementWithOverflow =
    EqualElement<*mut Int32IncrementWithOverflow, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32ModulusWithOverflow = EqualElement<*mut Int32ModulusWithOverflow, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32Multiply = EqualElement<*mut Int32Multiply, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32MultiplyOverflownBits =
    EqualElement<*mut Int32MultiplyOverflownBits, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32MultiplyWithOverflow = EqualElement<*mut Int32MultiplyWithOverflow, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32NegateWithOverflow = EqualElement<*mut Int32NegateWithOverflow, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32ShiftLeft = EqualElement<*mut Int32ShiftLeft, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32ShiftRight = EqualElement<*mut Int32ShiftRight, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32ShiftRightLogical = EqualElement<*mut Int32ShiftRightLogical, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32Subtract = EqualElement<*mut Int32Subtract, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32SubtractWithOverflow = EqualElement<*mut Int32SubtractWithOverflow, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32ToBoolean = EqualElement<*mut Int32ToBoolean, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32ToNumber = EqualElement<*mut Int32ToNumber, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32ToString = EqualElement<*mut Int32ToString, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementInt32ToUint8Clamped = EqualElement<*mut Int32ToUint8Clamped, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementIntPtrConstant = EqualElement<*mut IntPtrConstant, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementIntPtrToBoolean = EqualElement<*mut IntPtrToBoolean, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementIntPtrToNumber = EqualElement<*mut IntPtrToNumber, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementJump = EqualElement<*mut Jump, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementJumpLoop = EqualElement<*mut JumpLoop, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadContextSlot = EqualElement<*mut LoadContextSlot, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadContextSlotNoCells = EqualElement<*mut LoadContextSlotNoCells, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadDataViewByteLength = EqualElement<*mut LoadDataViewByteLength, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadDataViewDataPointer = EqualElement<*mut LoadDataViewDataPointer, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadDictionaryField = EqualElement<*mut LoadDictionaryField, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadDoubleConstantTypedArrayElement =
    EqualElement<*mut LoadDoubleConstantTypedArrayElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadDoubleDataViewElement = EqualElement<*mut LoadDoubleDataViewElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadDoubleTypedArrayElement =
    EqualElement<*mut LoadDoubleTypedArrayElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadEnumCacheLength = EqualElement<*mut LoadEnumCacheLength, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadFixedArrayElement = EqualElement<*mut LoadFixedArrayElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadFixedDoubleArrayElement =
    EqualElement<*mut LoadFixedDoubleArrayElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadFloat64 = EqualElement<*mut LoadFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadGlobal = EqualElement<*mut LoadGlobal, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadHoleyFixedDoubleArrayElement =
    EqualElement<*mut LoadHoleyFixedDoubleArrayElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadInt32 = EqualElement<*mut LoadInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadInt32DataViewElement = EqualElement<*mut LoadInt32DataViewElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadNamedFromSuperGeneric = EqualElement<*mut LoadNamedFromSuperGeneric, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadNamedGeneric = EqualElement<*mut LoadNamedGeneric, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadSignedIntConstantTypedArrayElement =
    EqualElement<*mut LoadSignedIntConstantTypedArrayElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadSignedIntTypedArrayElement =
    EqualElement<*mut LoadSignedIntTypedArrayElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadTaggedField = EqualElement<*mut LoadTaggedField, HashEqEq<*mut LoadTaggedField>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadTaggedField_2 = EqualElement<*mut LoadTaggedField, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadTaggedFieldByFieldIndex =
    EqualElement<*mut LoadTaggedFieldByFieldIndex, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadTypedArrayLength = EqualElement<*mut LoadTypedArrayLength, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadUint32DataViewElement = EqualElement<*mut LoadUint32DataViewElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadUnsignedIntConstantTypedArrayElement =
    EqualElement<*mut LoadUnsignedIntConstantTypedArrayElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLoadUnsignedIntTypedArrayElement =
    EqualElement<*mut LoadUnsignedIntTypedArrayElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementLogicalNot = EqualElement<*mut LogicalNot, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementMajorGCForCompilerTesting = EqualElement<*mut MajorGCForCompilerTesting, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementMapPrototypeGet = EqualElement<*mut MapPrototypeGet, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementMapPrototypeGetInt32Key = EqualElement<*mut MapPrototypeGetInt32Key, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementMaybeGrowFastElements = EqualElement<*mut MaybeGrowFastElements, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementMigrateMapIfNeeded = EqualElement<*mut MigrateMapIfNeeded, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementNewConsString = EqualElement<*mut NewConsString, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementNumberToString = EqualElement<*mut NumberToString, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementObjectField = EqualElement<ObjectField, equal_to<ObjectField>>;

#[cfg(feature = "v8")]
pub type EqualElementObjectIsArray = EqualElement<*mut ObjectIsArray, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementPhi = EqualElement<*mut Phi, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementPhi_2 = EqualElement<*mut Phi, HashEqEq<*mut Phi>>;

#[cfg(feature = "v8")]
pub type EqualElementPhi_3 = EqualElement<*mut Phi, HashEqEq<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type EqualElementProcessWasmArgument = EqualElement<*mut ProcessWasmArgument, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementReduceInterruptBudgetForLoop =
    EqualElement<*mut ReduceInterruptBudgetForLoop, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementReduceInterruptBudgetForReturn =
    EqualElement<*mut ReduceInterruptBudgetForReturn, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementRegisterInput = EqualElement<*mut RegisterInput, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementRestLength = EqualElement<*mut RestLength, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementRetain = EqualElement<*mut Retain, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementReturn = EqualElement<*mut Return, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementReturnedValue = EqualElement<*mut ReturnedValue, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementRootConstant = EqualElement<*mut RootConstant, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementSetContinuationPreservedEmbedderData =
    EqualElement<*mut SetContinuationPreservedEmbedderData, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementSetKeyedGeneric = EqualElement<*mut SetKeyedGeneric, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementSetNamedGeneric = EqualElement<*mut SetNamedGeneric, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementSetPendingMessage = EqualElement<*mut SetPendingMessage, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementSetPrototypeHas = EqualElement<*mut SetPrototypeHas, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementSmiConstant = EqualElement<*mut SmiConstant, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementSmiToString = EqualElement<*mut SmiToString, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreContextSlotWithWriteBarrier =
    EqualElement<*mut StoreContextSlotWithWriteBarrier, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreDoubleConstantTypedArrayElement =
    EqualElement<*mut StoreDoubleConstantTypedArrayElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreDoubleDataViewElement =
    EqualElement<*mut StoreDoubleDataViewElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreDoubleTypedArrayElement =
    EqualElement<*mut StoreDoubleTypedArrayElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreFixedArrayElementNoWriteBarrier =
    EqualElement<*mut StoreFixedArrayElementNoWriteBarrier, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreFixedArrayElementWithWriteBarrier =
    EqualElement<*mut StoreFixedArrayElementWithWriteBarrier, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreFixedDoubleArrayElement =
    EqualElement<*mut StoreFixedDoubleArrayElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreFixedDoubleArrayHole = EqualElement<*mut StoreFixedDoubleArrayHole, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreFixedHoleyDoubleArrayElement =
    EqualElement<*mut StoreFixedHoleyDoubleArrayElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreFloat64 = EqualElement<*mut StoreFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreFloat64ContextCell = EqualElement<*mut StoreFloat64ContextCell, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreGlobal = EqualElement<*mut StoreGlobal, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreInArrayLiteralGeneric =
    EqualElement<*mut StoreInArrayLiteralGeneric, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreInt32 = EqualElement<*mut StoreInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreInt32ContextCell = EqualElement<*mut StoreInt32ContextCell, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreInt32DataViewElement = EqualElement<*mut StoreInt32DataViewElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreIntConstantTypedArrayElement =
    EqualElement<*mut StoreIntConstantTypedArrayElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreIntTypedArrayElement = EqualElement<*mut StoreIntTypedArrayElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreMap = EqualElement<*mut StoreMap, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreSmiContextCell = EqualElement<*mut StoreSmiContextCell, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreTaggedFieldNoWriteBarrier =
    EqualElement<*mut StoreTaggedFieldNoWriteBarrier, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreTaggedFieldWithWriteBarrier =
    EqualElement<*mut StoreTaggedFieldWithWriteBarrier, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStoreTrustedPointerFieldWithWriteBarrier =
    EqualElement<*mut StoreTrustedPointerFieldWithWriteBarrier, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStringAt = EqualElement<*mut StringAt, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStringConcat = EqualElement<*mut StringConcat, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStringEqual = EqualElement<*mut StringEqual, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStringIndexOf = EqualElement<*mut StringIndexOf, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStringLength = EqualElement<*mut StringLength, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStringLocaleCompareIntl = EqualElement<*mut StringLocaleCompareIntl, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStringSlice = EqualElement<*mut StringSlice, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementStringSubstring = EqualElement<*mut StringSubstring, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementSwitch = EqualElement<*mut Switch, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTaggedCountLeadingZeros = EqualElement<*mut TaggedCountLeadingZeros, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTaggedEqual = EqualElement<*mut TaggedEqual, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTaggedIndexConstant = EqualElement<*mut TaggedIndexConstant, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTaggedNotEqual = EqualElement<*mut TaggedNotEqual, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTestInstanceOf = EqualElement<*mut TestInstanceOf, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTestTypeOf = EqualElement<*mut TestTypeOf, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTestUndetectable = EqualElement<*mut TestUndetectable, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementThrow = EqualElement<*mut Throw, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementThrowIfNotCallable = EqualElement<*mut ThrowIfNotCallable, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementThrowIfNotSuperConstructor =
    EqualElement<*mut ThrowIfNotSuperConstructor, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementThrowReferenceErrorIfTdzHole =
    EqualElement<*mut ThrowReferenceErrorIfTdzHole, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementThrowSuperAlreadyCalledIfNotTdzHole =
    EqualElement<*mut ThrowSuperAlreadyCalledIfNotTdzHole, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementThrowSuperNotCalledIfTdzHole =
    EqualElement<*mut ThrowSuperNotCalledIfTdzHole, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementToBoolean = EqualElement<*mut ToBoolean, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementToBooleanLogicalNot = EqualElement<*mut ToBooleanLogicalNot, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementToName = EqualElement<*mut ToName, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementToNumberOrNumeric = EqualElement<*mut ToNumberOrNumeric, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementToObject = EqualElement<*mut ToObject, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementToString = EqualElement<*mut ToString, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTransitionAndStoreArrayElement =
    EqualElement<*mut TransitionAndStoreArrayElement, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTransitionElementsKind = EqualElement<*mut TransitionElementsKind, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTransitionElementsKindOrCheckMap =
    EqualElement<*mut TransitionElementsKindOrCheckMap, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTrap = EqualElement<*mut Trap, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTruncateCheckedNumberAsSafeIntToInt32 =
    EqualElement<*mut TruncateCheckedNumberAsSafeIntToInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTruncateCheckedNumberOrOddballToInt32 =
    EqualElement<*mut TruncateCheckedNumberOrOddballToInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTruncateFloat64AsSafeIntToInt32 =
    EqualElement<*mut TruncateFloat64AsSafeIntToInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTruncateFloat64ToInt32 = EqualElement<*mut TruncateFloat64ToInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTruncateHoleyFloat64AsSafeIntToInt32 =
    EqualElement<*mut TruncateHoleyFloat64AsSafeIntToInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTruncateHoleyFloat64ToInt32 =
    EqualElement<*mut TruncateHoleyFloat64ToInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTruncateUint32ToInt32 = EqualElement<*mut TruncateUint32ToInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTruncateUnsafeNumberAsSafeIntToInt32 =
    EqualElement<*mut TruncateUnsafeNumberAsSafeIntToInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTruncateUnsafeNumberOrOddballToInt32 =
    EqualElement<*mut TruncateUnsafeNumberOrOddballToInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTrustedConstant = EqualElement<*mut TrustedConstant, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementTurbofanStaticAssert = EqualElement<*mut TurbofanStaticAssert, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementUint32Constant = EqualElement<*mut Uint32Constant, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementUint32ToNumber = EqualElement<*mut Uint32ToNumber, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementUint32ToUint8Clamped = EqualElement<*mut Uint32ToUint8Clamped, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementUnsafeFloat64ToHoleyFloat64 =
    EqualElement<*mut UnsafeFloat64ToHoleyFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementUnsafeFloat64ToInt32 = EqualElement<*mut UnsafeFloat64ToInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementUnsafeHoleyFloat64ToFloat64 =
    EqualElement<*mut UnsafeHoleyFloat64ToFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementUnsafeHoleyFloat64ToInt32 = EqualElement<*mut UnsafeHoleyFloat64ToInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementUnsafeInt32ToUint32 = EqualElement<*mut UnsafeInt32ToUint32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementUnsafeNumberOrOddballToFloat64 =
    EqualElement<*mut UnsafeNumberOrOddballToFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementUnsafeNumberOrOddballToHoleyFloat64 =
    EqualElement<*mut UnsafeNumberOrOddballToHoleyFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementUnsafeNumberToFloat64 = EqualElement<*mut UnsafeNumberToFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementUnsafeSmiTagFloat64 = EqualElement<*mut UnsafeSmiTagFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementUnsafeSmiTagHoleyFloat64 = EqualElement<*mut UnsafeSmiTagHoleyFloat64, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementUnsafeSmiTagInt32 = EqualElement<*mut UnsafeSmiTagInt32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementUnsafeSmiTagIntPtr = EqualElement<*mut UnsafeSmiTagIntPtr, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementUnsafeSmiTagUint32 = EqualElement<*mut UnsafeSmiTagUint32, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementUnsafeSmiUntag = EqualElement<*mut UnsafeSmiUntag, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementUnwrapStringWrapper = EqualElement<*mut UnwrapStringWrapper, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementUpdateJSArrayLength = EqualElement<*mut UpdateJSArrayLength, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementValueNode = EqualElement<*mut ValueNode, HashEqEq<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type EqualElementVirtualObject = EqualElement<*mut VirtualObject, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type EqualElementVirtualObject_2 = EqualElement<*mut VirtualObject, HashEqEq<*mut VirtualObject>>;

#[cfg(feature = "v8")]
pub type EqualElementWeakMapPrototypeGet = EqualElement<*mut WeakMapPrototypeGet, HashEqEq<*mut NodeBase>>;

#[cfg(feature = "torque_base")]
pub type EqualElementItem = EqualElement<Item, equal_to<Item>, *const Item>;

#[cfg(feature = "v8")]
impl<T: Copy> EqualElement<*const T, HashEqEq<*const T>> {
    #[inline]
    pub unsafe fn call_ptr_ref(this: *const Self, lhs: *const T, p2: *mut *const T) -> bool {
        return HashEqEq::<*const T> { _empty: 0, _of: std::marker::PhantomData }.call_ptr(lhs, (*this).rhs);
    }

    #[inline]
    pub unsafe fn call_ptr<U: Copy>(this: *const Self, lhs: *const T, p2: *const *const T, p3: *mut U) -> bool {
        return HashEqEq::<*const T> { _empty: 0, _of: std::marker::PhantomData }.call_ptr(lhs, (*this).rhs);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> EqualElement<*mut T, HashEqEq<*mut U>> {
    #[inline]
    pub unsafe fn call<V: Copy>(this: *const Self, lhs: *mut U, p2: *const *mut U, p3: *mut V) -> bool {
        return HashEqEq::<*mut U> { _empty: 0, _of: std::marker::PhantomData }.call::<T>(lhs, (*this).rhs);
    }

    #[inline]
    pub unsafe fn call_ptr_ref_3(this: *const Self, lhs: *mut U, p2: *mut *mut U) -> bool {
        return HashEqEq::<*mut U> { _empty: 0, _of: std::marker::PhantomData }.call::<T>(lhs, (*this).rhs);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> EqualElement<*mut T, HashEqEq<*const T>> {
    #[inline]
    pub unsafe fn call_ptr_ref_2(this: *const Self, lhs: *const T, p2: *mut *const T) -> bool {
        return HashEqEq::<*const T> { _empty: 0, _of: std::marker::PhantomData }.call_ptr_2(lhs, (*this).rhs);
    }

    #[inline]
    pub unsafe fn call_ptr_2<U: Copy>(this: *const Self, lhs: *const T, p2: *const *const T, p3: *mut U) -> bool {
        return HashEqEq::<*const T> { _empty: 0, _of: std::marker::PhantomData }.call_ptr_2(lhs, (*this).rhs);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> EqualElement<DictionaryEntry<T>, equal_to<DictionaryEntry<T>>, *const DictionaryEntry<T>> {
    #[inline]
    pub unsafe fn call_dictionary_entry_ref(
        this: *const Self,
        lhs: *const DictionaryEntry<T>,
        p2: *mut DictionaryEntry<T>,
    ) -> bool
    where
        *const DictionaryEntry<T>: Eq<T>,
    {
        return equal_to::<DictionaryEntry<T>> { _empty: 0, _of: std::marker::PhantomData }
            .call_4::<*const DictionaryEntry<T>, T>(lhs, (*this).rhs);
    }
}

impl EqualElementI32I32 {
    #[inline]
    pub unsafe fn call_i32<T: Copy>(this: *const Self, lhs: i32, p2: *const i32, p3: *mut T) -> bool {
        return equal_to::<i32> { _empty: 0, _of: std::marker::PhantomData }.call_5(lhs, (*this).rhs);
    }
}

#[cfg(feature = "v8")]
impl EqualElementMutrtcvoid {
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
    pub unsafe fn call_pair<V: Copy>(this: *const Self, lhs: pair<T, U>, p2: *const pair<T, U>, p3: *mut V) -> bool
    where
        pair<T, U>: utility::Eq<T, U>,
    {
        return equal_to::<pair<T, U>> { _empty: 0, _of: std::marker::PhantomData }.call_pair(lhs, (*this).rhs);
    }
}

#[cfg(feature = "v8")]
impl EqualElementStringView {
    #[inline]
    pub unsafe fn call_string<T: Copy>(
        self,
        lhs: *const basic_string<i8>,
        p2: *const basic_string<i8>,
        p3: *mut T,
    ) -> bool {
        return StringEq { _empty: 0 }.call(<basic_string<i8>>::to_string_view(lhs), self.rhs);
    }
}

impl EqualElementU32 {
    #[inline]
    pub unsafe fn call_u32<T: Copy>(this: *const Self, lhs: u32, p2: *const u32, p3: *mut T) -> bool {
        return equal_to::<u32> { _empty: 0, _of: std::marker::PhantomData }.call_5(lhs, (*this).rhs);
    }
}

impl EqualElementUsize {
    #[inline]
    pub unsafe fn call_usize<T: Copy>(this: *const Self, lhs: usize, p2: *const usize, p3: *mut T) -> bool {
        return equal_to::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize(lhs, (*this).rhs);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> EqualElement<Tagged<T>, KeyEqualSafe> {
    #[inline]
    pub unsafe fn call_js_object(
        self,
        lhs: TaggedUnion<UnionCppHeapExternalObject>,
        p2: *mut TaggedUnion<UnionCppHeapExternalObject>,
    ) -> bool {
        return KeyEqualSafe { _empty: 0 }
            .call(TaggedObject::from_tagged_impl(lhs.base.base), TaggedObject::from_tagged_impl(self.rhs.base.base));
    }
}

#[cfg(feature = "v8")]
impl EqualElementOpIndex {
    #[inline]
    pub unsafe fn call_op_index<T: Copy>(this: *const Self, lhs: OpIndex, p2: *const OpIndex, p3: *mut T) -> bool {
        return equal_to::<OpIndex> { _empty: 0, _of: std::marker::PhantomData }.call_op_index(lhs, (*this).rhs);
    }
}

#[cfg(feature = "unittests")]
impl
    Call_2<
        FastTypeIdType,
        *const FastTypeIdType,
        Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
        bool,
        FastTypeIdType,
        *const FastTypeIdType,
        *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    > for EqualElementFastTypeIdType
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: FastTypeIdType,
        p2: *const FastTypeIdType,
        p3: *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    ) -> bool {
        EqualElementFastTypeIdType::call_fast_type_id_type(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Call_3<*const T, *const T, bool, *mut *const T, (), ()> for EqualElement<*const T, HashEqEq<*const T>> {
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *const T, p2: *mut *const T) -> bool {
        <EqualElement<*const T, HashEqEq<*const T>>>::call_ptr_ref(this, lhs, p2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> Call_2<*const T, *const *const T, U, bool, *const T, *const *const T, *mut U>
    for EqualElement<*const T, HashEqEq<*const T>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *const T, p2: *const *const T, p3: *mut U) -> bool {
        <EqualElement<*const T, HashEqEq<*const T>>>::call_ptr::<U>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl Call_2<*mut BasePage, *const *mut BasePage, isize, bool, *mut BasePage, *const *mut BasePage, *mut isize>
    for EqualElementBasePage
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *mut BasePage, p2: *const *mut BasePage, p3: *mut isize) -> bool {
        EqualElementBasePage::call::<isize>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl Call_2<*mut DFAState, *const *mut DFAState, i32, bool, *mut DFAState, *const *mut DFAState, *mut i32>
    for EqualElementDFAState
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *mut DFAState, p2: *const *mut DFAState, p3: *mut i32) -> bool {
        EqualElementDFAState::call::<i32>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl Call_2<*mut Regexp, *const *mut Regexp, i32, bool, *mut Regexp, *const *mut Regexp, *mut i32>
    for EqualElementRegexp
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *mut Regexp, p2: *const *mut Regexp, p3: *mut i32) -> bool {
        EqualElementRegexp::call::<i32>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "redline")]
impl
    Call_2<
        *mut Scope,
        *const *mut Scope,
        FlatHashSetStringView,
        bool,
        *mut Scope,
        *const *mut Scope,
        *mut FlatHashSetStringView,
    > for EqualElementScope
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *mut Scope, p2: *const *mut Scope, p3: *mut FlatHashSetStringView) -> bool {
        EqualElementScope::call::<FlatHashSetStringView>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    Call_2<
        *mut Isolate,
        *const *mut Isolate,
        vector<T, allocator<T>>,
        bool,
        *mut Isolate,
        *const *mut Isolate,
        *mut vector<T, allocator<T>>,
    > for EqualElementIsolate
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut Isolate,
        p2: *const *mut Isolate,
        p3: *mut vector<T, allocator<T>>,
    ) -> bool {
        EqualElementIsolate::call::<vector<T, allocator<T>>>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut MutablePage,
        *const *mut MutablePage,
        UniquePtrTypedSlots,
        bool,
        *mut MutablePage,
        *const *mut MutablePage,
        *mut UniquePtrTypedSlots,
    > for EqualElementMutablePage
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut MutablePage,
        p2: *const *mut MutablePage,
        p3: *mut UniquePtrTypedSlots,
    ) -> bool {
        EqualElementMutablePage::call::<UniquePtrTypedSlots>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl Call_2<*mut Block, *const *mut Block, BlockPhis, bool, *mut Block, *const *mut Block, *mut BlockPhis>
    for EqualElementBlock
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *mut Block, p2: *const *mut Block, p3: *mut BlockPhis) -> bool {
        EqualElementBlock::call::<BlockPhis>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Call_2<*mut BasicBlock, *const *mut BasicBlock, T, bool, *mut BasicBlock, *const *mut BasicBlock, *mut T>
    for EqualElementBasicBlock_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *mut BasicBlock, p2: *const *mut BasicBlock, p3: *mut T) -> bool {
        EqualElementBasicBlock_2::call::<T>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut DeoptFrame,
        *const *mut DeoptFrame,
        pair<bytecode_register::Register, i32>,
        bool,
        *mut DeoptFrame,
        *const *mut DeoptFrame,
        *mut pair<bytecode_register::Register, i32>,
    > for EqualElementDeoptFrame
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut DeoptFrame,
        p2: *const *mut DeoptFrame,
        p3: *mut pair<bytecode_register::Register, i32>,
    ) -> bool {
        EqualElementDeoptFrame::call::<pair<bytecode_register::Register, i32>>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    Call_2<
        *mut InlinedAllocation,
        *const *mut InlinedAllocation,
        T,
        bool,
        *mut InlinedAllocation,
        *const *mut InlinedAllocation,
        *mut T,
    > for EqualElementInlinedAllocation
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut InlinedAllocation,
        p2: *const *mut InlinedAllocation,
        p3: *mut T,
    ) -> bool {
        EqualElementInlinedAllocation::call::<T>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut LoadTaggedField,
        *const *mut LoadTaggedField,
        *mut ValueNode,
        bool,
        *mut LoadTaggedField,
        *const *mut LoadTaggedField,
        *mut *mut ValueNode,
    > for EqualElementLoadTaggedField
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut LoadTaggedField,
        p2: *const *mut LoadTaggedField,
        p3: *mut *mut ValueNode,
    ) -> bool {
        EqualElementLoadTaggedField::call::<*mut ValueNode>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Call_2<*mut Phi, *const *mut Phi, T, bool, *mut Phi, *const *mut Phi, *mut T> for EqualElementPhi_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *mut Phi, p2: *const *mut Phi, p3: *mut T) -> bool {
        EqualElementPhi_2::call::<T>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut ValueNode,
        *const *mut ValueNode,
        *mut ValueNode,
        bool,
        *mut ValueNode,
        *const *mut ValueNode,
        *mut *mut ValueNode,
    > for EqualElementPhi_3
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *mut ValueNode, p2: *const *mut ValueNode, p3: *mut *mut ValueNode) -> bool {
        EqualElementPhi_3::call::<*mut ValueNode>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Call_2<*mut ValueNode, *const *mut ValueNode, T, bool, *mut ValueNode, *const *mut ValueNode, *mut T>
    for EqualElementValueNode
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *mut ValueNode, p2: *const *mut ValueNode, p3: *mut T) -> bool {
        EqualElementValueNode::call::<T>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementVirtualObject
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementVirtualObject::call::<SnapshotTableSnapshot<*mut ValueNode, ObjectField>>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Call_3<*const T, *const T, bool, *mut *const T, (), ()> for EqualElement<*mut T, HashEqEq<*const T>> {
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *const T, p2: *mut *const T) -> bool {
        <EqualElement<*mut T, HashEqEq<*const T>>>::call_ptr_ref_2(this, lhs, p2)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *const HeapObjectHeader,
        *const *const HeapObjectHeader,
        WrapperInfo,
        bool,
        *const HeapObjectHeader,
        *const *const HeapObjectHeader,
        *mut WrapperInfo,
    > for EqualElementHeapObjectHeader_2
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *const HeapObjectHeader,
        p2: *const *const HeapObjectHeader,
        p3: *mut WrapperInfo,
    ) -> bool {
        EqualElementHeapObjectHeader_2::call_ptr_2::<WrapperInfo>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "redline")]
impl Call_2<*const Node, *const *const Node, *mut Node, bool, *const Node, *const *const Node, *mut *mut Node>
    for EqualElementNode
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *const Node, p2: *const *const Node, p3: *mut *mut Node) -> bool {
        EqualElementNode::call_ptr_2::<*mut Node>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl<U: Copy, T: Copy> Call_3<*mut U, *mut U, bool, *mut *mut U, (), ()> for EqualElement<*mut T, HashEqEq<*mut U>> {
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *mut U, p2: *mut *mut U) -> bool {
        <EqualElement<*mut T, HashEqEq<*mut U>>>::call_ptr_ref_3(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Call_3<*const DictionaryEntry<T>, DictionaryEntry<T>, bool, *mut DictionaryEntry<T>, (), ()>
    for EqualElement<DictionaryEntry<T>, equal_to<DictionaryEntry<T>>, *const DictionaryEntry<T>>
where
    *const DictionaryEntry<T>: Eq<T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *const DictionaryEntry<T>, p2: *mut DictionaryEntry<T>) -> bool {
        EqualElement::<DictionaryEntry<T>, equal_to<DictionaryEntry<T>>, *const DictionaryEntry<T>>::call_dictionary_entry_ref(this, lhs, p2)
    }
}

impl<T: Copy> Call_2<i32, *const i32, T, bool, i32, *const i32, *mut T> for EqualElementI32I32 {
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: i32, p2: *const i32, p3: *mut T) -> bool {
        EqualElementI32I32::call_i32::<T>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl Call_3<i32, i32, bool, *mut i32, (), ()> for EqualElementI32I32 {
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: i32, p2: *mut i32) -> bool {
        EqualElementI32I32::call_i32_equal_to(this, lhs, p2)
    }
}

#[cfg(feature = "redline")]
impl Call_2<*const Node, *const *const Node, *mut Node, bool, *const Node, *const *const Node, *mut *mut Node>
    for EqualElementIdentifier
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *const Node, p2: *const *const Node, p3: *mut *mut Node) -> bool {
        EqualElementIdentifier::call_identifier(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    Call_2<
        *mut Isolate,
        *const *mut Isolate,
        vector<T, allocator<T>>,
        bool,
        *mut Isolate,
        *const *mut Isolate,
        *mut vector<T, allocator<T>>,
    > for EqualElementMutrtcvoid
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut Isolate,
        p2: *const *mut Isolate,
        p3: *mut vector<T, allocator<T>>,
    ) -> bool {
        EqualElementMutrtcvoid::call_isolate::<T>(this, lhs, p2, p3)
    }
}

impl<T: Copy, U: Copy, V: Copy> Call_2<pair<T, U>, *const pair<T, U>, V, bool, pair<T, U>, *const pair<T, U>, *mut V>
    for EqualElement<pair<T, U>, equal_to<pair<T, U>>>
where
    pair<T, U>: utility::Eq<T, U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: pair<T, U>, p2: *const pair<T, U>, p3: *mut V) -> bool {
        <EqualElement<pair<T, U>, equal_to<pair<T, U>>>>::call_pair::<V>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl
    Call_2<
        *const basic_string<i8>,
        *const basic_string<i8>,
        pair<Option<unsafe fn()>, Option<unsafe fn()>>,
        bool,
        basic_string<i8>,
        *const basic_string<i8>,
        *mut pair<Option<unsafe fn()>, Option<unsafe fn()>>,
    > for EqualElementStringBasicString
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *const basic_string<i8>,
        p2: *const basic_string<i8>,
        p3: *mut pair<Option<unsafe fn()>, Option<unsafe fn()>>,
    ) -> bool {
        EqualElementStringBasicString::call_string_basic_string(this, lhs, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl Call_3<*const basic_string<i8>, basic_string<i8>, bool, *mut basic_string<i8>, (), ()>
    for EqualElementStringBasicString
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *const basic_string<i8>, p2: *mut basic_string<i8>) -> bool {
        EqualElementStringBasicString::call_string_eq_i8_string(this, lhs, p2)
    }
}

#[cfg(feature = "redline")]
impl
    Call_3<
        basic_string_view<i8, CharTraitsI8>,
        basic_string_view<i8, CharTraitsI8>,
        bool,
        *mut basic_string_view<i8, CharTraitsI8>,
        (),
        (),
    > for EqualElementStringBasicString
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: basic_string_view<i8, CharTraitsI8>,
        p2: *mut basic_string_view<i8, CharTraitsI8>,
    ) -> bool {
        EqualElementStringBasicString::call_string_eq_i8_string_view(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
impl Call_3<u8, u8, bool, *mut u8, (), ()> for EqualElementU8 {
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: u8, p2: *mut u8) -> bool { EqualElementU8::call_u8_equal_to(this, lhs, p2) }
}

impl<T: Copy> Call_2<u32, *const u32, T, bool, u32, *const u32, *mut T> for EqualElementU32 {
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: u32, p2: *const u32, p3: *mut T) -> bool {
        EqualElementU32::call_u32::<T>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl Call_3<u32, u32, bool, *mut u32, (), ()> for EqualElementU32 {
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: u32, p2: *mut u32) -> bool {
        EqualElementU32::call_u32_equal_to(this, lhs, p2)
    }
}

impl<T: Copy> Call_2<usize, *const usize, T, bool, usize, *const usize, *mut T> for EqualElementUsize {
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: usize, p2: *const usize, p3: *mut T) -> bool {
        EqualElementUsize::call_usize::<T>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl Call_3<u16, u16, bool, *mut u16, (), ()> for EqualElementU16 {
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: u16, p2: *mut u16) -> bool { EqualElementU16::call_u16(this, lhs, p2) }
}

#[cfg(feature = "unittests")]
impl
    Call_2<
        SnapshotScopeId,
        *const SnapshotScopeId,
        *mut SnapshotSourceScopeData,
        bool,
        SnapshotScopeId,
        *const SnapshotScopeId,
        *mut *mut SnapshotSourceScopeData,
    > for EqualElementSnapshotScopeId
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: SnapshotScopeId,
        p2: *const SnapshotScopeId,
        p3: *mut *mut SnapshotSourceScopeData,
    ) -> bool {
        EqualElementSnapshotScopeId::call_snapshot_scope_id(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl Call_2<WasmCodePointer, *const WasmCodePointer, u32, bool, WasmCodePointer, *const WasmCodePointer, *mut u32>
    for EqualElementWasmCodePointer
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: WasmCodePointer, p2: *const WasmCodePointer, p3: *mut u32) -> bool {
        EqualElementWasmCodePointer::call_wasm_code_pointer(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        BlockIndex,
        *const BlockIndex,
        optional_2<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>,
        bool,
        BlockIndex,
        *const BlockIndex,
        *mut optional_2<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>,
    > for EqualElementBlockIndex
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: BlockIndex,
        p2: *const BlockIndex,
        p3: *mut optional_2<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>,
    ) -> bool {
        EqualElementBlockIndex::call_block_index(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        MemoryAddress,
        *const MemoryAddress,
        SnapshotTableKeyKeyDataOpIndex,
        bool,
        MemoryAddress,
        *const MemoryAddress,
        *mut SnapshotTableKeyKeyDataOpIndex,
    > for EqualElementMemoryAddress
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: MemoryAddress,
        p2: *const MemoryAddress,
        p3: *mut SnapshotTableKeyKeyDataOpIndex,
    ) -> bool {
        EqualElementMemoryAddress::call_memory_address(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Call_2<OpIndex, *const OpIndex, T, bool, OpIndex, *const OpIndex, *mut T> for EqualElementOpIndex {
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: OpIndex, p2: *const OpIndex, p3: *mut T) -> bool {
        EqualElementOpIndex::call_op_index::<T>(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        V<String>,
        *const V<String>,
        pair<ElidedStringPart, ElidedStringPart>,
        bool,
        V<String>,
        *const V<String>,
        *mut pair<ElidedStringPart, ElidedStringPart>,
    > for EqualElementStringV
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: V<String>,
        p2: *const V<String>,
        p3: *mut pair<ElidedStringPart, ElidedStringPart>,
    ) -> bool {
        EqualElementStringV::call_string(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl Call_3<V<None_>, V<None_>, bool, *mut V<None_>, (), ()> for EqualElementNone {
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: V<None_>, p2: *mut V<None_>) -> bool {
        EqualElementNone::call_none(this, lhs, p2)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementAbort
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementAbort::call_abort(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementAllocateElementsArray
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementAllocateElementsArray::call_allocate_elements_array(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementAllocationBlock
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementAllocationBlock::call_allocation_block(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementArgumentsElements
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementArgumentsElements::call_arguments_elements(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementArgumentsLength
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementArgumentsLength::call_arguments_length(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementAssertEscapeAnalysisElided
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementAssertEscapeAnalysisElided::call_assert_escape_analysis_elided(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementAssertInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementAssertInt32::call_assert_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementAssertPeeled
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementAssertPeeled::call_assert_peeled(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementAssertRangeFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementAssertRangeFloat64::call_assert_range_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementAssertRangeInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementAssertRangeInt32::call_assert_range_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementAssumeMap
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementAssumeMap::call_assume_map(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementAssumeType
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementAssumeType::call_assume_type(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBigIntBinaryOperation
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBigIntBinaryOperation::call_bigint_binary_operation(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBigIntCompare
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBigIntCompare::call_bigint_compare(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBigIntNegate
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBigIntNegate::call_bigint_negate(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBranchIfFloat64Compare
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBranchIfFloat64Compare::call_branch_if_float64_compare(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBranchIfFloat64IsHole
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBranchIfFloat64IsHole::call_branch_if_float64_is_hole(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBranchIfFloat64IsUndefinedOrHole
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBranchIfFloat64IsUndefinedOrHole::call_branch_if_float64_is_undefined_or_hole(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBranchIfFloat64ToBooleanTrue
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBranchIfFloat64ToBooleanTrue::call_branch_if_float64_to_boolean_true(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBranchIfHoleyFloat64ToBooleanTrue
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBranchIfHoleyFloat64ToBooleanTrue::call_branch_if_holey_float64_to_boolean_true(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBranchIfInt32BitwiseAndNonZero
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBranchIfInt32BitwiseAndNonZero::call_branch_if_int32_bitwise_and_non_zero(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBranchIfInt32Compare
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBranchIfInt32Compare::call_branch_if_int32_compare(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBranchIfInt32ToBooleanTrue
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBranchIfInt32ToBooleanTrue::call_branch_if_int32_to_boolean_true(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBranchIfIntPtrToBooleanTrue
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBranchIfIntPtrToBooleanTrue::call_branch_if_int_ptr_to_boolean_true(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBranchIfJSReceiver
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBranchIfJSReceiver::call_branch_if_js_receiver(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBranchIfReferenceEqual
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBranchIfReferenceEqual::call_branch_if_reference_equal(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBranchIfRootConstant
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBranchIfRootConstant::call_branch_if_root_constant(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBranchIfSmi
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBranchIfSmi::call_branch_if_smi(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBranchIfToBooleanTrue
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBranchIfToBooleanTrue::call_branch_if_to_boolean_true(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBranchIfTypedArrayBounds
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBranchIfTypedArrayBounds::call_branch_if_typed_array_bounds(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBranchIfUint32Compare
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBranchIfUint32Compare::call_branch_if_uint32_compare(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBranchIfUndefinedOrNull
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBranchIfUndefinedOrNull::call_branch_if_undefined_or_null(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBranchIfUndetectable
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBranchIfUndetectable::call_branch_if_undetectable(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBuiltinStringFromCharCode
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBuiltinStringFromCharCode::call_builtin_string_from_char_code(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementBuiltinStringPrototypeCharCodeOrCodePointAt
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementBuiltinStringPrototypeCharCodeOrCodePointAt::call_builtin_string_prototype_char_code_or_code_point_at(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCall
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCall::call_call(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCallBuiltin
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCallBuiltin::call_call_builtin(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCallForwardVarargs
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCallForwardVarargs::call_call_forward_varargs(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCallKnownApiFunction
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCallKnownApiFunction::call_call_known_api_function(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCallKnownBuiltin
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCallKnownBuiltin::call_call_known_builtin(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCallKnownJSFunction
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCallKnownJSFunction::call_call_known_js_function(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCallRuntime
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCallRuntime::call_call_runtime(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCallSelf
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCallSelf::call_call_self(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCallWithArrayLike
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCallWithArrayLike::call_call_with_array_like(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCallWithSpread
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCallWithSpread::call_call_with_spread(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementChangeFloat64ToHoleyFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementChangeFloat64ToHoleyFloat64::call_change_float64_to_holey_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementChangeInt32ToFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementChangeInt32ToFloat64::call_change_int32_to_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementChangeInt32ToHoleyFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementChangeInt32ToHoleyFloat64::call_change_int32_to_holey_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementChangeIntPtrToFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementChangeIntPtrToFloat64::call_change_int_ptr_to_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementChangeUint32ToFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementChangeUint32ToFloat64::call_change_uint32_to_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementChangeUint32ToHoleyFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementChangeUint32ToHoleyFloat64::call_change_uint32_to_holey_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckCacheIndicesNotCleared
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckCacheIndicesNotCleared::call_check_cache_indices_not_cleared(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckConstructResult
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckConstructResult::call_check_construct_result(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckDerivedConstructResult
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckDerivedConstructResult::call_check_derived_construct_result(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckDetectableCallable
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckDetectableCallable::call_check_detectable_callable(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckDynamicValue
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckDynamicValue::call_check_dynamic_value(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckFloat64IsSmi
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckFloat64IsSmi::call_check_float64_is_smi(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckFloat64SameValue
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckFloat64SameValue::call_check_float64_same_value(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckHeapObject
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckHeapObject::call_check_heap_object(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckHoleyFloat64IsSmi
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckHoleyFloat64IsSmi::call_check_holey_float64_is_smi(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckHoleyFloat64NotHoleOrUndefined
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckHoleyFloat64NotHoleOrUndefined::call_check_holey_float64_not_hole_or_undefined(
            this, lhs, p2, p3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckHomomorphicMap
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckHomomorphicMap::call_check_homomorphic_map(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckInstanceType
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckInstanceType::call_check_instance_type(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckInt32Condition
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckInt32Condition::call_check_int32_condition(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckInt32IsSmi
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckInt32IsSmi::call_check_int32_is_smi(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckIntPtrIsSmi
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckIntPtrIsSmi::call_check_int_ptr_is_smi(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckJSDataViewBounds
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckJSDataViewBounds::call_check_js_data_view_bounds(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckJSReceiverOrNullOrUndefined
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckJSReceiverOrNullOrUndefined::call_check_js_receiver_or_null_or_undefined(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckMaglevType
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckMaglevType::call_check_maglev_type(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckMaps
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckMaps::call_check_maps(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckMapsWithAlreadyLoadedMap
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckMapsWithAlreadyLoadedMap::call_check_maps_with_already_loaded_map(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckMapsWithMigration
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckMapsWithMigration::call_check_maps_with_migration(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckMapsWithMigrationAndDeopt
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckMapsWithMigrationAndDeopt::call_check_maps_with_migration_and_deopt(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckNotHole
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckNotHole::call_check_not_hole(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckNotUndefined
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckNotUndefined::call_check_not_undefined(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckNumber
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckNumber::call_check_number(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckSmi
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckSmi::call_check_smi(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckString
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckString::call_check_string(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckStringOrOddball
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckStringOrOddball::call_check_string_or_oddball(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckStringOrStringWrapper
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckStringOrStringWrapper::call_check_string_or_string_wrapper(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckSymbol
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckSymbol::call_check_symbol(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckTypedArrayBounds
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckTypedArrayBounds::call_check_typed_array_bounds(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckTypedArrayValid
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckTypedArrayValid::call_check_typed_array_valid(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckUint32IsSmi
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckUint32IsSmi::call_check_uint32_is_smi(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckValue
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckValue::call_check_value(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckValueEqualsInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckValueEqualsInt32::call_check_value_equals_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckValueEqualsString
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckValueEqualsString::call_check_value_equals_string(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedFloat64ToInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedFloat64ToInt32::call_checked_float64_to_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedFloat64ToSmiSizedInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedFloat64ToSmiSizedInt32::call_checked_float64_to_smi_sized_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedFloat64ToUint32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedFloat64ToUint32::call_checked_float64_to_uint32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedHoleyFloat64ToFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedHoleyFloat64ToFloat64::call_checked_holey_float64_to_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedHoleyFloat64ToInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedHoleyFloat64ToInt32::call_checked_holey_float64_to_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedHoleyFloat64ToSmiSizedInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedHoleyFloat64ToSmiSizedInt32::call_checked_holey_float64_to_smi_sized_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedHoleyFloat64ToUint32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedHoleyFloat64ToUint32::call_checked_holey_float64_to_uint32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedInt32ToUint32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedInt32ToUint32::call_checked_int32_to_uint32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedIntPtrToInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedIntPtrToInt32::call_checked_int_ptr_to_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedIntPtrToUint32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedIntPtrToUint32::call_checked_int_ptr_to_uint32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedInternalizedString
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedInternalizedString::call_checked_internalized_string(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedNumberOrOddballToFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedNumberOrOddballToFloat64::call_checked_number_or_oddball_to_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedNumberOrOddballToHoleyFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedNumberOrOddballToHoleyFloat64::call_checked_number_or_oddball_to_holey_float64(
            this, lhs, p2, p3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedNumberOrOddballToUint8Clamped
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedNumberOrOddballToUint8Clamped::call_checked_number_or_oddball_to_uint8_clamped(
            this, lhs, p2, p3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedNumberToFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedNumberToFloat64::call_checked_number_to_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedNumberToInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedNumberToInt32::call_checked_number_to_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedObjectToIndex
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedObjectToIndex::call_checked_object_to_index(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedSmiDecrement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedSmiDecrement::call_checked_smi_decrement(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedSmiIncrement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedSmiIncrement::call_checked_smi_increment(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedSmiSizedInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedSmiSizedInt32::call_checked_smi_sized_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedSmiTagFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedSmiTagFloat64::call_checked_smi_tag_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedSmiTagHoleyFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedSmiTagHoleyFloat64::call_checked_smi_tag_holey_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedSmiTagInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedSmiTagInt32::call_checked_smi_tag_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedSmiTagIntPtr
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedSmiTagIntPtr::call_checked_smi_tag_int_ptr(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedSmiTagUint32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedSmiTagUint32::call_checked_smi_tag_uint32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedSmiUntag
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedSmiUntag::call_checked_smi_untag(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckedUint32ToInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckedUint32ToInt32::call_checked_uint32_to_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCheckpointedJump
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCheckpointedJump::call_checkpointed_jump(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementConsStringMap
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementConsStringMap::call_cons_string_map(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementConstantGapMove
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementConstantGapMove::call_constant_gap_move(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementConstruct
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementConstruct::call_construct(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementConstructForwardVarargs
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementConstructForwardVarargs::call_construct_forward_varargs(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementConstructWithSpread
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementConstructWithSpread::call_construct_with_spread(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementConvertHoleToUndefined
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementConvertHoleToUndefined::call_convert_hole_to_undefined(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementConvertReceiver
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementConvertReceiver::call_convert_receiver(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCreateArrayLiteral
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCreateArrayLiteral::call_create_array_literal(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCreateClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCreateClosure::call_create_closure(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCreateFastArrayElements
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCreateFastArrayElements::call_create_fast_array_elements(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCreateFunctionContext
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCreateFunctionContext::call_create_function_context(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCreateObjectLiteral
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCreateObjectLiteral::call_create_object_literal(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCreateRegExpLiteral
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCreateRegExpLiteral::call_create_regexp_literal(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCreateShallowArrayLiteral
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCreateShallowArrayLiteral::call_create_shallow_array_literal(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementCreateShallowObjectLiteral
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementCreateShallowObjectLiteral::call_create_shallow_object_literal(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementDead
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementDead::call_dead(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementDeadValue
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementDeadValue::call_dead_value(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementDebugBreak
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementDebugBreak::call_debug_break(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementDefineKeyedOwnGeneric
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementDefineKeyedOwnGeneric::call_define_keyed_own_generic(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementDefineNamedOwnGeneric
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementDefineNamedOwnGeneric::call_define_named_own_generic(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementDeleteProperty
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementDeleteProperty::call_delete_property(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementDeopt
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementDeopt::call_deopt(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementEnsureWritableFastElements
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementEnsureWritableFastElements::call_ensure_writable_fast_elements(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementExtendPropertiesBackingStore
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementExtendPropertiesBackingStore::call_extend_properties_backing_store(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFastCreateClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFastCreateClosure::call_fast_create_closure(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64Abs
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64Abs::call_float64_abs(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64Add
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64Add::call_float64_add(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64Compare
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64Compare::call_float64_compare(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64Constant
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64Constant::call_float64_constant(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64CountLeadingZeros
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64CountLeadingZeros::call_float64_count_leading_zeros(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64Divide
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64Divide::call_float64_divide(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64Exponentiate
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64Exponentiate::call_float64_exponentiate(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64Ieee754Binary
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64Ieee754Binary::call_float64_ieee754_binary(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64Ieee754Unary
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64Ieee754Unary::call_float64_ieee754_unary(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64Max
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64Max::call_float64_max(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64Min
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64Min::call_float64_min(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64Modulus
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64Modulus::call_float64_modulus(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64Multiply
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64Multiply::call_float64_multiply(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64Negate
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64Negate::call_float64_negate(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64Round
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64Round::call_float64_round(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64RoundToFloat32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64RoundToFloat32::call_float64_round_to_float32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64SameValue
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64SameValue::call_float64_same_value(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64SpeculateSafeAdd
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64SpeculateSafeAdd::call_float64_speculate_safe_add(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64Sqrt
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64Sqrt::call_float64_sqrt(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64Subtract
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64Subtract::call_float64_subtract(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64ToBoolean
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64ToBoolean::call_float64_to_boolean(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64ToSilencedFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64ToSilencedFloat64::call_float64_to_silenced_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64ToString
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64ToString::call_float64_to_string(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64ToTagged
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64ToTagged::call_float64_to_tagged(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFloat64ToUint8Clamped
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFloat64ToUint8Clamped::call_float64_to_uint8_clamped(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementForInNext
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementForInNext::call_for_in_next(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementForInPrepare
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementForInPrepare::call_for_in_prepare(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFulfillPromise
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFulfillPromise::call_fulfill_promise(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementFunctionEntryStackCheck
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementFunctionEntryStackCheck::call_function_entry_stack_check(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGapMove
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGapMove::call_gap_move(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGeneratorRestoreRegister
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGeneratorRestoreRegister::call_generator_restore_register(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGeneratorStore
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGeneratorStore::call_generator_store(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericAdd
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericAdd::call_generic_add(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericBitwiseAnd
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericBitwiseAnd::call_generic_bitwise_and(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericBitwiseNot
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericBitwiseNot::call_generic_bitwise_not(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericBitwiseOr
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericBitwiseOr::call_generic_bitwise_or(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericBitwiseXor
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericBitwiseXor::call_generic_bitwise_xor(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericDecrement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericDecrement::call_generic_decrement(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericDivide
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericDivide::call_generic_divide(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericEqual
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericEqual::call_generic_equal(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericExponentiate
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericExponentiate::call_generic_exponentiate(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericGreaterThan
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericGreaterThan::call_generic_greater_than(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericGreaterThanOrEqual
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericGreaterThanOrEqual::call_generic_greater_than_or_equal(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericIncrement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericIncrement::call_generic_increment(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericLessThan
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericLessThan::call_generic_less_than(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericLessThanOrEqual
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericLessThanOrEqual::call_generic_less_than_or_equal(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericModulus
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericModulus::call_generic_modulus(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericMultiply
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericMultiply::call_generic_multiply(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericNegate
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericNegate::call_generic_negate(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericShiftLeft
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericShiftLeft::call_generic_shift_left(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericShiftRight
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericShiftRight::call_generic_shift_right(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericShiftRightLogical
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericShiftRightLogical::call_generic_shift_right_logical(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericStrictEqual
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericStrictEqual::call_generic_strict_equal(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGenericSubtract
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGenericSubtract::call_generic_subtract(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGetContinuationPreservedEmbedderData
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGetContinuationPreservedEmbedderData::call_get_continuation_preserved_embedder_data(
            this, lhs, p2, p3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGetIterator
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGetIterator::call_get_iterator(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGetKeyedGeneric
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGetKeyedGeneric::call_get_keyed_generic(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGetSecondReturnedValue
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGetSecondReturnedValue::call_get_second_returned_value(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementGetTemplateObject
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementGetTemplateObject::call_get_template_object(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementHandleNoHeapWritesInterrupt
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementHandleNoHeapWritesInterrupt::call_handle_no_heap_writes_interrupt(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementHasInPrototypeChain
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementHasInPrototypeChain::call_has_in_prototype_chain(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementHeapConstant
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementHeapConstant::call_heap_constant(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementHoleyFloat64Constant
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementHoleyFloat64Constant::call_holey_float64_constant(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementHoleyFloat64IsUndefinedOrHole
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementHoleyFloat64IsUndefinedOrHole::call_holey_float64_is_undefined_or_hole(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementHoleyFloat64ToTagged
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementHoleyFloat64ToTagged::call_holey_float64_to_tagged(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementIdentity
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementIdentity::call_identity(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInitialValue
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInitialValue::call_initial_value(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInlinedAllocation_2
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInlinedAllocation_2::call_inlined_allocation(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32AbsWithOverflow
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32AbsWithOverflow::call_int32_abs_with_overflow(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32Add
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32Add::call_int32_add(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32AddWithOverflow
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32AddWithOverflow::call_int32_add_with_overflow(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32BitwiseAnd
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32BitwiseAnd::call_int32_bitwise_and(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32BitwiseNot
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32BitwiseNot::call_int32_bitwise_not(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32BitwiseOr
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32BitwiseOr::call_int32_bitwise_or(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32BitwiseXor
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32BitwiseXor::call_int32_bitwise_xor(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32Compare
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32Compare::call_int32_compare(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32Constant
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32Constant::call_int32_constant(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32CountLeadingZeros
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32CountLeadingZeros::call_int32_count_leading_zeros(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32Decrement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32Decrement::call_int32_decrement(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32DecrementWithOverflow
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32DecrementWithOverflow::call_int32_decrement_with_overflow(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32Divide
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32Divide::call_int32_divide(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32DivideWithOverflow
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32DivideWithOverflow::call_int32_divide_with_overflow(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32Increment
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32Increment::call_int32_increment(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32IncrementWithOverflow
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32IncrementWithOverflow::call_int32_increment_with_overflow(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32ModulusWithOverflow
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32ModulusWithOverflow::call_int32_modulus_with_overflow(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32Multiply
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32Multiply::call_int32_multiply(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32MultiplyOverflownBits
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32MultiplyOverflownBits::call_int32_multiply_overflown_bits(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32MultiplyWithOverflow
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32MultiplyWithOverflow::call_int32_multiply_with_overflow(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32NegateWithOverflow
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32NegateWithOverflow::call_int32_negate_with_overflow(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32ShiftLeft
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32ShiftLeft::call_int32_shift_left(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32ShiftRight
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32ShiftRight::call_int32_shift_right(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32ShiftRightLogical
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32ShiftRightLogical::call_int32_shift_right_logical(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32Subtract
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32Subtract::call_int32_subtract(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32SubtractWithOverflow
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32SubtractWithOverflow::call_int32_subtract_with_overflow(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32ToBoolean
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32ToBoolean::call_int32_to_boolean(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32ToNumber
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32ToNumber::call_int32_to_number(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32ToString
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32ToString::call_int32_to_string(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementInt32ToUint8Clamped
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementInt32ToUint8Clamped::call_int32_to_uint8_clamped(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementIntPtrConstant
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementIntPtrConstant::call_int_ptr_constant(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementIntPtrToBoolean
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementIntPtrToBoolean::call_int_ptr_to_boolean(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementIntPtrToNumber
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementIntPtrToNumber::call_int_ptr_to_number(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementJump
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementJump::call_jump(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementJumpLoop
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementJumpLoop::call_jump_loop(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadContextSlot
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadContextSlot::call_load_context_slot(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadContextSlotNoCells
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadContextSlotNoCells::call_load_context_slot_no_cells(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadDataViewByteLength
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadDataViewByteLength::call_load_data_view_byte_length(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadDataViewDataPointer
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadDataViewDataPointer::call_load_data_view_data_pointer(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadDictionaryField
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadDictionaryField::call_load_dictionary_field(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadDoubleConstantTypedArrayElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadDoubleConstantTypedArrayElement::call_load_double_constant_typed_array_element(
            this, lhs, p2, p3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadDoubleDataViewElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadDoubleDataViewElement::call_load_double_data_view_element(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadDoubleTypedArrayElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadDoubleTypedArrayElement::call_load_double_typed_array_element(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadEnumCacheLength
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadEnumCacheLength::call_load_enum_cache_length(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadFixedArrayElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadFixedArrayElement::call_load_fixed_array_element(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadFixedDoubleArrayElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadFixedDoubleArrayElement::call_load_fixed_double_array_element(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadFloat64::call_load_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadGlobal
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadGlobal::call_load_global(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadHoleyFixedDoubleArrayElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadHoleyFixedDoubleArrayElement::call_load_holey_fixed_double_array_element(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadInt32::call_load_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadInt32DataViewElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadInt32DataViewElement::call_load_int32_data_view_element(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadNamedFromSuperGeneric
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadNamedFromSuperGeneric::call_load_named_from_super_generic(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadNamedGeneric
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadNamedGeneric::call_load_named_generic(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadSignedIntConstantTypedArrayElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadSignedIntConstantTypedArrayElement::call_load_signed_int_constant_typed_array_element(
            this, lhs, p2, p3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadSignedIntTypedArrayElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadSignedIntTypedArrayElement::call_load_signed_int_typed_array_element(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadTaggedField_2
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadTaggedField_2::call_load_tagged_field(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadTaggedFieldByFieldIndex
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadTaggedFieldByFieldIndex::call_load_tagged_field_by_field_index(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadTypedArrayLength
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadTypedArrayLength::call_load_typed_array_length(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadUint32DataViewElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadUint32DataViewElement::call_load_uint32_data_view_element(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadUnsignedIntConstantTypedArrayElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadUnsignedIntConstantTypedArrayElement::call_load_unsigned_int_constant_typed_array_element(
            this, lhs, p2, p3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLoadUnsignedIntTypedArrayElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLoadUnsignedIntTypedArrayElement::call_load_unsigned_int_typed_array_element(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementLogicalNot
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementLogicalNot::call_logical_not(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementMajorGCForCompilerTesting
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementMajorGCForCompilerTesting::call_major_gc_for_compiler_testing(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementMapPrototypeGet
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementMapPrototypeGet::call_map_prototype_get(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementMapPrototypeGetInt32Key
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementMapPrototypeGetInt32Key::call_map_prototype_get_int32_key(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementMaybeGrowFastElements
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementMaybeGrowFastElements::call_maybe_grow_fast_elements(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementMigrateMapIfNeeded
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementMigrateMapIfNeeded::call_migrate_map_if_needed(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementNewConsString
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementNewConsString::call_new_cons_string(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementNumberToString
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementNumberToString::call_number_to_string(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        ObjectField,
        *const ObjectField,
        SnapshotTableKeyObjectField,
        bool,
        ObjectField,
        *const ObjectField,
        *mut SnapshotTableKeyObjectField,
    > for EqualElementObjectField
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: ObjectField,
        p2: *const ObjectField,
        p3: *mut SnapshotTableKeyObjectField,
    ) -> bool {
        EqualElementObjectField::call_object_field(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementObjectIsArray
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementObjectIsArray::call_object_is_array(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementPhi
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementPhi::call_phi(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementProcessWasmArgument
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementProcessWasmArgument::call_process_wasm_argument(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementReduceInterruptBudgetForLoop
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementReduceInterruptBudgetForLoop::call_reduce_interrupt_budget_for_loop(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementReduceInterruptBudgetForReturn
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementReduceInterruptBudgetForReturn::call_reduce_interrupt_budget_for_return(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementRegisterInput
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementRegisterInput::call_register_input(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementRestLength
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementRestLength::call_rest_length(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementRetain
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementRetain::call_retain(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementReturn
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementReturn::call_return(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementReturnedValue
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementReturnedValue::call_returned_value(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementRootConstant
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementRootConstant::call_root_constant(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementSetContinuationPreservedEmbedderData
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementSetContinuationPreservedEmbedderData::call_set_continuation_preserved_embedder_data(
            this, lhs, p2, p3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementSetKeyedGeneric
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementSetKeyedGeneric::call_set_keyed_generic(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementSetNamedGeneric
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementSetNamedGeneric::call_set_named_generic(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementSetPendingMessage
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementSetPendingMessage::call_set_pending_message(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementSetPrototypeHas
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementSetPrototypeHas::call_set_prototype_has(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementSmiConstant
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementSmiConstant::call_smi_constant(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementSmiToString
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementSmiToString::call_smi_to_string(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreContextSlotWithWriteBarrier
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreContextSlotWithWriteBarrier::call_store_context_slot_with_write_barrier(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreDoubleConstantTypedArrayElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreDoubleConstantTypedArrayElement::call_store_double_constant_typed_array_element(
            this, lhs, p2, p3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreDoubleDataViewElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreDoubleDataViewElement::call_store_double_data_view_element(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreDoubleTypedArrayElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreDoubleTypedArrayElement::call_store_double_typed_array_element(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreFixedArrayElementNoWriteBarrier
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreFixedArrayElementNoWriteBarrier::call_store_fixed_array_element_no_write_barrier(
            this, lhs, p2, p3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreFixedArrayElementWithWriteBarrier
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreFixedArrayElementWithWriteBarrier::call_store_fixed_array_element_with_write_barrier(
            this, lhs, p2, p3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreFixedDoubleArrayElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreFixedDoubleArrayElement::call_store_fixed_double_array_element(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreFixedDoubleArrayHole
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreFixedDoubleArrayHole::call_store_fixed_double_array_hole(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreFixedHoleyDoubleArrayElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreFixedHoleyDoubleArrayElement::call_store_fixed_holey_double_array_element(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreFloat64::call_store_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreFloat64ContextCell
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreFloat64ContextCell::call_store_float64_context_cell(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreGlobal
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreGlobal::call_store_global(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreInArrayLiteralGeneric
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreInArrayLiteralGeneric::call_store_in_array_literal_generic(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreInt32::call_store_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreInt32ContextCell
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreInt32ContextCell::call_store_int32_context_cell(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreInt32DataViewElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreInt32DataViewElement::call_store_int32_data_view_element(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreIntConstantTypedArrayElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreIntConstantTypedArrayElement::call_store_int_constant_typed_array_element(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreIntTypedArrayElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreIntTypedArrayElement::call_store_int_typed_array_element(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreMap
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreMap::call_store_map(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreSmiContextCell
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreSmiContextCell::call_store_smi_context_cell(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreTaggedFieldNoWriteBarrier
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreTaggedFieldNoWriteBarrier::call_store_tagged_field_no_write_barrier(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreTaggedFieldWithWriteBarrier
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreTaggedFieldWithWriteBarrier::call_store_tagged_field_with_write_barrier(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStoreTrustedPointerFieldWithWriteBarrier
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStoreTrustedPointerFieldWithWriteBarrier::call_store_trusted_pointer_field_with_write_barrier(
            this, lhs, p2, p3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStringAt
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStringAt::call_string_at(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStringConcat
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStringConcat::call_string_concat(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStringEqual
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStringEqual::call_string_equal(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStringIndexOf
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStringIndexOf::call_string_index_of(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStringLength
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStringLength::call_string_length(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStringLocaleCompareIntl
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStringLocaleCompareIntl::call_string_locale_compare_intl(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStringSlice
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStringSlice::call_string_slice(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementStringSubstring
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementStringSubstring::call_string_substring(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementSwitch
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementSwitch::call_switch(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTaggedCountLeadingZeros
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTaggedCountLeadingZeros::call_tagged_count_leading_zeros(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTaggedEqual
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTaggedEqual::call_tagged_equal(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTaggedIndexConstant
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTaggedIndexConstant::call_tagged_index_constant(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTaggedNotEqual
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTaggedNotEqual::call_tagged_not_equal(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTestInstanceOf
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTestInstanceOf::call_test_instance_of(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTestTypeOf
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTestTypeOf::call_test_type_of(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTestUndetectable
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTestUndetectable::call_test_undetectable(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementThrow
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementThrow::call_throw(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementThrowIfNotCallable
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementThrowIfNotCallable::call_throw_if_not_callable(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementThrowIfNotSuperConstructor
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementThrowIfNotSuperConstructor::call_throw_if_not_super_constructor(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementThrowReferenceErrorIfTdzHole
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementThrowReferenceErrorIfTdzHole::call_throw_reference_error_if_tdz_hole(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementThrowSuperAlreadyCalledIfNotTdzHole
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementThrowSuperAlreadyCalledIfNotTdzHole::call_throw_super_already_called_if_not_tdz_hole(
            this, lhs, p2, p3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementThrowSuperNotCalledIfTdzHole
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementThrowSuperNotCalledIfTdzHole::call_throw_super_not_called_if_tdz_hole(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementToBoolean
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementToBoolean::call_to_boolean(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementToBooleanLogicalNot
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementToBooleanLogicalNot::call_to_boolean_logical_not(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementToName
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementToName::call_to_name(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementToNumberOrNumeric
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementToNumberOrNumeric::call_to_number_or_numeric(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementToObject
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementToObject::call_to_object(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementToString
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementToString::call_to_string(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTransitionAndStoreArrayElement
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTransitionAndStoreArrayElement::call_transition_and_store_array_element(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTransitionElementsKind
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTransitionElementsKind::call_transition_elements_kind(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTransitionElementsKindOrCheckMap
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTransitionElementsKindOrCheckMap::call_transition_elements_kind_or_check_map(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTrap
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTrap::call_trap(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTruncateCheckedNumberAsSafeIntToInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTruncateCheckedNumberAsSafeIntToInt32::call_truncate_checked_number_as_safe_int_to_int32(
            this, lhs, p2, p3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTruncateCheckedNumberOrOddballToInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTruncateCheckedNumberOrOddballToInt32::call_truncate_checked_number_or_oddball_to_int32(
            this, lhs, p2, p3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTruncateFloat64AsSafeIntToInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTruncateFloat64AsSafeIntToInt32::call_truncate_float64_as_safe_int_to_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTruncateFloat64ToInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTruncateFloat64ToInt32::call_truncate_float64_to_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTruncateHoleyFloat64AsSafeIntToInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTruncateHoleyFloat64AsSafeIntToInt32::call_truncate_holey_float64_as_safe_int_to_int32(
            this, lhs, p2, p3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTruncateHoleyFloat64ToInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTruncateHoleyFloat64ToInt32::call_truncate_holey_float64_to_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTruncateUint32ToInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTruncateUint32ToInt32::call_truncate_uint32_to_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTruncateUnsafeNumberAsSafeIntToInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTruncateUnsafeNumberAsSafeIntToInt32::call_truncate_unsafe_number_as_safe_int_to_int32(
            this, lhs, p2, p3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTruncateUnsafeNumberOrOddballToInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTruncateUnsafeNumberOrOddballToInt32::call_truncate_unsafe_number_or_oddball_to_int32(
            this, lhs, p2, p3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTrustedConstant
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTrustedConstant::call_trusted_constant(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementTurbofanStaticAssert
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementTurbofanStaticAssert::call_turbofan_static_assert(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementUint32Constant
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementUint32Constant::call_uint32_constant(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementUint32ToNumber
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementUint32ToNumber::call_uint32_to_number(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementUint32ToUint8Clamped
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementUint32ToUint8Clamped::call_uint32_to_uint8_clamped(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementUnsafeFloat64ToHoleyFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementUnsafeFloat64ToHoleyFloat64::call_unsafe_float64_to_holey_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementUnsafeFloat64ToInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementUnsafeFloat64ToInt32::call_unsafe_float64_to_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementUnsafeHoleyFloat64ToFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementUnsafeHoleyFloat64ToFloat64::call_unsafe_holey_float64_to_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementUnsafeHoleyFloat64ToInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementUnsafeHoleyFloat64ToInt32::call_unsafe_holey_float64_to_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementUnsafeInt32ToUint32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementUnsafeInt32ToUint32::call_unsafe_int32_to_uint32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementUnsafeNumberOrOddballToFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementUnsafeNumberOrOddballToFloat64::call_unsafe_number_or_oddball_to_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementUnsafeNumberOrOddballToHoleyFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementUnsafeNumberOrOddballToHoleyFloat64::call_unsafe_number_or_oddball_to_holey_float64(
            this, lhs, p2, p3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementUnsafeNumberToFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementUnsafeNumberToFloat64::call_unsafe_number_to_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementUnsafeSmiTagFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementUnsafeSmiTagFloat64::call_unsafe_smi_tag_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementUnsafeSmiTagHoleyFloat64
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementUnsafeSmiTagHoleyFloat64::call_unsafe_smi_tag_holey_float64(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementUnsafeSmiTagInt32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementUnsafeSmiTagInt32::call_unsafe_smi_tag_int32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementUnsafeSmiTagIntPtr
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementUnsafeSmiTagIntPtr::call_unsafe_smi_tag_int_ptr(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementUnsafeSmiTagUint32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementUnsafeSmiTagUint32::call_unsafe_smi_tag_uint32(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementUnsafeSmiUntag
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementUnsafeSmiUntag::call_unsafe_smi_untag(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementUnwrapStringWrapper
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementUnwrapStringWrapper::call_unwrap_string_wrapper(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementUpdateJSArrayLength
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementUpdateJSArrayLength::call_update_js_array_length(this, lhs, p2, p3)
    }
}

#[cfg(feature = "v8")]
impl
    Call_2<
        *mut NodeBase,
        *const *mut NodeBase,
        SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        bool,
        *mut NodeBase,
        *const *mut NodeBase,
        *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    > for EqualElementWeakMapPrototypeGet
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: *mut NodeBase,
        p2: *const *mut NodeBase,
        p3: *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> bool {
        EqualElementWeakMapPrototypeGet::call_weak_map_prototype_get(this, lhs, p2, p3)
    }
}

#[cfg(feature = "torque_base")]
impl Call_3<*const Item, Item, bool, *mut Item, (), ()> for EqualElementItem {
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *const Item, p2: *mut Item) -> bool {
        EqualElementItem::call_item(this, lhs, p2)
    }
}
