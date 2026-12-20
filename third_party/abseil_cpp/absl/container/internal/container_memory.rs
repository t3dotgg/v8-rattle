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

use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__new::launder::launder;
use crate::lib::__optional::optional::__Cr_optional_695cf;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::pair;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_JsType, vector_i32, vector_u16};
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::src::base::hashing::hash;
use crate::src::common::globals::WasmCodePointer;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashWithSeed};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{Identifier, Node};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{Binding, Scope};
#[cfg(feature = "torque_base")]
use crate::lib::__functional::operations::equal_to_pair_usize_Symbol_ptr;
#[cfg(feature = "torque_base")]
use crate::src::base::hashing::hash_pair_usize_Symbol_ptr;
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::{Item, Symbol};
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::{DFA_State, DFA_StateEqual, DFA_StateHash};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::Prefilter;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter_tree::{PrefilterTree_PrefilterEqual, PrefilterTree_PrefilterHash};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "v8")]
use crate::lib::__functional::operations::equal_to_pair_OpIndex_i32;
#[cfg(feature = "v8")]
use crate::lib::__optional::optional::__optional_move_base_4c2e;
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::pair_Variable_OpIndex;
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::{vector_PooledPage, vector_PooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::base_SmallVector_fb147;
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::Instruction;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{MemoryAddress, OffsetListTraits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::AllocateOp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    NoKeyData, SnapshotTableKey_0019, SnapshotTable_MaybeSnapshot, SnapshotTable_Snapshot,
    turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer_6c3f_ElidedStringPart;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
#[cfg(feature = "v8")]
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::value_;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::{MutablePage, hash_MutablePage_ptr};
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::ParallelMoveResolver_GapMoveTargets;
#[cfg(feature = "v8")]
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
use crate::src::objects::objects::{Object_Hasher, Object_KeyEqualSafe};
#[cfg(feature = "v8")]
use crate::src::objects::string::{ExternalString, String_};
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_351e1, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::objects::union::Union_JSObject_bc8a;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVector;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEq_Eq, HashEq_Hash, StringEq, StringHash,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash_pair_OpIndex_i32;

/// We only allow a maximum of 1 SOO element, which makes the implementation
/// much simpler. Complications with multiple SOO elements include:
/// - Satisfying the guarantee that erasing one element doesn't invalidate
///   iterators to other elements means we would probably need actual SOO
///   control bytes.
/// - In order to prevent user code from depending on iteration order for small
///   tables, we would need to randomize the iteration order somehow.
#[inline]
pub unsafe fn HashtableSooCapacity() -> usize { 1 }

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
    /// `AlignUpToMask` compute `(offset + mask) & ~mask` without negation.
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
    pub unsafe fn soo_capacity(self) -> u8 { (if self.soo_enabled { HashtableSooCapacity() } else { 0usize }) as u8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedType<const Alignment: usize, T> {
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
pub unsafe fn Allocate<T: Copy, U: Copy>(alloc_: *mut allocator<T>, n: usize) -> *mut rt::c_void {
    // On macOS, "mem_alloc" is a #define with one argument defined in
    // rpc/types.h, so we can't name the variable "mem_alloc" and initialize it
    // with the "foo(bar)" syntax.
    let mut my_mem_alloc = allocator::<U>::new::<T>(*alloc_);
    let p = allocator_traits::<allocator<U>>::__Cr_allocate_T_usize_1ae15(
        &raw mut my_mem_alloc,
        n.wrapping_add(size_of::<U>()).wrapping_sub(1) / size_of::<U>(),
    ) as *mut rt::c_void;
    p
}

#[cfg(feature = "v8")]
pub unsafe fn Allocate_ZoneAllocator_i8_ptr<T: Copy>(alloc_: *mut ZoneAllocator<i8>, n: usize) -> *mut rt::c_void {
    // On macOS, "mem_alloc" is a #define with one argument defined in
    // rpc/types.h, so we can't name the variable "mem_alloc" and initialize it
    // with the "foo(bar)" syntax.
    let mut my_mem_alloc = ZoneAllocator::<T>::new_T::<i8>(*alloc_);
    let p = allocator_traits::<ZoneAllocator<T>>::__Cr_allocate_T_usize_f3f93(
        &raw mut my_mem_alloc,
        n.wrapping_add(size_of::<T>()).wrapping_sub(1) / size_of::<T>(),
    ) as *mut rt::c_void;
    p
}

/// Returns true if the destruction of the value with given Allocator will be
/// trivial.
#[inline]
pub unsafe fn IsDestructionTrivial() -> integral_constant<bool> { rt::zeroed!(integral_constant<bool>) }

/// The pointer must have been previously obtained by calling
/// Allocate<Alignment>(alloc, n).
pub unsafe fn Deallocate<T: Copy, U: Copy>(alloc_: *mut allocator<T>, p: *mut rt::c_void, n: usize) {
    // On macOS, "mem_alloc" is a #define with one argument defined in
    // rpc/types.h, so we can't name the variable "mem_alloc" and initialize it
    // with the "foo(bar)" syntax.
    let mut my_mem_alloc = allocator::<U>::new::<T>(*alloc_);
    allocator_traits::<allocator<U>>::__Cr_deallocate_T_T_usize_3a201(
        &raw mut my_mem_alloc,
        p as *mut U,
        n.wrapping_add(size_of::<U>()).wrapping_sub(1) / size_of::<U>(),
    );
}

/// Ensures the argument is a std::pair, and returns std::pair::first as const&.
/// Necessary for proper handling of public subclasses of std::pair.
pub unsafe fn PairConstFirst<T1: Copy, T2: Copy>(p: *const pair<T1, T2>) -> *const T1 { &raw const (*p).first }

/// A helper function for implementing apply() in map policies.
#[cfg(feature = "v8")]
pub unsafe fn container_internal_DecomposePair_T_T_266_6527f<T: Copy, U: Copy>(
    f: *mut EqualElement<*const T, HashEq_Eq<*const T>, *const T>,
    p: *mut pair<*const T, U>,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement::<*const T, HashEq_Eq<*const T>, *const T>::container_internal_call_T_T_T_const_616_839df::<U>(
        f,
        *PairConstFirst::<*const T, U>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn container_internal_DecomposePair_T_T_266_f14f5<T: Copy, U: Copy, V: Copy>(
    f: *mut EqualElement<*mut T, HashEq_Eq<*mut U>, *mut T>,
    p: *mut pair<*mut U, V>,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement::<*mut T, HashEq_Eq<*mut U>, *mut T>::container_internal_call_T_T_T_const_616_1f023::<V>(
        f,
        *PairConstFirst::<*mut U, V>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn container_internal_DecomposePair_T_T_266_bdf85<T: Copy, U: Copy>(
    f: *mut EqualElement<*mut T, HashEq_Eq<*const T>, *mut T>,
    p: *mut pair<*const T, U>,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement::<*mut T, HashEq_Eq<*const T>, *mut T>::container_internal_call_T_T_T_const_616_26ff9::<U>(
        f,
        *PairConstFirst::<*const T, U>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_EqualElement_i32_equal_to_i32_ref<T: Copy>(
    f: *mut EqualElement_i32_equal_to_i32,
    p: *mut pair<i32, T>,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_i32_equal_to_i32::call_i32_ref::<T>(
        f,
        *PairConstFirst::<i32, T>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn DecomposePair_EqualElement_mutrtcvoid_Eq_ref<T: Copy>(
    f: *mut EqualElement_mutrtcvoid_Eq,
    p: *mut pair<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_mutrtcvoid_Eq::call_Isolate_ptr_ref::<T>(
        f,
        *PairConstFirst::<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn DecomposePair_EqualElement_string_view_StringEq_ref<T: Copy>(
    f: EqualElement_string_view_StringEq,
    p: *mut pair<string, T>,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    f.call_string_ref::<T>(PairConstFirst::<string, T>(p), &raw const (*p).first, &raw mut (*p).second)
}

pub unsafe fn DecomposePair_EqualElement_u32_equal_to_u32_ref<T: Copy>(
    f: *mut EqualElement_u32_equal_to_u32,
    p: *mut pair<u32, T>,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_u32_equal_to_u32::call_u32_ref::<T>(
        f,
        *PairConstFirst::<u32, T>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_EqualElement_usize_equal_to_usize_ref<T: Copy>(
    f: *mut EqualElement_usize_equal_to_usize,
    p: *mut pair<usize, T>,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_usize_equal_to_usize::call_usize_ref::<T>(
        f,
        *PairConstFirst::<usize, T>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn DecomposePair_EqualElement_OpIndex_equal_to_OpIndex_ref<T: Copy>(
    f: *mut EqualElement_OpIndex_equal_to_OpIndex,
    p: *mut pair<OpIndex, T>,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_OpIndex_equal_to_OpIndex::call_OpIndex_ref::<T>(
        f,
        *PairConstFirst::<OpIndex, T>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn container_internal_DecomposePair_HashElement_Hash_1_0_ref_T_266_42f6f<T: Copy, U: Copy>(
    f: *mut HashElement<HashEq_Hash<*const T>, true, 0>,
    p: *mut pair<*const T, U>,
) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    HashElement::<HashEq_Hash<*const T>, true, 0>::container_internal_call_T_T_T_const_580_deefd::<U>(
        f,
        *PairConstFirst::<*const T, U>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn container_internal_DecomposePair_HashElement_Hash_1_0_ref_T_266_7935b<T: Copy, U: Copy>(
    f: *mut HashElement<HashEq_Hash<*mut T>, true, 0>,
    p: *mut pair<*mut T, U>,
) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    HashElement::<HashEq_Hash<*mut T>, true, 0>::container_internal_call_T_T_T_const_580_4642f::<U>(
        f,
        *PairConstFirst::<*mut T, U>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn DecomposePair_HashElement_StringHash_1_0_ref<T: Copy>(
    f: *mut HashElement_StringHash_1_0,
    p: *mut pair<string, T>,
) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    HashElement_StringHash_1_0::call_string_ref::<T>(
        f,
        PairConstFirst::<string, T>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn DecomposePair_HashElement_Hash_i32_1_0_ref<T: Copy>(
    f: *mut HashElement_Hash_i32_1_0,
    p: *mut pair<i32, T>,
) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    HashElement_Hash_i32_1_0::call_i32_ref::<T>(
        f,
        *PairConstFirst::<i32, T>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn DecomposePair_HashElement_Hash_u32_1_0_ref<T: Copy>(
    f: *mut HashElement_Hash_u32_1_0,
    p: *mut pair<u32, T>,
) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    HashElement_Hash_u32_1_0::call_u32_ref::<T>(
        f,
        *PairConstFirst::<u32, T>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn DecomposePair_HashElement_Hash_usize_1_0_ref<T: Copy>(
    f: *mut HashElement_Hash_usize_1_0,
    p: *mut pair<usize, T>,
) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    HashElement_Hash_usize_1_0::call_usize_ref::<T>(
        f,
        *PairConstFirst::<usize, T>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn DecomposePair_HashElement_Hash_OpIndex_1_0_ref<T: Copy>(
    f: *mut HashElement_Hash_OpIndex_1_0,
    p: *mut pair<OpIndex, T>,
) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    HashElement_Hash_OpIndex_1_0::call_OpIndex_ref::<T>(
        f,
        *PairConstFirst::<OpIndex, T>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

/// A helper function for implementing apply() in set policies.
#[cfg(feature = "v8")]
pub unsafe fn container_internal_DecomposeValue_T_T_314_a3915<T: Copy>(
    f: *mut EqualElement<*const T, HashEq_Eq<*const T>, *const T>,
    arg: *mut *const T,
) -> bool {
    let key = arg as *const *const T;
    EqualElement::<*const T, HashEq_Eq<*const T>, *const T>::container_internal_call_T_T_const_616_1ea1b(f, *key, arg)
}

#[cfg(feature = "v8")]
pub unsafe fn container_internal_DecomposeValue_T_T_314_15d1d<T: Copy>(
    f: *mut EqualElement<*mut T, HashEq_Eq<*const T>, *mut T>,
    arg: *mut *const T,
) -> bool {
    let key = arg as *const *const T;
    EqualElement::<*mut T, HashEq_Eq<*const T>, *mut T>::container_internal_call_T_T_const_616_927cf(f, *key, arg)
}

#[cfg(feature = "v8")]
pub unsafe fn container_internal_DecomposeValue_T_T_314_67127<T: Copy, U: Copy>(
    f: *mut EqualElement<*mut T, HashEq_Eq<*mut U>, *mut T>,
    arg: *mut *mut U,
) -> bool {
    let key = arg as *const *mut U;
    EqualElement::<*mut T, HashEq_Eq<*mut U>, *mut T>::container_internal_call_T_T_const_616_0f04d(f, *key, arg)
}

#[cfg(feature = "unittests")]
pub unsafe fn container_internal_DecomposeValue_T_T_314_7c405<T: Copy>(
    f: *mut EqualElement<
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __Cr_equal_to_7c429<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    >,
    arg: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
) -> bool {
    let key = arg as *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>;
    EqualElement::<
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __Cr_equal_to_7c429<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    >::container_internal_call_T_T_const_616_16485(f, key, arg)
}

#[cfg(feature = "v8")]
pub unsafe fn DecomposeValue_Tagged_ea67_ref<T: Copy>(
    f: EqualElement<
        internal_Tagged_c3d49<T, Tagged_HeapObject>,
        Object_KeyEqualSafe,
        internal_Tagged_c3d49<T, Tagged_HeapObject>,
    >,
    arg: *mut internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>,
) -> bool {
    let key = arg as *const internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>;
    f.call_Tagged_ea67_ref(*key, arg)
}

#[cfg(feature = "v8")]
pub unsafe fn container_internal_DecomposeValue_HashElement_Hash_1_0_ref_T_314_23439<T: Copy>(
    f: *mut HashElement<HashEq_Hash<*const T>, true, 0>,
    arg: *mut *const T,
) -> usize {
    let key = arg as *const *const T;
    HashElement::<HashEq_Hash<*const T>, true, 0>::container_internal_call_T_T_const_580_57005(f, *key, arg)
}

#[cfg(feature = "v8")]
pub unsafe fn container_internal_DecomposeValue_HashElement_Hash_1_0_ref_T_314_6193d<T: Copy>(
    f: *mut HashElement<HashEq_Hash<*mut T>, true, 0>,
    arg: *mut *mut T,
) -> usize {
    let key = arg as *const *mut T;
    HashElement::<HashEq_Hash<*mut T>, true, 0>::container_internal_call_T_T_const_580_9ebb7(f, *key, arg)
}

#[cfg(feature = "unittests")]
pub unsafe fn container_internal_DecomposeValue_T_T_314_e38c7<T: Copy>(
    f: *mut HashElement<Hash<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>, true, 0>,
    arg: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
) -> usize {
    let key = arg as *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>;
    HashElement::<Hash<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>, true, 0>::container_internal_call_T_T_const_580_5611b(f, key, arg)
}

/// Helper functions for asan and msan.
#[inline]
pub unsafe fn SanitizerPoisonMemoryRegion(m: *const rt::c_void, s: usize) {}

#[inline]
pub unsafe fn SanitizerPoisonObject<T: Copy>(object: *const T) {}

#[inline]
pub unsafe fn SanitizerUnpoisonObject<T: Copy>(object: *const T) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLayoutCompatible<K, V> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(K, V)>,
}

#[cfg(feature = "unittests")]
pub type IsLayoutCompatible_FastTypeIdType_fn =
    IsLayoutCompatible<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatible_i32_1c90 =
    IsLayoutCompatible<i32, DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>>;

#[cfg(feature = "v8")]
pub type memory_internal_IsLayoutCompatible_i32_GapMoveTargets_27bea =
    IsLayoutCompatible<i32, ParallelMoveResolver_GapMoveTargets<Register>>;

#[cfg(feature = "v8")]
pub type memory_internal_IsLayoutCompatible_i32_GapMoveTargets_86ace =
    IsLayoutCompatible<i32, ParallelMoveResolver_GapMoveTargets<XMMRegister>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatible_pair_OpIndex_i32_ad11 = IsLayoutCompatible<pair<OpIndex, i32>, SnapshotTableKey_0019>;

pub type IsLayoutCompatible_string_pair_fn_fn =
    IsLayoutCompatible<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>;

#[cfg(feature = "redline")]
pub type IsLayoutCompatible_string_view_Binding_ptr =
    IsLayoutCompatible<basic_string_view<i8, char_traits_i8>, *mut Binding>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatible_u32_Snapshot = IsLayoutCompatible<u32, SnapshotTable_Snapshot<*mut ValueNode, NoKeyData>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatible_usize_Handle_HeapNumber = IsLayoutCompatible<usize, Handle<HeapNumber>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatible_BlockIndex_6c86 =
    IsLayoutCompatible<BlockIndex, __Cr_optional_695cf<ZoneVector<pair_Variable_OpIndex>, __optional_move_base_4c2e>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatible_OpIndex_ZoneVector_OpIndex = IsLayoutCompatible<OpIndex, ZoneVector<OpIndex>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatible_V_String__6d5b = IsLayoutCompatible<
    V<String_>,
    pair<StringEscapeAnalysisReducer_6c3f_ElidedStringPart, StringEscapeAnalysisReducer_6c3f_ElidedStringPart>,
>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatible_BasicBlock_ptr_MaybeSnapshot =
    IsLayoutCompatible<*mut BasicBlock, SnapshotTable_MaybeSnapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatible_DeoptFrame_ptr_pair_Register_i32 =
    IsLayoutCompatible<*mut DeoptFrame, pair<crate::src::interpreter::bytecode_register::Register, i32>>;

#[cfg(feature = "v8")]
pub type IsLayoutCompatible_NodeBase_ptr_Snapshot =
    IsLayoutCompatible<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>;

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
    pub unsafe fn mutable_value(&self) -> *mut pair<K, V> { &raw const *self as *mut pair<K, V> }

    #[inline(always)]
    pub unsafe fn key(&self) -> *mut K { &raw const *self as *mut K }
}

#[cfg(feature = "unittests")]
pub type map_slot_type_FastTypeIdType_fn =
    map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>;

#[cfg(feature = "v8")]
pub type map_slot_type_i32_ec83 =
    map_slot_type<i32, DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>>;

#[cfg(feature = "v8")]
pub type container_internal_map_slot_type_i32_GapMoveTargets_701de =
    map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<Register>>;

#[cfg(feature = "v8")]
pub type container_internal_map_slot_type_i32_GapMoveTargets_5722a =
    map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<XMMRegister>>;

#[cfg(feature = "v8")]
pub type map_slot_type_pair_OpIndex_i32_36c9 = map_slot_type<pair<OpIndex, i32>, SnapshotTableKey_0019>;

pub type map_slot_type_string_pair_fn_fn = map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>;

#[cfg(feature = "redline")]
pub type map_slot_type_string_view_Binding_ptr = map_slot_type<basic_string_view<i8, char_traits_i8>, *mut Binding>;

#[cfg(feature = "v8")]
pub type map_slot_type_u32_Snapshot = map_slot_type<u32, SnapshotTable_Snapshot<*mut ValueNode, NoKeyData>>;

#[cfg(feature = "v8")]
pub type map_slot_type_usize_Handle_HeapNumber = map_slot_type<usize, Handle<HeapNumber>>;

#[cfg(feature = "v8")]
pub type map_slot_type_BlockIndex_f6c8 =
    map_slot_type<BlockIndex, __Cr_optional_695cf<ZoneVector<pair_Variable_OpIndex>, __optional_move_base_4c2e>>;

#[cfg(feature = "v8")]
pub type map_slot_type_OpIndex_ZoneVector_OpIndex = map_slot_type<OpIndex, ZoneVector<OpIndex>>;

#[cfg(feature = "v8")]
pub type map_slot_type_V_String__7626 = map_slot_type<
    V<String_>,
    pair<StringEscapeAnalysisReducer_6c3f_ElidedStringPart, StringEscapeAnalysisReducer_6c3f_ElidedStringPart>,
>;

#[cfg(feature = "v8")]
pub type map_slot_type_BasicBlock_ptr_MaybeSnapshot =
    map_slot_type<*mut BasicBlock, SnapshotTable_MaybeSnapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type map_slot_type_DeoptFrame_ptr_pair_Register_i32 =
    map_slot_type<*mut DeoptFrame, pair<crate::src::interpreter::bytecode_register::Register, i32>>;

#[cfg(feature = "v8")]
pub type map_slot_type_NodeBase_ptr_Snapshot =
    map_slot_type<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>;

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
pub type map_slot_policy_FastTypeIdType_fn =
    map_slot_policy<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>;

#[cfg(feature = "v8")]
pub type map_slot_policy_i32_1556 =
    map_slot_policy<i32, DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>>;

#[cfg(feature = "v8")]
pub type container_internal_map_slot_policy_i32_GapMoveTargets_3f687 =
    map_slot_policy<i32, ParallelMoveResolver_GapMoveTargets<Register>>;

#[cfg(feature = "v8")]
pub type container_internal_map_slot_policy_i32_GapMoveTargets_1c071 =
    map_slot_policy<i32, ParallelMoveResolver_GapMoveTargets<XMMRegister>>;

#[cfg(feature = "v8")]
pub type map_slot_policy_pair_OpIndex_i32_1c4a = map_slot_policy<pair<OpIndex, i32>, SnapshotTableKey_0019>;

pub type map_slot_policy_string_pair_fn_fn = map_slot_policy<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>;

#[cfg(feature = "redline")]
pub type map_slot_policy_string_view_Binding_ptr = map_slot_policy<basic_string_view<i8, char_traits_i8>, *mut Binding>;

#[cfg(feature = "v8")]
pub type map_slot_policy_u32_Snapshot = map_slot_policy<u32, SnapshotTable_Snapshot<*mut ValueNode, NoKeyData>>;

#[cfg(feature = "v8")]
pub type map_slot_policy_usize_Handle_HeapNumber = map_slot_policy<usize, Handle<HeapNumber>>;

#[cfg(feature = "v8")]
pub type map_slot_policy_BlockIndex_36d4 =
    map_slot_policy<BlockIndex, __Cr_optional_695cf<ZoneVector<pair_Variable_OpIndex>, __optional_move_base_4c2e>>;

#[cfg(feature = "v8")]
pub type map_slot_policy_OpIndex_ZoneVector_OpIndex = map_slot_policy<OpIndex, ZoneVector<OpIndex>>;

#[cfg(feature = "v8")]
pub type map_slot_policy_V_String__de47 = map_slot_policy<
    V<String_>,
    pair<StringEscapeAnalysisReducer_6c3f_ElidedStringPart, StringEscapeAnalysisReducer_6c3f_ElidedStringPart>,
>;

#[cfg(feature = "v8")]
pub type map_slot_policy_BasicBlock_ptr_MaybeSnapshot =
    map_slot_policy<*mut BasicBlock, SnapshotTable_MaybeSnapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type map_slot_policy_DeoptFrame_ptr_pair_Register_i32 =
    map_slot_policy<*mut DeoptFrame, pair<crate::src::interpreter::bytecode_register::Register, i32>>;

#[cfg(feature = "v8")]
pub type map_slot_policy_NodeBase_ptr_Snapshot =
    map_slot_policy<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>;

impl<K: Copy, V: Copy> map_slot_policy<K, V> {
    #[inline]
    pub unsafe fn emplace(slot: *mut map_slot_type<K, V>) {
        // The construction of union doesn't do anything at runtime but it allows us
        // to access its members without violating aliasing rules.
        rt::new_at(slot, map_slot_type::<K, V>::new());
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_T_477_8a217(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *const K,
        args_4: *mut V,
    ) {
        Self::emplace(slot);
        if value_ {
            allocator_traits::<allocator<pair<K, V>>>::__Cr_construct_T_T_T_T_361_ee42d::<allocator<pair<K, V>>, K, V>(
                *alloc_,
                (*slot).mutable_value(),
                *args,
                *args_4,
            );
        } else {
            allocator_traits::<allocator<pair<K, V>>>::__Cr_construct_T_T_T_T_361_ee42d::<allocator<pair<K, V>>, K, V>(
                *alloc_,
                &raw mut (*slot).value,
                *args,
                *args_4,
            );
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_T_477_9f6d7(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *mut K,
        args_4: *mut V,
    ) {
        Self::emplace(slot);
        if value_ {
            allocator_traits::<allocator<pair<K, V>>>::__Cr_construct_T_T_T_T_361_ee42d::<allocator<pair<K, V>>, K, V>(
                *alloc_,
                (*slot).mutable_value(),
                *args,
                *args_4,
            );
        } else {
            allocator_traits::<allocator<pair<K, V>>>::__Cr_construct_T_T_T_T_361_ee42d::<allocator<pair<K, V>>, K, V>(
                *alloc_,
                &raw mut (*slot).value,
                *args,
                *args_4,
            );
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_T_477_4bd75(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *mut K,
        args_4: *mut V,
    ) {
        Self::emplace(slot);
        if value_ {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::__Cr_construct_T_T_T_T_361_ee42d::<
                *mut ZoneAllocator<pair<K, V>>,
                K,
                V,
            >(alloc_, (*slot).mutable_value(), *args, *args_4);
        } else {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::__Cr_construct_T_T_T_T_361_ee42d::<
                *mut ZoneAllocator<pair<K, V>>,
                K,
                V,
            >(alloc_, &raw mut (*slot).value, *args, *args_4);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn container_internal_transfer_T_T_T_521_ee30b(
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
        if value_ {
            allocator_traits::<allocator<pair<K, V>>>::__Cr_construct_T_T_T_361_17111::<
                allocator<pair<K, V>>,
                pair<K, V>,
            >(*alloc_, (*new_slot).mutable_value(), *(*old_slot).mutable_value());
        } else {
            allocator_traits::<allocator<pair<K, V>>>::__Cr_construct_T_T_T_361_17111::<
                allocator<pair<K, V>>,
                pair<K, V>,
            >(*alloc_, &raw mut (*new_slot).value, (*old_slot).value);
        }
        is_relocatable
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn container_internal_transfer_T_T_T_521_903bd<T: Copy, const N: bool>(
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
        if value_ {
            allocator_traits::<ZoneAllocator<T>>::__Cr_construct_T_T_T_361_17111::<*mut ZoneAllocator<T>, pair<K, V>>(
                alloc_,
                (*new_slot).mutable_value(),
                *(*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<ZoneAllocator<T>>::__Cr_construct_T_T_T_361_17111::<*mut ZoneAllocator<T>, pair<K, V>>(
                alloc_,
                &raw mut (*new_slot).value,
                (*old_slot).value,
            );
        }
        is_relocatable
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn container_internal_transfer_T_T_T_521_45a01<const N: bool>(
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
        if value_ {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::__Cr_construct_T_T_T_361_5c3b5::<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
            >(alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::__Cr_construct_T_T_T_361_5c3b5::<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
            >(alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        is_relocatable
    }
}

impl<T: Copy, V: Copy> map_slot_policy<*const T, V> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_T_477_531bd(
        alloc_: *mut allocator<pair<*const T, V>>,
        slot: *mut map_slot_type<*const T, V>,
        args: *mut *const T,
        args_4: *mut V,
    ) {
        Self::emplace(slot);
        if value_ {
            allocator_traits::<allocator<pair<*const T, V>>>::__Cr_construct_T_T_T_T_361_1211b::<
                allocator<pair<*const T, V>>,
                *const T,
                V,
            >(*alloc_, (*slot).mutable_value(), *args, args_4);
        } else {
            allocator_traits::<allocator<pair<*const T, V>>>::__Cr_construct_T_T_T_T_361_1211b::<
                allocator<pair<*const T, V>>,
                *const T,
                V,
            >(*alloc_, &raw mut (*slot).value, *args, args_4);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn container_internal_transfer_T_T_T_521_9b6db(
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
        if value_ {
            allocator_traits::<allocator<pair<*const T, V>>>::__Cr_construct_T_T_T_361_5c3b5::<
                allocator<pair<*const T, V>>,
                pair<*const T, V>,
            >(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<allocator<pair<*const T, V>>>::__Cr_construct_T_T_T_361_5c3b5::<
                allocator<pair<*const T, V>>,
                pair<*const T, V>,
            >(*alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        is_relocatable
    }
}

impl<K: Copy, T: Copy> map_slot_policy<K, __Cr_vector_a38e9<T, allocator<T>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_477_3599f(
        alloc_: *mut allocator<pair<K, __Cr_vector_a38e9<T, allocator<T>>>>,
        slot: *mut map_slot_type<K, __Cr_vector_a38e9<T, allocator<T>>>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const K>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        Self::emplace(slot);
        if value_ {
            allocator_traits::<allocator<pair<K, __Cr_vector_a38e9<T, allocator<T>>>>>::__Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_27fe7::<K, T>(*alloc_, (*slot).mutable_value(), *args, *args_4, *args_5);
        } else {
            allocator_traits::<allocator<pair<K, __Cr_vector_a38e9<T, allocator<T>>>>>::__Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_27fe7::<K, T>(*alloc_, &raw mut (*slot).value, *args, *args_4, *args_5);
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> map_slot_policy<i32, ParallelMoveResolver_GapMoveTargets<T>> {
    #[inline]
    pub unsafe fn construct_allocator_pair_const_i32_GapMoveTargets_ptr(
        alloc_: *mut allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        slot: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const i32>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        Self::emplace(slot);
        if value_ {
            allocator_traits::<allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>>::__Cr_construct_allocator_pair_const_i32_GapMoveTargets_ref_T_p_02207(*alloc_, (*slot).mutable_value(), *args, *args_4, *args_5);
        } else {
            allocator_traits::<allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>>::__Cr_construct_allocator_pair_const_i32_GapMoveTargets_ref_T_p_02207(*alloc_, &raw mut (*slot).value, *args, *args_4, *args_5);
        }
    }

    #[inline]
    pub unsafe fn destroy_allocator_pair_const_i32_GapMoveTargets_ptr(
        alloc_: *mut allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        slot: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
    ) -> integral_constant<bool> {
        if value_ {
            allocator_traits::<allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>>::__Cr_destroy_allocator_pair_const_i32_GapMoveTargets_ref_T_3_39b93(*alloc_, (*slot).mutable_value());
        } else {
            allocator_traits::<allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>>::__Cr_destroy_allocator_pair_const_i32_GapMoveTargets_ref_T_3_39b93(*alloc_, &raw mut (*slot).value);
        }
        IsDestructionTrivial()
    }

    #[inline]
    pub unsafe fn transfer_allocator_pair_const_i32_GapMoveTargets_ptr(
        alloc_: *mut allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        new_slot: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
        old_slot: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
    ) -> integral_constant<bool> {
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
                launder::<*mut pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>(&raw mut (*new_slot).value)
                    as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>(),
            );
            return is_relocatable;
        }
        if value_ {
            allocator_traits::<allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>>::__Cr_construct_allocator_pair_const_i32_GapMoveTargets_ref_T_T_a23d1(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>>::__Cr_construct_allocator_pair_const_i32_GapMoveTargets_ref_T_T_a23d1(*alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        Self::destroy_allocator_pair_const_i32_GapMoveTargets_ptr(alloc_, old_slot);
        is_relocatable
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, T: Copy, const N: usize> map_slot_policy<K, base_SmallVector_fb147<T, N, 8>> {
    #[inline]
    pub unsafe fn container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_477_d1fff<const M: usize>(
        alloc_: *mut allocator<pair<K, base_SmallVector_fb147<T, N, 8>>>,
        slot: *mut map_slot_type<K, base_SmallVector_fb147<T, N, 8>>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const K>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        Self::emplace(slot);
        if value_ {
            allocator_traits::<allocator<pair<K, base_SmallVector_fb147<T, N, 8>>>>::__Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_6dab5::<K, T, N, 8, M>(*alloc_, (*slot).mutable_value(), *args, *args_4, *args_5);
        } else {
            allocator_traits::<allocator<pair<K, base_SmallVector_fb147<T, N, 8>>>>::__Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_6dab5::<K, T, N, 8, M>(*alloc_, &raw mut (*slot).value, *args, *args_4, *args_5);
        }
    }

    #[inline]
    pub unsafe fn container_internal_destroy_T_T_511_e8fbb(
        alloc_: *mut allocator<pair<K, base_SmallVector_fb147<T, N, 8>>>,
        slot: *mut map_slot_type<K, base_SmallVector_fb147<T, N, 8>>,
    ) -> integral_constant<bool> {
        if value_ {
            allocator_traits::<allocator<pair<K, base_SmallVector_fb147<T, N, 8>>>>::__Cr_destroy_T_T_372_7636b::<
                K,
                T,
                N,
                8,
            >(*alloc_, (*slot).mutable_value());
        } else {
            allocator_traits::<allocator<pair<K, base_SmallVector_fb147<T, N, 8>>>>::__Cr_destroy_T_T_372_7636b::<
                K,
                T,
                N,
                8,
            >(*alloc_, &raw mut (*slot).value);
        }
        IsDestructionTrivial()
    }

    #[inline]
    pub unsafe fn container_internal_transfer_T_T_T_521_df107<const M: usize>(
        alloc_: *mut allocator<pair<K, base_SmallVector_fb147<T, N, 8>>>,
        new_slot: *mut map_slot_type<K, base_SmallVector_fb147<T, N, 8>>,
        old_slot: *mut map_slot_type<K, base_SmallVector_fb147<T, N, 8>>,
    ) -> integral_constant<bool> {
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
                launder::<*mut pair<K, base_SmallVector_fb147<T, N, 8>>>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<K, base_SmallVector_fb147<T, N, 8>>>(),
            );
            return is_relocatable;
        }
        if value_ {
            allocator_traits::<allocator<pair<K, base_SmallVector_fb147<T, N, 8>>>>::__Cr_construct_T_T_T_361_fbfa7::<M>(
                *alloc_,
                (*new_slot).mutable_value(),
                (*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator<pair<K, base_SmallVector_fb147<T, N, 8>>>>::__Cr_construct_T_T_T_361_fbfa7::<M>(
                *alloc_,
                &raw mut (*new_slot).value,
                &raw mut (*old_slot).value,
            );
        }
        Self::container_internal_destroy_T_T_511_e8fbb(alloc_, old_slot);
        is_relocatable
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> map_slot_policy<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>> {
    #[inline]
    pub unsafe fn construct_Isolate_ptr_ref(
        alloc_: *mut allocator<pair<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>>,
        slot: *mut map_slot_type<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>,
        args: *const *mut Isolate,
        args_4: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) {
        Self::emplace(slot);
        if value_ {
            allocator_traits::<allocator<pair<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>>>::__Cr_construct_T_T_T_T_361_856c3::<*mut Isolate, T>(*alloc_, (*slot).mutable_value(), *args, args_4);
        } else {
            allocator_traits::<allocator<pair<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>>>::__Cr_construct_T_T_T_T_361_856c3::<*mut Isolate, T>(*alloc_, &raw mut (*slot).value, *args, args_4);
        }
    }
}

impl<K: Copy, T: Copy> map_slot_policy<K, *mut T> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_477_ec109(
        alloc_: *mut ZoneAllocator<pair<K, *mut T>>,
        slot: *mut map_slot_type<K, *mut T>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const K>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        Self::emplace(slot);
        if value_ {
            allocator_traits::<ZoneAllocator<pair<K, *mut T>>>::__Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_f683f::<*mut ZoneAllocator<pair<K, *mut T>>, K, T>(alloc_, (*slot).mutable_value(), *args, *args_4, *args_5);
        } else {
            allocator_traits::<ZoneAllocator<pair<K, *mut T>>>::__Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_f683f::<*mut ZoneAllocator<pair<K, *mut T>>, K, T>(alloc_, &raw mut (*slot).value, *args, *args_4, *args_5);
        }
    }
}

impl<T: Copy, U: Copy> map_slot_policy<*mut T, *mut U> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_477_4f127(
        alloc_: *mut ZoneAllocator<pair<*mut T, *mut U>>,
        slot: *mut map_slot_type<*mut T, *mut U>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut *mut T>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        Self::emplace(slot);
        if value_ {
            allocator_traits::<ZoneAllocator<pair<*mut T, *mut U>>>::__Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_6e60b::<*mut ZoneAllocator<pair<*mut T, *mut U>>, *mut T, U>(alloc_, (*slot).mutable_value(), *args, *args_4, *args_5);
        } else {
            allocator_traits::<ZoneAllocator<pair<*mut T, *mut U>>>::__Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_6e60b::<*mut ZoneAllocator<pair<*mut T, *mut U>>, *mut T, U>(alloc_, &raw mut (*slot).value, *args, *args_4, *args_5);
        }
    }
}

impl<V: Copy> map_slot_policy<string, V> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn container_internal_destroy_T_T_511_669ed(
        alloc_: *mut allocator<pair<string, V>>,
        slot: *mut map_slot_type<string, V>,
    ) -> integral_constant<bool> {
        if value_ {
            allocator_traits::<allocator<pair<string, V>>>::__Cr_destroy_T_T_372_52f8b::<V>(
                *alloc_,
                (*slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator<pair<string, V>>>::__Cr_destroy_T_T_372_52f8b::<V>(
                *alloc_,
                &raw mut (*slot).value,
            );
        }
        IsDestructionTrivial()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn container_internal_transfer_T_T_T_521_9ed0d(
        alloc_: *mut allocator<pair<string, V>>,
        new_slot: *mut map_slot_type<string, V>,
        old_slot: *mut map_slot_type<string, V>,
    ) -> integral_constant<bool> {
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
                launder::<*mut pair<string, V>>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<string, V>>(),
            );
            return is_relocatable;
        }
        if value_ {
            allocator_traits::<allocator<pair<string, V>>>::__Cr_construct_T_T_T_361_995b3(
                *alloc_,
                (*new_slot).mutable_value(),
                (*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator<pair<string, V>>>::__Cr_construct_T_T_T_361_bc783::<V>(
                *alloc_,
                &raw mut (*new_slot).value,
                &raw mut (*old_slot).value,
            );
        }
        Self::container_internal_destroy_T_T_511_669ed(alloc_, old_slot);
        is_relocatable
    }
}

#[cfg(feature = "v8")]
impl map_slot_policy<*mut Isolate, vector_PooledVirtualMemory> {
    #[inline]
    pub unsafe fn destroy_map_slot_type_Isolate_ptr_e1d7_ptr<T: Copy>(
        alloc_: *mut allocator<T>,
        slot: *mut map_slot_type<*mut Isolate, vector_PooledVirtualMemory>,
    ) -> integral_constant<bool> {
        if value_ {
            allocator_traits::<allocator<T>>::__Cr_destroy_T_T_372_7aa89(*alloc_, (*slot).mutable_value());
        } else {
            allocator_traits::<allocator<T>>::__Cr_destroy_T_T_372_7aa89(*alloc_, &raw mut (*slot).value);
        }
        IsDestructionTrivial()
    }

    #[inline]
    pub unsafe fn transfer_map_slot_type_Isolate_ptr_e1d7_ptr<T: Copy>(
        alloc_: *mut allocator<T>,
        new_slot: *mut map_slot_type<*mut Isolate, vector_PooledVirtualMemory>,
        old_slot: *mut map_slot_type<*mut Isolate, vector_PooledVirtualMemory>,
    ) -> integral_constant<bool> {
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
                launder::<*mut pair<*mut Isolate, vector_PooledVirtualMemory>>(&raw mut (*new_slot).value)
                    as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<*mut Isolate, vector_PooledVirtualMemory>>(),
            );
            return is_relocatable;
        }
        if value_ {
            allocator_traits::<allocator<T>>::__Cr_construct_T_T_T_361_19503::<
                *mut Isolate,
                MemoryPool_PooledVirtualMemory,
            >(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<allocator<T>>::__Cr_construct_T_T_T_361_19503::<
                *mut Isolate,
                MemoryPool_PooledVirtualMemory,
            >(*alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        Self::destroy_map_slot_type_Isolate_ptr_e1d7_ptr::<T>(alloc_, old_slot);
        is_relocatable
    }
}

#[cfg(feature = "v8")]
impl map_slot_policy<*mut Isolate, vector_PooledPage> {
    #[inline]
    pub unsafe fn destroy_map_slot_type_Isolate_ptr_vector_PooledPage_ptr<T: Copy>(
        alloc_: *mut allocator<T>,
        slot: *mut map_slot_type<*mut Isolate, vector_PooledPage>,
    ) -> integral_constant<bool> {
        if value_ {
            allocator_traits::<allocator<T>>::__Cr_destroy_T_T_372_12909(*alloc_, (*slot).mutable_value());
        } else {
            allocator_traits::<allocator<T>>::__Cr_destroy_T_T_372_12909(*alloc_, &raw mut (*slot).value);
        }
        IsDestructionTrivial()
    }

    #[inline]
    pub unsafe fn transfer_map_slot_type_Isolate_ptr_vector_PooledPage_ptr<T: Copy>(
        alloc_: *mut allocator<T>,
        new_slot: *mut map_slot_type<*mut Isolate, vector_PooledPage>,
        old_slot: *mut map_slot_type<*mut Isolate, vector_PooledPage>,
    ) -> integral_constant<bool> {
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
                launder::<*mut pair<*mut Isolate, vector_PooledPage>>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<*mut Isolate, vector_PooledPage>>(),
            );
            return is_relocatable;
        }
        if value_ {
            allocator_traits::<allocator<T>>::__Cr_construct_T_T_T_361_19503::<*mut Isolate, PooledPage>(
                *alloc_,
                (*new_slot).mutable_value(),
                (*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator<T>>::__Cr_construct_T_T_T_361_19503::<*mut Isolate, PooledPage>(
                *alloc_,
                &raw mut (*new_slot).value,
                &raw mut (*old_slot).value,
            );
        }
        Self::destroy_map_slot_type_Isolate_ptr_vector_PooledPage_ptr::<T>(alloc_, old_slot);
        is_relocatable
    }
}

/// Variadic arguments hash function that ignore the rest of the arguments.
/// Useful for usage with policy traits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashElement<Hash, const kIsAbsl: bool, const kSeedShift: usize> {
    pub seed: usize,
    pub _of: std::marker::PhantomData<Hash>,
}

#[cfg(feature = "v8")]
pub type container_internal_HashElement_Hash_1_0_baffa = HashElement<HashEq_Hash<*const HeapObjectHeader>, true, 0>;

#[cfg(feature = "redline")]
pub type container_internal_HashElement_Hash_1_0_87fa2 = HashElement<HashEq_Hash<*const Binding>, true, 0>;

#[cfg(feature = "redline")]
pub type container_internal_HashElement_Hash_1_0_fd2cf = HashElement<HashEq_Hash<*const Node>, true, 0>;

#[cfg(feature = "v8")]
pub type container_internal_HashElement_Hash_1_0_457fd = HashElement<HashEq_Hash<*const AstRawString>, true, 0>;

#[cfg(feature = "v8")]
pub type container_internal_HashElement_Hash_1_0_56213 = HashElement<HashEq_Hash<*const Instruction>, true, 0>;

#[cfg(feature = "v8")]
pub type container_internal_HashElement_Hash_1_0_15f9d = HashElement<HashEq_Hash<*const AllocateOp>, true, 0>;

#[cfg(feature = "v8")]
pub type container_internal_HashElement_Hash_1_0_b9468 = HashElement<HashEq_Hash<*const PackNode>, true, 0>;

#[cfg(feature = "v8")]
pub type container_internal_HashElement_Hash_1_0_136d6 = HashElement<HashEq_Hash<*const BasicBlock>, true, 0>;

#[cfg(feature = "v8")]
pub type container_internal_HashElement_Hash_1_0_21181 = HashElement<HashEq_Hash<*const NodeBase>, true, 0>;

#[cfg(feature = "v8")]
pub type container_internal_HashElement_Hash_1_0_f71ed = HashElement<HashEq_Hash<*mut HeapObjectHeader>, true, 0>;

#[cfg(feature = "unittests")]
pub type container_internal_HashElement_Hash_1_0_46bd6 = HashElement<HashEq_Hash<*mut DFA_State>, true, 0>;

#[cfg(feature = "unittests")]
pub type container_internal_HashElement_Hash_1_0_8d4a9 = HashElement<HashEq_Hash<*mut Regexp>, true, 0>;

#[cfg(feature = "redline")]
pub type container_internal_HashElement_Hash_1_0_543a9 = HashElement<HashEq_Hash<*mut Binding>, true, 0>;

#[cfg(feature = "redline")]
pub type container_internal_HashElement_Hash_1_0_638e7 = HashElement<HashEq_Hash<*mut Scope>, true, 0>;

#[cfg(feature = "v8")]
pub type container_internal_HashElement_Hash_1_0_bc3d7 = HashElement<HashEq_Hash<*mut Isolate>, true, 0>;

#[cfg(feature = "v8")]
pub type container_internal_HashElement_Hash_1_0_9424b = HashElement<HashEq_Hash<*mut NormalPage>, true, 0>;

#[cfg(feature = "v8")]
pub type container_internal_HashElement_Hash_1_0_951fb = HashElement<HashEq_Hash<*mut Block>, true, 0>;

#[cfg(feature = "v8")]
pub type container_internal_HashElement_Hash_1_0_a3f6a = HashElement<HashEq_Hash<*mut BasicBlock>, true, 0>;

#[cfg(feature = "v8")]
pub type container_internal_HashElement_Hash_1_0_952bd = HashElement<HashEq_Hash<*mut DeoptFrame>, true, 0>;

#[cfg(feature = "v8")]
pub type container_internal_HashElement_Hash_1_0_edef3 = HashElement<HashEq_Hash<*mut InlinedAllocation>, true, 0>;

#[cfg(feature = "v8")]
pub type container_internal_HashElement_Hash_1_0_6a1ba = HashElement<HashEq_Hash<*mut LoadTaggedField>, true, 0>;

#[cfg(feature = "v8")]
pub type container_internal_HashElement_Hash_1_0_6c81c = HashElement<HashEq_Hash<*mut NodeBase>, true, 0>;

#[cfg(feature = "v8")]
pub type container_internal_HashElement_Hash_1_0_07abe = HashElement<HashEq_Hash<*mut Phi>, true, 0>;

#[cfg(feature = "v8")]
pub type container_internal_HashElement_Hash_1_0_241d2 = HashElement<HashEq_Hash<*mut ValueNode>, true, 0>;

#[cfg(feature = "v8")]
pub type container_internal_HashElement_Hash_1_0_fbe20 = HashElement<HashEq_Hash<*mut VirtualObject>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElement_StringHash_1_0 = HashElement<StringHash, true, 0>;

#[cfg(feature = "unittests")]
pub type HashElement_Hash_FastTypeIdType_1_0 = HashElement<Hash<FastTypeIdType>, true, 0>;

#[cfg(feature = "unittests")]
pub type HashElement_Hash_DictionaryEntry_string_1_0 = HashElement<Hash<DictionaryEntry<string>>, true, 0>;

#[cfg(feature = "unittests")]
pub type HashElement_9783 = HashElement<Hash<DictionaryEntry<vector_i32>>, true, 0>;

#[cfg(feature = "unittests")]
pub type HashElement_583b = HashElement<Hash<DictionaryEntry<vector_JsType>>, true, 0>;

#[cfg(feature = "unittests")]
pub type HashElement_586e = HashElement<Hash<DictionaryEntry<vector_u16>>, true, 0>;

pub type HashElement_Hash_i32_1_0 = HashElement<Hash<i32>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElement_Hash_pair_OpIndex_i32_1_0 = HashElement<Hash_pair_OpIndex_i32, true, 0>;

pub type HashElement_Hash_u8_1_0 = HashElement<Hash<u8>, true, 0>;

pub type HashElement_Hash_u32_1_0 = HashElement<Hash<u32>, true, 0>;

pub type HashElement_Hash_usize_1_0 = HashElement<Hash<usize>, true, 0>;

pub type HashElement_Hash_u16_1_0 = HashElement<Hash<u16>, true, 0>;

#[cfg(feature = "unittests")]
pub type HashElement_Hash_SnapshotScopeId_1_0 = HashElement<Hash<SnapshotScopeId>, true, 0>;

pub type HashElement_Hash_WasmCodePointer_1_0 = HashElement<Hash<WasmCodePointer>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElement_Hash_BlockIndex_1_0 = HashElement<Hash<BlockIndex>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElement_Hash_MemoryAddress_1_0 = HashElement<Hash<MemoryAddress>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElement_Hash_OpIndex_1_0 = HashElement<Hash<OpIndex>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElement_Hash_V_String__1_0 = HashElement<Hash<V<String_>>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElement_Hash_V_None__1_0 = HashElement<Hash<V<None_>>, true, 0>;

#[cfg(feature = "v8")]
pub type HashElement_Hash_ObjectField_1_0 = HashElement<Hash<ObjectField>, true, 0>;

#[cfg(feature = "unittests")]
pub type HashElement_StateHash_0_8 = HashElement<DFA_StateHash, false, 8>;

#[cfg(feature = "unittests")]
pub type HashElement_PrefilterHash_0_8 = HashElement<PrefilterTree_PrefilterHash, false, 8>;

#[cfg(feature = "v8")]
pub type HashElement_hash_BasePage_ptr_0_8 = HashElement<hash<*mut BasePage>, false, 8>;

#[cfg(feature = "torque_base")]
pub type HashElement_hash_pair_usize_Symbol_ptr_0_8 = HashElement<hash_pair_usize_Symbol_ptr, false, 8>;

#[cfg(feature = "v8")]
pub type HashElement_hash_MutablePage_ptr_0_8 = HashElement<hash_MutablePage_ptr, false, 8>;

#[cfg(feature = "torque_base")]
pub type HashElement_hash_Item_0_8 = HashElement<hash<Item>, false, 8>;

#[cfg(feature = "v8")]
pub type HashElement_Hasher_0_8 = HashElement<Object_Hasher, false, 8>;

impl<Hash: Copy> HashElement<Hash, true, 0> {
    #[inline]
    pub unsafe fn container_internal_new_T_usize_0268f(h: Hash, s: usize) -> Self {
        Self { seed: s, _of: std::marker::PhantomData }
    }
}

impl<Hash: Copy> HashElement<Hash, false, 8> {
    #[inline]
    pub unsafe fn container_internal_new_T_usize_42673(h: Hash, s: usize) -> Self {
        Self { seed: s >> 8, _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HashElement<HashEq_Hash<*const T>, true, 0> {
    #[inline]
    pub unsafe fn container_internal_call_T_T_const_580_57005(
        this: *const Self,
        key: *const T,
        p2: *mut *const T,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_internal_hash_Hash_ref_T_usize_const_402_15df9::<T>(
            HashEq_Hash::<*const T> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn container_internal_call_T_T_T_const_580_deefd<U: Copy>(
        this: *const Self,
        key: *const T,
        p2: *const *const T,
        p3: *mut U,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_internal_hash_Hash_ref_T_usize_const_402_15df9::<T>(
            HashEq_Hash::<*const T> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn container_internal_call_T_const_580_00277(this: *const Self, key: *const T) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_internal_hash_Hash_ref_T_usize_const_402_15df9::<T>(
            HashEq_Hash::<*const T> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HashElement<HashEq_Hash<T>, true, 0> {
    #[inline]
    pub unsafe fn container_internal_call_T_const_580_1f193<U: Copy>(this: *const Self, key: *mut U) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_internal_hash_Hash_ref_T_usize_const_402_1f54d::<T, U>(
            HashEq_Hash::<T> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HashElement<HashEq_Hash<*mut T>, true, 0> {
    #[inline]
    pub unsafe fn container_internal_call_T_T_const_580_9ebb7(
        this: *const Self,
        key: *mut T,
        p2: *mut *mut T,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_internal_hash_Hash_ref_T_usize_const_402_1f54d::<*mut T, T>(
            HashEq_Hash::<*mut T> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn container_internal_call_T_T_T_const_580_4642f<U: Copy>(
        this: *const Self,
        key: *mut T,
        p2: *const *mut T,
        p3: *mut U,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_internal_hash_Hash_ref_T_usize_const_402_1f54d::<*mut T, T>(
            HashEq_Hash::<*mut T> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn container_internal_call_T_const_580_6fd07<U: Copy>(this: *const Self, key: *mut U) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_internal_hash_Hash_ref_T_usize_const_402_36d61::<T, U>(
            HashEq_Hash::<*mut T> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

#[cfg(feature = "v8")]
impl HashElement_StringHash_1_0 {
    #[inline]
    pub unsafe fn call_string_ref<T: Copy>(
        this: *const Self,
        key: *const string,
        p2: *const string,
        p3: *mut T,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_StringHash_string(StringHash { _empty: 0 }, key, (*this).seed)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> HashElement<Hash<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>, true, 0> {
    #[inline]
    pub unsafe fn container_internal_call_T_T_const_580_5611b(
        this: *const Self,
        key: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        p2: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_78539::<T>(
            Hash::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn container_internal_call_T_const_580_84855(
        this: *const Self,
        key: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_78539::<T>(
            Hash::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

impl HashElement_Hash_i32_1_0 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_i32_ref<T: Copy>(this: *const Self, key: i32, p2: *const i32, p3: *mut T) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_i32_i32(
            Hash::<i32> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

impl HashElement_Hash_u32_1_0 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_u32_ref<T: Copy>(this: *const Self, key: u32, p2: *const u32, p3: *mut T) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_u32_u32(
            Hash::<u32> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

impl HashElement_Hash_usize_1_0 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_usize_ref<T: Copy>(this: *const Self, key: usize, p2: *const usize, p3: *mut T) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_usize_usize(
            Hash::<usize> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

#[cfg(feature = "v8")]
impl HashElement_Hash_OpIndex_1_0 {
    #[inline]
    pub unsafe fn call_OpIndex_ref<T: Copy>(this: *const Self, key: OpIndex, p2: *const OpIndex, p3: *mut T) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_OpIndex_OpIndex(
            Hash::<OpIndex> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HashElement<Hash<V<T>>, true, 0> {
    #[inline]
    pub unsafe fn container_internal_call_T_const_580_fb1d7(this: *const Self, key: V<T>) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_internal_hash_T_T_usize_const_402_9bf57::<T>(
            Hash::<V<T>> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

#[cfg(feature = "v8")]
impl HashElement_Hasher_0_8 {
    #[inline]
    pub unsafe fn container_internal_call_T_const_580_75adb<T: Copy>(
        self,
        key: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        Object_Hasher { _empty: 0 }.call(Tagged_Object::new_TaggedImpl_1_usize(key.base.base)) ^ self.seed
    }
}

/// No arguments function hash function for a specific key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey<Hash, Key, const kIsAbsl: bool, const kSeedShift: usize, T> {
    pub key: T,
    pub _of: std::marker::PhantomData<(Hash, Key)>,
}

#[cfg(feature = "v8")]
pub type HashKey_Hash_8f1e =
    HashKey<HashEq_Hash<*const HeapObjectHeader>, *const HeapObjectHeader, true, 0, *const HeapObjectHeader>;

#[cfg(feature = "v8")]
pub type container_internal_HashKey_Hash_HeapObjectHeader_ptr_1_0_a17f6 =
    HashKey<HashEq_Hash<*const HeapObjectHeader>, *mut HeapObjectHeader, true, 0, *mut HeapObjectHeader>;

#[cfg(feature = "redline")]
pub type container_internal_HashKey_Hash_Binding_ptr_1_0_28521 =
    HashKey<HashEq_Hash<*const Binding>, *mut Binding, true, 0, *mut Binding>;

#[cfg(feature = "redline")]
pub type HashKey_Hash_Node_ptr_1_0 = HashKey<HashEq_Hash<*const Node>, *mut Node, true, 0, *mut Node>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_const_AstRawString_ptr_1_0 =
    HashKey<HashEq_Hash<*const AstRawString>, *const AstRawString, true, 0, *const AstRawString>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_const_Instruction_ptr_1_0 =
    HashKey<HashEq_Hash<*const Instruction>, *const Instruction, true, 0, *const Instruction>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_const_AllocateOp_ptr_1_0 =
    HashKey<HashEq_Hash<*const AllocateOp>, *const AllocateOp, true, 0, *const AllocateOp>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_const_PackNode_ptr_1_0 =
    HashKey<HashEq_Hash<*const PackNode>, *const PackNode, true, 0, *const PackNode>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_const_BasicBlock_ptr_1_0 =
    HashKey<HashEq_Hash<*const BasicBlock>, *const BasicBlock, true, 0, *const BasicBlock>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_const_NodeBase_ptr_1_0 =
    HashKey<HashEq_Hash<*const NodeBase>, *const NodeBase, true, 0, *const NodeBase>;

#[cfg(feature = "v8")]
pub type container_internal_HashKey_Hash_HeapObjectHeader_ptr_1_0_d32be =
    HashKey<HashEq_Hash<*mut HeapObjectHeader>, *mut HeapObjectHeader, true, 0, *mut HeapObjectHeader>;

#[cfg(feature = "unittests")]
pub type HashKey_Hash_State_ptr_1_0 = HashKey<HashEq_Hash<*mut DFA_State>, *mut DFA_State, true, 0, *mut DFA_State>;

#[cfg(feature = "unittests")]
pub type HashKey_Hash_Regexp_ptr_1_0 = HashKey<HashEq_Hash<*mut Regexp>, *mut Regexp, true, 0, *mut Regexp>;

#[cfg(feature = "redline")]
pub type container_internal_HashKey_Hash_Binding_ptr_1_0_6cfcb =
    HashKey<HashEq_Hash<*mut Binding>, *mut Binding, true, 0, *mut Binding>;

#[cfg(feature = "redline")]
pub type HashKey_Hash_Scope_ptr_1_0 = HashKey<HashEq_Hash<*mut Scope>, *mut Scope, true, 0, *mut Scope>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Isolate_ptr_1_0 = HashKey<HashEq_Hash<*mut Isolate>, *mut Isolate, true, 0, *mut Isolate>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_NormalPage_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NormalPage>, *mut NormalPage, true, 0, *mut NormalPage>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Block_ptr_1_0 = HashKey<HashEq_Hash<*mut Block>, *mut Block, true, 0, *mut Block>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_BasicBlock_ptr_1_0 =
    HashKey<HashEq_Hash<*mut BasicBlock>, *mut BasicBlock, true, 0, *mut BasicBlock>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_DeoptFrame_ptr_1_0 =
    HashKey<HashEq_Hash<*mut DeoptFrame>, *mut DeoptFrame, true, 0, *mut DeoptFrame>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_InlinedAllocation_ptr_1_0 =
    HashKey<HashEq_Hash<*mut InlinedAllocation>, *mut InlinedAllocation, true, 0, *mut InlinedAllocation>;

#[cfg(feature = "v8")]
pub type container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_a034f =
    HashKey<HashEq_Hash<*mut LoadTaggedField>, *mut LoadTaggedField, true, 0, *mut LoadTaggedField>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Abort_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut Abort, true, 0, *mut Abort>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_30d6 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut AllocateElementsArray, true, 0, *mut AllocateElementsArray>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_AllocationBlock_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut AllocationBlock, true, 0, *mut AllocationBlock>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ArgumentsElements_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ArgumentsElements, true, 0, *mut ArgumentsElements>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ArgumentsLength_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ArgumentsLength, true, 0, *mut ArgumentsLength>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_AssertInt32_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut AssertInt32, true, 0, *mut AssertInt32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_AssertPeeled_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut AssertPeeled, true, 0, *mut AssertPeeled>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_AssertRangeFloat64_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut AssertRangeFloat64, true, 0, *mut AssertRangeFloat64>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_AssertRangeInt32_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut AssertRangeInt32, true, 0, *mut AssertRangeInt32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_AssumeMap_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut AssumeMap, true, 0, *mut AssumeMap>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_AssumeType_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut AssumeType, true, 0, *mut AssumeType>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_e1b1 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut BigIntBinaryOperation, true, 0, *mut BigIntBinaryOperation>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_BigIntCompare_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut BigIntCompare, true, 0, *mut BigIntCompare>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_BigIntNegate_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut BigIntNegate, true, 0, *mut BigIntNegate>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_0f34 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut BranchIfFloat64Compare, true, 0, *mut BranchIfFloat64Compare>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_89f8 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut BranchIfFloat64IsHole, true, 0, *mut BranchIfFloat64IsHole>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_cde9 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut BranchIfFloat64IsUndefinedOrHole,
    true,
    0,
    *mut BranchIfFloat64IsUndefinedOrHole,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_225d =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut BranchIfFloat64ToBooleanTrue, true, 0, *mut BranchIfFloat64ToBooleanTrue>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_2a7e = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut BranchIfHoleyFloat64ToBooleanTrue,
    true,
    0,
    *mut BranchIfHoleyFloat64ToBooleanTrue,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_30d9 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut BranchIfInt32BitwiseAndNonZero,
    true,
    0,
    *mut BranchIfInt32BitwiseAndNonZero,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_4743 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut BranchIfInt32Compare, true, 0, *mut BranchIfInt32Compare>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_2db9 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut BranchIfInt32ToBooleanTrue, true, 0, *mut BranchIfInt32ToBooleanTrue>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_9987 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut BranchIfIntPtrToBooleanTrue, true, 0, *mut BranchIfIntPtrToBooleanTrue>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_BranchIfJSReceiver_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut BranchIfJSReceiver, true, 0, *mut BranchIfJSReceiver>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_9160 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut BranchIfReferenceEqual, true, 0, *mut BranchIfReferenceEqual>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_6a1f =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut BranchIfRootConstant, true, 0, *mut BranchIfRootConstant>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_BranchIfSmi_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut BranchIfSmi, true, 0, *mut BranchIfSmi>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_5763 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut BranchIfToBooleanTrue, true, 0, *mut BranchIfToBooleanTrue>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_eafa =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut BranchIfTypedArrayBounds, true, 0, *mut BranchIfTypedArrayBounds>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_6315 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut BranchIfUint32Compare, true, 0, *mut BranchIfUint32Compare>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_5784 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut BranchIfUndefinedOrNull, true, 0, *mut BranchIfUndefinedOrNull>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_4d49 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut BranchIfUndetectable, true, 0, *mut BranchIfUndetectable>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_54dd =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut BuiltinStringFromCharCode, true, 0, *mut BuiltinStringFromCharCode>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_6a83 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
    true,
    0,
    *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Call_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut Call, true, 0, *mut Call>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CallBuiltin_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CallBuiltin, true, 0, *mut CallBuiltin>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CallForwardVarargs_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CallForwardVarargs, true, 0, *mut CallForwardVarargs>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_5db1 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CallKnownApiFunction, true, 0, *mut CallKnownApiFunction>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CallKnownBuiltin_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CallKnownBuiltin, true, 0, *mut CallKnownBuiltin>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CallKnownJSFunction_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CallKnownJSFunction, true, 0, *mut CallKnownJSFunction>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CallRuntime_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CallRuntime, true, 0, *mut CallRuntime>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CallSelf_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut CallSelf, true, 0, *mut CallSelf>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CallWithArrayLike_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CallWithArrayLike, true, 0, *mut CallWithArrayLike>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CallWithSpread_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CallWithSpread, true, 0, *mut CallWithSpread>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_a3fd =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ChangeFloat64ToHoleyFloat64, true, 0, *mut ChangeFloat64ToHoleyFloat64>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_cd65 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ChangeInt32ToFloat64, true, 0, *mut ChangeInt32ToFloat64>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_702c =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ChangeInt32ToHoleyFloat64, true, 0, *mut ChangeInt32ToHoleyFloat64>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_74d4 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ChangeIntPtrToFloat64, true, 0, *mut ChangeIntPtrToFloat64>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_fb54 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ChangeUint32ToFloat64, true, 0, *mut ChangeUint32ToFloat64>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_0f0e =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ChangeUint32ToHoleyFloat64, true, 0, *mut ChangeUint32ToHoleyFloat64>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_659b =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckCacheIndicesNotCleared, true, 0, *mut CheckCacheIndicesNotCleared>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_8f0e =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckConstructResult, true, 0, *mut CheckConstructResult>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_8a9a =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckDerivedConstructResult, true, 0, *mut CheckDerivedConstructResult>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_3c15 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckDetectableCallable, true, 0, *mut CheckDetectableCallable>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckDynamicValue_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckDynamicValue, true, 0, *mut CheckDynamicValue>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckFloat64IsSmi_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckFloat64IsSmi, true, 0, *mut CheckFloat64IsSmi>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_a21e =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckFloat64SameValue, true, 0, *mut CheckFloat64SameValue>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckHeapObject_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckHeapObject, true, 0, *mut CheckHeapObject>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_1443 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckHoleyFloat64IsSmi, true, 0, *mut CheckHoleyFloat64IsSmi>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_73c4 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut CheckHoleyFloat64NotHoleOrUndefined,
    true,
    0,
    *mut CheckHoleyFloat64NotHoleOrUndefined,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckHomomorphicMap_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckHomomorphicMap, true, 0, *mut CheckHomomorphicMap>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckInstanceType_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckInstanceType, true, 0, *mut CheckInstanceType>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckInt32Condition_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckInt32Condition, true, 0, *mut CheckInt32Condition>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckInt32IsSmi_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckInt32IsSmi, true, 0, *mut CheckInt32IsSmi>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckIntPtrIsSmi_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckIntPtrIsSmi, true, 0, *mut CheckIntPtrIsSmi>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_08b6 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckJSDataViewBounds, true, 0, *mut CheckJSDataViewBounds>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_3269 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut CheckJSReceiverOrNullOrUndefined,
    true,
    0,
    *mut CheckJSReceiverOrNullOrUndefined,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckMaglevType_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckMaglevType, true, 0, *mut CheckMaglevType>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckMaps_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckMaps, true, 0, *mut CheckMaps>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_e2a5 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut CheckMapsWithAlreadyLoadedMap,
    true,
    0,
    *mut CheckMapsWithAlreadyLoadedMap,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ef4b =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckMapsWithMigration, true, 0, *mut CheckMapsWithMigration>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_f08b = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut CheckMapsWithMigrationAndDeopt,
    true,
    0,
    *mut CheckMapsWithMigrationAndDeopt,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckNotHole_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckNotHole, true, 0, *mut CheckNotHole>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckNotUndefined_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckNotUndefined, true, 0, *mut CheckNotUndefined>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckNumber_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckNumber, true, 0, *mut CheckNumber>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckSmi_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckSmi, true, 0, *mut CheckSmi>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckString_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckString, true, 0, *mut CheckString>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_986c =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckStringOrOddball, true, 0, *mut CheckStringOrOddball>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_023b =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckStringOrStringWrapper, true, 0, *mut CheckStringOrStringWrapper>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckSymbol_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckSymbol, true, 0, *mut CheckSymbol>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_c8af =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckTypedArrayBounds, true, 0, *mut CheckTypedArrayBounds>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_6345 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckTypedArrayValid, true, 0, *mut CheckTypedArrayValid>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckUint32IsSmi_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckUint32IsSmi, true, 0, *mut CheckUint32IsSmi>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckValue_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckValue, true, 0, *mut CheckValue>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_4871 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckValueEqualsInt32, true, 0, *mut CheckValueEqualsInt32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_1d54 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckValueEqualsString, true, 0, *mut CheckValueEqualsString>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_5678 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedFloat64ToInt32, true, 0, *mut CheckedFloat64ToInt32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_e132 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut CheckedFloat64ToSmiSizedInt32,
    true,
    0,
    *mut CheckedFloat64ToSmiSizedInt32,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_d3cf =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedFloat64ToUint32, true, 0, *mut CheckedFloat64ToUint32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_085d =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedHoleyFloat64ToFloat64, true, 0, *mut CheckedHoleyFloat64ToFloat64>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_dd82 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedHoleyFloat64ToInt32, true, 0, *mut CheckedHoleyFloat64ToInt32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_9909 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut CheckedHoleyFloat64ToSmiSizedInt32,
    true,
    0,
    *mut CheckedHoleyFloat64ToSmiSizedInt32,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_d36a =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedHoleyFloat64ToUint32, true, 0, *mut CheckedHoleyFloat64ToUint32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_4a8f =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedInt32ToUint32, true, 0, *mut CheckedInt32ToUint32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_cbeb =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedIntPtrToInt32, true, 0, *mut CheckedIntPtrToInt32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ea4a =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedIntPtrToUint32, true, 0, *mut CheckedIntPtrToUint32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_1a35 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedInternalizedString, true, 0, *mut CheckedInternalizedString>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_30fa = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut CheckedNumberOrOddballToFloat64,
    true,
    0,
    *mut CheckedNumberOrOddballToFloat64,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_b739 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut CheckedNumberOrOddballToHoleyFloat64,
    true,
    0,
    *mut CheckedNumberOrOddballToHoleyFloat64,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_5624 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut CheckedNumberOrOddballToUint8Clamped,
    true,
    0,
    *mut CheckedNumberOrOddballToUint8Clamped,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_0ba6 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedNumberToFloat64, true, 0, *mut CheckedNumberToFloat64>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ed95 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedNumberToInt32, true, 0, *mut CheckedNumberToInt32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_a900 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedObjectToIndex, true, 0, *mut CheckedObjectToIndex>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckedSmiDecrement_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedSmiDecrement, true, 0, *mut CheckedSmiDecrement>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckedSmiIncrement_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedSmiIncrement, true, 0, *mut CheckedSmiIncrement>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_2cb1 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedSmiSizedInt32, true, 0, *mut CheckedSmiSizedInt32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_fa41 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedSmiTagFloat64, true, 0, *mut CheckedSmiTagFloat64>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_1f99 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedSmiTagHoleyFloat64, true, 0, *mut CheckedSmiTagHoleyFloat64>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckedSmiTagInt32_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedSmiTagInt32, true, 0, *mut CheckedSmiTagInt32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckedSmiTagIntPtr_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedSmiTagIntPtr, true, 0, *mut CheckedSmiTagIntPtr>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckedSmiTagUint32_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedSmiTagUint32, true, 0, *mut CheckedSmiTagUint32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckedSmiUntag_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedSmiUntag, true, 0, *mut CheckedSmiUntag>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_5519 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckedUint32ToInt32, true, 0, *mut CheckedUint32ToInt32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CheckpointedJump_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CheckpointedJump, true, 0, *mut CheckpointedJump>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ConsStringMap_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ConsStringMap, true, 0, *mut ConsStringMap>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ConstantGapMove_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ConstantGapMove, true, 0, *mut ConstantGapMove>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Construct_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut Construct, true, 0, *mut Construct>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_760f =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ConstructForwardVarargs, true, 0, *mut ConstructForwardVarargs>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ConstructWithSpread_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ConstructWithSpread, true, 0, *mut ConstructWithSpread>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_eade =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ConvertHoleToUndefined, true, 0, *mut ConvertHoleToUndefined>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ConvertReceiver_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ConvertReceiver, true, 0, *mut ConvertReceiver>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CreateArrayLiteral_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CreateArrayLiteral, true, 0, *mut CreateArrayLiteral>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CreateClosure_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CreateClosure, true, 0, *mut CreateClosure>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_457d =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CreateFastArrayElements, true, 0, *mut CreateFastArrayElements>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_2910 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CreateFunctionContext, true, 0, *mut CreateFunctionContext>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CreateObjectLiteral_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CreateObjectLiteral, true, 0, *mut CreateObjectLiteral>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_CreateRegExpLiteral_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CreateRegExpLiteral, true, 0, *mut CreateRegExpLiteral>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_c614 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CreateShallowArrayLiteral, true, 0, *mut CreateShallowArrayLiteral>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ecd3 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut CreateShallowObjectLiteral, true, 0, *mut CreateShallowObjectLiteral>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Dead_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut Dead, true, 0, *mut Dead>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_DeadValue_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut DeadValue, true, 0, *mut DeadValue>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_DebugBreak_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut DebugBreak, true, 0, *mut DebugBreak>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_8ea2 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut DefineKeyedOwnGeneric, true, 0, *mut DefineKeyedOwnGeneric>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_5b5a =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut DefineNamedOwnGeneric, true, 0, *mut DefineNamedOwnGeneric>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_DeleteProperty_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut DeleteProperty, true, 0, *mut DeleteProperty>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Deopt_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut Deopt, true, 0, *mut Deopt>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_b365 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut EnsureWritableFastElements, true, 0, *mut EnsureWritableFastElements>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_c7bb =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ExtendPropertiesBackingStore, true, 0, *mut ExtendPropertiesBackingStore>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_FastCreateClosure_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut FastCreateClosure, true, 0, *mut FastCreateClosure>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Float64Abs_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64Abs, true, 0, *mut Float64Abs>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Float64Add_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64Add, true, 0, *mut Float64Add>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Float64Compare_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64Compare, true, 0, *mut Float64Compare>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Float64Constant_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64Constant, true, 0, *mut Float64Constant>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_3e90 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64CountLeadingZeros, true, 0, *mut Float64CountLeadingZeros>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Float64Divide_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64Divide, true, 0, *mut Float64Divide>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Float64Exponentiate_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64Exponentiate, true, 0, *mut Float64Exponentiate>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_2c09 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64Ieee754Binary, true, 0, *mut Float64Ieee754Binary>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Float64Ieee754Unary_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64Ieee754Unary, true, 0, *mut Float64Ieee754Unary>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Float64Max_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64Max, true, 0, *mut Float64Max>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Float64Min_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64Min, true, 0, *mut Float64Min>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Float64Modulus_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64Modulus, true, 0, *mut Float64Modulus>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Float64Multiply_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64Multiply, true, 0, *mut Float64Multiply>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Float64Negate_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64Negate, true, 0, *mut Float64Negate>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Float64Round_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64Round, true, 0, *mut Float64Round>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_5cd2 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64RoundToFloat32, true, 0, *mut Float64RoundToFloat32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Float64SameValue_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64SameValue, true, 0, *mut Float64SameValue>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_4d9e =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64SpeculateSafeAdd, true, 0, *mut Float64SpeculateSafeAdd>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Float64Sqrt_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64Sqrt, true, 0, *mut Float64Sqrt>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Float64Subtract_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64Subtract, true, 0, *mut Float64Subtract>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Float64ToBoolean_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64ToBoolean, true, 0, *mut Float64ToBoolean>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ae49 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64ToSilencedFloat64, true, 0, *mut Float64ToSilencedFloat64>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Float64ToString_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64ToString, true, 0, *mut Float64ToString>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Float64ToTagged_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64ToTagged, true, 0, *mut Float64ToTagged>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_240e =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Float64ToUint8Clamped, true, 0, *mut Float64ToUint8Clamped>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ForInNext_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut ForInNext, true, 0, *mut ForInNext>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ForInPrepare_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ForInPrepare, true, 0, *mut ForInPrepare>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_FulfillPromise_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut FulfillPromise, true, 0, *mut FulfillPromise>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_df4c =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut FunctionEntryStackCheck, true, 0, *mut FunctionEntryStackCheck>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GapMove_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut GapMove, true, 0, *mut GapMove>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_15de =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GeneratorRestoreRegister, true, 0, *mut GeneratorRestoreRegister>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GeneratorStore_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GeneratorStore, true, 0, *mut GeneratorStore>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GenericAdd_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericAdd, true, 0, *mut GenericAdd>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GenericBitwiseAnd_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericBitwiseAnd, true, 0, *mut GenericBitwiseAnd>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GenericBitwiseNot_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericBitwiseNot, true, 0, *mut GenericBitwiseNot>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GenericBitwiseOr_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericBitwiseOr, true, 0, *mut GenericBitwiseOr>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GenericBitwiseXor_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericBitwiseXor, true, 0, *mut GenericBitwiseXor>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GenericDecrement_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericDecrement, true, 0, *mut GenericDecrement>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GenericDivide_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericDivide, true, 0, *mut GenericDivide>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GenericEqual_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericEqual, true, 0, *mut GenericEqual>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GenericExponentiate_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericExponentiate, true, 0, *mut GenericExponentiate>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GenericGreaterThan_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericGreaterThan, true, 0, *mut GenericGreaterThan>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_6dd0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericGreaterThanOrEqual, true, 0, *mut GenericGreaterThanOrEqual>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GenericIncrement_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericIncrement, true, 0, *mut GenericIncrement>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GenericLessThan_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericLessThan, true, 0, *mut GenericLessThan>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_680a =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericLessThanOrEqual, true, 0, *mut GenericLessThanOrEqual>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GenericModulus_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericModulus, true, 0, *mut GenericModulus>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GenericMultiply_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericMultiply, true, 0, *mut GenericMultiply>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GenericNegate_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericNegate, true, 0, *mut GenericNegate>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GenericShiftLeft_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericShiftLeft, true, 0, *mut GenericShiftLeft>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GenericShiftRight_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericShiftRight, true, 0, *mut GenericShiftRight>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_6f70 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericShiftRightLogical, true, 0, *mut GenericShiftRightLogical>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GenericStrictEqual_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericStrictEqual, true, 0, *mut GenericStrictEqual>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GenericSubtract_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GenericSubtract, true, 0, *mut GenericSubtract>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_2a64 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut GetContinuationPreservedEmbedderData,
    true,
    0,
    *mut GetContinuationPreservedEmbedderData,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GetIterator_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GetIterator, true, 0, *mut GetIterator>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GetKeyedGeneric_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GetKeyedGeneric, true, 0, *mut GetKeyedGeneric>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ff0f =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GetSecondReturnedValue, true, 0, *mut GetSecondReturnedValue>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_GetTemplateObject_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut GetTemplateObject, true, 0, *mut GetTemplateObject>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_9f32 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut HandleNoHeapWritesInterrupt, true, 0, *mut HandleNoHeapWritesInterrupt>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_HasInPrototypeChain_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut HasInPrototypeChain, true, 0, *mut HasInPrototypeChain>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_HeapConstant_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut HeapConstant, true, 0, *mut HeapConstant>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_8bee =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut HoleyFloat64Constant, true, 0, *mut HoleyFloat64Constant>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_31ea = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut HoleyFloat64IsUndefinedOrHole,
    true,
    0,
    *mut HoleyFloat64IsUndefinedOrHole,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_e9e4 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut HoleyFloat64ToTagged, true, 0, *mut HoleyFloat64ToTagged>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Identity_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut Identity, true, 0, *mut Identity>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_InitialValue_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut InitialValue, true, 0, *mut InitialValue>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_8271 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32AbsWithOverflow, true, 0, *mut Int32AbsWithOverflow>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Int32Add_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32Add, true, 0, *mut Int32Add>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_c6f9 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32AddWithOverflow, true, 0, *mut Int32AddWithOverflow>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Int32BitwiseAnd_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32BitwiseAnd, true, 0, *mut Int32BitwiseAnd>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Int32BitwiseNot_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32BitwiseNot, true, 0, *mut Int32BitwiseNot>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Int32BitwiseOr_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32BitwiseOr, true, 0, *mut Int32BitwiseOr>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Int32BitwiseXor_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32BitwiseXor, true, 0, *mut Int32BitwiseXor>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Int32Compare_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32Compare, true, 0, *mut Int32Compare>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Int32Constant_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32Constant, true, 0, *mut Int32Constant>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_b3e4 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32CountLeadingZeros, true, 0, *mut Int32CountLeadingZeros>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Int32Decrement_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32Decrement, true, 0, *mut Int32Decrement>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_84d8 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32DecrementWithOverflow, true, 0, *mut Int32DecrementWithOverflow>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Int32Divide_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32Divide, true, 0, *mut Int32Divide>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_0358 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32DivideWithOverflow, true, 0, *mut Int32DivideWithOverflow>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Int32Increment_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32Increment, true, 0, *mut Int32Increment>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_dd00 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32IncrementWithOverflow, true, 0, *mut Int32IncrementWithOverflow>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_77aa =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32ModulusWithOverflow, true, 0, *mut Int32ModulusWithOverflow>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Int32Multiply_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32Multiply, true, 0, *mut Int32Multiply>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_1abf =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32MultiplyOverflownBits, true, 0, *mut Int32MultiplyOverflownBits>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_f7a3 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32MultiplyWithOverflow, true, 0, *mut Int32MultiplyWithOverflow>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_1f32 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32NegateWithOverflow, true, 0, *mut Int32NegateWithOverflow>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Int32ShiftLeft_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32ShiftLeft, true, 0, *mut Int32ShiftLeft>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Int32ShiftRight_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32ShiftRight, true, 0, *mut Int32ShiftRight>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_5958 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32ShiftRightLogical, true, 0, *mut Int32ShiftRightLogical>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Int32Subtract_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32Subtract, true, 0, *mut Int32Subtract>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_7145 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32SubtractWithOverflow, true, 0, *mut Int32SubtractWithOverflow>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Int32ToBoolean_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32ToBoolean, true, 0, *mut Int32ToBoolean>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Int32ToNumber_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32ToNumber, true, 0, *mut Int32ToNumber>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Int32ToString_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32ToString, true, 0, *mut Int32ToString>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Int32ToUint8Clamped_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Int32ToUint8Clamped, true, 0, *mut Int32ToUint8Clamped>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_IntPtrConstant_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut IntPtrConstant, true, 0, *mut IntPtrConstant>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_IntPtrToBoolean_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut IntPtrToBoolean, true, 0, *mut IntPtrToBoolean>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_IntPtrToNumber_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut IntPtrToNumber, true, 0, *mut IntPtrToNumber>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Jump_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut Jump, true, 0, *mut Jump>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_JumpLoop_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut JumpLoop, true, 0, *mut JumpLoop>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_LoadContextSlot_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut LoadContextSlot, true, 0, *mut LoadContextSlot>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_3d57 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut LoadContextSlotNoCells, true, 0, *mut LoadContextSlotNoCells>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_743b =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut LoadDataViewByteLength, true, 0, *mut LoadDataViewByteLength>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_75ee =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut LoadDataViewDataPointer, true, 0, *mut LoadDataViewDataPointer>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_LoadDictionaryField_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut LoadDictionaryField, true, 0, *mut LoadDictionaryField>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_9963 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut LoadDoubleConstantTypedArrayElement,
    true,
    0,
    *mut LoadDoubleConstantTypedArrayElement,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_2283 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut LoadDoubleDataViewElement, true, 0, *mut LoadDoubleDataViewElement>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_5746 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut LoadDoubleTypedArrayElement, true, 0, *mut LoadDoubleTypedArrayElement>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_LoadEnumCacheLength_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut LoadEnumCacheLength, true, 0, *mut LoadEnumCacheLength>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_0e9a =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut LoadFixedArrayElement, true, 0, *mut LoadFixedArrayElement>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_cf4b =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut LoadFixedDoubleArrayElement, true, 0, *mut LoadFixedDoubleArrayElement>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_LoadFloat64_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut LoadFloat64, true, 0, *mut LoadFloat64>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_LoadGlobal_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut LoadGlobal, true, 0, *mut LoadGlobal>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_d3ea = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut LoadHoleyFixedDoubleArrayElement,
    true,
    0,
    *mut LoadHoleyFixedDoubleArrayElement,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_LoadInt32_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut LoadInt32, true, 0, *mut LoadInt32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_58f8 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut LoadInt32DataViewElement, true, 0, *mut LoadInt32DataViewElement>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_496f =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut LoadNamedFromSuperGeneric, true, 0, *mut LoadNamedFromSuperGeneric>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_LoadNamedGeneric_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut LoadNamedGeneric, true, 0, *mut LoadNamedGeneric>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_05a1 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut LoadSignedIntConstantTypedArrayElement,
    true,
    0,
    *mut LoadSignedIntConstantTypedArrayElement,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_f6d3 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut LoadSignedIntTypedArrayElement,
    true,
    0,
    *mut LoadSignedIntTypedArrayElement,
>;

#[cfg(feature = "v8")]
pub type container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_1c3a4 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut LoadTaggedField, true, 0, *mut LoadTaggedField>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ff29 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut LoadTaggedFieldByFieldIndex, true, 0, *mut LoadTaggedFieldByFieldIndex>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_f44b =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut LoadTypedArrayLength, true, 0, *mut LoadTypedArrayLength>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_09ae =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut LoadUint32DataViewElement, true, 0, *mut LoadUint32DataViewElement>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_75d3 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut LoadUnsignedIntConstantTypedArrayElement,
    true,
    0,
    *mut LoadUnsignedIntConstantTypedArrayElement,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_9b15 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut LoadUnsignedIntTypedArrayElement,
    true,
    0,
    *mut LoadUnsignedIntTypedArrayElement,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_LogicalNot_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut LogicalNot, true, 0, *mut LogicalNot>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_7e5d =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut MajorGCForCompilerTesting, true, 0, *mut MajorGCForCompilerTesting>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_MapPrototypeGet_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut MapPrototypeGet, true, 0, *mut MapPrototypeGet>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_d7d3 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut MapPrototypeGetInt32Key, true, 0, *mut MapPrototypeGetInt32Key>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_8f59 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut MaybeGrowFastElements, true, 0, *mut MaybeGrowFastElements>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_MigrateMapIfNeeded_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut MigrateMapIfNeeded, true, 0, *mut MigrateMapIfNeeded>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_NewConsString_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut NewConsString, true, 0, *mut NewConsString>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_NumberToString_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut NumberToString, true, 0, *mut NumberToString>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ObjectIsArray_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ObjectIsArray, true, 0, *mut ObjectIsArray>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ProcessWasmArgument_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ProcessWasmArgument, true, 0, *mut ProcessWasmArgument>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_876d =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ReduceInterruptBudgetForLoop, true, 0, *mut ReduceInterruptBudgetForLoop>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_75e8 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut ReduceInterruptBudgetForReturn,
    true,
    0,
    *mut ReduceInterruptBudgetForReturn,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_RegisterInput_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut RegisterInput, true, 0, *mut RegisterInput>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_RestLength_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut RestLength, true, 0, *mut RestLength>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Retain_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut Retain, true, 0, *mut Retain>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Return_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut Return, true, 0, *mut Return>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ReturnedValue_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ReturnedValue, true, 0, *mut ReturnedValue>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_RootConstant_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut RootConstant, true, 0, *mut RootConstant>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_65c4 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut SetContinuationPreservedEmbedderData,
    true,
    0,
    *mut SetContinuationPreservedEmbedderData,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_SetKeyedGeneric_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut SetKeyedGeneric, true, 0, *mut SetKeyedGeneric>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_SetNamedGeneric_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut SetNamedGeneric, true, 0, *mut SetNamedGeneric>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_SetPendingMessage_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut SetPendingMessage, true, 0, *mut SetPendingMessage>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_SetPrototypeHas_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut SetPrototypeHas, true, 0, *mut SetPrototypeHas>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_SmiConstant_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut SmiConstant, true, 0, *mut SmiConstant>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_SmiToString_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut SmiToString, true, 0, *mut SmiToString>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_a9dc = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut StoreContextSlotWithWriteBarrier,
    true,
    0,
    *mut StoreContextSlotWithWriteBarrier,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_11e3 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut StoreDoubleConstantTypedArrayElement,
    true,
    0,
    *mut StoreDoubleConstantTypedArrayElement,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_f7d6 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut StoreDoubleDataViewElement, true, 0, *mut StoreDoubleDataViewElement>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_b218 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut StoreDoubleTypedArrayElement, true, 0, *mut StoreDoubleTypedArrayElement>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_77ee = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut StoreFixedArrayElementNoWriteBarrier,
    true,
    0,
    *mut StoreFixedArrayElementNoWriteBarrier,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ab4e = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut StoreFixedArrayElementWithWriteBarrier,
    true,
    0,
    *mut StoreFixedArrayElementWithWriteBarrier,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_789b =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut StoreFixedDoubleArrayElement, true, 0, *mut StoreFixedDoubleArrayElement>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_9445 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut StoreFixedDoubleArrayHole, true, 0, *mut StoreFixedDoubleArrayHole>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_6a3e = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut StoreFixedHoleyDoubleArrayElement,
    true,
    0,
    *mut StoreFixedHoleyDoubleArrayElement,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_StoreFloat64_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut StoreFloat64, true, 0, *mut StoreFloat64>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_c6c4 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut StoreFloat64ContextCell, true, 0, *mut StoreFloat64ContextCell>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_StoreGlobal_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut StoreGlobal, true, 0, *mut StoreGlobal>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_9ab0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut StoreInArrayLiteralGeneric, true, 0, *mut StoreInArrayLiteralGeneric>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_StoreInt32_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut StoreInt32, true, 0, *mut StoreInt32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_a94a =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut StoreInt32ContextCell, true, 0, *mut StoreInt32ContextCell>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_8440 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut StoreInt32DataViewElement, true, 0, *mut StoreInt32DataViewElement>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_1bc7 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut StoreIntConstantTypedArrayElement,
    true,
    0,
    *mut StoreIntConstantTypedArrayElement,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_1367 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut StoreIntTypedArrayElement, true, 0, *mut StoreIntTypedArrayElement>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_StoreMap_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut StoreMap, true, 0, *mut StoreMap>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_StoreSmiContextCell_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut StoreSmiContextCell, true, 0, *mut StoreSmiContextCell>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_1817 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut StoreTaggedFieldNoWriteBarrier,
    true,
    0,
    *mut StoreTaggedFieldNoWriteBarrier,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_88ad = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut StoreTaggedFieldWithWriteBarrier,
    true,
    0,
    *mut StoreTaggedFieldWithWriteBarrier,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_e4ff = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut StoreTrustedPointerFieldWithWriteBarrier,
    true,
    0,
    *mut StoreTrustedPointerFieldWithWriteBarrier,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_StringAt_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut StringAt, true, 0, *mut StringAt>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_StringConcat_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut StringConcat, true, 0, *mut StringConcat>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_StringEqual_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut StringEqual, true, 0, *mut StringEqual>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_StringIndexOf_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut StringIndexOf, true, 0, *mut StringIndexOf>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_StringLength_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut StringLength, true, 0, *mut StringLength>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_a507 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut StringLocaleCompareIntl, true, 0, *mut StringLocaleCompareIntl>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_StringSlice_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut StringSlice, true, 0, *mut StringSlice>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_StringSubstring_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut StringSubstring, true, 0, *mut StringSubstring>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Switch_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut Switch, true, 0, *mut Switch>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_901d =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut TaggedCountLeadingZeros, true, 0, *mut TaggedCountLeadingZeros>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_TaggedEqual_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut TaggedEqual, true, 0, *mut TaggedEqual>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_TaggedIndexConstant_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut TaggedIndexConstant, true, 0, *mut TaggedIndexConstant>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_TaggedNotEqual_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut TaggedNotEqual, true, 0, *mut TaggedNotEqual>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_TestInstanceOf_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut TestInstanceOf, true, 0, *mut TestInstanceOf>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_TestTypeOf_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut TestTypeOf, true, 0, *mut TestTypeOf>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_TestUndetectable_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut TestUndetectable, true, 0, *mut TestUndetectable>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Throw_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut Throw, true, 0, *mut Throw>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ThrowIfNotCallable_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ThrowIfNotCallable, true, 0, *mut ThrowIfNotCallable>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_bfcc =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ThrowIfNotSuperConstructor, true, 0, *mut ThrowIfNotSuperConstructor>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_c3d4 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ThrowReferenceErrorIfTdzHole, true, 0, *mut ThrowReferenceErrorIfTdzHole>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_7a0e = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut ThrowSuperAlreadyCalledIfNotTdzHole,
    true,
    0,
    *mut ThrowSuperAlreadyCalledIfNotTdzHole,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_f4e9 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ThrowSuperNotCalledIfTdzHole, true, 0, *mut ThrowSuperNotCalledIfTdzHole>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ToBoolean_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut ToBoolean, true, 0, *mut ToBoolean>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ToBooleanLogicalNot_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ToBooleanLogicalNot, true, 0, *mut ToBooleanLogicalNot>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ToName_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut ToName, true, 0, *mut ToName>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ToNumberOrNumeric_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut ToNumberOrNumeric, true, 0, *mut ToNumberOrNumeric>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ToObject_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut ToObject, true, 0, *mut ToObject>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ToString_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut ToString, true, 0, *mut ToString>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_e137 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut TransitionAndStoreArrayElement,
    true,
    0,
    *mut TransitionAndStoreArrayElement,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_0ef8 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut TransitionElementsKind, true, 0, *mut TransitionElementsKind>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_4afa = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut TransitionElementsKindOrCheckMap,
    true,
    0,
    *mut TransitionElementsKindOrCheckMap,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Trap_ptr_1_0 = HashKey<HashEq_Hash<*mut NodeBase>, *mut Trap, true, 0, *mut Trap>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_6f2c = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut TruncateCheckedNumberAsSafeIntToInt32,
    true,
    0,
    *mut TruncateCheckedNumberAsSafeIntToInt32,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_8377 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut TruncateCheckedNumberOrOddballToInt32,
    true,
    0,
    *mut TruncateCheckedNumberOrOddballToInt32,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_79b9 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut TruncateFloat64AsSafeIntToInt32,
    true,
    0,
    *mut TruncateFloat64AsSafeIntToInt32,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_3710 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut TruncateFloat64ToInt32, true, 0, *mut TruncateFloat64ToInt32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_30c5 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut TruncateHoleyFloat64AsSafeIntToInt32,
    true,
    0,
    *mut TruncateHoleyFloat64AsSafeIntToInt32,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_c041 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut TruncateHoleyFloat64ToInt32, true, 0, *mut TruncateHoleyFloat64ToInt32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_e533 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut TruncateUint32ToInt32, true, 0, *mut TruncateUint32ToInt32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_e8bf = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut TruncateUnsafeNumberAsSafeIntToInt32,
    true,
    0,
    *mut TruncateUnsafeNumberAsSafeIntToInt32,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ef65 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut TruncateUnsafeNumberOrOddballToInt32,
    true,
    0,
    *mut TruncateUnsafeNumberOrOddballToInt32,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_TrustedConstant_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut TrustedConstant, true, 0, *mut TrustedConstant>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_43ad =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut TurbofanStaticAssert, true, 0, *mut TurbofanStaticAssert>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Uint32Constant_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Uint32Constant, true, 0, *mut Uint32Constant>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_Uint32ToNumber_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Uint32ToNumber, true, 0, *mut Uint32ToNumber>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_db35 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut Uint32ToUint8Clamped, true, 0, *mut Uint32ToUint8Clamped>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_8a1e =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut UnsafeFloat64ToHoleyFloat64, true, 0, *mut UnsafeFloat64ToHoleyFloat64>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_d6f9 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut UnsafeFloat64ToInt32, true, 0, *mut UnsafeFloat64ToInt32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_1082 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut UnsafeHoleyFloat64ToFloat64, true, 0, *mut UnsafeHoleyFloat64ToFloat64>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_455f =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut UnsafeHoleyFloat64ToInt32, true, 0, *mut UnsafeHoleyFloat64ToInt32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_UnsafeInt32ToUint32_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut UnsafeInt32ToUint32, true, 0, *mut UnsafeInt32ToUint32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_10c6 = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut UnsafeNumberOrOddballToFloat64,
    true,
    0,
    *mut UnsafeNumberOrOddballToFloat64,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_6b5d = HashKey<
    HashEq_Hash<*mut NodeBase>,
    *mut UnsafeNumberOrOddballToHoleyFloat64,
    true,
    0,
    *mut UnsafeNumberOrOddballToHoleyFloat64,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_413b =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut UnsafeNumberToFloat64, true, 0, *mut UnsafeNumberToFloat64>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_UnsafeSmiTagFloat64_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut UnsafeSmiTagFloat64, true, 0, *mut UnsafeSmiTagFloat64>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_1650 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut UnsafeSmiTagHoleyFloat64, true, 0, *mut UnsafeSmiTagHoleyFloat64>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_UnsafeSmiTagInt32_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut UnsafeSmiTagInt32, true, 0, *mut UnsafeSmiTagInt32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_UnsafeSmiTagIntPtr_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut UnsafeSmiTagIntPtr, true, 0, *mut UnsafeSmiTagIntPtr>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_UnsafeSmiTagUint32_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut UnsafeSmiTagUint32, true, 0, *mut UnsafeSmiTagUint32>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_UnsafeSmiUntag_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut UnsafeSmiUntag, true, 0, *mut UnsafeSmiUntag>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_UnwrapStringWrapper_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut UnwrapStringWrapper, true, 0, *mut UnwrapStringWrapper>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_UpdateJSArrayLength_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut UpdateJSArrayLength, true, 0, *mut UpdateJSArrayLength>;

#[cfg(feature = "v8")]
pub type container_internal_HashKey_Hash_VirtualObject_ptr_1_0_9145d =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut VirtualObject, true, 0, *mut VirtualObject>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_WeakMapPrototypeGet_ptr_1_0 =
    HashKey<HashEq_Hash<*mut NodeBase>, *mut WeakMapPrototypeGet, true, 0, *mut WeakMapPrototypeGet>;

#[cfg(feature = "v8")]
pub type container_internal_HashKey_Hash_Phi_ptr_1_0_700d5 =
    HashKey<HashEq_Hash<*mut Phi>, *mut Phi, true, 0, *mut Phi>;

#[cfg(feature = "v8")]
pub type container_internal_HashKey_Hash_Phi_ptr_1_0_63fad =
    HashKey<HashEq_Hash<*mut ValueNode>, *mut Phi, true, 0, *mut Phi>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ValueNode_ptr_1_0 = HashKey<HashEq_Hash<*mut ValueNode>, *mut ValueNode, true, 0, *mut ValueNode>;

#[cfg(feature = "v8")]
pub type container_internal_HashKey_Hash_VirtualObject_ptr_1_0_18328 =
    HashKey<HashEq_Hash<*mut VirtualObject>, *mut VirtualObject, true, 0, *mut VirtualObject>;

#[cfg(feature = "v8")]
pub type HashKey_StringHash_const_i8_ptr_1_0 = HashKey<StringHash, *const i8, true, 0, *const i8>;

#[cfg(feature = "unittests")]
pub type HashKey_StringHash_string_1_0 = HashKey<StringHash, string, true, 0, *const string>;

#[cfg(feature = "v8")]
pub type HashKey_StringHash_string_view_1_0 =
    HashKey<StringHash, basic_string_view<i8, char_traits_i8>, true, 0, basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "unittests")]
pub type HashKey_e643 = HashKey<Hash<FastTypeIdType>, FastTypeIdType, true, 0, FastTypeIdType>;

#[cfg(feature = "unittests")]
pub type HashKey_864a =
    HashKey<Hash<DictionaryEntry<string>>, DictionaryEntry<string>, true, 0, *const DictionaryEntry<string>>;

#[cfg(feature = "unittests")]
pub type HashKey_20ff = HashKey<
    Hash<DictionaryEntry<vector_i32>>,
    DictionaryEntry<vector_i32>,
    true,
    0,
    *const DictionaryEntry<vector_i32>,
>;

#[cfg(feature = "unittests")]
pub type HashKey_d8e6 = HashKey<
    Hash<DictionaryEntry<vector_JsType>>,
    DictionaryEntry<vector_JsType>,
    true,
    0,
    *const DictionaryEntry<vector_JsType>,
>;

#[cfg(feature = "unittests")]
pub type HashKey_7208 = HashKey<
    Hash<DictionaryEntry<vector_u16>>,
    DictionaryEntry<vector_u16>,
    true,
    0,
    *const DictionaryEntry<vector_u16>,
>;

pub type HashKey_Hash_i32_i32_1_0 = HashKey<Hash<i32>, i32, true, 0, i32>;

#[cfg(feature = "v8")]
pub type HashKey_d41a = HashKey<Hash_pair_OpIndex_i32, pair<OpIndex, i32>, true, 0, pair<OpIndex, i32>>;

pub type HashKey_Hash_u8_i8_1_0 = HashKey<Hash<u8>, i8, true, 0, i8>;

pub type HashKey_Hash_u8_u8_1_0 = HashKey<Hash<u8>, u8, true, 0, u8>;

pub type HashKey_Hash_u32_i32_1_0 = HashKey<Hash<u32>, i32, true, 0, i32>;

pub type HashKey_Hash_u32_u32_1_0 = HashKey<Hash<u32>, u32, true, 0, u32>;

pub type HashKey_Hash_usize_usize_1_0 = HashKey<Hash<usize>, usize, true, 0, usize>;

pub type HashKey_Hash_u16_u16_1_0 = HashKey<Hash<u16>, u16, true, 0, u16>;

#[cfg(feature = "unittests")]
pub type HashKey_ef0b = HashKey<Hash<SnapshotScopeId>, SnapshotScopeId, true, 0, SnapshotScopeId>;

pub type HashKey_96a3 = HashKey<Hash<WasmCodePointer>, WasmCodePointer, true, 0, WasmCodePointer>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_BlockIndex_BlockIndex_1_0 = HashKey<Hash<BlockIndex>, BlockIndex, true, 0, BlockIndex>;

#[cfg(feature = "v8")]
pub type HashKey_d413 = HashKey<Hash<MemoryAddress>, MemoryAddress, true, 0, *const MemoryAddress>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_OpIndex_OpIndex_1_0 = HashKey<Hash<OpIndex>, OpIndex, true, 0, OpIndex>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_V_String__V_String__1_0 = HashKey<Hash<V<String_>>, V<String_>, true, 0, V<String_>>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_V_None__V_None__1_0 = HashKey<Hash<V<None_>>, V<None_>, true, 0, V<None_>>;

#[cfg(feature = "v8")]
pub type HashKey_Hash_ObjectField_ObjectField_1_0 = HashKey<Hash<ObjectField>, ObjectField, true, 0, ObjectField>;

#[cfg(feature = "unittests")]
pub type HashKey_StateHash_State_ptr_0_8 = HashKey<DFA_StateHash, *mut DFA_State, false, 8, *mut DFA_State>;

#[cfg(feature = "unittests")]
pub type HashKey_PrefilterHash_Prefilter_ptr_0_8 =
    HashKey<PrefilterTree_PrefilterHash, *mut Prefilter, false, 8, *mut Prefilter>;

#[cfg(feature = "v8")]
pub type HashKey_8aa7 = HashKey<hash<*mut BasePage>, *mut BasePage, false, 8, *mut BasePage>;

#[cfg(feature = "torque_base")]
pub type HashKey_b7f8 =
    HashKey<hash_pair_usize_Symbol_ptr, pair<usize, *mut Symbol>, false, 8, pair<usize, *mut Symbol>>;

#[cfg(feature = "v8")]
pub type HashKey_e0ec = HashKey<hash_MutablePage_ptr, *mut MutablePage, false, 8, *mut MutablePage>;

#[cfg(feature = "torque_base")]
pub type HashKey_hash_Item_Item_0_8 = HashKey<hash<Item>, Item, false, 8, *const Item>;

#[cfg(feature = "v8")]
pub type HashKey_Hasher_c28c = HashKey<
    Object_Hasher,
    internal_Tagged_c3d49<CppGCManagedBase, Tagged_HeapObject>,
    false,
    8,
    internal_Tagged_c3d49<CppGCManagedBase, Tagged_HeapObject>,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hasher_93d2 = HashKey<
    Object_Hasher,
    internal_Tagged_c3d49<CppHeapExternalObject, Tagged_HeapObject>,
    false,
    8,
    internal_Tagged_c3d49<CppHeapExternalObject, Tagged_HeapObject>,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hasher_Tagged_ExternalString_0_8 = HashKey<
    Object_Hasher,
    internal_Tagged_c3d49<ExternalString, Tagged_HeapObject>,
    false,
    8,
    internal_Tagged_c3d49<ExternalString, Tagged_HeapObject>,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hasher_Tagged_HeapObject_0_8 = HashKey<Object_Hasher, Tagged_HeapObject, false, 8, Tagged_HeapObject>;

#[cfg(feature = "v8")]
pub type HashKey_Hasher_Tagged_JSObject_0_8 = HashKey<
    Object_Hasher,
    internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    false,
    8,
    internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
>;

#[cfg(feature = "v8")]
pub type HashKey_Hasher_Tagged_String__0_8 = HashKey<
    Object_Hasher,
    internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    false,
    8,
    internal_Tagged_c3d49<String_, Tagged_HeapObject>,
>;

#[cfg(feature = "v8")]
impl<T: Copy> HashKey<HashEq_Hash<*const T>, *const T, true, 0, *const T> {
    #[inline]
    pub unsafe fn container_internal_call_usize_const_0187f(this: *const Self, seed: usize) -> usize {
        HashElement::<HashEq_Hash<*const T>, true, 0>::container_internal_call_T_const_580_00277(
            &HashElement::<HashEq_Hash<*const T>, true, 0>::container_internal_new_T_usize_0268f(
                HashEq_Hash::<*const T> { _empty: 0, _of: std::marker::PhantomData },
                seed,
            ),
            (*this).key,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> HashKey<HashEq_Hash<T>, *mut U, true, 0, *mut U> {
    #[inline]
    pub unsafe fn container_internal_call_usize_const_0d767(this: *const Self, seed: usize) -> usize {
        HashElement::<HashEq_Hash<T>, true, 0>::container_internal_call_T_const_580_1f193::<U>(
            &HashElement::<HashEq_Hash<T>, true, 0>::container_internal_new_T_usize_0268f(
                HashEq_Hash::<T> { _empty: 0, _of: std::marker::PhantomData },
                seed,
            ),
            (*this).key,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> HashKey<HashEq_Hash<*mut T>, *mut U, true, 0, *mut U> {
    #[inline]
    pub unsafe fn container_internal_call_usize_const_e73c3(this: *const Self, seed: usize) -> usize {
        HashElement::<HashEq_Hash<*mut T>, true, 0>::container_internal_call_T_const_580_6fd07::<U>(
            &HashElement::<HashEq_Hash<*mut T>, true, 0>::container_internal_new_T_usize_0268f(
                HashEq_Hash::<*mut T> { _empty: 0, _of: std::marker::PhantomData },
                seed,
            ),
            (*this).key,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    HashKey<
        Hash<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        true,
        0,
        *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn container_internal_call_usize_const_67cb5(this: *const Self, seed: usize) -> usize {
        HashElement::<Hash<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>, true, 0>::container_internal_call_T_const_580_84855(&HashElement::<Hash<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>, true, 0>::container_internal_new_T_usize_0268f(Hash::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>> { _empty: 0, _of: std::marker::PhantomData }, seed), (*this).key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HashKey<Hash<V<T>>, V<T>, true, 0, V<T>> {
    #[inline]
    pub unsafe fn container_internal_call_usize_const_8c05b(this: *const Self, seed: usize) -> usize {
        HashElement::<Hash<V<T>>, true, 0>::container_internal_call_T_const_580_fb1d7(
            &HashElement::<Hash<V<T>>, true, 0>::container_internal_new_T_usize_0268f(
                Hash::<V<T>> { _empty: 0, _of: std::marker::PhantomData },
                seed,
            ),
            (*this).key,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    HashKey<
        Object_Hasher,
        internal_Tagged_c3d49<T, Tagged_HeapObject>,
        false,
        8,
        internal_Tagged_c3d49<T, Tagged_HeapObject>,
    >
{
    #[inline]
    pub unsafe fn container_internal_call_usize_const_51e7b(this: *const Self, seed: usize) -> usize {
        HashElement_Hasher_0_8::container_internal_new_T_usize_42673(Object_Hasher { _empty: 0 }, seed)
            .container_internal_call_T_const_580_75adb::<T>((*this).key)
    }
}

/// Variadic arguments equality function that ignore the rest of the arguments.
/// Useful for usage with policy traits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement<K1, KeyEqual, T> {
    pub rhs: T,
    pub _of: std::marker::PhantomData<(K1, KeyEqual)>,
}

#[cfg(feature = "unittests")]
pub type EqualElement_FastTypeIdType_9acc =
    EqualElement<FastTypeIdType, __Cr_equal_to_7c429<FastTypeIdType>, FastTypeIdType>;

pub type EqualElement_i8_equal_to_u8 = EqualElement<i8, __Cr_equal_to_7c429<u8>, i8>;

#[cfg(feature = "v8")]
pub type EqualElement_const_i8_ptr_StringEq = EqualElement<*const i8, StringEq, *const i8>;

#[cfg(feature = "v8")]
pub type EqualElement_const_HeapObjectHeader_ptr_Eq =
    EqualElement<*const HeapObjectHeader, HashEq_Eq<*const HeapObjectHeader>, *const HeapObjectHeader>;

#[cfg(feature = "v8")]
pub type EqualElement_const_AstRawString_ptr_Eq =
    EqualElement<*const AstRawString, HashEq_Eq<*const AstRawString>, *const AstRawString>;

#[cfg(feature = "v8")]
pub type EqualElement_const_Instruction_ptr_Eq =
    EqualElement<*const Instruction, HashEq_Eq<*const Instruction>, *const Instruction>;

#[cfg(feature = "v8")]
pub type EqualElement_const_AllocateOp_ptr_Eq =
    EqualElement<*const AllocateOp, HashEq_Eq<*const AllocateOp>, *const AllocateOp>;

#[cfg(feature = "v8")]
pub type EqualElement_const_PackNode_ptr_Eq =
    EqualElement<*const PackNode, HashEq_Eq<*const PackNode>, *const PackNode>;

#[cfg(feature = "v8")]
pub type EqualElement_const_BasicBlock_ptr_Eq =
    EqualElement<*const BasicBlock, HashEq_Eq<*const BasicBlock>, *const BasicBlock>;

#[cfg(feature = "v8")]
pub type EqualElement_const_NodeBase_ptr_Eq =
    EqualElement<*const NodeBase, HashEq_Eq<*const NodeBase>, *const NodeBase>;

#[cfg(feature = "v8")]
pub type EqualElement_BasePage_ptr_Eq = EqualElement<*mut BasePage, HashEq_Eq<*mut BasePage>, *mut BasePage>;

#[cfg(feature = "v8")]
pub type container_internal_EqualElement_HeapObjectHeader_ptr_Eq_93e3a =
    EqualElement<*mut HeapObjectHeader, HashEq_Eq<*const HeapObjectHeader>, *mut HeapObjectHeader>;

#[cfg(feature = "v8")]
pub type container_internal_EqualElement_HeapObjectHeader_ptr_Eq_93a09 =
    EqualElement<*mut HeapObjectHeader, HashEq_Eq<*mut HeapObjectHeader>, *mut HeapObjectHeader>;

#[cfg(feature = "unittests")]
pub type EqualElement_5e64 =
    EqualElement<DictionaryEntry<string>, __Cr_equal_to_7c429<DictionaryEntry<string>>, *const DictionaryEntry<string>>;

#[cfg(feature = "unittests")]
pub type EqualElement_c743 = EqualElement<
    DictionaryEntry<vector_i32>,
    __Cr_equal_to_7c429<DictionaryEntry<vector_i32>>,
    *const DictionaryEntry<vector_i32>,
>;

#[cfg(feature = "unittests")]
pub type EqualElement_0d02 = EqualElement<
    DictionaryEntry<vector_JsType>,
    __Cr_equal_to_7c429<DictionaryEntry<vector_JsType>>,
    *const DictionaryEntry<vector_JsType>,
>;

#[cfg(feature = "unittests")]
pub type EqualElement_106c = EqualElement<
    DictionaryEntry<vector_u16>,
    __Cr_equal_to_7c429<DictionaryEntry<vector_u16>>,
    *const DictionaryEntry<vector_u16>,
>;

pub type EqualElement_i32_equal_to_i32 = EqualElement<i32, __Cr_equal_to_7c429<i32>, i32>;

pub type EqualElement_i32_equal_to_u32 = EqualElement<i32, __Cr_equal_to_7c429<u32>, i32>;

#[cfg(feature = "unittests")]
pub type EqualElement_State_ptr_Eq = EqualElement<*mut DFA_State, HashEq_Eq<*mut DFA_State>, *mut DFA_State>;

#[cfg(feature = "unittests")]
pub type EqualElement_State_ptr_StateEqual = EqualElement<*mut DFA_State, DFA_StateEqual, *mut DFA_State>;

#[cfg(feature = "unittests")]
pub type EqualElement_Prefilter_ptr_PrefilterEqual =
    EqualElement<*mut Prefilter, PrefilterTree_PrefilterEqual, *mut Prefilter>;

#[cfg(feature = "unittests")]
pub type EqualElement_Regexp_ptr_Eq = EqualElement<*mut Regexp, HashEq_Eq<*mut Regexp>, *mut Regexp>;

#[cfg(feature = "redline")]
pub type container_internal_EqualElement_Binding_ptr_Eq_12aac =
    EqualElement<*mut Binding, HashEq_Eq<*const Binding>, *mut Binding>;

#[cfg(feature = "redline")]
pub type container_internal_EqualElement_Binding_ptr_Eq_ead08 =
    EqualElement<*mut Binding, HashEq_Eq<*mut Binding>, *mut Binding>;

#[cfg(feature = "redline")]
pub type EqualElement_Identifier_ptr_Eq = EqualElement<*mut Identifier, HashEq_Eq<*const Node>, *mut Identifier>;

#[cfg(feature = "redline")]
pub type EqualElement_Node_ptr_Eq = EqualElement<*mut Node, HashEq_Eq<*const Node>, *mut Node>;

#[cfg(feature = "redline")]
pub type EqualElement_Scope_ptr_Eq = EqualElement<*mut Scope, HashEq_Eq<*mut Scope>, *mut Scope>;

#[cfg(feature = "v8")]
pub type EqualElement_mutrtcvoid_Eq = EqualElement<*mut rt::c_void, HashEq_Eq<*mut Isolate>, *mut rt::c_void>;

#[cfg(feature = "torque_base")]
pub type EqualElement_9964 =
    EqualElement<pair<usize, *mut Symbol>, equal_to_pair_usize_Symbol_ptr, pair<usize, *mut Symbol>>;

#[cfg(feature = "v8")]
pub type EqualElement_pair_OpIndex_i32_c3a8 =
    EqualElement<pair<OpIndex, i32>, equal_to_pair_OpIndex_i32, pair<OpIndex, i32>>;

#[cfg(feature = "v8")]
pub type EqualElement_string_StringEq = EqualElement<string, StringEq, *const string>;

#[cfg(feature = "v8")]
pub type EqualElement_string_view_StringEq =
    EqualElement<basic_string_view<i8, char_traits_i8>, StringEq, basic_string_view<i8, char_traits_i8>>;

pub type EqualElement_u8_equal_to_u8 = EqualElement<u8, __Cr_equal_to_7c429<u8>, u8>;

pub type EqualElement_u32_equal_to_u32 = EqualElement<u32, __Cr_equal_to_7c429<u32>, u32>;

pub type EqualElement_usize_equal_to_usize = EqualElement<usize, __Cr_equal_to_7c429<usize>, usize>;

pub type EqualElement_u16_equal_to_u16 = EqualElement<u16, __Cr_equal_to_7c429<u16>, u16>;

#[cfg(feature = "unittests")]
pub type EqualElement_SnapshotScopeId_b327 =
    EqualElement<SnapshotScopeId, __Cr_equal_to_7c429<SnapshotScopeId>, SnapshotScopeId>;

#[cfg(feature = "v8")]
pub type EqualElement_Isolate_ptr_Eq = EqualElement<*mut Isolate, HashEq_Eq<*mut Isolate>, *mut Isolate>;

#[cfg(feature = "v8")]
pub type EqualElement_MutablePage_ptr_Eq =
    EqualElement<*mut MutablePage, HashEq_Eq<*mut MutablePage>, *mut MutablePage>;

#[cfg(feature = "v8")]
pub type EqualElement_NormalPage_ptr_Eq = EqualElement<*mut NormalPage, HashEq_Eq<*mut NormalPage>, *mut NormalPage>;

#[cfg(feature = "v8")]
pub type EqualElement_cf3e = EqualElement<
    internal_Tagged_c3d49<CppGCManagedBase, Tagged_HeapObject>,
    Object_KeyEqualSafe,
    internal_Tagged_c3d49<CppGCManagedBase, Tagged_HeapObject>,
>;

#[cfg(feature = "v8")]
pub type EqualElement_8a38 = EqualElement<
    internal_Tagged_c3d49<CppHeapExternalObject, Tagged_HeapObject>,
    Object_KeyEqualSafe,
    internal_Tagged_c3d49<CppHeapExternalObject, Tagged_HeapObject>,
>;

#[cfg(feature = "v8")]
pub type EqualElement_d6a8 = EqualElement<
    internal_Tagged_c3d49<ExternalString, Tagged_HeapObject>,
    Object_KeyEqualSafe,
    internal_Tagged_c3d49<ExternalString, Tagged_HeapObject>,
>;

#[cfg(feature = "v8")]
pub type EqualElement_Tagged_HeapObject_KeyEqualSafe =
    EqualElement<Tagged_HeapObject, Object_KeyEqualSafe, Tagged_HeapObject>;

#[cfg(feature = "v8")]
pub type EqualElement_Tagged_JSObject_KeyEqualSafe = EqualElement<
    internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    Object_KeyEqualSafe,
    internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
>;

#[cfg(feature = "v8")]
pub type EqualElement_Tagged_String__KeyEqualSafe = EqualElement<
    internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    Object_KeyEqualSafe,
    internal_Tagged_c3d49<String_, Tagged_HeapObject>,
>;

pub type EqualElement_WasmCodePointer_3eea =
    EqualElement<WasmCodePointer, __Cr_equal_to_7c429<WasmCodePointer>, WasmCodePointer>;

#[cfg(feature = "v8")]
pub type EqualElement_Block_ptr_Eq = EqualElement<*mut Block, HashEq_Eq<*mut Block>, *mut Block>;

#[cfg(feature = "v8")]
pub type EqualElement_BlockIndex_equal_to_BlockIndex =
    EqualElement<BlockIndex, __Cr_equal_to_7c429<BlockIndex>, BlockIndex>;

#[cfg(feature = "v8")]
pub type EqualElement_MemoryAddress_88ca =
    EqualElement<MemoryAddress, __Cr_equal_to_7c429<MemoryAddress>, *const MemoryAddress>;

#[cfg(feature = "v8")]
pub type EqualElement_OpIndex_equal_to_OpIndex = EqualElement<OpIndex, __Cr_equal_to_7c429<OpIndex>, OpIndex>;

#[cfg(feature = "v8")]
pub type EqualElement_V_String__equal_to_V_String_ =
    EqualElement<V<String_>, __Cr_equal_to_7c429<V<String_>>, V<String_>>;

#[cfg(feature = "v8")]
pub type EqualElement_V_None__equal_to_V_None_ = EqualElement<V<None_>, __Cr_equal_to_7c429<V<None_>>, V<None_>>;

#[cfg(feature = "v8")]
pub type EqualElement_Abort_ptr_Eq = EqualElement<*mut Abort, HashEq_Eq<*mut NodeBase>, *mut Abort>;

#[cfg(feature = "v8")]
pub type EqualElement_AllocateElementsArray_ptr_Eq =
    EqualElement<*mut AllocateElementsArray, HashEq_Eq<*mut NodeBase>, *mut AllocateElementsArray>;

#[cfg(feature = "v8")]
pub type EqualElement_AllocationBlock_ptr_Eq =
    EqualElement<*mut AllocationBlock, HashEq_Eq<*mut NodeBase>, *mut AllocationBlock>;

#[cfg(feature = "v8")]
pub type EqualElement_ArgumentsElements_ptr_Eq =
    EqualElement<*mut ArgumentsElements, HashEq_Eq<*mut NodeBase>, *mut ArgumentsElements>;

#[cfg(feature = "v8")]
pub type EqualElement_ArgumentsLength_ptr_Eq =
    EqualElement<*mut ArgumentsLength, HashEq_Eq<*mut NodeBase>, *mut ArgumentsLength>;

#[cfg(feature = "v8")]
pub type EqualElement_8909 =
    EqualElement<*mut AssertEscapeAnalysisElided, HashEq_Eq<*mut NodeBase>, *mut AssertEscapeAnalysisElided>;

#[cfg(feature = "v8")]
pub type EqualElement_AssertInt32_ptr_Eq = EqualElement<*mut AssertInt32, HashEq_Eq<*mut NodeBase>, *mut AssertInt32>;

#[cfg(feature = "v8")]
pub type EqualElement_AssertPeeled_ptr_Eq =
    EqualElement<*mut AssertPeeled, HashEq_Eq<*mut NodeBase>, *mut AssertPeeled>;

#[cfg(feature = "v8")]
pub type EqualElement_AssertRangeFloat64_ptr_Eq =
    EqualElement<*mut AssertRangeFloat64, HashEq_Eq<*mut NodeBase>, *mut AssertRangeFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_AssertRangeInt32_ptr_Eq =
    EqualElement<*mut AssertRangeInt32, HashEq_Eq<*mut NodeBase>, *mut AssertRangeInt32>;

#[cfg(feature = "v8")]
pub type EqualElement_AssumeMap_ptr_Eq = EqualElement<*mut AssumeMap, HashEq_Eq<*mut NodeBase>, *mut AssumeMap>;

#[cfg(feature = "v8")]
pub type EqualElement_AssumeType_ptr_Eq = EqualElement<*mut AssumeType, HashEq_Eq<*mut NodeBase>, *mut AssumeType>;

#[cfg(feature = "v8")]
pub type EqualElement_BasicBlock_ptr_Eq = EqualElement<*mut BasicBlock, HashEq_Eq<*mut BasicBlock>, *mut BasicBlock>;

#[cfg(feature = "v8")]
pub type EqualElement_BigIntBinaryOperation_ptr_Eq =
    EqualElement<*mut BigIntBinaryOperation, HashEq_Eq<*mut NodeBase>, *mut BigIntBinaryOperation>;

#[cfg(feature = "v8")]
pub type EqualElement_BigIntCompare_ptr_Eq =
    EqualElement<*mut BigIntCompare, HashEq_Eq<*mut NodeBase>, *mut BigIntCompare>;

#[cfg(feature = "v8")]
pub type EqualElement_BigIntNegate_ptr_Eq =
    EqualElement<*mut BigIntNegate, HashEq_Eq<*mut NodeBase>, *mut BigIntNegate>;

#[cfg(feature = "v8")]
pub type EqualElement_BranchIfFloat64Compare_ptr_Eq =
    EqualElement<*mut BranchIfFloat64Compare, HashEq_Eq<*mut NodeBase>, *mut BranchIfFloat64Compare>;

#[cfg(feature = "v8")]
pub type EqualElement_BranchIfFloat64IsHole_ptr_Eq =
    EqualElement<*mut BranchIfFloat64IsHole, HashEq_Eq<*mut NodeBase>, *mut BranchIfFloat64IsHole>;

#[cfg(feature = "v8")]
pub type EqualElement_9082 = EqualElement<
    *mut BranchIfFloat64IsUndefinedOrHole,
    HashEq_Eq<*mut NodeBase>,
    *mut BranchIfFloat64IsUndefinedOrHole,
>;

#[cfg(feature = "v8")]
pub type EqualElement_d87d =
    EqualElement<*mut BranchIfFloat64ToBooleanTrue, HashEq_Eq<*mut NodeBase>, *mut BranchIfFloat64ToBooleanTrue>;

#[cfg(feature = "v8")]
pub type EqualElement_f41a = EqualElement<
    *mut BranchIfHoleyFloat64ToBooleanTrue,
    HashEq_Eq<*mut NodeBase>,
    *mut BranchIfHoleyFloat64ToBooleanTrue,
>;

#[cfg(feature = "v8")]
pub type EqualElement_ad00 =
    EqualElement<*mut BranchIfInt32BitwiseAndNonZero, HashEq_Eq<*mut NodeBase>, *mut BranchIfInt32BitwiseAndNonZero>;

#[cfg(feature = "v8")]
pub type EqualElement_BranchIfInt32Compare_ptr_Eq =
    EqualElement<*mut BranchIfInt32Compare, HashEq_Eq<*mut NodeBase>, *mut BranchIfInt32Compare>;

#[cfg(feature = "v8")]
pub type EqualElement_78cc =
    EqualElement<*mut BranchIfInt32ToBooleanTrue, HashEq_Eq<*mut NodeBase>, *mut BranchIfInt32ToBooleanTrue>;

#[cfg(feature = "v8")]
pub type EqualElement_ce5f =
    EqualElement<*mut BranchIfIntPtrToBooleanTrue, HashEq_Eq<*mut NodeBase>, *mut BranchIfIntPtrToBooleanTrue>;

#[cfg(feature = "v8")]
pub type EqualElement_BranchIfJSReceiver_ptr_Eq =
    EqualElement<*mut BranchIfJSReceiver, HashEq_Eq<*mut NodeBase>, *mut BranchIfJSReceiver>;

#[cfg(feature = "v8")]
pub type EqualElement_BranchIfReferenceEqual_ptr_Eq =
    EqualElement<*mut BranchIfReferenceEqual, HashEq_Eq<*mut NodeBase>, *mut BranchIfReferenceEqual>;

#[cfg(feature = "v8")]
pub type EqualElement_BranchIfRootConstant_ptr_Eq =
    EqualElement<*mut BranchIfRootConstant, HashEq_Eq<*mut NodeBase>, *mut BranchIfRootConstant>;

#[cfg(feature = "v8")]
pub type EqualElement_BranchIfSmi_ptr_Eq = EqualElement<*mut BranchIfSmi, HashEq_Eq<*mut NodeBase>, *mut BranchIfSmi>;

#[cfg(feature = "v8")]
pub type EqualElement_BranchIfToBooleanTrue_ptr_Eq =
    EqualElement<*mut BranchIfToBooleanTrue, HashEq_Eq<*mut NodeBase>, *mut BranchIfToBooleanTrue>;

#[cfg(feature = "v8")]
pub type EqualElement_BranchIfTypedArrayBounds_ptr_Eq =
    EqualElement<*mut BranchIfTypedArrayBounds, HashEq_Eq<*mut NodeBase>, *mut BranchIfTypedArrayBounds>;

#[cfg(feature = "v8")]
pub type EqualElement_BranchIfUint32Compare_ptr_Eq =
    EqualElement<*mut BranchIfUint32Compare, HashEq_Eq<*mut NodeBase>, *mut BranchIfUint32Compare>;

#[cfg(feature = "v8")]
pub type EqualElement_BranchIfUndefinedOrNull_ptr_Eq =
    EqualElement<*mut BranchIfUndefinedOrNull, HashEq_Eq<*mut NodeBase>, *mut BranchIfUndefinedOrNull>;

#[cfg(feature = "v8")]
pub type EqualElement_BranchIfUndetectable_ptr_Eq =
    EqualElement<*mut BranchIfUndetectable, HashEq_Eq<*mut NodeBase>, *mut BranchIfUndetectable>;

#[cfg(feature = "v8")]
pub type EqualElement_BuiltinStringFromCharCode_ptr_Eq =
    EqualElement<*mut BuiltinStringFromCharCode, HashEq_Eq<*mut NodeBase>, *mut BuiltinStringFromCharCode>;

#[cfg(feature = "v8")]
pub type EqualElement_5a27 = EqualElement<
    *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
    HashEq_Eq<*mut NodeBase>,
    *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
>;

#[cfg(feature = "v8")]
pub type EqualElement_Call_ptr_Eq = EqualElement<*mut Call, HashEq_Eq<*mut NodeBase>, *mut Call>;

#[cfg(feature = "v8")]
pub type EqualElement_CallBuiltin_ptr_Eq = EqualElement<*mut CallBuiltin, HashEq_Eq<*mut NodeBase>, *mut CallBuiltin>;

#[cfg(feature = "v8")]
pub type EqualElement_CallForwardVarargs_ptr_Eq =
    EqualElement<*mut CallForwardVarargs, HashEq_Eq<*mut NodeBase>, *mut CallForwardVarargs>;

#[cfg(feature = "v8")]
pub type EqualElement_CallKnownApiFunction_ptr_Eq =
    EqualElement<*mut CallKnownApiFunction, HashEq_Eq<*mut NodeBase>, *mut CallKnownApiFunction>;

#[cfg(feature = "v8")]
pub type EqualElement_CallKnownBuiltin_ptr_Eq =
    EqualElement<*mut CallKnownBuiltin, HashEq_Eq<*mut NodeBase>, *mut CallKnownBuiltin>;

#[cfg(feature = "v8")]
pub type EqualElement_CallKnownJSFunction_ptr_Eq =
    EqualElement<*mut CallKnownJSFunction, HashEq_Eq<*mut NodeBase>, *mut CallKnownJSFunction>;

#[cfg(feature = "v8")]
pub type EqualElement_CallRuntime_ptr_Eq = EqualElement<*mut CallRuntime, HashEq_Eq<*mut NodeBase>, *mut CallRuntime>;

#[cfg(feature = "v8")]
pub type EqualElement_CallSelf_ptr_Eq = EqualElement<*mut CallSelf, HashEq_Eq<*mut NodeBase>, *mut CallSelf>;

#[cfg(feature = "v8")]
pub type EqualElement_CallWithArrayLike_ptr_Eq =
    EqualElement<*mut CallWithArrayLike, HashEq_Eq<*mut NodeBase>, *mut CallWithArrayLike>;

#[cfg(feature = "v8")]
pub type EqualElement_CallWithSpread_ptr_Eq =
    EqualElement<*mut CallWithSpread, HashEq_Eq<*mut NodeBase>, *mut CallWithSpread>;

#[cfg(feature = "v8")]
pub type EqualElement_4e33 =
    EqualElement<*mut ChangeFloat64ToHoleyFloat64, HashEq_Eq<*mut NodeBase>, *mut ChangeFloat64ToHoleyFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_ChangeInt32ToFloat64_ptr_Eq =
    EqualElement<*mut ChangeInt32ToFloat64, HashEq_Eq<*mut NodeBase>, *mut ChangeInt32ToFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_ChangeInt32ToHoleyFloat64_ptr_Eq =
    EqualElement<*mut ChangeInt32ToHoleyFloat64, HashEq_Eq<*mut NodeBase>, *mut ChangeInt32ToHoleyFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_ChangeIntPtrToFloat64_ptr_Eq =
    EqualElement<*mut ChangeIntPtrToFloat64, HashEq_Eq<*mut NodeBase>, *mut ChangeIntPtrToFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_ChangeUint32ToFloat64_ptr_Eq =
    EqualElement<*mut ChangeUint32ToFloat64, HashEq_Eq<*mut NodeBase>, *mut ChangeUint32ToFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_4e3c =
    EqualElement<*mut ChangeUint32ToHoleyFloat64, HashEq_Eq<*mut NodeBase>, *mut ChangeUint32ToHoleyFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_dc96 =
    EqualElement<*mut CheckCacheIndicesNotCleared, HashEq_Eq<*mut NodeBase>, *mut CheckCacheIndicesNotCleared>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckConstructResult_ptr_Eq =
    EqualElement<*mut CheckConstructResult, HashEq_Eq<*mut NodeBase>, *mut CheckConstructResult>;

#[cfg(feature = "v8")]
pub type EqualElement_4b9b =
    EqualElement<*mut CheckDerivedConstructResult, HashEq_Eq<*mut NodeBase>, *mut CheckDerivedConstructResult>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckDetectableCallable_ptr_Eq =
    EqualElement<*mut CheckDetectableCallable, HashEq_Eq<*mut NodeBase>, *mut CheckDetectableCallable>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckDynamicValue_ptr_Eq =
    EqualElement<*mut CheckDynamicValue, HashEq_Eq<*mut NodeBase>, *mut CheckDynamicValue>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckFloat64IsSmi_ptr_Eq =
    EqualElement<*mut CheckFloat64IsSmi, HashEq_Eq<*mut NodeBase>, *mut CheckFloat64IsSmi>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckFloat64SameValue_ptr_Eq =
    EqualElement<*mut CheckFloat64SameValue, HashEq_Eq<*mut NodeBase>, *mut CheckFloat64SameValue>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckHeapObject_ptr_Eq =
    EqualElement<*mut CheckHeapObject, HashEq_Eq<*mut NodeBase>, *mut CheckHeapObject>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckHoleyFloat64IsSmi_ptr_Eq =
    EqualElement<*mut CheckHoleyFloat64IsSmi, HashEq_Eq<*mut NodeBase>, *mut CheckHoleyFloat64IsSmi>;

#[cfg(feature = "v8")]
pub type EqualElement_c788 = EqualElement<
    *mut CheckHoleyFloat64NotHoleOrUndefined,
    HashEq_Eq<*mut NodeBase>,
    *mut CheckHoleyFloat64NotHoleOrUndefined,
>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckHomomorphicMap_ptr_Eq =
    EqualElement<*mut CheckHomomorphicMap, HashEq_Eq<*mut NodeBase>, *mut CheckHomomorphicMap>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckInstanceType_ptr_Eq =
    EqualElement<*mut CheckInstanceType, HashEq_Eq<*mut NodeBase>, *mut CheckInstanceType>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckInt32Condition_ptr_Eq =
    EqualElement<*mut CheckInt32Condition, HashEq_Eq<*mut NodeBase>, *mut CheckInt32Condition>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckInt32IsSmi_ptr_Eq =
    EqualElement<*mut CheckInt32IsSmi, HashEq_Eq<*mut NodeBase>, *mut CheckInt32IsSmi>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckIntPtrIsSmi_ptr_Eq =
    EqualElement<*mut CheckIntPtrIsSmi, HashEq_Eq<*mut NodeBase>, *mut CheckIntPtrIsSmi>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckJSDataViewBounds_ptr_Eq =
    EqualElement<*mut CheckJSDataViewBounds, HashEq_Eq<*mut NodeBase>, *mut CheckJSDataViewBounds>;

#[cfg(feature = "v8")]
pub type EqualElement_70b4 = EqualElement<
    *mut CheckJSReceiverOrNullOrUndefined,
    HashEq_Eq<*mut NodeBase>,
    *mut CheckJSReceiverOrNullOrUndefined,
>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckMaglevType_ptr_Eq =
    EqualElement<*mut CheckMaglevType, HashEq_Eq<*mut NodeBase>, *mut CheckMaglevType>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckMaps_ptr_Eq = EqualElement<*mut CheckMaps, HashEq_Eq<*mut NodeBase>, *mut CheckMaps>;

#[cfg(feature = "v8")]
pub type EqualElement_2019 =
    EqualElement<*mut CheckMapsWithAlreadyLoadedMap, HashEq_Eq<*mut NodeBase>, *mut CheckMapsWithAlreadyLoadedMap>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckMapsWithMigration_ptr_Eq =
    EqualElement<*mut CheckMapsWithMigration, HashEq_Eq<*mut NodeBase>, *mut CheckMapsWithMigration>;

#[cfg(feature = "v8")]
pub type EqualElement_2435 =
    EqualElement<*mut CheckMapsWithMigrationAndDeopt, HashEq_Eq<*mut NodeBase>, *mut CheckMapsWithMigrationAndDeopt>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckNotHole_ptr_Eq =
    EqualElement<*mut CheckNotHole, HashEq_Eq<*mut NodeBase>, *mut CheckNotHole>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckNotUndefined_ptr_Eq =
    EqualElement<*mut CheckNotUndefined, HashEq_Eq<*mut NodeBase>, *mut CheckNotUndefined>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckNumber_ptr_Eq = EqualElement<*mut CheckNumber, HashEq_Eq<*mut NodeBase>, *mut CheckNumber>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckSmi_ptr_Eq = EqualElement<*mut CheckSmi, HashEq_Eq<*mut NodeBase>, *mut CheckSmi>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckString_ptr_Eq = EqualElement<*mut CheckString, HashEq_Eq<*mut NodeBase>, *mut CheckString>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckStringOrOddball_ptr_Eq =
    EqualElement<*mut CheckStringOrOddball, HashEq_Eq<*mut NodeBase>, *mut CheckStringOrOddball>;

#[cfg(feature = "v8")]
pub type EqualElement_8811 =
    EqualElement<*mut CheckStringOrStringWrapper, HashEq_Eq<*mut NodeBase>, *mut CheckStringOrStringWrapper>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckSymbol_ptr_Eq = EqualElement<*mut CheckSymbol, HashEq_Eq<*mut NodeBase>, *mut CheckSymbol>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckTypedArrayBounds_ptr_Eq =
    EqualElement<*mut CheckTypedArrayBounds, HashEq_Eq<*mut NodeBase>, *mut CheckTypedArrayBounds>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckTypedArrayValid_ptr_Eq =
    EqualElement<*mut CheckTypedArrayValid, HashEq_Eq<*mut NodeBase>, *mut CheckTypedArrayValid>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckUint32IsSmi_ptr_Eq =
    EqualElement<*mut CheckUint32IsSmi, HashEq_Eq<*mut NodeBase>, *mut CheckUint32IsSmi>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckValue_ptr_Eq = EqualElement<*mut CheckValue, HashEq_Eq<*mut NodeBase>, *mut CheckValue>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckValueEqualsInt32_ptr_Eq =
    EqualElement<*mut CheckValueEqualsInt32, HashEq_Eq<*mut NodeBase>, *mut CheckValueEqualsInt32>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckValueEqualsString_ptr_Eq =
    EqualElement<*mut CheckValueEqualsString, HashEq_Eq<*mut NodeBase>, *mut CheckValueEqualsString>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckedFloat64ToInt32_ptr_Eq =
    EqualElement<*mut CheckedFloat64ToInt32, HashEq_Eq<*mut NodeBase>, *mut CheckedFloat64ToInt32>;

#[cfg(feature = "v8")]
pub type EqualElement_622d =
    EqualElement<*mut CheckedFloat64ToSmiSizedInt32, HashEq_Eq<*mut NodeBase>, *mut CheckedFloat64ToSmiSizedInt32>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckedFloat64ToUint32_ptr_Eq =
    EqualElement<*mut CheckedFloat64ToUint32, HashEq_Eq<*mut NodeBase>, *mut CheckedFloat64ToUint32>;

#[cfg(feature = "v8")]
pub type EqualElement_22a5 =
    EqualElement<*mut CheckedHoleyFloat64ToFloat64, HashEq_Eq<*mut NodeBase>, *mut CheckedHoleyFloat64ToFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_2fa6 =
    EqualElement<*mut CheckedHoleyFloat64ToInt32, HashEq_Eq<*mut NodeBase>, *mut CheckedHoleyFloat64ToInt32>;

#[cfg(feature = "v8")]
pub type EqualElement_0f82 = EqualElement<
    *mut CheckedHoleyFloat64ToSmiSizedInt32,
    HashEq_Eq<*mut NodeBase>,
    *mut CheckedHoleyFloat64ToSmiSizedInt32,
>;

#[cfg(feature = "v8")]
pub type EqualElement_ac3c =
    EqualElement<*mut CheckedHoleyFloat64ToUint32, HashEq_Eq<*mut NodeBase>, *mut CheckedHoleyFloat64ToUint32>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckedInt32ToUint32_ptr_Eq =
    EqualElement<*mut CheckedInt32ToUint32, HashEq_Eq<*mut NodeBase>, *mut CheckedInt32ToUint32>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckedIntPtrToInt32_ptr_Eq =
    EqualElement<*mut CheckedIntPtrToInt32, HashEq_Eq<*mut NodeBase>, *mut CheckedIntPtrToInt32>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckedIntPtrToUint32_ptr_Eq =
    EqualElement<*mut CheckedIntPtrToUint32, HashEq_Eq<*mut NodeBase>, *mut CheckedIntPtrToUint32>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckedInternalizedString_ptr_Eq =
    EqualElement<*mut CheckedInternalizedString, HashEq_Eq<*mut NodeBase>, *mut CheckedInternalizedString>;

#[cfg(feature = "v8")]
pub type EqualElement_22c8 =
    EqualElement<*mut CheckedNumberOrOddballToFloat64, HashEq_Eq<*mut NodeBase>, *mut CheckedNumberOrOddballToFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_6eb7 = EqualElement<
    *mut CheckedNumberOrOddballToHoleyFloat64,
    HashEq_Eq<*mut NodeBase>,
    *mut CheckedNumberOrOddballToHoleyFloat64,
>;

#[cfg(feature = "v8")]
pub type EqualElement_b641 = EqualElement<
    *mut CheckedNumberOrOddballToUint8Clamped,
    HashEq_Eq<*mut NodeBase>,
    *mut CheckedNumberOrOddballToUint8Clamped,
>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckedNumberToFloat64_ptr_Eq =
    EqualElement<*mut CheckedNumberToFloat64, HashEq_Eq<*mut NodeBase>, *mut CheckedNumberToFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckedNumberToInt32_ptr_Eq =
    EqualElement<*mut CheckedNumberToInt32, HashEq_Eq<*mut NodeBase>, *mut CheckedNumberToInt32>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckedObjectToIndex_ptr_Eq =
    EqualElement<*mut CheckedObjectToIndex, HashEq_Eq<*mut NodeBase>, *mut CheckedObjectToIndex>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckedSmiDecrement_ptr_Eq =
    EqualElement<*mut CheckedSmiDecrement, HashEq_Eq<*mut NodeBase>, *mut CheckedSmiDecrement>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckedSmiIncrement_ptr_Eq =
    EqualElement<*mut CheckedSmiIncrement, HashEq_Eq<*mut NodeBase>, *mut CheckedSmiIncrement>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckedSmiSizedInt32_ptr_Eq =
    EqualElement<*mut CheckedSmiSizedInt32, HashEq_Eq<*mut NodeBase>, *mut CheckedSmiSizedInt32>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckedSmiTagFloat64_ptr_Eq =
    EqualElement<*mut CheckedSmiTagFloat64, HashEq_Eq<*mut NodeBase>, *mut CheckedSmiTagFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckedSmiTagHoleyFloat64_ptr_Eq =
    EqualElement<*mut CheckedSmiTagHoleyFloat64, HashEq_Eq<*mut NodeBase>, *mut CheckedSmiTagHoleyFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckedSmiTagInt32_ptr_Eq =
    EqualElement<*mut CheckedSmiTagInt32, HashEq_Eq<*mut NodeBase>, *mut CheckedSmiTagInt32>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckedSmiTagIntPtr_ptr_Eq =
    EqualElement<*mut CheckedSmiTagIntPtr, HashEq_Eq<*mut NodeBase>, *mut CheckedSmiTagIntPtr>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckedSmiTagUint32_ptr_Eq =
    EqualElement<*mut CheckedSmiTagUint32, HashEq_Eq<*mut NodeBase>, *mut CheckedSmiTagUint32>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckedSmiUntag_ptr_Eq =
    EqualElement<*mut CheckedSmiUntag, HashEq_Eq<*mut NodeBase>, *mut CheckedSmiUntag>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckedUint32ToInt32_ptr_Eq =
    EqualElement<*mut CheckedUint32ToInt32, HashEq_Eq<*mut NodeBase>, *mut CheckedUint32ToInt32>;

#[cfg(feature = "v8")]
pub type EqualElement_CheckpointedJump_ptr_Eq =
    EqualElement<*mut CheckpointedJump, HashEq_Eq<*mut NodeBase>, *mut CheckpointedJump>;

#[cfg(feature = "v8")]
pub type EqualElement_ConsStringMap_ptr_Eq =
    EqualElement<*mut ConsStringMap, HashEq_Eq<*mut NodeBase>, *mut ConsStringMap>;

#[cfg(feature = "v8")]
pub type EqualElement_ConstantGapMove_ptr_Eq =
    EqualElement<*mut ConstantGapMove, HashEq_Eq<*mut NodeBase>, *mut ConstantGapMove>;

#[cfg(feature = "v8")]
pub type EqualElement_Construct_ptr_Eq = EqualElement<*mut Construct, HashEq_Eq<*mut NodeBase>, *mut Construct>;

#[cfg(feature = "v8")]
pub type EqualElement_ConstructForwardVarargs_ptr_Eq =
    EqualElement<*mut ConstructForwardVarargs, HashEq_Eq<*mut NodeBase>, *mut ConstructForwardVarargs>;

#[cfg(feature = "v8")]
pub type EqualElement_ConstructWithSpread_ptr_Eq =
    EqualElement<*mut ConstructWithSpread, HashEq_Eq<*mut NodeBase>, *mut ConstructWithSpread>;

#[cfg(feature = "v8")]
pub type EqualElement_ConvertHoleToUndefined_ptr_Eq =
    EqualElement<*mut ConvertHoleToUndefined, HashEq_Eq<*mut NodeBase>, *mut ConvertHoleToUndefined>;

#[cfg(feature = "v8")]
pub type EqualElement_ConvertReceiver_ptr_Eq =
    EqualElement<*mut ConvertReceiver, HashEq_Eq<*mut NodeBase>, *mut ConvertReceiver>;

#[cfg(feature = "v8")]
pub type EqualElement_CreateArrayLiteral_ptr_Eq =
    EqualElement<*mut CreateArrayLiteral, HashEq_Eq<*mut NodeBase>, *mut CreateArrayLiteral>;

#[cfg(feature = "v8")]
pub type EqualElement_CreateClosure_ptr_Eq =
    EqualElement<*mut CreateClosure, HashEq_Eq<*mut NodeBase>, *mut CreateClosure>;

#[cfg(feature = "v8")]
pub type EqualElement_CreateFastArrayElements_ptr_Eq =
    EqualElement<*mut CreateFastArrayElements, HashEq_Eq<*mut NodeBase>, *mut CreateFastArrayElements>;

#[cfg(feature = "v8")]
pub type EqualElement_CreateFunctionContext_ptr_Eq =
    EqualElement<*mut CreateFunctionContext, HashEq_Eq<*mut NodeBase>, *mut CreateFunctionContext>;

#[cfg(feature = "v8")]
pub type EqualElement_CreateObjectLiteral_ptr_Eq =
    EqualElement<*mut CreateObjectLiteral, HashEq_Eq<*mut NodeBase>, *mut CreateObjectLiteral>;

#[cfg(feature = "v8")]
pub type EqualElement_CreateRegExpLiteral_ptr_Eq =
    EqualElement<*mut CreateRegExpLiteral, HashEq_Eq<*mut NodeBase>, *mut CreateRegExpLiteral>;

#[cfg(feature = "v8")]
pub type EqualElement_CreateShallowArrayLiteral_ptr_Eq =
    EqualElement<*mut CreateShallowArrayLiteral, HashEq_Eq<*mut NodeBase>, *mut CreateShallowArrayLiteral>;

#[cfg(feature = "v8")]
pub type EqualElement_d29e =
    EqualElement<*mut CreateShallowObjectLiteral, HashEq_Eq<*mut NodeBase>, *mut CreateShallowObjectLiteral>;

#[cfg(feature = "v8")]
pub type EqualElement_Dead_ptr_Eq = EqualElement<*mut Dead, HashEq_Eq<*mut NodeBase>, *mut Dead>;

#[cfg(feature = "v8")]
pub type EqualElement_DeadValue_ptr_Eq = EqualElement<*mut DeadValue, HashEq_Eq<*mut NodeBase>, *mut DeadValue>;

#[cfg(feature = "v8")]
pub type EqualElement_DebugBreak_ptr_Eq = EqualElement<*mut DebugBreak, HashEq_Eq<*mut NodeBase>, *mut DebugBreak>;

#[cfg(feature = "v8")]
pub type EqualElement_DefineKeyedOwnGeneric_ptr_Eq =
    EqualElement<*mut DefineKeyedOwnGeneric, HashEq_Eq<*mut NodeBase>, *mut DefineKeyedOwnGeneric>;

#[cfg(feature = "v8")]
pub type EqualElement_DefineNamedOwnGeneric_ptr_Eq =
    EqualElement<*mut DefineNamedOwnGeneric, HashEq_Eq<*mut NodeBase>, *mut DefineNamedOwnGeneric>;

#[cfg(feature = "v8")]
pub type EqualElement_DeleteProperty_ptr_Eq =
    EqualElement<*mut DeleteProperty, HashEq_Eq<*mut NodeBase>, *mut DeleteProperty>;

#[cfg(feature = "v8")]
pub type EqualElement_Deopt_ptr_Eq = EqualElement<*mut Deopt, HashEq_Eq<*mut NodeBase>, *mut Deopt>;

#[cfg(feature = "v8")]
pub type EqualElement_DeoptFrame_ptr_Eq = EqualElement<*mut DeoptFrame, HashEq_Eq<*mut DeoptFrame>, *mut DeoptFrame>;

#[cfg(feature = "v8")]
pub type EqualElement_e13a =
    EqualElement<*mut EnsureWritableFastElements, HashEq_Eq<*mut NodeBase>, *mut EnsureWritableFastElements>;

#[cfg(feature = "v8")]
pub type EqualElement_1edc =
    EqualElement<*mut ExtendPropertiesBackingStore, HashEq_Eq<*mut NodeBase>, *mut ExtendPropertiesBackingStore>;

#[cfg(feature = "v8")]
pub type EqualElement_FastCreateClosure_ptr_Eq =
    EqualElement<*mut FastCreateClosure, HashEq_Eq<*mut NodeBase>, *mut FastCreateClosure>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64Abs_ptr_Eq = EqualElement<*mut Float64Abs, HashEq_Eq<*mut NodeBase>, *mut Float64Abs>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64Add_ptr_Eq = EqualElement<*mut Float64Add, HashEq_Eq<*mut NodeBase>, *mut Float64Add>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64Compare_ptr_Eq =
    EqualElement<*mut Float64Compare, HashEq_Eq<*mut NodeBase>, *mut Float64Compare>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64Constant_ptr_Eq =
    EqualElement<*mut Float64Constant, HashEq_Eq<*mut NodeBase>, *mut Float64Constant>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64CountLeadingZeros_ptr_Eq =
    EqualElement<*mut Float64CountLeadingZeros, HashEq_Eq<*mut NodeBase>, *mut Float64CountLeadingZeros>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64Divide_ptr_Eq =
    EqualElement<*mut Float64Divide, HashEq_Eq<*mut NodeBase>, *mut Float64Divide>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64Exponentiate_ptr_Eq =
    EqualElement<*mut Float64Exponentiate, HashEq_Eq<*mut NodeBase>, *mut Float64Exponentiate>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64Ieee754Binary_ptr_Eq =
    EqualElement<*mut Float64Ieee754Binary, HashEq_Eq<*mut NodeBase>, *mut Float64Ieee754Binary>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64Ieee754Unary_ptr_Eq =
    EqualElement<*mut Float64Ieee754Unary, HashEq_Eq<*mut NodeBase>, *mut Float64Ieee754Unary>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64Max_ptr_Eq = EqualElement<*mut Float64Max, HashEq_Eq<*mut NodeBase>, *mut Float64Max>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64Min_ptr_Eq = EqualElement<*mut Float64Min, HashEq_Eq<*mut NodeBase>, *mut Float64Min>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64Modulus_ptr_Eq =
    EqualElement<*mut Float64Modulus, HashEq_Eq<*mut NodeBase>, *mut Float64Modulus>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64Multiply_ptr_Eq =
    EqualElement<*mut Float64Multiply, HashEq_Eq<*mut NodeBase>, *mut Float64Multiply>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64Negate_ptr_Eq =
    EqualElement<*mut Float64Negate, HashEq_Eq<*mut NodeBase>, *mut Float64Negate>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64Round_ptr_Eq =
    EqualElement<*mut Float64Round, HashEq_Eq<*mut NodeBase>, *mut Float64Round>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64RoundToFloat32_ptr_Eq =
    EqualElement<*mut Float64RoundToFloat32, HashEq_Eq<*mut NodeBase>, *mut Float64RoundToFloat32>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64SameValue_ptr_Eq =
    EqualElement<*mut Float64SameValue, HashEq_Eq<*mut NodeBase>, *mut Float64SameValue>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64SpeculateSafeAdd_ptr_Eq =
    EqualElement<*mut Float64SpeculateSafeAdd, HashEq_Eq<*mut NodeBase>, *mut Float64SpeculateSafeAdd>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64Sqrt_ptr_Eq = EqualElement<*mut Float64Sqrt, HashEq_Eq<*mut NodeBase>, *mut Float64Sqrt>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64Subtract_ptr_Eq =
    EqualElement<*mut Float64Subtract, HashEq_Eq<*mut NodeBase>, *mut Float64Subtract>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64ToBoolean_ptr_Eq =
    EqualElement<*mut Float64ToBoolean, HashEq_Eq<*mut NodeBase>, *mut Float64ToBoolean>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64ToSilencedFloat64_ptr_Eq =
    EqualElement<*mut Float64ToSilencedFloat64, HashEq_Eq<*mut NodeBase>, *mut Float64ToSilencedFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64ToString_ptr_Eq =
    EqualElement<*mut Float64ToString, HashEq_Eq<*mut NodeBase>, *mut Float64ToString>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64ToTagged_ptr_Eq =
    EqualElement<*mut Float64ToTagged, HashEq_Eq<*mut NodeBase>, *mut Float64ToTagged>;

#[cfg(feature = "v8")]
pub type EqualElement_Float64ToUint8Clamped_ptr_Eq =
    EqualElement<*mut Float64ToUint8Clamped, HashEq_Eq<*mut NodeBase>, *mut Float64ToUint8Clamped>;

#[cfg(feature = "v8")]
pub type EqualElement_ForInNext_ptr_Eq = EqualElement<*mut ForInNext, HashEq_Eq<*mut NodeBase>, *mut ForInNext>;

#[cfg(feature = "v8")]
pub type EqualElement_ForInPrepare_ptr_Eq =
    EqualElement<*mut ForInPrepare, HashEq_Eq<*mut NodeBase>, *mut ForInPrepare>;

#[cfg(feature = "v8")]
pub type EqualElement_FulfillPromise_ptr_Eq =
    EqualElement<*mut FulfillPromise, HashEq_Eq<*mut NodeBase>, *mut FulfillPromise>;

#[cfg(feature = "v8")]
pub type EqualElement_FunctionEntryStackCheck_ptr_Eq =
    EqualElement<*mut FunctionEntryStackCheck, HashEq_Eq<*mut NodeBase>, *mut FunctionEntryStackCheck>;

#[cfg(feature = "v8")]
pub type EqualElement_GapMove_ptr_Eq = EqualElement<*mut GapMove, HashEq_Eq<*mut NodeBase>, *mut GapMove>;

#[cfg(feature = "v8")]
pub type EqualElement_GeneratorRestoreRegister_ptr_Eq =
    EqualElement<*mut GeneratorRestoreRegister, HashEq_Eq<*mut NodeBase>, *mut GeneratorRestoreRegister>;

#[cfg(feature = "v8")]
pub type EqualElement_GeneratorStore_ptr_Eq =
    EqualElement<*mut GeneratorStore, HashEq_Eq<*mut NodeBase>, *mut GeneratorStore>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericAdd_ptr_Eq = EqualElement<*mut GenericAdd, HashEq_Eq<*mut NodeBase>, *mut GenericAdd>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericBitwiseAnd_ptr_Eq =
    EqualElement<*mut GenericBitwiseAnd, HashEq_Eq<*mut NodeBase>, *mut GenericBitwiseAnd>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericBitwiseNot_ptr_Eq =
    EqualElement<*mut GenericBitwiseNot, HashEq_Eq<*mut NodeBase>, *mut GenericBitwiseNot>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericBitwiseOr_ptr_Eq =
    EqualElement<*mut GenericBitwiseOr, HashEq_Eq<*mut NodeBase>, *mut GenericBitwiseOr>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericBitwiseXor_ptr_Eq =
    EqualElement<*mut GenericBitwiseXor, HashEq_Eq<*mut NodeBase>, *mut GenericBitwiseXor>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericDecrement_ptr_Eq =
    EqualElement<*mut GenericDecrement, HashEq_Eq<*mut NodeBase>, *mut GenericDecrement>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericDivide_ptr_Eq =
    EqualElement<*mut GenericDivide, HashEq_Eq<*mut NodeBase>, *mut GenericDivide>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericEqual_ptr_Eq =
    EqualElement<*mut GenericEqual, HashEq_Eq<*mut NodeBase>, *mut GenericEqual>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericExponentiate_ptr_Eq =
    EqualElement<*mut GenericExponentiate, HashEq_Eq<*mut NodeBase>, *mut GenericExponentiate>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericGreaterThan_ptr_Eq =
    EqualElement<*mut GenericGreaterThan, HashEq_Eq<*mut NodeBase>, *mut GenericGreaterThan>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericGreaterThanOrEqual_ptr_Eq =
    EqualElement<*mut GenericGreaterThanOrEqual, HashEq_Eq<*mut NodeBase>, *mut GenericGreaterThanOrEqual>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericIncrement_ptr_Eq =
    EqualElement<*mut GenericIncrement, HashEq_Eq<*mut NodeBase>, *mut GenericIncrement>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericLessThan_ptr_Eq =
    EqualElement<*mut GenericLessThan, HashEq_Eq<*mut NodeBase>, *mut GenericLessThan>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericLessThanOrEqual_ptr_Eq =
    EqualElement<*mut GenericLessThanOrEqual, HashEq_Eq<*mut NodeBase>, *mut GenericLessThanOrEqual>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericModulus_ptr_Eq =
    EqualElement<*mut GenericModulus, HashEq_Eq<*mut NodeBase>, *mut GenericModulus>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericMultiply_ptr_Eq =
    EqualElement<*mut GenericMultiply, HashEq_Eq<*mut NodeBase>, *mut GenericMultiply>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericNegate_ptr_Eq =
    EqualElement<*mut GenericNegate, HashEq_Eq<*mut NodeBase>, *mut GenericNegate>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericShiftLeft_ptr_Eq =
    EqualElement<*mut GenericShiftLeft, HashEq_Eq<*mut NodeBase>, *mut GenericShiftLeft>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericShiftRight_ptr_Eq =
    EqualElement<*mut GenericShiftRight, HashEq_Eq<*mut NodeBase>, *mut GenericShiftRight>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericShiftRightLogical_ptr_Eq =
    EqualElement<*mut GenericShiftRightLogical, HashEq_Eq<*mut NodeBase>, *mut GenericShiftRightLogical>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericStrictEqual_ptr_Eq =
    EqualElement<*mut GenericStrictEqual, HashEq_Eq<*mut NodeBase>, *mut GenericStrictEqual>;

#[cfg(feature = "v8")]
pub type EqualElement_GenericSubtract_ptr_Eq =
    EqualElement<*mut GenericSubtract, HashEq_Eq<*mut NodeBase>, *mut GenericSubtract>;

#[cfg(feature = "v8")]
pub type EqualElement_a6a6 = EqualElement<
    *mut GetContinuationPreservedEmbedderData,
    HashEq_Eq<*mut NodeBase>,
    *mut GetContinuationPreservedEmbedderData,
>;

#[cfg(feature = "v8")]
pub type EqualElement_GetIterator_ptr_Eq = EqualElement<*mut GetIterator, HashEq_Eq<*mut NodeBase>, *mut GetIterator>;

#[cfg(feature = "v8")]
pub type EqualElement_GetKeyedGeneric_ptr_Eq =
    EqualElement<*mut GetKeyedGeneric, HashEq_Eq<*mut NodeBase>, *mut GetKeyedGeneric>;

#[cfg(feature = "v8")]
pub type EqualElement_GetSecondReturnedValue_ptr_Eq =
    EqualElement<*mut GetSecondReturnedValue, HashEq_Eq<*mut NodeBase>, *mut GetSecondReturnedValue>;

#[cfg(feature = "v8")]
pub type EqualElement_GetTemplateObject_ptr_Eq =
    EqualElement<*mut GetTemplateObject, HashEq_Eq<*mut NodeBase>, *mut GetTemplateObject>;

#[cfg(feature = "v8")]
pub type EqualElement_9cc8 =
    EqualElement<*mut HandleNoHeapWritesInterrupt, HashEq_Eq<*mut NodeBase>, *mut HandleNoHeapWritesInterrupt>;

#[cfg(feature = "v8")]
pub type EqualElement_HasInPrototypeChain_ptr_Eq =
    EqualElement<*mut HasInPrototypeChain, HashEq_Eq<*mut NodeBase>, *mut HasInPrototypeChain>;

#[cfg(feature = "v8")]
pub type EqualElement_HeapConstant_ptr_Eq =
    EqualElement<*mut HeapConstant, HashEq_Eq<*mut NodeBase>, *mut HeapConstant>;

#[cfg(feature = "v8")]
pub type EqualElement_HoleyFloat64Constant_ptr_Eq =
    EqualElement<*mut HoleyFloat64Constant, HashEq_Eq<*mut NodeBase>, *mut HoleyFloat64Constant>;

#[cfg(feature = "v8")]
pub type EqualElement_caad =
    EqualElement<*mut HoleyFloat64IsUndefinedOrHole, HashEq_Eq<*mut NodeBase>, *mut HoleyFloat64IsUndefinedOrHole>;

#[cfg(feature = "v8")]
pub type EqualElement_HoleyFloat64ToTagged_ptr_Eq =
    EqualElement<*mut HoleyFloat64ToTagged, HashEq_Eq<*mut NodeBase>, *mut HoleyFloat64ToTagged>;

#[cfg(feature = "v8")]
pub type EqualElement_Identity_ptr_Eq = EqualElement<*mut Identity, HashEq_Eq<*mut NodeBase>, *mut Identity>;

#[cfg(feature = "v8")]
pub type EqualElement_InitialValue_ptr_Eq =
    EqualElement<*mut InitialValue, HashEq_Eq<*mut NodeBase>, *mut InitialValue>;

#[cfg(feature = "v8")]
pub type container_internal_EqualElement_InlinedAllocation_ptr_Eq_de645 =
    EqualElement<*mut InlinedAllocation, HashEq_Eq<*mut InlinedAllocation>, *mut InlinedAllocation>;

#[cfg(feature = "v8")]
pub type container_internal_EqualElement_InlinedAllocation_ptr_Eq_c620f =
    EqualElement<*mut InlinedAllocation, HashEq_Eq<*mut NodeBase>, *mut InlinedAllocation>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32AbsWithOverflow_ptr_Eq =
    EqualElement<*mut Int32AbsWithOverflow, HashEq_Eq<*mut NodeBase>, *mut Int32AbsWithOverflow>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32Add_ptr_Eq = EqualElement<*mut Int32Add, HashEq_Eq<*mut NodeBase>, *mut Int32Add>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32AddWithOverflow_ptr_Eq =
    EqualElement<*mut Int32AddWithOverflow, HashEq_Eq<*mut NodeBase>, *mut Int32AddWithOverflow>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32BitwiseAnd_ptr_Eq =
    EqualElement<*mut Int32BitwiseAnd, HashEq_Eq<*mut NodeBase>, *mut Int32BitwiseAnd>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32BitwiseNot_ptr_Eq =
    EqualElement<*mut Int32BitwiseNot, HashEq_Eq<*mut NodeBase>, *mut Int32BitwiseNot>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32BitwiseOr_ptr_Eq =
    EqualElement<*mut Int32BitwiseOr, HashEq_Eq<*mut NodeBase>, *mut Int32BitwiseOr>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32BitwiseXor_ptr_Eq =
    EqualElement<*mut Int32BitwiseXor, HashEq_Eq<*mut NodeBase>, *mut Int32BitwiseXor>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32Compare_ptr_Eq =
    EqualElement<*mut Int32Compare, HashEq_Eq<*mut NodeBase>, *mut Int32Compare>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32Constant_ptr_Eq =
    EqualElement<*mut Int32Constant, HashEq_Eq<*mut NodeBase>, *mut Int32Constant>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32CountLeadingZeros_ptr_Eq =
    EqualElement<*mut Int32CountLeadingZeros, HashEq_Eq<*mut NodeBase>, *mut Int32CountLeadingZeros>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32Decrement_ptr_Eq =
    EqualElement<*mut Int32Decrement, HashEq_Eq<*mut NodeBase>, *mut Int32Decrement>;

#[cfg(feature = "v8")]
pub type EqualElement_75e6 =
    EqualElement<*mut Int32DecrementWithOverflow, HashEq_Eq<*mut NodeBase>, *mut Int32DecrementWithOverflow>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32Divide_ptr_Eq = EqualElement<*mut Int32Divide, HashEq_Eq<*mut NodeBase>, *mut Int32Divide>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32DivideWithOverflow_ptr_Eq =
    EqualElement<*mut Int32DivideWithOverflow, HashEq_Eq<*mut NodeBase>, *mut Int32DivideWithOverflow>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32Increment_ptr_Eq =
    EqualElement<*mut Int32Increment, HashEq_Eq<*mut NodeBase>, *mut Int32Increment>;

#[cfg(feature = "v8")]
pub type EqualElement_a0c4 =
    EqualElement<*mut Int32IncrementWithOverflow, HashEq_Eq<*mut NodeBase>, *mut Int32IncrementWithOverflow>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32ModulusWithOverflow_ptr_Eq =
    EqualElement<*mut Int32ModulusWithOverflow, HashEq_Eq<*mut NodeBase>, *mut Int32ModulusWithOverflow>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32Multiply_ptr_Eq =
    EqualElement<*mut Int32Multiply, HashEq_Eq<*mut NodeBase>, *mut Int32Multiply>;

#[cfg(feature = "v8")]
pub type EqualElement_0b6c =
    EqualElement<*mut Int32MultiplyOverflownBits, HashEq_Eq<*mut NodeBase>, *mut Int32MultiplyOverflownBits>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32MultiplyWithOverflow_ptr_Eq =
    EqualElement<*mut Int32MultiplyWithOverflow, HashEq_Eq<*mut NodeBase>, *mut Int32MultiplyWithOverflow>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32NegateWithOverflow_ptr_Eq =
    EqualElement<*mut Int32NegateWithOverflow, HashEq_Eq<*mut NodeBase>, *mut Int32NegateWithOverflow>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32ShiftLeft_ptr_Eq =
    EqualElement<*mut Int32ShiftLeft, HashEq_Eq<*mut NodeBase>, *mut Int32ShiftLeft>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32ShiftRight_ptr_Eq =
    EqualElement<*mut Int32ShiftRight, HashEq_Eq<*mut NodeBase>, *mut Int32ShiftRight>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32ShiftRightLogical_ptr_Eq =
    EqualElement<*mut Int32ShiftRightLogical, HashEq_Eq<*mut NodeBase>, *mut Int32ShiftRightLogical>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32Subtract_ptr_Eq =
    EqualElement<*mut Int32Subtract, HashEq_Eq<*mut NodeBase>, *mut Int32Subtract>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32SubtractWithOverflow_ptr_Eq =
    EqualElement<*mut Int32SubtractWithOverflow, HashEq_Eq<*mut NodeBase>, *mut Int32SubtractWithOverflow>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32ToBoolean_ptr_Eq =
    EqualElement<*mut Int32ToBoolean, HashEq_Eq<*mut NodeBase>, *mut Int32ToBoolean>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32ToNumber_ptr_Eq =
    EqualElement<*mut Int32ToNumber, HashEq_Eq<*mut NodeBase>, *mut Int32ToNumber>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32ToString_ptr_Eq =
    EqualElement<*mut Int32ToString, HashEq_Eq<*mut NodeBase>, *mut Int32ToString>;

#[cfg(feature = "v8")]
pub type EqualElement_Int32ToUint8Clamped_ptr_Eq =
    EqualElement<*mut Int32ToUint8Clamped, HashEq_Eq<*mut NodeBase>, *mut Int32ToUint8Clamped>;

#[cfg(feature = "v8")]
pub type EqualElement_IntPtrConstant_ptr_Eq =
    EqualElement<*mut IntPtrConstant, HashEq_Eq<*mut NodeBase>, *mut IntPtrConstant>;

#[cfg(feature = "v8")]
pub type EqualElement_IntPtrToBoolean_ptr_Eq =
    EqualElement<*mut IntPtrToBoolean, HashEq_Eq<*mut NodeBase>, *mut IntPtrToBoolean>;

#[cfg(feature = "v8")]
pub type EqualElement_IntPtrToNumber_ptr_Eq =
    EqualElement<*mut IntPtrToNumber, HashEq_Eq<*mut NodeBase>, *mut IntPtrToNumber>;

#[cfg(feature = "v8")]
pub type EqualElement_Jump_ptr_Eq = EqualElement<*mut Jump, HashEq_Eq<*mut NodeBase>, *mut Jump>;

#[cfg(feature = "v8")]
pub type EqualElement_JumpLoop_ptr_Eq = EqualElement<*mut JumpLoop, HashEq_Eq<*mut NodeBase>, *mut JumpLoop>;

#[cfg(feature = "v8")]
pub type EqualElement_LoadContextSlot_ptr_Eq =
    EqualElement<*mut LoadContextSlot, HashEq_Eq<*mut NodeBase>, *mut LoadContextSlot>;

#[cfg(feature = "v8")]
pub type EqualElement_LoadContextSlotNoCells_ptr_Eq =
    EqualElement<*mut LoadContextSlotNoCells, HashEq_Eq<*mut NodeBase>, *mut LoadContextSlotNoCells>;

#[cfg(feature = "v8")]
pub type EqualElement_LoadDataViewByteLength_ptr_Eq =
    EqualElement<*mut LoadDataViewByteLength, HashEq_Eq<*mut NodeBase>, *mut LoadDataViewByteLength>;

#[cfg(feature = "v8")]
pub type EqualElement_LoadDataViewDataPointer_ptr_Eq =
    EqualElement<*mut LoadDataViewDataPointer, HashEq_Eq<*mut NodeBase>, *mut LoadDataViewDataPointer>;

#[cfg(feature = "v8")]
pub type EqualElement_LoadDictionaryField_ptr_Eq =
    EqualElement<*mut LoadDictionaryField, HashEq_Eq<*mut NodeBase>, *mut LoadDictionaryField>;

#[cfg(feature = "v8")]
pub type EqualElement_2e17 = EqualElement<
    *mut LoadDoubleConstantTypedArrayElement,
    HashEq_Eq<*mut NodeBase>,
    *mut LoadDoubleConstantTypedArrayElement,
>;

#[cfg(feature = "v8")]
pub type EqualElement_LoadDoubleDataViewElement_ptr_Eq =
    EqualElement<*mut LoadDoubleDataViewElement, HashEq_Eq<*mut NodeBase>, *mut LoadDoubleDataViewElement>;

#[cfg(feature = "v8")]
pub type EqualElement_83ce =
    EqualElement<*mut LoadDoubleTypedArrayElement, HashEq_Eq<*mut NodeBase>, *mut LoadDoubleTypedArrayElement>;

#[cfg(feature = "v8")]
pub type EqualElement_LoadEnumCacheLength_ptr_Eq =
    EqualElement<*mut LoadEnumCacheLength, HashEq_Eq<*mut NodeBase>, *mut LoadEnumCacheLength>;

#[cfg(feature = "v8")]
pub type EqualElement_LoadFixedArrayElement_ptr_Eq =
    EqualElement<*mut LoadFixedArrayElement, HashEq_Eq<*mut NodeBase>, *mut LoadFixedArrayElement>;

#[cfg(feature = "v8")]
pub type EqualElement_246a =
    EqualElement<*mut LoadFixedDoubleArrayElement, HashEq_Eq<*mut NodeBase>, *mut LoadFixedDoubleArrayElement>;

#[cfg(feature = "v8")]
pub type EqualElement_LoadFloat64_ptr_Eq = EqualElement<*mut LoadFloat64, HashEq_Eq<*mut NodeBase>, *mut LoadFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_LoadGlobal_ptr_Eq = EqualElement<*mut LoadGlobal, HashEq_Eq<*mut NodeBase>, *mut LoadGlobal>;

#[cfg(feature = "v8")]
pub type EqualElement_9ae6 = EqualElement<
    *mut LoadHoleyFixedDoubleArrayElement,
    HashEq_Eq<*mut NodeBase>,
    *mut LoadHoleyFixedDoubleArrayElement,
>;

#[cfg(feature = "v8")]
pub type EqualElement_LoadInt32_ptr_Eq = EqualElement<*mut LoadInt32, HashEq_Eq<*mut NodeBase>, *mut LoadInt32>;

#[cfg(feature = "v8")]
pub type EqualElement_LoadInt32DataViewElement_ptr_Eq =
    EqualElement<*mut LoadInt32DataViewElement, HashEq_Eq<*mut NodeBase>, *mut LoadInt32DataViewElement>;

#[cfg(feature = "v8")]
pub type EqualElement_LoadNamedFromSuperGeneric_ptr_Eq =
    EqualElement<*mut LoadNamedFromSuperGeneric, HashEq_Eq<*mut NodeBase>, *mut LoadNamedFromSuperGeneric>;

#[cfg(feature = "v8")]
pub type EqualElement_LoadNamedGeneric_ptr_Eq =
    EqualElement<*mut LoadNamedGeneric, HashEq_Eq<*mut NodeBase>, *mut LoadNamedGeneric>;

#[cfg(feature = "v8")]
pub type EqualElement_378c = EqualElement<
    *mut LoadSignedIntConstantTypedArrayElement,
    HashEq_Eq<*mut NodeBase>,
    *mut LoadSignedIntConstantTypedArrayElement,
>;

#[cfg(feature = "v8")]
pub type EqualElement_3ed3 =
    EqualElement<*mut LoadSignedIntTypedArrayElement, HashEq_Eq<*mut NodeBase>, *mut LoadSignedIntTypedArrayElement>;

#[cfg(feature = "v8")]
pub type container_internal_EqualElement_LoadTaggedField_ptr_Eq_ed3e2 =
    EqualElement<*mut LoadTaggedField, HashEq_Eq<*mut LoadTaggedField>, *mut LoadTaggedField>;

#[cfg(feature = "v8")]
pub type container_internal_EqualElement_LoadTaggedField_ptr_Eq_e7b5e =
    EqualElement<*mut LoadTaggedField, HashEq_Eq<*mut NodeBase>, *mut LoadTaggedField>;

#[cfg(feature = "v8")]
pub type EqualElement_5428 =
    EqualElement<*mut LoadTaggedFieldByFieldIndex, HashEq_Eq<*mut NodeBase>, *mut LoadTaggedFieldByFieldIndex>;

#[cfg(feature = "v8")]
pub type EqualElement_LoadTypedArrayLength_ptr_Eq =
    EqualElement<*mut LoadTypedArrayLength, HashEq_Eq<*mut NodeBase>, *mut LoadTypedArrayLength>;

#[cfg(feature = "v8")]
pub type EqualElement_LoadUint32DataViewElement_ptr_Eq =
    EqualElement<*mut LoadUint32DataViewElement, HashEq_Eq<*mut NodeBase>, *mut LoadUint32DataViewElement>;

#[cfg(feature = "v8")]
pub type EqualElement_f5be = EqualElement<
    *mut LoadUnsignedIntConstantTypedArrayElement,
    HashEq_Eq<*mut NodeBase>,
    *mut LoadUnsignedIntConstantTypedArrayElement,
>;

#[cfg(feature = "v8")]
pub type EqualElement_46c1 = EqualElement<
    *mut LoadUnsignedIntTypedArrayElement,
    HashEq_Eq<*mut NodeBase>,
    *mut LoadUnsignedIntTypedArrayElement,
>;

#[cfg(feature = "v8")]
pub type EqualElement_LogicalNot_ptr_Eq = EqualElement<*mut LogicalNot, HashEq_Eq<*mut NodeBase>, *mut LogicalNot>;

#[cfg(feature = "v8")]
pub type EqualElement_MajorGCForCompilerTesting_ptr_Eq =
    EqualElement<*mut MajorGCForCompilerTesting, HashEq_Eq<*mut NodeBase>, *mut MajorGCForCompilerTesting>;

#[cfg(feature = "v8")]
pub type EqualElement_MapPrototypeGet_ptr_Eq =
    EqualElement<*mut MapPrototypeGet, HashEq_Eq<*mut NodeBase>, *mut MapPrototypeGet>;

#[cfg(feature = "v8")]
pub type EqualElement_MapPrototypeGetInt32Key_ptr_Eq =
    EqualElement<*mut MapPrototypeGetInt32Key, HashEq_Eq<*mut NodeBase>, *mut MapPrototypeGetInt32Key>;

#[cfg(feature = "v8")]
pub type EqualElement_MaybeGrowFastElements_ptr_Eq =
    EqualElement<*mut MaybeGrowFastElements, HashEq_Eq<*mut NodeBase>, *mut MaybeGrowFastElements>;

#[cfg(feature = "v8")]
pub type EqualElement_MigrateMapIfNeeded_ptr_Eq =
    EqualElement<*mut MigrateMapIfNeeded, HashEq_Eq<*mut NodeBase>, *mut MigrateMapIfNeeded>;

#[cfg(feature = "v8")]
pub type EqualElement_NewConsString_ptr_Eq =
    EqualElement<*mut NewConsString, HashEq_Eq<*mut NodeBase>, *mut NewConsString>;

#[cfg(feature = "v8")]
pub type EqualElement_NumberToString_ptr_Eq =
    EqualElement<*mut NumberToString, HashEq_Eq<*mut NodeBase>, *mut NumberToString>;

#[cfg(feature = "v8")]
pub type EqualElement_ObjectField_equal_to_ObjectField =
    EqualElement<ObjectField, __Cr_equal_to_7c429<ObjectField>, ObjectField>;

#[cfg(feature = "v8")]
pub type EqualElement_ObjectIsArray_ptr_Eq =
    EqualElement<*mut ObjectIsArray, HashEq_Eq<*mut NodeBase>, *mut ObjectIsArray>;

#[cfg(feature = "v8")]
pub type container_internal_EqualElement_Phi_ptr_Eq_94f16 = EqualElement<*mut Phi, HashEq_Eq<*mut NodeBase>, *mut Phi>;

#[cfg(feature = "v8")]
pub type container_internal_EqualElement_Phi_ptr_Eq_05d36 = EqualElement<*mut Phi, HashEq_Eq<*mut Phi>, *mut Phi>;

#[cfg(feature = "v8")]
pub type container_internal_EqualElement_Phi_ptr_Eq_96889 = EqualElement<*mut Phi, HashEq_Eq<*mut ValueNode>, *mut Phi>;

#[cfg(feature = "v8")]
pub type EqualElement_ProcessWasmArgument_ptr_Eq =
    EqualElement<*mut ProcessWasmArgument, HashEq_Eq<*mut NodeBase>, *mut ProcessWasmArgument>;

#[cfg(feature = "v8")]
pub type EqualElement_036b =
    EqualElement<*mut ReduceInterruptBudgetForLoop, HashEq_Eq<*mut NodeBase>, *mut ReduceInterruptBudgetForLoop>;

#[cfg(feature = "v8")]
pub type EqualElement_8bc1 =
    EqualElement<*mut ReduceInterruptBudgetForReturn, HashEq_Eq<*mut NodeBase>, *mut ReduceInterruptBudgetForReturn>;

#[cfg(feature = "v8")]
pub type EqualElement_RegisterInput_ptr_Eq =
    EqualElement<*mut RegisterInput, HashEq_Eq<*mut NodeBase>, *mut RegisterInput>;

#[cfg(feature = "v8")]
pub type EqualElement_RestLength_ptr_Eq = EqualElement<*mut RestLength, HashEq_Eq<*mut NodeBase>, *mut RestLength>;

#[cfg(feature = "v8")]
pub type EqualElement_Retain_ptr_Eq = EqualElement<*mut Retain, HashEq_Eq<*mut NodeBase>, *mut Retain>;

#[cfg(feature = "v8")]
pub type EqualElement_Return_ptr_Eq = EqualElement<*mut Return, HashEq_Eq<*mut NodeBase>, *mut Return>;

#[cfg(feature = "v8")]
pub type EqualElement_ReturnedValue_ptr_Eq =
    EqualElement<*mut ReturnedValue, HashEq_Eq<*mut NodeBase>, *mut ReturnedValue>;

#[cfg(feature = "v8")]
pub type EqualElement_RootConstant_ptr_Eq =
    EqualElement<*mut RootConstant, HashEq_Eq<*mut NodeBase>, *mut RootConstant>;

#[cfg(feature = "v8")]
pub type EqualElement_7a71 = EqualElement<
    *mut SetContinuationPreservedEmbedderData,
    HashEq_Eq<*mut NodeBase>,
    *mut SetContinuationPreservedEmbedderData,
>;

#[cfg(feature = "v8")]
pub type EqualElement_SetKeyedGeneric_ptr_Eq =
    EqualElement<*mut SetKeyedGeneric, HashEq_Eq<*mut NodeBase>, *mut SetKeyedGeneric>;

#[cfg(feature = "v8")]
pub type EqualElement_SetNamedGeneric_ptr_Eq =
    EqualElement<*mut SetNamedGeneric, HashEq_Eq<*mut NodeBase>, *mut SetNamedGeneric>;

#[cfg(feature = "v8")]
pub type EqualElement_SetPendingMessage_ptr_Eq =
    EqualElement<*mut SetPendingMessage, HashEq_Eq<*mut NodeBase>, *mut SetPendingMessage>;

#[cfg(feature = "v8")]
pub type EqualElement_SetPrototypeHas_ptr_Eq =
    EqualElement<*mut SetPrototypeHas, HashEq_Eq<*mut NodeBase>, *mut SetPrototypeHas>;

#[cfg(feature = "v8")]
pub type EqualElement_SmiConstant_ptr_Eq = EqualElement<*mut SmiConstant, HashEq_Eq<*mut NodeBase>, *mut SmiConstant>;

#[cfg(feature = "v8")]
pub type EqualElement_SmiToString_ptr_Eq = EqualElement<*mut SmiToString, HashEq_Eq<*mut NodeBase>, *mut SmiToString>;

#[cfg(feature = "v8")]
pub type EqualElement_579a = EqualElement<
    *mut StoreContextSlotWithWriteBarrier,
    HashEq_Eq<*mut NodeBase>,
    *mut StoreContextSlotWithWriteBarrier,
>;

#[cfg(feature = "v8")]
pub type EqualElement_148a = EqualElement<
    *mut StoreDoubleConstantTypedArrayElement,
    HashEq_Eq<*mut NodeBase>,
    *mut StoreDoubleConstantTypedArrayElement,
>;

#[cfg(feature = "v8")]
pub type EqualElement_02a9 =
    EqualElement<*mut StoreDoubleDataViewElement, HashEq_Eq<*mut NodeBase>, *mut StoreDoubleDataViewElement>;

#[cfg(feature = "v8")]
pub type EqualElement_6316 =
    EqualElement<*mut StoreDoubleTypedArrayElement, HashEq_Eq<*mut NodeBase>, *mut StoreDoubleTypedArrayElement>;

#[cfg(feature = "v8")]
pub type EqualElement_90c3 = EqualElement<
    *mut StoreFixedArrayElementNoWriteBarrier,
    HashEq_Eq<*mut NodeBase>,
    *mut StoreFixedArrayElementNoWriteBarrier,
>;

#[cfg(feature = "v8")]
pub type EqualElement_b282 = EqualElement<
    *mut StoreFixedArrayElementWithWriteBarrier,
    HashEq_Eq<*mut NodeBase>,
    *mut StoreFixedArrayElementWithWriteBarrier,
>;

#[cfg(feature = "v8")]
pub type EqualElement_05e9 =
    EqualElement<*mut StoreFixedDoubleArrayElement, HashEq_Eq<*mut NodeBase>, *mut StoreFixedDoubleArrayElement>;

#[cfg(feature = "v8")]
pub type EqualElement_StoreFixedDoubleArrayHole_ptr_Eq =
    EqualElement<*mut StoreFixedDoubleArrayHole, HashEq_Eq<*mut NodeBase>, *mut StoreFixedDoubleArrayHole>;

#[cfg(feature = "v8")]
pub type EqualElement_14aa = EqualElement<
    *mut StoreFixedHoleyDoubleArrayElement,
    HashEq_Eq<*mut NodeBase>,
    *mut StoreFixedHoleyDoubleArrayElement,
>;

#[cfg(feature = "v8")]
pub type EqualElement_StoreFloat64_ptr_Eq =
    EqualElement<*mut StoreFloat64, HashEq_Eq<*mut NodeBase>, *mut StoreFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_StoreFloat64ContextCell_ptr_Eq =
    EqualElement<*mut StoreFloat64ContextCell, HashEq_Eq<*mut NodeBase>, *mut StoreFloat64ContextCell>;

#[cfg(feature = "v8")]
pub type EqualElement_StoreGlobal_ptr_Eq = EqualElement<*mut StoreGlobal, HashEq_Eq<*mut NodeBase>, *mut StoreGlobal>;

#[cfg(feature = "v8")]
pub type EqualElement_886e =
    EqualElement<*mut StoreInArrayLiteralGeneric, HashEq_Eq<*mut NodeBase>, *mut StoreInArrayLiteralGeneric>;

#[cfg(feature = "v8")]
pub type EqualElement_StoreInt32_ptr_Eq = EqualElement<*mut StoreInt32, HashEq_Eq<*mut NodeBase>, *mut StoreInt32>;

#[cfg(feature = "v8")]
pub type EqualElement_StoreInt32ContextCell_ptr_Eq =
    EqualElement<*mut StoreInt32ContextCell, HashEq_Eq<*mut NodeBase>, *mut StoreInt32ContextCell>;

#[cfg(feature = "v8")]
pub type EqualElement_StoreInt32DataViewElement_ptr_Eq =
    EqualElement<*mut StoreInt32DataViewElement, HashEq_Eq<*mut NodeBase>, *mut StoreInt32DataViewElement>;

#[cfg(feature = "v8")]
pub type EqualElement_dc20 = EqualElement<
    *mut StoreIntConstantTypedArrayElement,
    HashEq_Eq<*mut NodeBase>,
    *mut StoreIntConstantTypedArrayElement,
>;

#[cfg(feature = "v8")]
pub type EqualElement_StoreIntTypedArrayElement_ptr_Eq =
    EqualElement<*mut StoreIntTypedArrayElement, HashEq_Eq<*mut NodeBase>, *mut StoreIntTypedArrayElement>;

#[cfg(feature = "v8")]
pub type EqualElement_StoreMap_ptr_Eq = EqualElement<*mut StoreMap, HashEq_Eq<*mut NodeBase>, *mut StoreMap>;

#[cfg(feature = "v8")]
pub type EqualElement_StoreSmiContextCell_ptr_Eq =
    EqualElement<*mut StoreSmiContextCell, HashEq_Eq<*mut NodeBase>, *mut StoreSmiContextCell>;

#[cfg(feature = "v8")]
pub type EqualElement_4dfc =
    EqualElement<*mut StoreTaggedFieldNoWriteBarrier, HashEq_Eq<*mut NodeBase>, *mut StoreTaggedFieldNoWriteBarrier>;

#[cfg(feature = "v8")]
pub type EqualElement_3645 = EqualElement<
    *mut StoreTaggedFieldWithWriteBarrier,
    HashEq_Eq<*mut NodeBase>,
    *mut StoreTaggedFieldWithWriteBarrier,
>;

#[cfg(feature = "v8")]
pub type EqualElement_a345 = EqualElement<
    *mut StoreTrustedPointerFieldWithWriteBarrier,
    HashEq_Eq<*mut NodeBase>,
    *mut StoreTrustedPointerFieldWithWriteBarrier,
>;

#[cfg(feature = "v8")]
pub type EqualElement_StringAt_ptr_Eq = EqualElement<*mut StringAt, HashEq_Eq<*mut NodeBase>, *mut StringAt>;

#[cfg(feature = "v8")]
pub type EqualElement_StringConcat_ptr_Eq =
    EqualElement<*mut StringConcat, HashEq_Eq<*mut NodeBase>, *mut StringConcat>;

#[cfg(feature = "v8")]
pub type EqualElement_StringEqual_ptr_Eq = EqualElement<*mut StringEqual, HashEq_Eq<*mut NodeBase>, *mut StringEqual>;

#[cfg(feature = "v8")]
pub type EqualElement_StringIndexOf_ptr_Eq =
    EqualElement<*mut StringIndexOf, HashEq_Eq<*mut NodeBase>, *mut StringIndexOf>;

#[cfg(feature = "v8")]
pub type EqualElement_StringLength_ptr_Eq =
    EqualElement<*mut StringLength, HashEq_Eq<*mut NodeBase>, *mut StringLength>;

#[cfg(feature = "v8")]
pub type EqualElement_StringLocaleCompareIntl_ptr_Eq =
    EqualElement<*mut StringLocaleCompareIntl, HashEq_Eq<*mut NodeBase>, *mut StringLocaleCompareIntl>;

#[cfg(feature = "v8")]
pub type EqualElement_StringSlice_ptr_Eq = EqualElement<*mut StringSlice, HashEq_Eq<*mut NodeBase>, *mut StringSlice>;

#[cfg(feature = "v8")]
pub type EqualElement_StringSubstring_ptr_Eq =
    EqualElement<*mut StringSubstring, HashEq_Eq<*mut NodeBase>, *mut StringSubstring>;

#[cfg(feature = "v8")]
pub type EqualElement_Switch_ptr_Eq = EqualElement<*mut Switch, HashEq_Eq<*mut NodeBase>, *mut Switch>;

#[cfg(feature = "v8")]
pub type EqualElement_TaggedCountLeadingZeros_ptr_Eq =
    EqualElement<*mut TaggedCountLeadingZeros, HashEq_Eq<*mut NodeBase>, *mut TaggedCountLeadingZeros>;

#[cfg(feature = "v8")]
pub type EqualElement_TaggedEqual_ptr_Eq = EqualElement<*mut TaggedEqual, HashEq_Eq<*mut NodeBase>, *mut TaggedEqual>;

#[cfg(feature = "v8")]
pub type EqualElement_TaggedIndexConstant_ptr_Eq =
    EqualElement<*mut TaggedIndexConstant, HashEq_Eq<*mut NodeBase>, *mut TaggedIndexConstant>;

#[cfg(feature = "v8")]
pub type EqualElement_TaggedNotEqual_ptr_Eq =
    EqualElement<*mut TaggedNotEqual, HashEq_Eq<*mut NodeBase>, *mut TaggedNotEqual>;

#[cfg(feature = "v8")]
pub type EqualElement_TestInstanceOf_ptr_Eq =
    EqualElement<*mut TestInstanceOf, HashEq_Eq<*mut NodeBase>, *mut TestInstanceOf>;

#[cfg(feature = "v8")]
pub type EqualElement_TestTypeOf_ptr_Eq = EqualElement<*mut TestTypeOf, HashEq_Eq<*mut NodeBase>, *mut TestTypeOf>;

#[cfg(feature = "v8")]
pub type EqualElement_TestUndetectable_ptr_Eq =
    EqualElement<*mut TestUndetectable, HashEq_Eq<*mut NodeBase>, *mut TestUndetectable>;

#[cfg(feature = "v8")]
pub type EqualElement_Throw_ptr_Eq = EqualElement<*mut Throw, HashEq_Eq<*mut NodeBase>, *mut Throw>;

#[cfg(feature = "v8")]
pub type EqualElement_ThrowIfNotCallable_ptr_Eq =
    EqualElement<*mut ThrowIfNotCallable, HashEq_Eq<*mut NodeBase>, *mut ThrowIfNotCallable>;

#[cfg(feature = "v8")]
pub type EqualElement_407e =
    EqualElement<*mut ThrowIfNotSuperConstructor, HashEq_Eq<*mut NodeBase>, *mut ThrowIfNotSuperConstructor>;

#[cfg(feature = "v8")]
pub type EqualElement_bb39 =
    EqualElement<*mut ThrowReferenceErrorIfTdzHole, HashEq_Eq<*mut NodeBase>, *mut ThrowReferenceErrorIfTdzHole>;

#[cfg(feature = "v8")]
pub type EqualElement_976c = EqualElement<
    *mut ThrowSuperAlreadyCalledIfNotTdzHole,
    HashEq_Eq<*mut NodeBase>,
    *mut ThrowSuperAlreadyCalledIfNotTdzHole,
>;

#[cfg(feature = "v8")]
pub type EqualElement_77b5 =
    EqualElement<*mut ThrowSuperNotCalledIfTdzHole, HashEq_Eq<*mut NodeBase>, *mut ThrowSuperNotCalledIfTdzHole>;

#[cfg(feature = "v8")]
pub type EqualElement_ToBoolean_ptr_Eq = EqualElement<*mut ToBoolean, HashEq_Eq<*mut NodeBase>, *mut ToBoolean>;

#[cfg(feature = "v8")]
pub type EqualElement_ToBooleanLogicalNot_ptr_Eq =
    EqualElement<*mut ToBooleanLogicalNot, HashEq_Eq<*mut NodeBase>, *mut ToBooleanLogicalNot>;

#[cfg(feature = "v8")]
pub type EqualElement_ToName_ptr_Eq = EqualElement<*mut ToName, HashEq_Eq<*mut NodeBase>, *mut ToName>;

#[cfg(feature = "v8")]
pub type EqualElement_ToNumberOrNumeric_ptr_Eq =
    EqualElement<*mut ToNumberOrNumeric, HashEq_Eq<*mut NodeBase>, *mut ToNumberOrNumeric>;

#[cfg(feature = "v8")]
pub type EqualElement_ToObject_ptr_Eq = EqualElement<*mut ToObject, HashEq_Eq<*mut NodeBase>, *mut ToObject>;

#[cfg(feature = "v8")]
pub type EqualElement_ToString_ptr_Eq = EqualElement<*mut ToString, HashEq_Eq<*mut NodeBase>, *mut ToString>;

#[cfg(feature = "v8")]
pub type EqualElement_4786 =
    EqualElement<*mut TransitionAndStoreArrayElement, HashEq_Eq<*mut NodeBase>, *mut TransitionAndStoreArrayElement>;

#[cfg(feature = "v8")]
pub type EqualElement_TransitionElementsKind_ptr_Eq =
    EqualElement<*mut TransitionElementsKind, HashEq_Eq<*mut NodeBase>, *mut TransitionElementsKind>;

#[cfg(feature = "v8")]
pub type EqualElement_baf7 = EqualElement<
    *mut TransitionElementsKindOrCheckMap,
    HashEq_Eq<*mut NodeBase>,
    *mut TransitionElementsKindOrCheckMap,
>;

#[cfg(feature = "v8")]
pub type EqualElement_Trap_ptr_Eq = EqualElement<*mut Trap, HashEq_Eq<*mut NodeBase>, *mut Trap>;

#[cfg(feature = "v8")]
pub type EqualElement_cbc5 = EqualElement<
    *mut TruncateCheckedNumberAsSafeIntToInt32,
    HashEq_Eq<*mut NodeBase>,
    *mut TruncateCheckedNumberAsSafeIntToInt32,
>;

#[cfg(feature = "v8")]
pub type EqualElement_8829 = EqualElement<
    *mut TruncateCheckedNumberOrOddballToInt32,
    HashEq_Eq<*mut NodeBase>,
    *mut TruncateCheckedNumberOrOddballToInt32,
>;

#[cfg(feature = "v8")]
pub type EqualElement_e5e1 =
    EqualElement<*mut TruncateFloat64AsSafeIntToInt32, HashEq_Eq<*mut NodeBase>, *mut TruncateFloat64AsSafeIntToInt32>;

#[cfg(feature = "v8")]
pub type EqualElement_TruncateFloat64ToInt32_ptr_Eq =
    EqualElement<*mut TruncateFloat64ToInt32, HashEq_Eq<*mut NodeBase>, *mut TruncateFloat64ToInt32>;

#[cfg(feature = "v8")]
pub type EqualElement_c711 = EqualElement<
    *mut TruncateHoleyFloat64AsSafeIntToInt32,
    HashEq_Eq<*mut NodeBase>,
    *mut TruncateHoleyFloat64AsSafeIntToInt32,
>;

#[cfg(feature = "v8")]
pub type EqualElement_99f6 =
    EqualElement<*mut TruncateHoleyFloat64ToInt32, HashEq_Eq<*mut NodeBase>, *mut TruncateHoleyFloat64ToInt32>;

#[cfg(feature = "v8")]
pub type EqualElement_TruncateUint32ToInt32_ptr_Eq =
    EqualElement<*mut TruncateUint32ToInt32, HashEq_Eq<*mut NodeBase>, *mut TruncateUint32ToInt32>;

#[cfg(feature = "v8")]
pub type EqualElement_ad71 = EqualElement<
    *mut TruncateUnsafeNumberAsSafeIntToInt32,
    HashEq_Eq<*mut NodeBase>,
    *mut TruncateUnsafeNumberAsSafeIntToInt32,
>;

#[cfg(feature = "v8")]
pub type EqualElement_c4bc = EqualElement<
    *mut TruncateUnsafeNumberOrOddballToInt32,
    HashEq_Eq<*mut NodeBase>,
    *mut TruncateUnsafeNumberOrOddballToInt32,
>;

#[cfg(feature = "v8")]
pub type EqualElement_TrustedConstant_ptr_Eq =
    EqualElement<*mut TrustedConstant, HashEq_Eq<*mut NodeBase>, *mut TrustedConstant>;

#[cfg(feature = "v8")]
pub type EqualElement_TurbofanStaticAssert_ptr_Eq =
    EqualElement<*mut TurbofanStaticAssert, HashEq_Eq<*mut NodeBase>, *mut TurbofanStaticAssert>;

#[cfg(feature = "v8")]
pub type EqualElement_Uint32Constant_ptr_Eq =
    EqualElement<*mut Uint32Constant, HashEq_Eq<*mut NodeBase>, *mut Uint32Constant>;

#[cfg(feature = "v8")]
pub type EqualElement_Uint32ToNumber_ptr_Eq =
    EqualElement<*mut Uint32ToNumber, HashEq_Eq<*mut NodeBase>, *mut Uint32ToNumber>;

#[cfg(feature = "v8")]
pub type EqualElement_Uint32ToUint8Clamped_ptr_Eq =
    EqualElement<*mut Uint32ToUint8Clamped, HashEq_Eq<*mut NodeBase>, *mut Uint32ToUint8Clamped>;

#[cfg(feature = "v8")]
pub type EqualElement_bd11 =
    EqualElement<*mut UnsafeFloat64ToHoleyFloat64, HashEq_Eq<*mut NodeBase>, *mut UnsafeFloat64ToHoleyFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_UnsafeFloat64ToInt32_ptr_Eq =
    EqualElement<*mut UnsafeFloat64ToInt32, HashEq_Eq<*mut NodeBase>, *mut UnsafeFloat64ToInt32>;

#[cfg(feature = "v8")]
pub type EqualElement_30f6 =
    EqualElement<*mut UnsafeHoleyFloat64ToFloat64, HashEq_Eq<*mut NodeBase>, *mut UnsafeHoleyFloat64ToFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_UnsafeHoleyFloat64ToInt32_ptr_Eq =
    EqualElement<*mut UnsafeHoleyFloat64ToInt32, HashEq_Eq<*mut NodeBase>, *mut UnsafeHoleyFloat64ToInt32>;

#[cfg(feature = "v8")]
pub type EqualElement_UnsafeInt32ToUint32_ptr_Eq =
    EqualElement<*mut UnsafeInt32ToUint32, HashEq_Eq<*mut NodeBase>, *mut UnsafeInt32ToUint32>;

#[cfg(feature = "v8")]
pub type EqualElement_7d3b =
    EqualElement<*mut UnsafeNumberOrOddballToFloat64, HashEq_Eq<*mut NodeBase>, *mut UnsafeNumberOrOddballToFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_f956 = EqualElement<
    *mut UnsafeNumberOrOddballToHoleyFloat64,
    HashEq_Eq<*mut NodeBase>,
    *mut UnsafeNumberOrOddballToHoleyFloat64,
>;

#[cfg(feature = "v8")]
pub type EqualElement_UnsafeNumberToFloat64_ptr_Eq =
    EqualElement<*mut UnsafeNumberToFloat64, HashEq_Eq<*mut NodeBase>, *mut UnsafeNumberToFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_UnsafeSmiTagFloat64_ptr_Eq =
    EqualElement<*mut UnsafeSmiTagFloat64, HashEq_Eq<*mut NodeBase>, *mut UnsafeSmiTagFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_UnsafeSmiTagHoleyFloat64_ptr_Eq =
    EqualElement<*mut UnsafeSmiTagHoleyFloat64, HashEq_Eq<*mut NodeBase>, *mut UnsafeSmiTagHoleyFloat64>;

#[cfg(feature = "v8")]
pub type EqualElement_UnsafeSmiTagInt32_ptr_Eq =
    EqualElement<*mut UnsafeSmiTagInt32, HashEq_Eq<*mut NodeBase>, *mut UnsafeSmiTagInt32>;

#[cfg(feature = "v8")]
pub type EqualElement_UnsafeSmiTagIntPtr_ptr_Eq =
    EqualElement<*mut UnsafeSmiTagIntPtr, HashEq_Eq<*mut NodeBase>, *mut UnsafeSmiTagIntPtr>;

#[cfg(feature = "v8")]
pub type EqualElement_UnsafeSmiTagUint32_ptr_Eq =
    EqualElement<*mut UnsafeSmiTagUint32, HashEq_Eq<*mut NodeBase>, *mut UnsafeSmiTagUint32>;

#[cfg(feature = "v8")]
pub type EqualElement_UnsafeSmiUntag_ptr_Eq =
    EqualElement<*mut UnsafeSmiUntag, HashEq_Eq<*mut NodeBase>, *mut UnsafeSmiUntag>;

#[cfg(feature = "v8")]
pub type EqualElement_UnwrapStringWrapper_ptr_Eq =
    EqualElement<*mut UnwrapStringWrapper, HashEq_Eq<*mut NodeBase>, *mut UnwrapStringWrapper>;

#[cfg(feature = "v8")]
pub type EqualElement_UpdateJSArrayLength_ptr_Eq =
    EqualElement<*mut UpdateJSArrayLength, HashEq_Eq<*mut NodeBase>, *mut UpdateJSArrayLength>;

#[cfg(feature = "v8")]
pub type EqualElement_ValueNode_ptr_Eq = EqualElement<*mut ValueNode, HashEq_Eq<*mut ValueNode>, *mut ValueNode>;

#[cfg(feature = "v8")]
pub type container_internal_EqualElement_VirtualObject_ptr_Eq_28b24 =
    EqualElement<*mut VirtualObject, HashEq_Eq<*mut NodeBase>, *mut VirtualObject>;

#[cfg(feature = "v8")]
pub type container_internal_EqualElement_VirtualObject_ptr_Eq_9908f =
    EqualElement<*mut VirtualObject, HashEq_Eq<*mut VirtualObject>, *mut VirtualObject>;

#[cfg(feature = "v8")]
pub type EqualElement_WeakMapPrototypeGet_ptr_Eq =
    EqualElement<*mut WeakMapPrototypeGet, HashEq_Eq<*mut NodeBase>, *mut WeakMapPrototypeGet>;

#[cfg(feature = "torque_base")]
pub type EqualElement_Item_equal_to_Item = EqualElement<Item, __Cr_equal_to_7c429<Item>, *const Item>;

#[cfg(feature = "v8")]
impl<T: Copy> EqualElement<*const T, HashEq_Eq<*const T>, *const T> {
    #[inline]
    pub unsafe fn container_internal_call_T_T_const_616_1ea1b(
        this: *const Self,
        lhs: *const T,
        p2: *mut *const T,
    ) -> bool {
        HashEq_Eq::<*const T> { _empty: 0, _of: std::marker::PhantomData }
            .container_internal_call_T_T_const_199_cdd95(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn container_internal_call_T_T_T_const_616_839df<U: Copy>(
        this: *const Self,
        lhs: *const T,
        p2: *const *const T,
        p3: *mut U,
    ) -> bool {
        HashEq_Eq::<*const T> { _empty: 0, _of: std::marker::PhantomData }
            .container_internal_call_T_T_const_199_cdd95(lhs, (*this).rhs)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> EqualElement<*mut T, HashEq_Eq<*mut U>, *mut T> {
    #[inline]
    pub unsafe fn container_internal_call_T_T_T_const_616_1f023<V: Copy>(
        this: *const Self,
        lhs: *mut U,
        p2: *const *mut U,
        p3: *mut V,
    ) -> bool {
        HashEq_Eq::<*mut U> { _empty: 0, _of: std::marker::PhantomData }
            .container_internal_call_T_T_const_199_fb351::<T>(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn container_internal_call_T_T_const_616_0f04d(this: *const Self, lhs: *mut U, p2: *mut *mut U) -> bool {
        HashEq_Eq::<*mut U> { _empty: 0, _of: std::marker::PhantomData }
            .container_internal_call_T_T_const_199_fb351::<T>(lhs, (*this).rhs)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> EqualElement<*mut T, HashEq_Eq<*const T>, *mut T> {
    #[inline]
    pub unsafe fn container_internal_call_T_T_const_616_927cf(
        this: *const Self,
        lhs: *const T,
        p2: *mut *const T,
    ) -> bool {
        HashEq_Eq::<*const T> { _empty: 0, _of: std::marker::PhantomData }
            .container_internal_call_T_T_const_199_093ef(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn container_internal_call_T_T_T_const_616_26ff9<U: Copy>(
        this: *const Self,
        lhs: *const T,
        p2: *const *const T,
        p3: *mut U,
    ) -> bool {
        HashEq_Eq::<*const T> { _empty: 0, _of: std::marker::PhantomData }
            .container_internal_call_T_T_const_199_093ef(lhs, (*this).rhs)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    EqualElement<
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __Cr_equal_to_7c429<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn container_internal_call_T_T_const_616_16485(
        this: *const Self,
        lhs: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        p2: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> bool {
        __Cr_equal_to_7c429::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>> {
            _empty: 0,
            _of: std::marker::PhantomData,
        }
        .__Cr_call_T_T_const_87c01(lhs, (*this).rhs)
    }
}

impl EqualElement_i32_equal_to_i32 {
    #[inline]
    pub unsafe fn call_i32_ref<T: Copy>(this: *const Self, lhs: i32, p2: *const i32, p3: *mut T) -> bool {
        __Cr_equal_to_7c429::<i32> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d51b9(lhs, (*this).rhs)
    }
}

#[cfg(feature = "v8")]
impl EqualElement_mutrtcvoid_Eq {
    #[inline]
    pub unsafe fn call_Isolate_ptr_ref<T: Copy>(
        this: *const Self,
        lhs: *mut Isolate,
        p2: *const *mut Isolate,
        p3: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> bool {
        HashEq_Eq::<*mut Isolate> { _empty: 0, _of: std::marker::PhantomData }
            .call_Isolate_ptr_mutrtcvoid(lhs, &raw const (*this).rhs)
    }
}

#[cfg(feature = "v8")]
impl EqualElement_string_view_StringEq {
    #[inline]
    pub unsafe fn call_string_ref<T: Copy>(self, lhs: *const string, p2: *const string, p3: *mut T) -> bool {
        StringEq { _empty: 0 }.call(string::to_string_view(lhs), self.rhs)
    }
}

impl EqualElement_u32_equal_to_u32 {
    #[inline]
    pub unsafe fn call_u32_ref<T: Copy>(this: *const Self, lhs: u32, p2: *const u32, p3: *mut T) -> bool {
        __Cr_equal_to_7c429::<u32> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_93df7(lhs, (*this).rhs)
    }
}

impl EqualElement_usize_equal_to_usize {
    #[inline]
    pub unsafe fn call_usize_ref<T: Copy>(this: *const Self, lhs: usize, p2: *const usize, p3: *mut T) -> bool {
        __Cr_equal_to_7c429::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize_ref(lhs, (*this).rhs)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    EqualElement<
        internal_Tagged_c3d49<T, Tagged_HeapObject>,
        Object_KeyEqualSafe,
        internal_Tagged_c3d49<T, Tagged_HeapObject>,
    >
{
    #[inline]
    pub unsafe fn call_Tagged_ea67_ref(
        self,
        lhs: internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>,
        p2: *mut internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>,
    ) -> bool {
        Object_KeyEqualSafe { _empty: 0 }.call(
            Tagged_Object::new_TaggedImpl_1_usize(lhs.base.base),
            Tagged_Object::new_TaggedImpl_1_usize(self.rhs.base.base),
        )
    }
}

#[cfg(feature = "v8")]
impl EqualElement_OpIndex_equal_to_OpIndex {
    #[inline]
    pub unsafe fn call_OpIndex_ref<T: Copy>(this: *const Self, lhs: OpIndex, p2: *const OpIndex, p3: *mut T) -> bool {
        __Cr_equal_to_7c429::<OpIndex> { _empty: 0, _of: std::marker::PhantomData }.call_OpIndex_ref(lhs, (*this).rhs)
    }
}
