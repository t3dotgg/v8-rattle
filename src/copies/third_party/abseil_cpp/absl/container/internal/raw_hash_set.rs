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
// An open-addressing
// [https://en.wikipedia.org/wiki/Open_addressing]
// hashtable with quadratic probing.
//
// This is a low level hashtable on top of which different interfaces can be
// implemented, like flat_hash_set, node_hash_set, string_hash_set, etc.
//
// The table interface is similar to that of std::unordered_set. Notable
// differences are that most member functions support heterogeneous keys when
// BOTH the hash and eq functions are marked as transparent. They do so by
// providing a typedef called `is_transparent`.
//
// When heterogeneous lookup is enabled, functions that take key_type act as if
// they have an overload set like:
//
//   iterator find(const key_type& key);
//   template <class K>
//   iterator find(const K& key);
//
//   size_type erase(const key_type& key);
//   template <class K>
//   size_type erase(const K& key);
//
//   std::pair<iterator, iterator> equal_range(const key_type& key);
//   template <class K>
//   std::pair<iterator, iterator> equal_range(const K& key);
//
// When heterogeneous lookup is disabled, only the explicit `key_type` overloads
// exist.
//
// In addition the pointer to element and iterator stability guarantees are
// weaker: all iterators and pointers are invalidated after a new element is
// inserted.
//
// IMPLEMENTATION DETAILS
//
// # Table Layout
//
// A raw_hash_set's backing array consists of control bytes followed by slots
// that may or may not contain objects.
//
// The layout of the backing array, for `capacity` slots, is thus, as a
// pseudo-struct:
//
//   struct BackingArray {
//     // Sampling handler. This field isn't present when the sampling is
//     // disabled or this allocation hasn't been selected for sampling.
//     HashtablezInfoHandle infoz_;  // optional
//     // Additional number that can be added to growth_left_lower_bound.
//     // Only stored for tables with large capacities.
//     uint64_t growth_left_overflow;  // optional
//     // Control bytes for the "real" slots.
//     ctrl_t ctrl[capacity];
//     // Always `ctrl_t::kSentinel`. This is used by iterators to find when to
//     // stop and serves no other purpose.
//     ctrl_t sentinel;
//     // A copy of the first `kWidth - 1` elements of `ctrl`. This is used so
//     // that if a probe sequence picks a value near the end of `ctrl`,
//     // `Group` will have valid control bytes to look at.
//     ctrl_t clones[kWidth - 1];
//     // The actual slot data.
//     slot_type slots[capacity];
//   };
//
// The length of this array is computed by `RawHashSetLayout::alloc_size` below.
//
// Control bytes (`ctrl_t`) are bytes (collected into groups of a
// platform-specific size) that define the state of the corresponding slot in
// the slot array. Group manipulation is tightly optimized to be as efficient
// as possible: SSE and friends on x86, clever bit operations on other arches.
//
//      Group 1         Group 2        Group 3
// +---------------+---------------+---------------+
// | | | | | | | | | | | | | | | | | | | | | | | | |
// +---------------+---------------+---------------+
//
// Each control byte is either a special value for empty slots, deleted slots
// (sometimes called *tombstones*), and a special end-of-table marker used by
// iterators, or, if occupied, seven bits (H2) from the hash of the value in the
// corresponding slot.
//
// Storing control bytes in a separate array also has beneficial cache effects,
// since more logical slots will fit into a cache line.
//
// # Small Object Optimization (SOO)
//
// When the size/alignment of the value_type and the capacity of the table are
// small, we enable small object optimization and store the values inline in
// the raw_hash_set object. This optimization allows us to avoid
// allocation/deallocation as well as cache/dTLB misses.
//
// # Hashing
//
// We compute two separate hashes, `H1` and `H2`, from the hash of an object.
// `H1(hash(x))` is an index into `slots`, and essentially the starting point
// for the probe sequence. `H2(hash(x))` is a 7-bit value used to filter out
// objects that cannot possibly be the one we are looking for.
//
// # Table operations.
//
// The key operations are `insert`, `find`, and `erase`.
//
// Since `insert` and `erase` are implemented in terms of `find`, we describe
// `find` first. To `find` a value `x`, we compute `hash(x)`. From
// `H1(hash(x))` and the capacity, we construct a `probe_seq` that visits every
// group of slots in some interesting order.
//
// We now walk through these indices. At each index, we select the entire group
// starting with that index and extract potential candidates: occupied slots
// with a control byte equal to `H2(hash(x))`. If we find an empty slot in the
// group, we stop and return an error. Each candidate slot `y` is compared with
// `x`; if `x == y`, we are done and return `&y`; otherwise we continue to the
// next probe index. Tombstones effectively behave like full slots that never
// match the value we're looking for.
//
// The `H2` bits ensure when we compare a slot to an object with `==`, we are
// likely to have actually found the object.  That is, the chance is low that
// `==` is called and returns `false`.  Thus, when we search for an object, we
// are unlikely to call `==` many times.  This likelyhood can be analyzed as
// follows (assuming that H2 is a random enough hash function).
//
// Let's assume that there are `k` "wrong" objects that must be examined in a
// probe sequence.  For example, when doing a `find` on an object that is in the
// table, `k` is the number of objects between the start of the probe sequence
// and the final found object (not including the final found object).  The
// expected number of objects with an H2 match is then `k/128`.  Measurements
// and analysis indicate that even at high load factors, `k` is less than 32,
// meaning that the number of "false positive" comparisons we must perform is
// less than 1/8 per `find`.
//
// From third_party/abseil-cpp/absl/container/internal/raw_hash_set.h

use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::lib::absl::functional::function_ref::FunctionRef_14;
use crate::lib::functional::equal_to;
use crate::lib::memory::{
    AllocatorBasePagePtrPairIsize, AllocatorMutablePageTypedSlots, AllocatorU32PairRegallocLoopInfo,
    UniquePtrTypedSlots, allocator, allocator_traits,
};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{tuple, tuple_5};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{
    PairAstRawStringPtrMapSlotTypePtr, PairBasePagePtrMapSlotTypePtr, PairBasicBlockPtrMapSlotTypePtr, PairBlockIndex,
    PairBlockPtrMapSlotTypePtr, PairHeapObjectTaggedConstHeapObject, PairI32ConstGapMoveTargets,
    PairI32ConstGapMoveTargets_2, PairInstruction, PairJSObjectUnionTaggedPtr, PairLoadTaggedField, PairMemoryAddress,
    PairMutablePagePtrMapSlotTypePtr, PairNodeBasePtrMapSlotTypePtr, PairNone, PairObjectField,
    PairOpIndexMapSlotTypePtr_2, PairPhiPtr, PairRawHashSetIterator_9, PairStringBasicStringConstHeapEntry,
    PairStringTaggedPtr, PairU32ConstSnapshotTableSnapshot, PairUsizeConstHeapNumber, PairValueNodePtrMapSlotTypePtr_3,
    PairWasmCodePointer, pair, piecewise_construct_t,
};
use crate::lib::vector::{VectorPooledPage, VectorPooledVirtualMemory};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{BaseData, MemoryAddress};
use crate::src::compiler::turboshaft::operations::AllocateOp;
use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTableKeyKeyDataOpIndex, SnapshotTableKeyObjectField};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducerDeduplicator;
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
use crate::src::copies::base::small_vector::INLINE_SIZE_1;
use crate::src::copies::lib::iterator;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    AlignedType4, type_erased_apply_to_slot_fn_allocate_op, type_erased_apply_to_slot_fn_ast_raw_string,
    type_erased_apply_to_slot_fn_base_page, type_erased_apply_to_slot_fn_basic_block,
    type_erased_apply_to_slot_fn_basic_block_2, type_erased_apply_to_slot_fn_block,
    type_erased_apply_to_slot_fn_block_index, type_erased_apply_to_slot_fn_deopt_frame,
    type_erased_apply_to_slot_fn_heap_object, type_erased_apply_to_slot_fn_heap_object_header,
    type_erased_apply_to_slot_fn_heap_object_header_2, type_erased_apply_to_slot_fn_i32,
    type_erased_apply_to_slot_fn_inlined_allocation, type_erased_apply_to_slot_fn_instruction,
    type_erased_apply_to_slot_fn_isolate, type_erased_apply_to_slot_fn_js_object,
    type_erased_apply_to_slot_fn_load_tagged_field, type_erased_apply_to_slot_fn_memory_address,
    type_erased_apply_to_slot_fn_mutable_page, type_erased_apply_to_slot_fn_node_base,
    type_erased_apply_to_slot_fn_node_base_2, type_erased_apply_to_slot_fn_none,
    type_erased_apply_to_slot_fn_normal_page, type_erased_apply_to_slot_fn_object_field,
    type_erased_apply_to_slot_fn_op_index, type_erased_apply_to_slot_fn_op_index_pair,
    type_erased_apply_to_slot_fn_pack_node, type_erased_apply_to_slot_fn_phi, type_erased_apply_to_slot_fn_string,
    type_erased_apply_to_slot_fn_string_tagged, type_erased_apply_to_slot_fn_string_v,
    type_erased_apply_to_slot_fn_u32, type_erased_apply_to_slot_fn_usize, type_erased_apply_to_slot_fn_value_node,
    type_erased_apply_to_slot_fn_virtual_object, type_erased_apply_to_slot_fn_wasm_code_pointer,
};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::cppgc_internal::heap_base::FilterSampledObjectsClosure;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_js::cpp_snapshot::WrapperInfo;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::GapMoveTargetsRegister;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabellerNodeInfo;
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertInt32, AssertPeeled,
    AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType, BigIntBinaryOperation, BigIntCompare, BigIntNegate,
    BranchIfFloat64Compare, BranchIfFloat64IsHole, BranchIfFloat64IsUndefinedOrHole, BranchIfFloat64ToBooleanTrue,
    BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32BitwiseAndNonZero, BranchIfInt32Compare,
    BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue, BranchIfJSReceiver, BranchIfReferenceEqual,
    BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue, BranchIfTypedArrayBounds, BranchIfUint32Compare,
    BranchIfUndefinedOrNull, BranchIfUndetectable, BuiltinStringFromCharCode,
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
use crate::src::maglev::maglev_regalloc::RegallocLoopInfo;
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::objects::KeyEqualSafe;
use crate::src::objects::string::{ExternalString, String};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedUnion};
use crate::src::objects::union::UnionCppHeapExternalObject;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::wasm::turboshaft_graph_interface::BlockPhis;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::ZoneVectorPhi;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapPolicyBase, FlatHashMapPolicyGapMoveTargets, FlatHashMapPolicyGapMoveTargets_2,
    FlatHashMapPolicyHeapEntry, FlatHashMapPolicyHeapNumber, FlatHashMapPolicyHeapObject, FlatHashMapPolicyRegister,
    FlatHashMapPolicySnapshotTableSnapshotU32, FlatHashMapPolicyVariable,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    CommonPolicyTraitsBlockIndex, CommonPolicyTraitsIsizeBasePage, CommonPolicyTraitsJSObject, CommonPolicyTraitsNone,
    CommonPolicyTraitsOpIndex, CommonPolicyTraitsPooledPage, CommonPolicyTraitsPooledVirtualMemory,
    CommonPolicyTraitsRegallocLoopInfo, CommonPolicyTraitsTypedSlots, common_policy_traits,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    AlignedType, HashElementI32Hash, HashElementMemoryAddress, HashElementMutablePage, HashElementObjectHasher,
    HashElementU32, HashKeyAbort, HashKeyAllocateElementsArray, HashKeyAllocationBlock, HashKeyArgumentsElements,
    HashKeyArgumentsLength, HashKeyAssertInt32, HashKeyAssertPeeled, HashKeyAssertRangeFloat64,
    HashKeyAssertRangeInt32, HashKeyAssumeMap, HashKeyAssumeType, HashKeyAstRawString, HashKeyBasePage,
    HashKeyBasicBlock, HashKeyBasicBlock_2, HashKeyBigIntBinaryOperation, HashKeyBigIntCompare, HashKeyBigIntNegate,
    HashKeyBlock, HashKeyBlockIndex, HashKeyBranchIfFloat64Compare, HashKeyBranchIfFloat64IsHole,
    HashKeyBranchIfFloat64IsUndefinedOrHole, HashKeyBranchIfFloat64ToBooleanTrue,
    HashKeyBranchIfHoleyFloat64ToBooleanTrue, HashKeyBranchIfInt32BitwiseAndNonZero, HashKeyBranchIfInt32Compare,
    HashKeyBranchIfInt32ToBooleanTrue, HashKeyBranchIfIntPtrToBooleanTrue, HashKeyBranchIfJSReceiver,
    HashKeyBranchIfReferenceEqual, HashKeyBranchIfRootConstant, HashKeyBranchIfSmi, HashKeyBranchIfToBooleanTrue,
    HashKeyBranchIfTypedArrayBounds, HashKeyBranchIfUint32Compare, HashKeyBranchIfUndefinedOrNull,
    HashKeyBranchIfUndetectable, HashKeyBuiltinStringFromCharCode, HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt,
    HashKeyCall, HashKeyCallBuiltin, HashKeyCallForwardVarargs, HashKeyCallKnownApiFunction, HashKeyCallKnownBuiltin,
    HashKeyCallKnownJSFunction, HashKeyCallRuntime, HashKeyCallSelf, HashKeyCallWithArrayLike, HashKeyCallWithSpread,
    HashKeyChangeFloat64ToHoleyFloat64, HashKeyChangeInt32ToFloat64, HashKeyChangeInt32ToHoleyFloat64,
    HashKeyChangeIntPtrToFloat64, HashKeyChangeUint32ToFloat64, HashKeyChangeUint32ToHoleyFloat64,
    HashKeyCheckCacheIndicesNotCleared, HashKeyCheckConstructResult, HashKeyCheckDerivedConstructResult,
    HashKeyCheckDetectableCallable, HashKeyCheckDynamicValue, HashKeyCheckFloat64IsSmi, HashKeyCheckFloat64SameValue,
    HashKeyCheckHeapObject, HashKeyCheckHoleyFloat64IsSmi, HashKeyCheckHoleyFloat64NotHoleOrUndefined,
    HashKeyCheckHomomorphicMap, HashKeyCheckInstanceType, HashKeyCheckInt32Condition, HashKeyCheckInt32IsSmi,
    HashKeyCheckIntPtrIsSmi, HashKeyCheckJSDataViewBounds, HashKeyCheckJSReceiverOrNullOrUndefined,
    HashKeyCheckMaglevType, HashKeyCheckMaps, HashKeyCheckMapsWithAlreadyLoadedMap, HashKeyCheckMapsWithMigration,
    HashKeyCheckMapsWithMigrationAndDeopt, HashKeyCheckNotHole, HashKeyCheckNotUndefined, HashKeyCheckNumber,
    HashKeyCheckSmi, HashKeyCheckString, HashKeyCheckStringOrOddball, HashKeyCheckStringOrStringWrapper,
    HashKeyCheckSymbol, HashKeyCheckTypedArrayBounds, HashKeyCheckTypedArrayValid, HashKeyCheckUint32IsSmi,
    HashKeyCheckValue, HashKeyCheckValueEqualsInt32, HashKeyCheckValueEqualsString, HashKeyCheckedFloat64ToInt32,
    HashKeyCheckedFloat64ToSmiSizedInt32, HashKeyCheckedFloat64ToUint32, HashKeyCheckedHoleyFloat64ToFloat64,
    HashKeyCheckedHoleyFloat64ToInt32, HashKeyCheckedHoleyFloat64ToSmiSizedInt32, HashKeyCheckedHoleyFloat64ToUint32,
    HashKeyCheckedInt32ToUint32, HashKeyCheckedIntPtrToInt32, HashKeyCheckedIntPtrToUint32,
    HashKeyCheckedInternalizedString, HashKeyCheckedNumberOrOddballToFloat64,
    HashKeyCheckedNumberOrOddballToHoleyFloat64, HashKeyCheckedNumberOrOddballToUint8Clamped,
    HashKeyCheckedNumberToFloat64, HashKeyCheckedNumberToInt32, HashKeyCheckedObjectToIndex,
    HashKeyCheckedSmiDecrement, HashKeyCheckedSmiIncrement, HashKeyCheckedSmiSizedInt32, HashKeyCheckedSmiTagFloat64,
    HashKeyCheckedSmiTagHoleyFloat64, HashKeyCheckedSmiTagInt32, HashKeyCheckedSmiTagIntPtr,
    HashKeyCheckedSmiTagUint32, HashKeyCheckedSmiUntag, HashKeyCheckedUint32ToInt32, HashKeyCheckpointedJump,
    HashKeyConsStringMap, HashKeyConstantGapMove, HashKeyConstruct, HashKeyConstructForwardVarargs,
    HashKeyConstructWithSpread, HashKeyConvertHoleToUndefined, HashKeyConvertReceiver, HashKeyCppGCManagedBase,
    HashKeyCppHeapExternalObject, HashKeyCreateArrayLiteral, HashKeyCreateClosure, HashKeyCreateFastArrayElements,
    HashKeyCreateFunctionContext, HashKeyCreateObjectLiteral, HashKeyCreateRegExpLiteral,
    HashKeyCreateShallowArrayLiteral, HashKeyCreateShallowObjectLiteral, HashKeyDead, HashKeyDeadValue,
    HashKeyDebugBreak, HashKeyDefineKeyedOwnGeneric, HashKeyDefineNamedOwnGeneric, HashKeyDeleteProperty, HashKeyDeopt,
    HashKeyDeoptFrame, HashKeyEnsureWritableFastElements, HashKeyExtendPropertiesBackingStore, HashKeyExternalString,
    HashKeyFastCreateClosure, HashKeyFloat64Abs, HashKeyFloat64Add, HashKeyFloat64Compare, HashKeyFloat64Constant,
    HashKeyFloat64CountLeadingZeros, HashKeyFloat64Divide, HashKeyFloat64Exponentiate, HashKeyFloat64Ieee754Binary,
    HashKeyFloat64Ieee754Unary, HashKeyFloat64Max, HashKeyFloat64Min, HashKeyFloat64Modulus, HashKeyFloat64Multiply,
    HashKeyFloat64Negate, HashKeyFloat64Round, HashKeyFloat64RoundToFloat32, HashKeyFloat64SameValue,
    HashKeyFloat64SpeculateSafeAdd, HashKeyFloat64Sqrt, HashKeyFloat64Subtract, HashKeyFloat64ToBoolean,
    HashKeyFloat64ToSilencedFloat64, HashKeyFloat64ToString, HashKeyFloat64ToTagged, HashKeyFloat64ToUint8Clamped,
    HashKeyForInNext, HashKeyForInPrepare, HashKeyFulfillPromise, HashKeyFunctionEntryStackCheck, HashKeyGapMove,
    HashKeyGeneratorRestoreRegister, HashKeyGeneratorStore, HashKeyGenericAdd, HashKeyGenericBitwiseAnd,
    HashKeyGenericBitwiseNot, HashKeyGenericBitwiseOr, HashKeyGenericBitwiseXor, HashKeyGenericDecrement,
    HashKeyGenericDivide, HashKeyGenericEqual, HashKeyGenericExponentiate, HashKeyGenericGreaterThan,
    HashKeyGenericGreaterThanOrEqual, HashKeyGenericIncrement, HashKeyGenericLessThan, HashKeyGenericLessThanOrEqual,
    HashKeyGenericModulus, HashKeyGenericMultiply, HashKeyGenericNegate, HashKeyGenericShiftLeft,
    HashKeyGenericShiftRight, HashKeyGenericShiftRightLogical, HashKeyGenericStrictEqual, HashKeyGenericSubtract,
    HashKeyGetContinuationPreservedEmbedderData, HashKeyGetIterator, HashKeyGetKeyedGeneric,
    HashKeyGetSecondReturnedValue, HashKeyGetTemplateObject, HashKeyHandleNoHeapWritesInterrupt,
    HashKeyHasInPrototypeChain, HashKeyHeapConstant, HashKeyHeapObject, HashKeyHeapObjectHeader,
    HashKeyHeapObjectHeader_2, HashKeyHeapObjectHeader_3, HashKeyHoleyFloat64Constant,
    HashKeyHoleyFloat64IsUndefinedOrHole, HashKeyHoleyFloat64ToTagged, HashKeyI32I32, HashKeyIdentity,
    HashKeyInitialValue, HashKeyInstruction, HashKeyInt32AbsWithOverflow, HashKeyInt32Add, HashKeyInt32AddWithOverflow,
    HashKeyInt32BitwiseAnd, HashKeyInt32BitwiseNot, HashKeyInt32BitwiseOr, HashKeyInt32BitwiseXor, HashKeyInt32Compare,
    HashKeyInt32Constant, HashKeyInt32CountLeadingZeros, HashKeyInt32Decrement, HashKeyInt32DecrementWithOverflow,
    HashKeyInt32Divide, HashKeyInt32DivideWithOverflow, HashKeyInt32Increment, HashKeyInt32IncrementWithOverflow,
    HashKeyInt32ModulusWithOverflow, HashKeyInt32Multiply, HashKeyInt32MultiplyOverflownBits,
    HashKeyInt32MultiplyWithOverflow, HashKeyInt32NegateWithOverflow, HashKeyInt32ShiftLeft, HashKeyInt32ShiftRight,
    HashKeyInt32ShiftRightLogical, HashKeyInt32Subtract, HashKeyInt32SubtractWithOverflow, HashKeyInt32ToBoolean,
    HashKeyInt32ToNumber, HashKeyInt32ToString, HashKeyInt32ToUint8Clamped, HashKeyIntPtrConstant,
    HashKeyIntPtrToBoolean, HashKeyIntPtrToNumber, HashKeyIsolate, HashKeyJSObject, HashKeyJump, HashKeyJumpLoop,
    HashKeyLoadContextSlot, HashKeyLoadContextSlotNoCells, HashKeyLoadDataViewByteLength,
    HashKeyLoadDataViewDataPointer, HashKeyLoadDictionaryField, HashKeyLoadDoubleConstantTypedArrayElement,
    HashKeyLoadDoubleDataViewElement, HashKeyLoadDoubleTypedArrayElement, HashKeyLoadEnumCacheLength,
    HashKeyLoadFixedArrayElement, HashKeyLoadFixedDoubleArrayElement, HashKeyLoadFloat64, HashKeyLoadGlobal,
    HashKeyLoadHoleyFixedDoubleArrayElement, HashKeyLoadInt32, HashKeyLoadInt32DataViewElement,
    HashKeyLoadNamedFromSuperGeneric, HashKeyLoadNamedGeneric, HashKeyLoadSignedIntConstantTypedArrayElement,
    HashKeyLoadSignedIntTypedArrayElement, HashKeyLoadTaggedField, HashKeyLoadTaggedFieldByFieldIndex,
    HashKeyLoadTaggedField_2, HashKeyLoadTypedArrayLength, HashKeyLoadUint32DataViewElement,
    HashKeyLoadUnsignedIntConstantTypedArrayElement, HashKeyLoadUnsignedIntTypedArrayElement, HashKeyLogicalNot,
    HashKeyMajorGCForCompilerTesting, HashKeyMapPrototypeGet, HashKeyMapPrototypeGetInt32Key,
    HashKeyMaybeGrowFastElements, HashKeyMemoryAddress, HashKeyMigrateMapIfNeeded, HashKeyMutablePage,
    HashKeyNewConsString, HashKeyNodeBase, HashKeyNone, HashKeyNormalPage, HashKeyNumberToString, HashKeyObjectField,
    HashKeyObjectIsArray, HashKeyOpIndex, HashKeyOpIndexPair, HashKeyPackNode, HashKeyPhi, HashKeyPhi_2,
    HashKeyProcessWasmArgument, HashKeyReduceInterruptBudgetForLoop, HashKeyReduceInterruptBudgetForReturn,
    HashKeyRegisterInput, HashKeyRestLength, HashKeyRetain, HashKeyReturn, HashKeyReturnedValue, HashKeyRootConstant,
    HashKeySetContinuationPreservedEmbedderData, HashKeySetKeyedGeneric, HashKeySetNamedGeneric,
    HashKeySetPendingMessage, HashKeySetPrototypeHas, HashKeySmiConstant, HashKeySmiToString,
    HashKeyStoreContextSlotWithWriteBarrier, HashKeyStoreDoubleConstantTypedArrayElement,
    HashKeyStoreDoubleDataViewElement, HashKeyStoreDoubleTypedArrayElement,
    HashKeyStoreFixedArrayElementNoWriteBarrier, HashKeyStoreFixedArrayElementWithWriteBarrier,
    HashKeyStoreFixedDoubleArrayElement, HashKeyStoreFixedDoubleArrayHole, HashKeyStoreFixedHoleyDoubleArrayElement,
    HashKeyStoreFloat64, HashKeyStoreFloat64ContextCell, HashKeyStoreGlobal, HashKeyStoreInArrayLiteralGeneric,
    HashKeyStoreInt32, HashKeyStoreInt32ContextCell, HashKeyStoreInt32DataViewElement,
    HashKeyStoreIntConstantTypedArrayElement, HashKeyStoreIntTypedArrayElement, HashKeyStoreMap,
    HashKeyStoreSmiContextCell, HashKeyStoreTaggedFieldNoWriteBarrier, HashKeyStoreTaggedFieldWithWriteBarrier,
    HashKeyStoreTrustedPointerFieldWithWriteBarrier, HashKeyStr, HashKeyStringAt, HashKeyStringConcat,
    HashKeyStringEqual, HashKeyStringIndexOf, HashKeyStringLength, HashKeyStringLocaleCompareIntl, HashKeyStringSlice,
    HashKeyStringSubstring, HashKeyStringTagged, HashKeyStringV, HashKeySwitch, HashKeyTaggedCountLeadingZeros,
    HashKeyTaggedEqual, HashKeyTaggedIndexConstant, HashKeyTaggedNotEqual, HashKeyTestInstanceOf, HashKeyTestTypeOf,
    HashKeyTestUndetectable, HashKeyThrow, HashKeyThrowIfNotCallable, HashKeyThrowIfNotSuperConstructor,
    HashKeyThrowReferenceErrorIfTdzHole, HashKeyThrowSuperAlreadyCalledIfNotTdzHole,
    HashKeyThrowSuperNotCalledIfTdzHole, HashKeyToBoolean, HashKeyToBooleanLogicalNot, HashKeyToName,
    HashKeyToNumberOrNumeric, HashKeyToObject, HashKeyToString, HashKeyTransitionAndStoreArrayElement,
    HashKeyTransitionElementsKind, HashKeyTransitionElementsKindOrCheckMap, HashKeyTrap,
    HashKeyTruncateCheckedNumberAsSafeIntToInt32, HashKeyTruncateCheckedNumberOrOddballToInt32,
    HashKeyTruncateFloat64AsSafeIntToInt32, HashKeyTruncateFloat64ToInt32, HashKeyTruncateHoleyFloat64AsSafeIntToInt32,
    HashKeyTruncateHoleyFloat64ToInt32, HashKeyTruncateUint32ToInt32, HashKeyTruncateUnsafeNumberAsSafeIntToInt32,
    HashKeyTruncateUnsafeNumberOrOddballToInt32, HashKeyTrustedConstant, HashKeyTurbofanStaticAssert,
    HashKeyUint32Constant, HashKeyUint32ToNumber, HashKeyUint32ToUint8Clamped, HashKeyUnsafeFloat64ToHoleyFloat64,
    HashKeyUnsafeFloat64ToInt32, HashKeyUnsafeHoleyFloat64ToFloat64, HashKeyUnsafeHoleyFloat64ToInt32,
    HashKeyUnsafeInt32ToUint32, HashKeyUnsafeNumberOrOddballToFloat64, HashKeyUnsafeNumberOrOddballToHoleyFloat64,
    HashKeyUnsafeNumberToFloat64, HashKeyUnsafeSmiTagFloat64, HashKeyUnsafeSmiTagHoleyFloat64,
    HashKeyUnsafeSmiTagInt32, HashKeyUnsafeSmiTagIntPtr, HashKeyUnsafeSmiTagUint32, HashKeyUnsafeSmiUntag,
    HashKeyUnwrapStringWrapper, HashKeyUpdateJSArrayLength, HashKeyValueNode, HashKeyVirtualObject,
    HashKeyVirtualObject_2, HashKeyWasmCodePointer, HashKeyWeakMapPrototypeGet, HashtableTypeInfo, MapSlotTypeBool,
    MapSlotTypeElidedStringPart, MapSlotTypeGapMoveTargets, MapSlotTypeGapMoveTargets_2, MapSlotTypeHeapEntry,
    MapSlotTypeHeapNumber, MapSlotTypeHeapObject, MapSlotTypeMapMaskAndOr, MapSlotTypeMaybeSnapshot,
    MapSlotTypeOpIndexSnapshotTableKeyDoublyThreadedList, MapSlotTypeOpIndexZoneVector, MapSlotTypeRegister,
    MapSlotTypeSnapshotTableSnapshotNodeBase, MapSlotTypeSnapshotTableSnapshotU32, MapSlotTypeStoreObservability,
    MapSlotTypeValueNode, MapSlotTypeValueType, MapSlotTypeVariable, allocate, deallocate, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::{
    HashPolicyTraitsBlockIndex, HashPolicyTraitsOpIndex, HashPolicyTraitsTypedSlots, hash_policy_traits,
};
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::{
    BitMask, GroupSse2Impl, ctrl_t, ctrl_t_, ne_u32,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    AllocPolicy, AllocPolicyP16_4, AllocPolicyP16_8, AllocPolicyP24_8, AllocPolicyP32_24, AllocPolicyP32_8,
    AllocPolicyP40_4, AllocPolicyP40_8, AllocPolicyP48_4, AllocPolicyP48_8, AllocPolicyP8_8, CommonFields,
    CustomAllocPolicy, DtorPolicy, HashtableFreeFunctionsAccess, PROBED_ELEMENT_INDEX_SENTINEL, PolicyFunctions,
    RawHashSetAllocateOpAllocateOp, RawHashSetAllocateOpU32, RawHashSetAstRawString, RawHashSetBasePage,
    RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock, RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock_2,
    RawHashSetBasicBlockPtrPairZoneAllocatorMaybeSnapshot, RawHashSetBasicBlockPtrPairZoneAllocatorPhi,
    RawHashSetBasicBlockPtrZoneAllocator, RawHashSetBlock, RawHashSetBlockIndex, RawHashSetConstIteratorHeapObject,
    RawHashSetConstIteratorI32FlatHashSetPolicy, RawHashSetConstIteratorPhiPtrFlatHashMapPolicyValueNode,
    RawHashSetConstIteratorStringTaggedFlatHashSetPolicy, RawHashSetConstIteratorWasmCodePointer,
    RawHashSetDeoptFramePtrPairZoneAllocator, RawHashSetDeoptFramePtrZoneAllocator,
    RawHashSetEmplaceDecomposableMemoryAddress, RawHashSetEmplaceDecomposableOpIndexFlatHashMapPolicyBlockIndex,
    RawHashSetEmplaceDecomposableValueNodePtrFlatHashSetPolicy, RawHashSetGapMoveTargets,
    RawHashSetHeapEntryHeapObjectHeader, RawHashSetHeapEntryI32, RawHashSetHeapEntryU32, RawHashSetHeapObject,
    RawHashSetI32PairZoneAllocator, RawHashSetInlinedAllocationBasicBlock, RawHashSetInlinedAllocationCandidateStatus,
    RawHashSetInstruction, RawHashSetIteratorHeapObject, RawHashSetIteratorHeapObjectHeaderPtrFlatHashSetPolicy,
    RawHashSetIteratorHeapObjectHeaderPtrFlatHashSetPolicy_2, RawHashSetIteratorI32FlatHashSetPolicy,
    RawHashSetIteratorMemoryAddress, RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex,
    RawHashSetIteratorValueNodePtrFlatHashSetPolicy, RawHashSetJSObject, RawHashSetLoadTaggedField,
    RawHashSetMemoryAddress, RawHashSetMutablePage, RawHashSetNodeBase, RawHashSetNodeInfo, RawHashSetNone,
    RawHashSetObjectField, RawHashSetOpIndexPairPairZoneAllocator, RawHashSetOpIndexPairZoneAllocatorBaseData,
    RawHashSetOpIndexPairZoneAllocatorBlockIndex, RawHashSetOpIndexPairZoneAllocatorBool,
    RawHashSetOpIndexPairZoneAllocatorMapMaskAndOr, RawHashSetOpIndexPairZoneAllocatorOpIndex,
    RawHashSetOpIndexPairZoneAllocatorStringEscapeAnalysisReducerDeduplicator,
    RawHashSetOpIndexPairZoneAllocatorValueType, RawHashSetPhiPtrPairZoneAllocatorPhi,
    RawHashSetPhiPtrPairZoneAllocatorValueNode, RawHashSetPhiPtrZoneAllocator, RawHashSetPooledPage,
    RawHashSetPooledVirtualMemory, RawHashSetRegallocLoopInfo, RawHashSetString, RawHashSetString_2,
    RawHashSetTraceDescriptor, RawHashSetU32, RawHashSetU32PairZoneAllocator, RawHashSetU32ZoneAllocator,
    RawHashSetValueNodePtrPairZoneAllocatorBasicBlock, RawHashSetValueNodePtrPairZoneAllocatorIsize,
    RawHashSetValueNodePtrPairZoneAllocatorValueNode, RawHashSetValueNodePtrZoneAllocator, RawHashSetWrapperInfo, copy,
    destruct, destruct_with_dealloc_and_alloc_no_soo_enabled, erase_meta_only_large, erase_meta_only_small,
    full_soo_tag_t, grow_soo_table_to_next_capacity_and_prepare_insert, h2, iterate_over_full_slots, ne, ne_4,
    next_capacity, non_soo_tag_t, prepare_insert_small_non_soo, raw_hash_set, raw_hash_set_iterator,
    reserve_table_to_fit_new_size, swisstable_generations_enabled, transfer_n_relocatable,
    try_find_new_index_without_probing, unregister_and_dealloc_backing_array,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

pub unsafe fn copy_alloc(lhs: *mut allocator<i8>, rhs: *mut allocator<i8>, p3: integral_constant<bool>) {}

impl CommonFields {
    #[inline]
    pub unsafe fn create_default_no_soo_enabled() -> Self { Self::from_non_soo_tag_t(non_soo_tag_t { _empty: 0 }) }
}

/// Allocates `n` bytes for a backing array.
pub unsafe fn allocate_backing_array_4_i8_allocator(alloc_: *mut rt::c_void, n: usize) -> *mut rt::c_void {
    allocate::<allocator<i8>, allocator<AlignedType4>, i8, AlignedType4>(alloc_ as *mut allocator<i8>, n)
}

pub unsafe fn allocate_backing_array_4_i8_zone_allocator(alloc_: *mut rt::c_void, n: usize) -> *mut rt::c_void {
    allocate::<ZoneAllocator<i8>, ZoneAllocator<AlignedType4>, i8, AlignedType4>(alloc_ as *mut ZoneAllocator<i8>, n)
}

pub unsafe fn allocate_backing_array_8(alloc_: *mut rt::c_void, n: usize) -> *mut rt::c_void {
    allocate::<ZoneAllocator<i8>, ZoneAllocator<AlignedType<8>>, i8, AlignedType<8>>(
        alloc_ as *mut ZoneAllocator<i8>,
        n,
    )
}

pub unsafe fn deallocate_backing_array_4_i8_allocator(
    alloc_: *mut rt::c_void,
    backing_array: *mut rt::c_void,
    n: usize,
) {
    deallocate::<i8, AlignedType4>(alloc_ as *mut allocator<i8>, backing_array, n);
}

pub unsafe fn deallocate_backing_array_4_i8_zone_allocator(
    alloc_: *mut rt::c_void,
    backing_array: *mut rt::c_void,
    n: usize,
) {
}

pub unsafe fn deallocate_backing_array_8(alloc_: *mut rt::c_void, backing_array: *mut rt::c_void, n: usize) {}

impl AllocPolicyP16_4 {
    pub const P: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 16,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 0,
            key_size: 4,
            value_size: 16,
        },
    };
}

pub static P_16_4_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP16_4::P);

impl AllocPolicyP16_8 {
    pub const P: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 16,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 0,
            key_size: 8,
            value_size: 16,
        },
    };
}

pub static P_16_8_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP16_8::P);

impl AllocPolicyP24_8 {
    pub const P: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 24,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 0,
            key_size: 8,
            value_size: 24,
        },
    };
}

pub static P_24_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP24_8::P);

impl AllocPolicyP32_24 {
    pub const P: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 32,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 0,
            key_size: 24,
            value_size: 32,
        },
    };
}

pub static P_32_24_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP32_24::P);

impl AllocPolicyP32_8 {
    pub const P: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 32,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 0,
            key_size: 8,
            value_size: 32,
        },
    };
}

pub static P_32_8_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP32_8::P);

impl AllocPolicyP40_4 {
    pub const P: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 40,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 0,
            key_size: 4,
            value_size: 40,
        },
    };
}

pub static P_40_4_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP40_4::P);

impl AllocPolicyP40_8 {
    pub const P: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 40,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 0,
            key_size: 8,
            value_size: 40,
        },
    };
}

pub static P_40_8_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP40_8::P);

impl AllocPolicyP48_4 {
    pub const P: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 48,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 0,
            key_size: 4,
            value_size: 48,
        },
    };
}

pub static P_48_4_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP48_4::P);

impl AllocPolicyP48_8 {
    pub const P: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 48,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 0,
            key_size: 8,
            value_size: 48,
        },
    };
}

pub static P_48_8_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP48_8::P);

impl AllocPolicyP8_8 {
    pub const P: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 8,
            slot_align_mask: 7,
            soo_enabled: true,
            bits: 0,
            key_size: 8,
            value_size: 8,
        },
    };
}

pub static P_8_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP8_8::P);

pub static S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
    base: AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 16,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 2,
            key_size: 8,
            value_size: 16,
        },
    },
    alloc_offset: 16,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_2: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
    base: AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 8,
            slot_align_mask: 3,
            soo_enabled: true,
            bits: 2,
            key_size: 4,
            value_size: 8,
        },
    },
    alloc_offset: 0,
    alloc_: Some(allocate_backing_array_4_i8_allocator),
    dealloc: Some(deallocate_backing_array_4_i8_allocator),
});

pub static S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_3: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
    base: AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 16,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 2,
            key_size: 4,
            value_size: 16,
        },
    },
    alloc_offset: 16,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_4: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
    base: AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 8,
            slot_align_mask: 3,
            soo_enabled: true,
            bits: 2,
            key_size: 4,
            value_size: 8,
        },
    },
    alloc_offset: 16,
    alloc_: Some(allocate_backing_array_4_i8_zone_allocator),
    dealloc: Some(deallocate_backing_array_4_i8_zone_allocator),
});

pub static S_P_BLOCK: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
    base: AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 80,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 2,
            key_size: 8,
            value_size: 80,
        },
    },
    alloc_offset: 16,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_BLOCK_INDEX: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
    base: AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 48,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 2,
            key_size: 4,
            value_size: 48,
        },
    },
    alloc_offset: 16,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_5: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
    base: AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 24,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 2,
            key_size: 16,
            value_size: 24,
        },
    },
    alloc_offset: 16,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_OP_INDEX: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
    base: AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 40,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 2,
            key_size: 4,
            value_size: 40,
        },
    },
    alloc_offset: 16,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_OP_INDEX_2: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
    base: AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 24,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 2,
            key_size: 4,
            value_size: 24,
        },
    },
    alloc_offset: 16,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_STRING: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
    base: AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 20,
            slot_align_mask: 3,
            soo_enabled: false,
            bits: 2,
            key_size: 4,
            value_size: 20,
        },
    },
    alloc_offset: 16,
    alloc_: Some(allocate_backing_array_4_i8_zone_allocator),
    dealloc: Some(deallocate_backing_array_4_i8_zone_allocator),
});

pub static S_P_FLAT_HASH_SET_POLICY_RAW_HASH_SET: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
    base: AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 4,
            slot_align_mask: 3,
            soo_enabled: true,
            bits: 2,
            key_size: 4,
            value_size: 4,
        },
    },
    alloc_offset: 0,
    alloc_: Some(allocate_backing_array_4_i8_allocator),
    dealloc: Some(deallocate_backing_array_4_i8_allocator),
});

pub static S_P_FLAT_HASH_SET_POLICY_RAW_HASH_SET_2: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
    base: AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 4,
            slot_align_mask: 3,
            soo_enabled: true,
            bits: 2,
            key_size: 4,
            value_size: 4,
        },
    },
    alloc_offset: 16,
    alloc_: Some(allocate_backing_array_4_i8_zone_allocator),
    dealloc: Some(deallocate_backing_array_4_i8_zone_allocator),
});

pub static S_P_PTR_FLAT_HASH_SET_POLICY_RAW_HASH_SET: rt::Const<CustomAllocPolicy> =
    rt::Const::new(CustomAllocPolicy {
        base: AllocPolicy {
            base: HashtableTypeInfo {
                slot_size: 8,
                slot_align_mask: 7,
                soo_enabled: true,
                bits: 2,
                key_size: 8,
                value_size: 8,
            },
        },
        alloc_offset: 16,
        alloc_: Some(allocate_backing_array_8),
        dealloc: Some(deallocate_backing_array_8),
    });

impl AllocPolicy {
    #[inline]
    pub unsafe fn get_ref_deopt_frame_ptr_flat_hash_map_policy_raw_hash_set() -> *const Self {
        S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET.p() as *const Self
    }

    #[inline]
    pub unsafe fn get_ref_u32() -> *const Self { S_P_FLAT_HASH_SET_POLICY_RAW_HASH_SET_2.p() as *const Self }

    #[inline]
    pub unsafe fn get_ref_deopt_frame_ptr_flat_hash_set_policy_raw_hash_set() -> *const Self {
        S_P_PTR_FLAT_HASH_SET_POLICY_RAW_HASH_SET.p() as *const Self
    }

    #[inline]
    pub unsafe fn get_ref_value_node() -> *const Self { S_P_PTR_FLAT_HASH_SET_POLICY_RAW_HASH_SET.p() as *const Self }
}

impl DtorPolicy {
    /// Code below is aimed to optimize linker input size. Destructors are being
    /// instantiated way more often than other functions, so we make a small effort
    /// to minimize the name length of static variables.
    #[inline]
    pub unsafe fn r_16() -> *const Self { R_P_16.p() }

    #[inline]
    pub unsafe fn r_24() -> *const Self { R_P_24.p() }

    #[inline]
    pub unsafe fn r_32() -> *const Self { R_P_32.p() }

    #[inline]
    pub unsafe fn r_40() -> *const Self { R_P_40.p() }

    #[inline]
    pub unsafe fn r_48() -> *const Self { R_P_48.p() }

    #[inline]
    pub unsafe fn r_4() -> *const Self { R_P_4.p() }

    #[inline]
    pub unsafe fn r_8_4() -> *const Self { R_P_8_4.p() }

    #[inline]
    pub unsafe fn r_8_8() -> *const Self { R_P_8_8.p() }
}

pub static R_P_16: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy { slot_size: 16, slot_align_mask: 8 - 1, destroy_slot: None });

pub static R_P_24: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy { slot_size: 24, slot_align_mask: 8 - 1, destroy_slot: None });

pub static R_P_32: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy { slot_size: 32, slot_align_mask: 8 - 1, destroy_slot: None });

pub static R_P_4: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy { slot_size: 4, slot_align_mask: 4 - 1, destroy_slot: None });

pub static R_P_40: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy { slot_size: 40, slot_align_mask: 8 - 1, destroy_slot: None });

pub static R_P_48: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy { slot_size: 48, slot_align_mask: 8 - 1, destroy_slot: None });

pub static R_P_8_4: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy { slot_size: 8, slot_align_mask: 4 - 1, destroy_slot: None });

pub static R_P_8_8: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy { slot_size: 8, slot_align_mask: 8 - 1, destroy_slot: None });

pub static R_P_NONE: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<V<None_>>() as u32,
    slot_align_mask: (align_of::<V<None_>>() - 1) as u16,
    destroy_slot: Some(RawHashSetNone::destroy_slot_fn_impl),
});

pub static R_P_PHI_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeValueNode>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeValueNode>() - 1) as u16,
    destroy_slot: Some(RawHashSetPhiPtrPairZoneAllocatorValueNode::destroy_slot_fn_impl),
});

pub static R_P_MUTABLE_PAGE: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut MutablePage, UniquePtrTypedSlots>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut MutablePage, UniquePtrTypedSlots>>() - 1) as u16,
    destroy_slot: Some(RawHashSetMutablePage::destroy_slot_fn_impl),
});

pub static R_P_STRING_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeHeapEntry>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeHeapEntry>() - 1) as u16,
    destroy_slot: Some(raw_hash_set::<FlatHashMapPolicyHeapEntry>::destroy_slot_fn_impl),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<OpIndex, BlockIndex>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<OpIndex, BlockIndex>>() - 1) as u16,
    destroy_slot: Some(RawHashSetOpIndexPairZoneAllocatorBlockIndex::destroy_slot_fn_impl),
});

pub static R_P_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut ValueNode, *mut ValueNode>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut ValueNode, *mut ValueNode>>() - 1) as u16,
    destroy_slot: Some(RawHashSetValueNodePtrPairZoneAllocatorValueNode::destroy_slot_fn_impl),
});

pub static R_P_HEAP_OBJECT: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeHeapObject>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeHeapObject>() - 1) as u16,
    destroy_slot: Some(RawHashSetHeapObject::destroy_slot_fn_impl),
});

pub static R_P_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_4: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy {
        slot_size: size_of::<map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi>>() as u32,
        slot_align_mask: (align_of::<map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi>>() - 1) as u16,
        destroy_slot: Some(RawHashSetBasicBlockPtrPairZoneAllocatorPhi::destroy_slot_fn_impl),
    });

pub static R_P_NODE_BASE: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeSnapshotTableSnapshotNodeBase>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeSnapshotTableSnapshotNodeBase>() - 1) as u16,
    destroy_slot: Some(RawHashSetNodeBase::destroy_slot_fn_impl),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_4: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeBool>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeBool>() - 1) as u16,
    destroy_slot: Some(RawHashSetOpIndexPairZoneAllocatorBool::destroy_slot_fn_impl),
});

pub static R_P_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_2: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy {
        slot_size: size_of::<map_slot_type<*const BasicBlock, *const BasicBlock>>() as u32,
        slot_align_mask: (align_of::<map_slot_type<*const BasicBlock, *const BasicBlock>>() - 1) as u16,
        destroy_slot: Some(RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock::destroy_slot_fn_impl),
    });

pub static R_P_ISOLATE: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut Isolate, VectorPooledPage>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut Isolate, VectorPooledPage>>() - 1) as u16,
    destroy_slot: Some(RawHashSetPooledPage::destroy_slot_fn_impl),
});

pub static R_P_I32_3: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeGapMoveTargets_2>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeGapMoveTargets_2>() - 1) as u16,
    destroy_slot: Some(raw_hash_set::<FlatHashMapPolicyGapMoveTargets_2>::destroy_slot_fn_impl),
});

pub static R_P_MEMORY_ADDRESS: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>>() - 1) as u16,
    destroy_slot: Some(RawHashSetMemoryAddress::destroy_slot_fn_impl),
});

pub static R_P_INLINED_ALLOCATION_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut InlinedAllocation, CandidateStatus>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut InlinedAllocation, CandidateStatus>>() - 1) as u16,
    destroy_slot: Some(RawHashSetInlinedAllocationCandidateStatus::destroy_slot_fn_impl),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_3: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeOpIndexZoneVector>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeOpIndexZoneVector>() - 1) as u16,
    destroy_slot: Some(RawHashSetOpIndexPairZoneAllocatorOpIndex::destroy_slot_fn_impl),
});

pub static R_P_STRING: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeElidedStringPart>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeElidedStringPart>() - 1) as u16,
    destroy_slot: Some(RawHashSetString::destroy_slot_fn_impl),
});

pub static R_P_ISOLATE_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut Isolate, VectorPooledVirtualMemory>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut Isolate, VectorPooledVirtualMemory>>() - 1) as u16,
    destroy_slot: Some(RawHashSetPooledVirtualMemory::destroy_slot_fn_impl),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_7: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>>() - 1) as u16,
    destroy_slot: Some(RawHashSetOpIndexPairZoneAllocatorStringEscapeAnalysisReducerDeduplicator::destroy_slot_fn_impl),
});

pub static R_P_I32_4: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeOpIndexSnapshotTableKeyDoublyThreadedList>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeOpIndexSnapshotTableKeyDoublyThreadedList>() - 1) as u16,
    destroy_slot: Some(RawHashSetI32PairZoneAllocator::destroy_slot_fn_impl),
});

pub static R_P_ALLOCATE_OP: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*const AllocateOp, u32>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*const AllocateOp, u32>>() - 1) as u16,
    destroy_slot: Some(RawHashSetAllocateOpU32::destroy_slot_fn_impl),
});

pub static R_P_OP_INDEX_PAIR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeStoreObservability>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeStoreObservability>() - 1) as u16,
    destroy_slot: Some(RawHashSetOpIndexPairPairZoneAllocator::destroy_slot_fn_impl),
});

pub static R_P_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut ValueNode, isize>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut ValueNode, isize>>() - 1) as u16,
    destroy_slot: Some(RawHashSetValueNodePtrPairZoneAllocatorIsize::destroy_slot_fn_impl),
});

pub static R_P_I32_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<i32, GapMoveTargetsRegister>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<i32, GapMoveTargetsRegister>>() - 1) as u16,
    destroy_slot: Some(RawHashSetGapMoveTargets::destroy_slot_fn_impl),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<OpIndex, BaseData>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<OpIndex, BaseData>>() - 1) as u16,
    destroy_slot: Some(RawHashSetOpIndexPairZoneAllocatorBaseData::destroy_slot_fn_impl),
});

pub static R_P_AST_RAW_STRING: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*const AstRawString, i32>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*const AstRawString, i32>>() - 1) as u16,
    destroy_slot: Some(RawHashSetAstRawString::destroy_slot_fn_impl),
});

pub static R_P_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_3: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut ValueNode, *mut BasicBlock>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut ValueNode, *mut BasicBlock>>() - 1) as u16,
    destroy_slot: Some(RawHashSetValueNodePtrPairZoneAllocatorBasicBlock::destroy_slot_fn_impl),
});

pub static R_P_U32: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<u32, u32>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<u32, u32>>() - 1) as u16,
    destroy_slot: Some(RawHashSetU32PairZoneAllocator::destroy_slot_fn_impl),
});

pub static R_P_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut BasicBlock, *mut BasicBlock>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut BasicBlock, *mut BasicBlock>>() - 1) as u16,
    destroy_slot: Some(RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock_2::destroy_slot_fn_impl),
});

pub static R_P_INLINED_ALLOCATION: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut InlinedAllocation, *mut BasicBlock>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut InlinedAllocation, *mut BasicBlock>>() - 1) as u16,
    destroy_slot: Some(RawHashSetInlinedAllocationBasicBlock::destroy_slot_fn_impl),
});

pub static R_P_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_3: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy {
        slot_size: size_of::<MapSlotTypeMaybeSnapshot>() as u32,
        slot_align_mask: (align_of::<MapSlotTypeMaybeSnapshot>() - 1) as u16,
        destroy_slot: Some(RawHashSetBasicBlockPtrPairZoneAllocatorMaybeSnapshot::destroy_slot_fn_impl),
    });

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_5: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeMapMaskAndOr>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeMapMaskAndOr>() - 1) as u16,
    destroy_slot: Some(RawHashSetOpIndexPairZoneAllocatorMapMaskAndOr::destroy_slot_fn_impl),
});

pub static R_P_I32: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeGapMoveTargets>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeGapMoveTargets>() - 1) as u16,
    destroy_slot: Some(raw_hash_set::<FlatHashMapPolicyGapMoveTargets>::destroy_slot_fn_impl),
});

pub static R_P_BLOCK: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut Block, BlockPhis>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut Block, BlockPhis>>() - 1) as u16,
    destroy_slot: Some(RawHashSetBlock::destroy_slot_fn_impl),
});

pub static R_P_ALLOCATE_OP_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*const AllocateOp, *const AllocateOp>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*const AllocateOp, *const AllocateOp>>() - 1) as u16,
    destroy_slot: Some(RawHashSetAllocateOpAllocateOp::destroy_slot_fn_impl),
});

pub static R_P_PHI_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut Phi, *mut Phi>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut Phi, *mut Phi>>() - 1) as u16,
    destroy_slot: Some(RawHashSetPhiPtrPairZoneAllocatorPhi::destroy_slot_fn_impl),
});

pub static R_P_OBJECT_FIELD: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<ObjectField, SnapshotTableKeyObjectField>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<ObjectField, SnapshotTableKeyObjectField>>() - 1) as u16,
    destroy_slot: Some(RawHashSetObjectField::destroy_slot_fn_impl),
});

pub static R_P_BLOCK_INDEX: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeVariable>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeVariable>() - 1) as u16,
    destroy_slot: Some(RawHashSetBlockIndex::destroy_slot_fn_impl),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_6: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeValueType>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeValueType>() - 1) as u16,
    destroy_slot: Some(RawHashSetOpIndexPairZoneAllocatorValueType::destroy_slot_fn_impl),
});

pub static R_P_LOAD_TAGGED_FIELD: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut LoadTaggedField, *mut ValueNode>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut LoadTaggedField, *mut ValueNode>>() - 1) as u16,
    destroy_slot: Some(RawHashSetLoadTaggedField::destroy_slot_fn_impl),
});

pub static R_P_PHI_PTR_FLAT_HASH_SET_POLICY_RAW_HASH_SET: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<*mut Phi>() as u32,
    slot_align_mask: (align_of::<*mut Phi>() - 1) as u16,
    destroy_slot: Some(RawHashSetPhiPtrZoneAllocator::destroy_slot_fn_impl),
});

pub static R_P_BASIC_BLOCK_PTR_FLAT_HASH_SET_POLICY_RAW_HASH_SET: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<*mut BasicBlock>() as u32,
    slot_align_mask: (align_of::<*mut BasicBlock>() - 1) as u16,
    destroy_slot: Some(RawHashSetBasicBlockPtrZoneAllocator::destroy_slot_fn_impl),
});

pub static R_P_VALUE_NODE_PTR_FLAT_HASH_SET_POLICY_RAW_HASH_SET: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<*mut ValueNode>() as u32,
    slot_align_mask: (align_of::<*mut ValueNode>() - 1) as u16,
    destroy_slot: Some(RawHashSetValueNodePtrZoneAllocator::destroy_slot_fn_impl),
});

/// For trivially relocatable types we use memcpy directly. This allows us to
/// share the same function body for raw_hash_set instantiations that have the
/// same slot size as long as they are relocatable.
/// Separate function for relocating single slot cause significant binary bloat.
#[inline(never)]
pub unsafe fn transfer_n_relocatable_16(p1: *mut rt::c_void, dst: *mut rt::c_void, src: *mut rt::c_void, count: usize) {
    // TODO(b/382423690): Experiment with making specialization for power of 2 and
    // non power of 2. This would require passing the size of the slot.
    rt::memcpy(dst, src, 16usize.wrapping_mul(count));
}

#[inline(never)]
pub unsafe fn transfer_n_relocatable_24(p1: *mut rt::c_void, dst: *mut rt::c_void, src: *mut rt::c_void, count: usize) {
    // TODO(b/382423690): Experiment with making specialization for power of 2 and
    // non power of 2. This would require passing the size of the slot.
    rt::memcpy(dst, src, 24usize.wrapping_mul(count));
}

#[inline(never)]
pub unsafe fn transfer_n_relocatable_32(p1: *mut rt::c_void, dst: *mut rt::c_void, src: *mut rt::c_void, count: usize) {
    // TODO(b/382423690): Experiment with making specialization for power of 2 and
    // non power of 2. This would require passing the size of the slot.
    rt::memcpy(dst, src, 32usize.wrapping_mul(count));
}

#[inline(never)]
pub unsafe fn transfer_n_relocatable_48(p1: *mut rt::c_void, dst: *mut rt::c_void, src: *mut rt::c_void, count: usize) {
    // TODO(b/382423690): Experiment with making specialization for power of 2 and
    // non power of 2. This would require passing the size of the slot.
    rt::memcpy(dst, src, 48usize.wrapping_mul(count));
}

#[inline(never)]
pub unsafe fn transfer_n_relocatable_4(p1: *mut rt::c_void, dst: *mut rt::c_void, src: *mut rt::c_void, count: usize) {
    // TODO(b/382423690): Experiment with making specialization for power of 2 and
    // non power of 2. This would require passing the size of the slot.
    rt::memcpy(dst, src, 4usize.wrapping_mul(count));
}

impl RawHashSetIteratorHeapObject {
    /// PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn deref_heap_object(this: *const Self) -> *mut PairHeapObjectTaggedConstHeapObject {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref_heap_object()
    }

    /// PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *mut PairHeapObjectTaggedConstHeapObject {
        Self::assert_is_full(this, c"operator->".as_ptr());
        Self::deref_heap_object(this)
    }

    /// Dereferences the iterator without ABSL Hardening iterator invalidation
    /// checks.
    #[inline]
    pub unsafe fn unchecked_deref_heap_object(self) -> *mut PairHeapObjectTaggedConstHeapObject {
        common_policy_traits::<FlatHashMapPolicyHeapObject>::element::<
            MapSlotTypeHeapObject,
            PairHeapObjectTaggedConstHeapObject,
            FlatHashMapPolicyHeapObject,
        >(self.slot)
    }
}

impl RawHashSetIteratorI32FlatHashSetPolicy {
    /// PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::inc(this);
        tmp
    }
}

impl RawHashSetConstIteratorStringTaggedFlatHashSetPolicy {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.inner.unchecked_equals(b.inner) }
}

impl RawHashSetConstIteratorWasmCodePointer {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *const pair<WasmCodePointer, u32> { self.inner.unchecked_deref() }
}

impl RawHashSetConstIteratorPhiPtrFlatHashMapPolicyValueNode {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *const PairPhiPtr { self.inner.unchecked_deref() }
}

impl RawHashSetConstIteratorHeapObject {
    #[inline]
    pub unsafe fn slot(self) -> *mut MapSlotTypeHeapObject { self.inner.slot() }
}

impl RawHashSetEmplaceDecomposableMemoryAddress {
    #[inline]
    pub unsafe fn call_memory_address(
        this: *const Self,
        key: *const MemoryAddress,
        args: *mut MemoryAddress,
        args_3: *mut SnapshotTableKeyKeyDataOpIndex,
    ) -> pair<RawHashSetIteratorMemoryAddress, bool> {
        let res = RawHashSetMemoryAddress::find_or_prepare_insert_memory_address((*this).s, key);
        if res.second {
            RawHashSetMemoryAddress::emplace_at::<
                *mut MemoryAddress,
                SnapshotTableKeyKeyDataOpIndex,
                MemoryAddress,
                SnapshotTableKeyKeyDataOpIndex,
            >((*this).s, res.first, args, args_3);
        }
        pair::with_u1(
            RawHashSetMemoryAddress::non_iterable_iterator_at_slot::<
                map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>,
            >((*this).s, res.first),
            res.second,
        )
    }
}

impl RawHashSetEmplaceDecomposableValueNodePtrFlatHashSetPolicy {
    #[inline]
    pub unsafe fn call_value_node(
        this: *const Self,
        key: *const *mut Phi,
        args: *const *mut Phi,
    ) -> pair<RawHashSetIteratorValueNodePtrFlatHashSetPolicy, bool> {
        let res = RawHashSetValueNodePtrZoneAllocator::find_or_prepare_insert::<
            *mut Phi,
            *mut ValueNode,
            (),
            FlatHashSetPolicy<*mut ValueNode>,
        >((*this).s, key);
        if res.second {
            RawHashSetValueNodePtrZoneAllocator::emplace_at_value_node((*this).s, res.first, *args);
        }
        pair::with_u1(
            RawHashSetValueNodePtrZoneAllocator::non_iterable_iterator_at_slot::<*mut ValueNode>((*this).s, res.first),
            res.second,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InsertSlot {
    pub s: *mut raw_hash_set<FlatHashSetPolicy<i32>>,
    /// Constructed slot. Either moved into place or destroyed.
    pub slot: *mut i32,
}

impl InsertSlot {
    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        key: *const i32,
        p2: *mut i32,
    ) -> pair<RawHashSetIteratorI32FlatHashSetPolicy, bool> {
        let res = raw_hash_set::<FlatHashSetPolicy<i32>>::find_or_prepare_insert::<
            i32,
            i32,
            i32,
            Hash<i32>,
            (),
            FlatHashSetPolicy<i32>,
            (),
        >((*this).s, key);
        if res.second {
            raw_hash_set::<FlatHashSetPolicy<i32>>::transfer((*this).s, res.first, (*this).slot);
        }
        pair::with_u1(
            raw_hash_set::<FlatHashSetPolicy<i32>>::non_iterable_iterator_at_slot::<i32>((*this).s, res.first),
            res.second,
        )
    }
}

impl RawHashSetBasePage {
    /// Whether this table is in SOO mode or non-SOO mode.
    #[inline]
    pub unsafe fn is_soo(this: *const Self) -> bool {
        Self::soo_enabled::<map_slot_type<*mut BasePage, isize>>() && Self::maybe_invalid_capacity(this).is_small()
    }

    #[inline]
    pub unsafe fn is_full_soo(this: *const Self) -> bool { Self::is_soo(this) && !Self::empty_when_small(this) }

    #[inline(never)]
    pub unsafe fn new_move(that: *mut Self) -> Self {
        let this = Self {
            common: if CommonPolicyTraitsIsizeBasePage::transfer_uses_memcpy::<true>() || !Self::is_full_soo(that) {
                *Self::common(that)
            } else {
                CommonFields::new_full_soo_tag_t(
                    full_soo_tag_t { _empty: 0 },
                    (*Self::common(that)).soo_has_tried_sampling(),
                )
            },
            _of: std::marker::PhantomData,
        };
        _ = *Self::hash_ref(that);
        _ = *Self::eq_ref(that);
        _ = *Self::char_alloc_ref(that);
        *Self::common(that) = CommonFields::create_default_no_soo_enabled();
        this
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        slot: *mut map_slot_type<*mut BasePage, isize>,
        args: *const *mut BasePage,
        args_3: *mut isize,
    ) {
        let mut alloc_ = AllocatorBasePagePtrPairIsize::new::<i8>(*Self::char_alloc_ref(this));
        CommonPolicyTraitsIsizeBasePage::construct_2::<
            AllocatorBasePagePtrPairIsize,
            *const *mut BasePage,
            isize,
            *const *mut BasePage,
            isize,
        >(&raw mut alloc_, slot, args, args_3);
    }

    #[inline]
    pub unsafe fn transfer_base_page(
        this: *mut Self,
        to: *mut map_slot_type<*mut BasePage, isize>,
        from: *mut map_slot_type<*mut BasePage, isize>,
    ) {
        let mut alloc_ = AllocatorBasePagePtrPairIsize::new::<i8>(*Self::char_alloc_ref(this));
        CommonPolicyTraitsIsizeBasePage::transfer_pair_allocator_ptr(&raw mut alloc_, to, from);
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_base_page(
        this: *mut Self,
        key: *const *mut BasePage,
    ) -> PairBasePagePtrMapSlotTypePtr {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<map_slot_type<*mut BasePage, isize>>(this);
            if Self::equal_to::<
                *mut BasePage,
                map_slot_type<*mut BasePage, isize>,
                *mut BasePage,
                HashEqEq<*mut BasePage>,
                pair<*mut BasePage, isize>,
                FlatHashMapPolicy<*mut BasePage, isize>,
                FlatHashMapPolicyBase,
            >(this, *key, a)
            {
                return PairBasePagePtrMapSlotTypePtr::with_u1(
                    Self::single_slot::<map_slot_type<*mut BasePage, isize>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBasePage = {
            let mut v = rt::room!(HashKeyBasePage);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        PairBasePagePtrMapSlotTypePtr::with_u1(
            Self::to_slot::<map_slot_type<*mut BasePage, isize>>(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBasePage::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn eq_ref(this: *mut Self) -> *mut HashEqEq<*mut BasePage> {
        &raw mut (*this).common as *mut HashEqEq<*mut BasePage>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if CommonPolicyTraitsIsizeBasePage::destroy_is_trivial_allocator() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl)
        }
    }

    /// TODO(b/382423690): Try to type erase entire function or at least type erase
    /// by GetKey + Hash for memcpyable types.
    /// TODO(b/382423690): Try to type erase for big slots: sizeof(slot_type) > 16.
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<*mut BasePage, isize>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*mut BasePage, isize>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<*mut BasePage, isize>,
                        pair<*mut BasePage, isize>,
                        FlatHashMapPolicyBase,
                        FlatHashMapPolicy<*mut BasePage, isize>,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_base_page(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }

    #[inline]
    pub unsafe fn get_dtor_policy_base_page() -> *const DtorPolicy { DtorPolicy::get_trivial_destruct_ref::<16, 8>() }
}

impl RawHashSetJSObject {
    #[inline]
    pub unsafe fn is_soo(this: *const Self) -> bool {
        Self::soo_enabled::<TaggedUnion<UnionCppHeapExternalObject>>() && Self::maybe_invalid_capacity(this).is_small()
    }

    #[inline]
    pub unsafe fn is_full_soo(this: *const Self) -> bool { Self::is_soo(this) && !Self::empty_when_small(this) }

    #[inline(never)]
    pub unsafe fn new_move(that: *mut Self) -> Self {
        let this = Self {
            common: if CommonPolicyTraitsJSObject::transfer_uses_memcpy::<true>() || !Self::is_full_soo(that) {
                *Self::common(that)
            } else {
                CommonFields::new_full_soo_tag_t(
                    full_soo_tag_t { _empty: 0 },
                    (*Self::common(that)).soo_has_tried_sampling(),
                )
            },
            _of: std::marker::PhantomData,
        };
        _ = *Self::hash_ref(that);
        _ = *Self::eq_ref(that);
        _ = *Self::char_alloc_ref(that);
        *Self::common(that) = CommonFields::create_default_soo_enabled();
        this
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_cpp_gc_managed_base(
        this: *mut Self,
        key: *const Tagged<CppGCManagedBase>,
    ) -> PairJSObjectUnionTaggedPtr {
        let mut slot = Self::single_slot::<TaggedUnion<UnionCppHeapExternalObject>>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return PairJSObjectUnionTaggedPtr::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            Tagged<CppGCManagedBase>,
            TaggedUnion<UnionCppHeapExternalObject>,
            TaggedUnion<UnionCppHeapExternalObject>,
            FlatHashSetPolicy<TaggedUnion<UnionCppHeapExternalObject>>,
        >(this, *key, slot)
        {
            return PairJSObjectUnionTaggedPtr::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyCppGCManagedBase = {
            let mut v = rt::room!(HashKeyCppGCManagedBase);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<TaggedUnion<UnionCppHeapExternalObject>>(
            grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCppGCManagedBase::get_hash),
                force_sampling,
            ),
        );
        PairJSObjectUnionTaggedPtr::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_cpp_heap_external_object(
        this: *mut Self,
        key: *const Tagged<CppHeapExternalObject>,
    ) -> PairJSObjectUnionTaggedPtr {
        let mut slot = Self::single_slot::<TaggedUnion<UnionCppHeapExternalObject>>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return PairJSObjectUnionTaggedPtr::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            Tagged<CppHeapExternalObject>,
            TaggedUnion<UnionCppHeapExternalObject>,
            TaggedUnion<UnionCppHeapExternalObject>,
            FlatHashSetPolicy<TaggedUnion<UnionCppHeapExternalObject>>,
        >(this, *key, slot)
        {
            return PairJSObjectUnionTaggedPtr::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyCppHeapExternalObject = {
            let mut v = rt::room!(HashKeyCppHeapExternalObject);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<TaggedUnion<UnionCppHeapExternalObject>>(
            grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCppHeapExternalObject::get_hash),
                force_sampling,
            ),
        );
        PairJSObjectUnionTaggedPtr::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_external_string(
        this: *mut Self,
        key: *const Tagged<ExternalString>,
    ) -> PairJSObjectUnionTaggedPtr {
        let mut slot = Self::single_slot::<TaggedUnion<UnionCppHeapExternalObject>>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return PairJSObjectUnionTaggedPtr::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            Tagged<ExternalString>,
            TaggedUnion<UnionCppHeapExternalObject>,
            TaggedUnion<UnionCppHeapExternalObject>,
            FlatHashSetPolicy<TaggedUnion<UnionCppHeapExternalObject>>,
        >(this, *key, slot)
        {
            return PairJSObjectUnionTaggedPtr::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyExternalString = {
            let mut v = rt::room!(HashKeyExternalString);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<TaggedUnion<UnionCppHeapExternalObject>>(
            grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyExternalString::get_hash),
                force_sampling,
            ),
        );
        PairJSObjectUnionTaggedPtr::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_js_object(
        this: *mut Self,
        key: *const Tagged<JSObject>,
    ) -> PairJSObjectUnionTaggedPtr {
        let mut slot = Self::single_slot::<TaggedUnion<UnionCppHeapExternalObject>>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return PairJSObjectUnionTaggedPtr::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            Tagged<JSObject>,
            TaggedUnion<UnionCppHeapExternalObject>,
            TaggedUnion<UnionCppHeapExternalObject>,
            FlatHashSetPolicy<TaggedUnion<UnionCppHeapExternalObject>>,
        >(this, *key, slot)
        {
            return PairJSObjectUnionTaggedPtr::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyJSObject = {
            let mut v = rt::room!(HashKeyJSObject);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<TaggedUnion<UnionCppHeapExternalObject>>(
            grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyJSObject::get_hash),
                force_sampling,
            ),
        );
        PairJSObjectUnionTaggedPtr::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn eq_ref(this: *mut Self) -> *mut KeyEqualSafe { &raw mut (*this).common as *mut KeyEqualSafe }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<TaggedUnion<UnionCppHeapExternalObject>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<TaggedUnion<UnionCppHeapExternalObject>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr_2::<
                        TaggedUnion<UnionCppHeapExternalObject>,
                        TaggedUnion<UnionCppHeapExternalObject>,
                        FlatHashSetPolicy<TaggedUnion<UnionCppHeapExternalObject>>,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_tagged_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl raw_hash_set<FlatHashSetPolicy<i32>> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, that: *const Self) {
        Self::construct(
            this,
            that,
            allocator_traits::<allocator<i32>>::select_on_container_copy_construction(allocator::<i32>::new::<i8>(
                *Self::char_alloc_ref_const(that),
            )),
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, that: *const Self, a: allocator<i32>) {
        Self::construct_with_reservation_size::<Hash<i32>, equal_to<i32>, true>(
            this,
            0,
            *Self::hash_ref_const::<Hash<i32>>(that),
            *Self::eq_ref_const::<equal_to<i32>>(that),
            a,
        );
        copy(Self::common(this), Self::get_policy_functions(), Self::common_const(that), Some(Self::copy_slot_fn));
    }

    /// Moves elements from `src` into `this`.
    /// If the element already exists in `this`, it is left unmodified in `src`.
    #[inline]
    pub unsafe fn merge(this: *mut Self, src: *mut Self) {
        // NOLINT
        // Returns whether insertion took place.
        let insert_slot = RawHashSetMergeClosure { this_: this };
        if Self::is_small(src) {
            if Self::empty_when_small(src) {
                return;
            }
            if RawHashSetMergeClosure::call(&raw const insert_slot, Self::single_slot::<i32>(src)) {
                Self::erase_meta_only_small::<i32>(src);
            }
            return;
        }
        let mut it = Self::begin::<i32>(src);
        let e = Self::end::<i32>(src);
        while ne::<FlatHashSetPolicy<i32>, i32>(&raw const it, &raw const e) {
            let next = iterator::next(it, 1);
            if RawHashSetMergeClosure::call(&raw const insert_slot, it.slot()) {
                Self::erase_meta_only_large::<i32>(src, RawHashSetConstIteratorI32FlatHashSetPolicy::new(it));
            }
            it = next;
        }
    }

    #[inline]
    pub unsafe fn merge_move(this: *mut Self, src: *mut Self) {
        // NOLINT
        Self::merge(this, src);
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr_i32(this: *const Self, slot: *mut i32) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<i32>>::apply_i32_i32(
            &mut HashElementI32Hash::new(
                *Self::hash_ref_const::<Hash<i32>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicy<i32>>::element::<i32, i32, FlatHashSetPolicy<i32>>(slot),
        )
    }

    #[inline]
    pub unsafe fn char_alloc_ref_const(this: *const Self) -> *const allocator<i8> {
        &raw const (*this).common as *const allocator<i8>
    }

    #[inline]
    pub unsafe fn copy_slot_fn(set: *mut rt::c_void, dst: *mut rt::c_void, src: *const rt::c_void) {
        // TODO(b/413598253): type erase for trivially copyable types via
        // PolicyTraits.
        Self::construct_ptr::<*mut i32>(
            set as *mut Self,
            Self::to_slot::<i32>(dst),
            *common_policy_traits::<FlatHashSetPolicy<i32>>::element::<i32, i32, FlatHashSetPolicy<i32>>(
                src as *mut i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<i32>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<i32>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr_i32(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetOpIndexPairZoneAllocatorBlockIndex {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, that: *mut Self) -> *mut Self {
        // TODO(sbenza): We should only use the operations from the noexcept clause
        // to make sure we actually adhere to that contract.
        // NOLINTNEXTLINE: not returning *this for performance.
        Self::move_assign(this, that, rt::zeroed!(integral_constant<bool>))
    }

    /// This overload kicks in when the argument is an rvalue of insertable and
    /// decomposable type other than init_type.
    ///
    ///   flat_hash_map<std::string, int> m;
    ///   m.insert(std::make_pair("abc", 42));
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        value: *mut pair<OpIndex, BlockIndex>,
    ) -> pair<RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex, bool> {
        Self::emplace_op_index(this, value)
    }

    /// This overload kicks in if we can deduce the key from args. This enables us
    /// to avoid constructing value_type if an entry with the same key already
    /// exists.
    ///
    /// For example:
    ///
    ///   flat_hash_map<std::string, std::string> m = {{"abc", "def"}};
    ///   // Creates no std::string copies and makes no heap allocations.
    ///   m.emplace("abc", "xyz");
    #[inline]
    pub unsafe fn emplace_op_index(
        this: *mut Self,
        args: *mut pair<OpIndex, BlockIndex>,
    ) -> pair<RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex, bool> {
        HashPolicyTraitsBlockIndex::apply_flat_hash_map_policy::<
            RawHashSetEmplaceDecomposableOpIndexFlatHashMapPolicyBlockIndex,
            pair<RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex, bool>,
            OpIndex,
            BlockIndex,
        >(
            &mut RawHashSetEmplaceDecomposableOpIndexFlatHashMapPolicyBlockIndex {
                s: this,
                _of: std::marker::PhantomData,
            },
            args,
        )
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, n: usize) {
        if n > Self::default_capacity::<map_slot_type<OpIndex, BlockIndex>>() {
            reserve_table_to_fit_new_size(Self::common(this), Self::get_policy_functions(), n);
        }
    }

    /// Casting directly from e.g. char* to slot_type* can cause compilation errors
    /// on objective-C. This function converts to void* first, avoiding the issue.
    #[inline(always)]
    pub unsafe fn to_slot_block_index(buf: *mut rt::c_void) -> *mut map_slot_type<OpIndex, BlockIndex> {
        buf as *mut map_slot_type<OpIndex, BlockIndex>
    }

    /// Requires that lhs does not have a full SOO slot.
    #[inline]
    pub unsafe fn move_common(
        rhs_is_full_soo: bool,
        rhs_alloc: *mut ZoneAllocator<i8>,
        lhs: *mut CommonFields,
        rhs: *mut CommonFields,
    ) {
        if CommonPolicyTraitsBlockIndex::transfer_uses_memcpy::<true>() || !rhs_is_full_soo {
            *lhs = *rhs;
        } else {
            CommonFields::move_non_heap_or_soo_fields(lhs, rhs);
            CommonPolicyTraitsBlockIndex::transfer::<
                ZoneAllocator<i8>,
                map_slot_type<OpIndex, BlockIndex>,
                FlatHashMapPolicy<OpIndex, BlockIndex>,
                true,
            >(
                rhs_alloc,
                Self::to_slot_block_index(CommonFields::soo_data_mut(lhs)),
                Self::to_slot_block_index(CommonFields::soo_data_mut(rhs)),
            );
        }
    }

    #[inline]
    pub unsafe fn assign_impl(this: *mut Self, that: *mut Self) -> *mut Self {
        // We don't bother checking for this/that aliasing. We just need to avoid
        // breaking the invariants in that case.
        Self::destructor_impl(this);
        Self::move_common(
            Self::is_full_soo::<map_slot_type<OpIndex, BlockIndex>>(that),
            Self::char_alloc_ref(that),
            Self::common(this),
            Self::common(that),
        );
        Hash::<OpIndex>::assign(Self::hash_ref(this), *Self::hash_ref(that));
        equal_to::<OpIndex>::assign(Self::eq_ref(this), *Self::eq_ref(that));
        *Self::common(that) = CommonFields::create_default_soo_enabled();
        this
    }

    #[inline]
    pub unsafe fn move_elements_allocs_unequal(this: *mut Self, that: *mut Self) -> *mut Self {
        let size = Self::size(that);
        if size == 0 {
            return this;
        }
        Self::reserve(this, size);
        let mut it = Self::begin::<map_slot_type<OpIndex, BlockIndex>>(that);
        while ne_4::<
            FlatHashMapPolicy<OpIndex, BlockIndex>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            pair<OpIndex, BlockIndex>,
            map_slot_type<OpIndex, BlockIndex>,
        >(&raw const it, &Self::end::<map_slot_type<OpIndex, BlockIndex>>(that))
        {
            Self::insert(
                this,
                CommonPolicyTraitsBlockIndex::element::<
                    map_slot_type<OpIndex, BlockIndex>,
                    pair<OpIndex, BlockIndex>,
                    FlatHashMapPolicy<OpIndex, BlockIndex>,
                >(it.slot()),
            );
            RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex::inc(&raw mut it);
        }
        if !Self::is_soo::<map_slot_type<OpIndex, BlockIndex>>(that) {
            unregister_and_dealloc_backing_array(
                Self::common(that),
                Self::get_dtor_policy(),
                Self::get_dealloc_backing_array_fn(),
                Self::char_alloc_ref(that) as *mut rt::c_void,
            );
        }
        *Self::common(that) = CommonFields::create_default_soo_enabled();
        this
    }

    #[inline]
    pub unsafe fn move_assign(this: *mut Self, that: *mut Self, p2: integral_constant<bool>) -> *mut Self {
        if (*Self::char_alloc_ref(this)).eq(*Self::char_alloc_ref(that)) {
            return Self::assign_impl(this, that);
        }
        // Aliasing can't happen here because allocs would compare equal above.
        Self::destructor_impl(this);
        // destructor_impl() leaves common() pointing at the freed backing array
        // (or at the stale small-table state), so reset it to the default state
        // before re-inserting elements.
        *Self::common(this) = CommonFields::create_default_soo_enabled();
        // We can't take over that's memory so we need to move each element.
        // While moving elements, this should have that's hash/eq so copy hash/eq
        // before moving elements.
        Hash::<OpIndex>::assign(Self::hash_ref(this), *Self::hash_ref(that));
        equal_to::<OpIndex>::assign(Self::eq_ref(this), *Self::eq_ref(that));
        Self::move_elements_allocs_unequal(this, that)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_op_index(
        this: *mut Self,
        key: *const OpIndex,
    ) -> PairOpIndexMapSlotTypePtr_2 {
        let mut slot = Self::single_slot::<map_slot_type<OpIndex, BlockIndex>>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return PairOpIndexMapSlotTypePtr_2::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<OpIndex, map_slot_type<OpIndex, BlockIndex>, OpIndex, FlatHashMapPolicyBase>(
            this, *key, slot,
        ) {
            return PairOpIndexMapSlotTypePtr_2::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyOpIndex = {
            let mut v = rt::room!(HashKeyOpIndex);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot_block_index(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyOpIndex::get_hash),
            force_sampling,
        ));
        PairOpIndexMapSlotTypePtr_2::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_block_index(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<OpIndex, BlockIndex>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash =
                        Self::hash_of_ptr::<map_slot_type<OpIndex, BlockIndex>, FlatHashMapPolicyBase>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetString {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) { Self::destructor_impl_string(this); }

    #[inline]
    pub unsafe fn destructor_impl_string(this: *mut Self) {
        if swisstable_generations_enabled() && Self::maybe_invalid_capacity(this).is_moved_from() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        destruct_with_dealloc_and_alloc_no_soo_enabled(
            Self::common(this),
            Self::get_dtor_policy(),
            Self::get_dealloc_backing_array_fn(),
            Self::char_alloc_ref(this) as *mut rt::c_void,
        );
    }

    #[inline(always)]
    pub unsafe fn to_slot_elided_string_part(buf: *mut rt::c_void) -> *mut MapSlotTypeElidedStringPart {
        buf as *mut MapSlotTypeElidedStringPart
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string(
        this: *mut Self,
        key: *const V<String>,
    ) -> pair<*mut MapSlotTypeElidedStringPart, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<V<String>, MapSlotTypeElidedStringPart, V<String>, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<MapSlotTypeElidedStringPart>(this),
            ) {
                return pair::with_u1(Self::single_slot::<MapSlotTypeElidedStringPart>(this), false);
            }
        }
        let mut hash_key: HashKeyStringV = {
            let mut v = rt::room!(HashKeyStringV);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_elided_string_part(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStringV::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot_elided_string_part(src);
        let mut dst_slot = Self::to_slot_elided_string_part(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_map_slot_type_ptr_3::<false>(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_elided_string_part(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeElidedStringPart>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<MapSlotTypeElidedStringPart, FlatHashMapPolicyBase>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_ptr_3::<false>(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetString_2 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> RawHashSetConstIteratorStringTaggedFlatHashSetPolicy {
        RawHashSetConstIteratorStringTaggedFlatHashSetPolicy::new(Self::end::<Tagged<String>>(this as *mut Self))
    }

    #[inline]
    pub unsafe fn find_string(
        this: *const Self,
        key: *const Tagged<String>,
    ) -> RawHashSetConstIteratorStringTaggedFlatHashSetPolicy {
        RawHashSetConstIteratorStringTaggedFlatHashSetPolicy::new(Self::find::<
            Tagged<String>,
            Tagged<String>,
            Tagged<String>,
            FlatHashSetPolicy<Tagged<String>>,
        >(this as *mut Self, key))
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, key: *const Tagged<String>) -> bool {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::find_string(this, key).unchecked_equals(Self::end_const(this))
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_string(
        this: *mut Self,
        key: *const Tagged<String>,
    ) -> PairStringTaggedPtr {
        let mut slot = Self::single_slot::<Tagged<String>>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return PairStringTaggedPtr::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<Tagged<String>, Tagged<String>, Tagged<String>, FlatHashSetPolicy<Tagged<String>>>(
            this, *key, slot,
        ) {
            return PairStringTaggedPtr::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyStringTagged = {
            let mut v = rt::room!(HashKeyStringTagged);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<Tagged<String>>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyStringTagged::get_hash),
            force_sampling,
        ));
        PairStringTaggedPtr::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<Tagged<String>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<Tagged<String>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr_2::<Tagged<String>, Tagged<String>, FlatHashSetPolicy<Tagged<String>>>(
                        set, old_slot,
                    );
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_tagged_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetValueNodePtrZoneAllocator {
    /// This overload kicks in when the argument is a bitfield or an lvalue of
    /// insertable and decomposable type.
    ///
    ///   union { int n : 1; };
    ///   flat_hash_set<int> s;
    ///   s.insert(n);
    ///
    ///   flat_hash_set<std::string> s;
    ///   const char* p = "hello";
    ///   s.insert(p);
    ///
    #[inline]
    pub unsafe fn insert_value_phi(
        this: *mut Self,
        value: *const *mut Phi,
    ) -> pair<RawHashSetIteratorValueNodePtrFlatHashSetPolicy, bool> {
        Self::emplace_value_node(this, value)
    }

    #[inline]
    pub unsafe fn emplace_value_node(
        this: *mut Self,
        args: *const *mut Phi,
    ) -> pair<RawHashSetIteratorValueNodePtrFlatHashSetPolicy, bool> {
        hash_policy_traits::<FlatHashSetPolicy<*mut ValueNode>>::apply_value_node(
            &mut RawHashSetEmplaceDecomposableValueNodePtrFlatHashSetPolicy { s: this, _of: std::marker::PhantomData },
            args,
        )
    }

    #[inline]
    pub unsafe fn construct_ptr_value_node(this: *mut Self, slot: *mut *mut ValueNode, args: *mut Phi) {
        let mut alloc_ = ZoneAllocator::<*mut ValueNode>::from_other::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<*mut ValueNode>>::construct_value_node(&raw mut alloc_, slot, args);
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_phi(
        this: *mut Self,
        key: *const *mut Phi,
    ) -> pair<*mut *mut ValueNode, bool> {
        let mut slot = Self::single_slot::<*mut ValueNode>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<*mut Phi, *mut ValueNode, *mut Phi, FlatHashSetPolicy<*mut ValueNode>>(
            this, *key, slot,
        ) {
            return pair::<*mut *mut ValueNode, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyPhi_2 = {
            let mut v = rt::room!(HashKeyPhi_2);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyPhi_2::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_value_node(
        this: *mut Self,
        key: *const *mut ValueNode,
    ) -> pair<*mut *mut ValueNode, bool> {
        let mut slot = Self::single_slot::<*mut ValueNode>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<*mut ValueNode, *mut ValueNode, *mut ValueNode, FlatHashSetPolicy<*mut ValueNode>>(
            this, *key, slot,
        ) {
            return pair::<*mut *mut ValueNode, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyValueNode = {
            let mut v = rt::room!(HashKeyValueNode);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyValueNode::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    /// Constructs the value in the space pointed by the iterator. This only works
    /// after an unsuccessful find_or_prepare_insert() and before any other
    /// modifications happen in the raw_hash_set.
    ///
    /// PRECONDITION: iter was returned from find_or_prepare_insert(k), where k is
    /// the key decomposed from `forward<Args>(args)...`, and the bool returned by
    /// find_or_prepare_insert(k) was true.
    /// POSTCONDITION: *m.iterator_at(i) == value_type(forward<Args>(args)...).
    #[inline]
    pub unsafe fn emplace_at_value_node(this: *mut Self, slot: *mut *mut ValueNode, args: *mut Phi) {
        Self::construct_ptr_value_node(this, slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashSetPolicy<*mut ValueNode>>::destroy_is_trivial() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl)
        }
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*mut ValueNode>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<*mut ValueNode, FlatHashSetPolicy<*mut ValueNode>>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl raw_hash_set<FlatHashMapPolicyHeapNumber> {
    /// This overload kicks in when the argument is an rvalue of init_type. Its
    /// purpose is to handle brace-init-list arguments.
    ///
    ///   flat_hash_map<std::string, int> s;
    ///   s.insert({"abc", 42});
    #[inline]
    pub unsafe fn insert_usize(this: *mut Self, mut value: PairUsizeConstHeapNumber) -> PairRawHashSetIterator_9 {
        Self::emplace_2::<
            *mut PairUsizeConstHeapNumber,
            MapSlotTypeHeapNumber,
            FlatHashMapPolicyBase,
            PairUsizeConstHeapNumber,
        >(this, &raw mut value)
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<MapSlotTypeHeapNumber>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeHeapNumber>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        MapSlotTypeHeapNumber,
                        Hash<usize>,
                        PairUsizeConstHeapNumber,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl raw_hash_set<FlatHashSetPolicy<*const HeapObjectHeader>> {
    #[inline]
    pub unsafe fn insert_heap_object_header(
        this: *mut Self,
        mut value: *const HeapObjectHeader,
    ) -> pair<RawHashSetIteratorHeapObjectHeaderPtrFlatHashSetPolicy, bool> {
        Self::emplace_move::<*const HeapObjectHeader, FlatHashSetPolicy<*const HeapObjectHeader>>(this, &raw mut value)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_heap_object_header(
        this: *mut Self,
        key: *const *const HeapObjectHeader,
    ) -> pair<*mut *const HeapObjectHeader, bool> {
        let mut slot = Self::single_slot::<*const HeapObjectHeader>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            *const HeapObjectHeader,
            *const HeapObjectHeader,
            *const HeapObjectHeader,
            HashEqEq<*const HeapObjectHeader>,
            *const HeapObjectHeader,
            FlatHashSetPolicy<*const HeapObjectHeader>,
        >(this, *key, slot)
        {
            return pair::<*mut *const HeapObjectHeader, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyHeapObjectHeader = {
            let mut v = rt::room!(HashKeyHeapObjectHeader);
            _ = *Self::hash_ref::<HashEqHash<*const HeapObjectHeader>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*const HeapObjectHeader>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyHeapObjectHeader::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_heap_object_header_2(
        this: *mut Self,
        key: *const *mut HeapObjectHeader,
    ) -> pair<*mut *const HeapObjectHeader, bool> {
        let mut slot = Self::single_slot::<*const HeapObjectHeader>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            *mut HeapObjectHeader,
            *const HeapObjectHeader,
            *mut HeapObjectHeader,
            HashEqEq<*const HeapObjectHeader>,
            *const HeapObjectHeader,
            FlatHashSetPolicy<*const HeapObjectHeader>,
        >(this, *key, slot)
        {
            return pair::<*mut *const HeapObjectHeader, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyHeapObjectHeader_2 = {
            let mut v = rt::room!(HashKeyHeapObjectHeader_2);
            _ = *Self::hash_ref::<HashEqHash<*const HeapObjectHeader>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*const HeapObjectHeader>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyHeapObjectHeader_2::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<*const HeapObjectHeader>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*const HeapObjectHeader>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        *const HeapObjectHeader,
                        HashEqHash<*const HeapObjectHeader>,
                        *const HeapObjectHeader,
                        FlatHashSetPolicy<*const HeapObjectHeader>,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetHeapObject {
    /// This overload is necessary because otherwise erase<K>(const K&) would be
    /// a better match if non-const iterator is passed as an argument.
    #[inline]
    pub unsafe fn erase(this: *mut Self, it: RawHashSetIteratorHeapObject) {
        RawHashSetIteratorHeapObject::assert_is_full(&raw const it, c"erase()".as_ptr());
        Self::destroy_with_slot(this, it.slot());
        Self::erase_meta_only(this, RawHashSetConstIteratorHeapObject::new(it));
    }

    #[inline]
    pub unsafe fn construct_piecewise_construct_t(
        this: *mut Self,
        slot: *mut MapSlotTypeHeapObject,
        args: *const piecewise_construct_t,
        args_3: *mut tuple<*const TaggedHeapObject>,
        args_4: *mut tuple_5,
    ) {
        let mut alloc_ = allocator::<PairHeapObjectTaggedConstHeapObject>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicyHeapObject>::construct_heap_object(
            &raw mut alloc_,
            slot,
            args,
            args_3,
            args_4,
        );
    }

    #[inline]
    pub unsafe fn destroy_with_slot(this: *mut Self, slot: *mut MapSlotTypeHeapObject) {
        let mut alloc_ = allocator::<PairHeapObjectTaggedConstHeapObject>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicyHeapObject>::destroy::<
            allocator<PairHeapObjectTaggedConstHeapObject>,
            MapSlotTypeHeapObject,
        >(&raw mut alloc_, slot);
    }

    #[inline]
    pub unsafe fn transfer_heap_object(
        this: *mut Self,
        to: *mut MapSlotTypeHeapObject,
        from: *mut MapSlotTypeHeapObject,
    ) {
        let mut alloc_ = allocator::<PairHeapObjectTaggedConstHeapObject>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicyHeapObject>::transfer_pair_allocator_ptr_2::<8, { INLINE_SIZE_1 }>(
            &raw mut alloc_,
            to,
            from,
        );
    }

    #[inline]
    pub unsafe fn destructor_impl_heap_object(this: *mut Self) {
        if swisstable_generations_enabled() && Self::maybe_invalid_capacity(this).is_moved_from() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        destruct::<false>(Self::common(this), Self::get_dtor_policy_heap_object());
    }

    /// Erases, but does not destroy, the value pointed to by `it`.
    ///
    /// This merely updates the pertinent control byte. This can be used in
    /// conjunction with Policy::transfer to move the object to another place.
    #[inline]
    pub unsafe fn erase_meta_only(this: *mut Self, it: RawHashSetConstIteratorHeapObject) {
        if Self::is_small(this) {
            Self::erase_meta_only_small(this);
            return;
        }
        Self::erase_meta_only_large(this, it);
    }

    #[inline]
    pub unsafe fn erase_meta_only_small(this: *mut Self) {
        erase_meta_only_small(
            Self::common(this),
            Self::soo_enabled::<MapSlotTypeHeapObject>(),
            size_of::<MapSlotTypeHeapObject>(),
        );
    }

    #[inline]
    pub unsafe fn erase_meta_only_large(this: *mut Self, it: RawHashSetConstIteratorHeapObject) {
        // `it` can be non-iterable iterator, so we can't use
        // it.control().
        erase_meta_only_large(
            Self::common(this),
            rt::ptr_diff(it.slot(), Self::slot_array::<MapSlotTypeHeapObject>(this, Self::capacity(this))) as usize,
            size_of::<MapSlotTypeHeapObject>(),
        );
    }

    #[inline(always)]
    pub unsafe fn hash_of_heap_object(this: *const Self, key: TaggedHeapObject) -> usize {
        HashElementObjectHasher::new_2(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed())
            .call_heap_object_object_hasher(key)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_heap_object(
        this: *mut Self,
        key: *const TaggedHeapObject,
    ) -> pair<*mut MapSlotTypeHeapObject, bool> {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<MapSlotTypeHeapObject>(this);
            if Self::equal_to::<
                TaggedHeapObject,
                MapSlotTypeHeapObject,
                PairHeapObjectTaggedConstHeapObject,
                FlatHashMapPolicyBase,
            >(this, *key, a)
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeHeapObject>(this), false);
            }
        }
        let mut hash_key: HashKeyHeapObject = {
            let mut v = rt::room!(HashKeyHeapObject);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<MapSlotTypeHeapObject>(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyHeapObject::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn emplace_at_piecewise_construct_t(
        this: *mut Self,
        slot: *mut MapSlotTypeHeapObject,
        args: *const piecewise_construct_t,
        args_3: *mut tuple<*const TaggedHeapObject>,
        args_4: *mut tuple_5,
    ) {
        Self::construct_piecewise_construct_t(this, slot, args, args_3, args_4);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<MapSlotTypeHeapObject>(src);
        let mut dst_slot = Self::to_slot::<MapSlotTypeHeapObject>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_heap_object(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot(h, Self::to_slot::<MapSlotTypeHeapObject>(slot));
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashMapPolicyHeapObject>::destroy_is_trivial() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl)
        }
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<MapSlotTypeHeapObject>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeHeapObject>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr_2::<
                        MapSlotTypeHeapObject,
                        PairHeapObjectTaggedConstHeapObject,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_heap_object(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }

    #[inline]
    pub unsafe fn get_dtor_policy_heap_object() -> *const DtorPolicy { DtorPolicy::get_ref::<Self>() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawHashSetMergeClosure {
    pub this_: *mut raw_hash_set<FlatHashSetPolicy<i32>>,
}

impl RawHashSetMergeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, src_slot: *mut i32) -> bool {
        hash_policy_traits::<FlatHashSetPolicy<i32>>::apply_i32_insert_slot(
            &mut InsertSlot { s: (*this).this_, slot: src_slot },
            common_policy_traits::<FlatHashSetPolicy<i32>>::element::<i32, i32, FlatHashSetPolicy<i32>>(src_slot),
        )
        .second
    }
}

impl RawHashSetHeapEntryU32 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, n: usize) {
        if n > Self::default_capacity::<map_slot_type<u32, *mut HeapEntry>>() {
            reserve_table_to_fit_new_size(Self::common(this), Self::get_policy_functions(), n);
        }
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<u32, *mut HeapEntry>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<u32, *mut HeapEntry>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<u32, *mut HeapEntry>,
                        Hash<u32>,
                        pair<u32, *mut HeapEntry>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetMemoryAddress {
    /// The API of find() has one extension: the type of the key argument doesn't
    /// have to be key_type. This is so called heterogeneous key support.
    #[inline]
    pub unsafe fn find_memory_address(this: *mut Self, key: *const MemoryAddress) -> RawHashSetIteratorMemoryAddress {
        if Self::is_small(this) {
            return Self::find_small_memory_address(this, key);
        }
        Self::find_large::<
            *const MemoryAddress,
            map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>,
            MemoryAddress,
            FlatHashMapPolicyBase,
        >(this, key)
    }

    /// TODO(b/289225379): consider having a helper class that has the impls for
    /// SOO functionality.
    #[inline(always)]
    pub unsafe fn find_small_memory_address(
        this: *mut Self,
        key: *const MemoryAddress,
    ) -> RawHashSetIteratorMemoryAddress {
        if Self::empty_when_small(this)
            || !Self::equal_to::<
                *const MemoryAddress,
                map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>,
                MemoryAddress,
                FlatHashMapPolicyBase,
            >(
                this, key, Self::single_slot::<map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>>(this)
            )
        {
            Self::end::<map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>>(this)
        } else {
            Self::single_iterator::<map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>>(this)
        }
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr_memory_address(
        this: *const Self,
        slot: *mut map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>,
    ) -> usize {
        HashPolicyTraitsOpIndex::apply_flat_hash_map_policy::<
            HashElementMemoryAddress,
            usize,
            *const MemoryAddress,
            *mut SnapshotTableKeyKeyDataOpIndex,
        >(
            &mut HashElementMemoryAddress::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            CommonPolicyTraitsOpIndex::element::<
                map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>,
                pair<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>,
                FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>,
            >(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn to_slot_op_index_snapshot_table_key(
        buf: *mut rt::c_void,
    ) -> *mut map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex> {
        buf as *mut map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_memory_address(
        this: *mut Self,
        key: *const MemoryAddress,
    ) -> PairMemoryAddress {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *const MemoryAddress,
                map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>,
                MemoryAddress,
                FlatHashMapPolicyBase,
            >(
                this, key, Self::single_slot::<map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>>(this)
            ) {
                return PairMemoryAddress::with_u1(
                    Self::single_slot::<map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyMemoryAddress = {
            let mut v = rt::room!(HashKeyMemoryAddress);
            _ = *Self::hash_ref(this);
            v.key = key;
            v
        };
        PairMemoryAddress::with_u1(
            Self::to_slot_op_index_snapshot_table_key(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyMemoryAddress::get_hash),
            )),
            true,
        )
    }

    /// Attempts to find `key` in the table; if it isn't found, returns an iterator
    /// where the value can be inserted into, with the control byte already set to
    /// `key`'s H2. Returns a bool indicating whether an insertion can take place.
    #[inline]
    pub unsafe fn find_or_prepare_insert_memory_address(
        this: *mut Self,
        key: *const MemoryAddress,
    ) -> PairMemoryAddress {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_memory_address(this, key)
        } else {
            Self::find_or_prepare_insert_large::<
                *const MemoryAddress,
                map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>,
                MemoryAddress,
                FlatHashMapPolicyBase,
            >(this, key)
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_op_index_snapshot_table_key(old_slots);
        let new_ctrl = (*common).control();
        let new_slots =
            Self::slot_array::<map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr_memory_address(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_ptr_3::<true>(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetMutablePage {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        slot: *mut map_slot_type<*mut MutablePage, UniquePtrTypedSlots>,
        args: *const *mut MutablePage,
        args_3: *mut UniquePtrTypedSlots,
    ) {
        let mut alloc_ = AllocatorMutablePageTypedSlots::new::<i8>(*Self::char_alloc_ref(this));
        CommonPolicyTraitsTypedSlots::construct_pair_allocator::<*mut MutablePage>(&raw mut alloc_, slot, args, args_3);
    }

    #[inline]
    pub unsafe fn destroy_with_slot_mutable_page(
        this: *mut Self,
        slot: *mut map_slot_type<*mut MutablePage, UniquePtrTypedSlots>,
    ) {
        let mut alloc_ = AllocatorMutablePageTypedSlots::new::<i8>(*Self::char_alloc_ref(this));
        CommonPolicyTraitsTypedSlots::destroy::<
            AllocatorMutablePageTypedSlots,
            map_slot_type<*mut MutablePage, UniquePtrTypedSlots>,
        >(&raw mut alloc_, slot);
    }

    #[inline]
    pub unsafe fn transfer_mutable_page(
        this: *mut Self,
        to: *mut map_slot_type<*mut MutablePage, UniquePtrTypedSlots>,
        from: *mut map_slot_type<*mut MutablePage, UniquePtrTypedSlots>,
    ) {
        let mut alloc_ = AllocatorMutablePageTypedSlots::new::<i8>(*Self::char_alloc_ref(this));
        CommonPolicyTraitsTypedSlots::transfer::<
            AllocatorMutablePageTypedSlots,
            map_slot_type<*mut MutablePage, UniquePtrTypedSlots>,
            FlatHashMapPolicy<*mut MutablePage, UniquePtrTypedSlots>,
            false,
        >(&raw mut alloc_, to, from);
    }

    #[inline(always)]
    pub unsafe fn hash_of_mutable_page(this: *const Self, key: *mut MutablePage) -> usize {
        HashElementMutablePage::new_2(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed())
            .call_mutable_page_mutable_page_ptr_hash(key)
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr_mutable_page(
        this: *const Self,
        slot: *mut map_slot_type<*mut MutablePage, UniquePtrTypedSlots>,
    ) -> usize {
        HashPolicyTraitsTypedSlots::apply::<
            HashElementMutablePage,
            *mut pair<*mut MutablePage, UniquePtrTypedSlots>,
            usize,
            FlatHashMapPolicyBase,
            HashElementMutablePage,
            *mut pair<*mut MutablePage, UniquePtrTypedSlots>,
        >(
            HashElementMutablePage::new_2(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            CommonPolicyTraitsTypedSlots::element::<
                map_slot_type<*mut MutablePage, UniquePtrTypedSlots>,
                pair<*mut MutablePage, UniquePtrTypedSlots>,
                FlatHashMapPolicy<*mut MutablePage, UniquePtrTypedSlots>,
            >(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_mutable_page(
        this: *mut Self,
        key: *const *mut MutablePage,
    ) -> PairMutablePagePtrMapSlotTypePtr {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<map_slot_type<*mut MutablePage, UniquePtrTypedSlots>>(this);
            if Self::equal_to::<
                *mut MutablePage,
                map_slot_type<*mut MutablePage, UniquePtrTypedSlots>,
                *mut MutablePage,
                HashEqEq<*mut MutablePage>,
                pair<*mut MutablePage, UniquePtrTypedSlots>,
                FlatHashMapPolicy<*mut MutablePage, UniquePtrTypedSlots>,
                FlatHashMapPolicyBase,
            >(this, *key, a)
            {
                return PairMutablePagePtrMapSlotTypePtr::with_u1(
                    Self::single_slot::<map_slot_type<*mut MutablePage, UniquePtrTypedSlots>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyMutablePage = {
            let mut v = rt::room!(HashKeyMutablePage);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        PairMutablePagePtrMapSlotTypePtr::with_u1(
            Self::to_slot::<map_slot_type<*mut MutablePage, UniquePtrTypedSlots>>(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyMutablePage::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<map_slot_type<*mut MutablePage, UniquePtrTypedSlots>>(src);
        let mut dst_slot = Self::to_slot::<map_slot_type<*mut MutablePage, UniquePtrTypedSlots>>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_mutable_page(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot_mutable_page(
            h,
            Self::to_slot::<map_slot_type<*mut MutablePage, UniquePtrTypedSlots>>(slot),
        );
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if CommonPolicyTraitsTypedSlots::destroy_is_trivial() { None } else { Some(Self::destroy_slot_fn_impl) }
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<*mut MutablePage, UniquePtrTypedSlots>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*mut MutablePage, UniquePtrTypedSlots>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr_mutable_page(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_mutable_page(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl raw_hash_set<FlatHashMapPolicyHeapEntry> {
    #[inline]
    pub unsafe fn destroy_with_slot_heap_entry(this: *mut Self, slot: *mut MapSlotTypeHeapEntry) {
        let mut alloc_ = allocator::<PairStringBasicStringConstHeapEntry>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicyHeapEntry>::destroy_string(&raw mut alloc_, slot);
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_flat_hash_map_policy(
        this: *mut Self,
        key: *const *const i8,
    ) -> pair<*mut MapSlotTypeHeapEntry, bool> {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<MapSlotTypeHeapEntry>(this);
            if Self::equal_to_2::<
                *const i8,
                MapSlotTypeHeapEntry,
                StringEq,
                PairStringBasicStringConstHeapEntry,
                FlatHashMapPolicyBase,
            >(this, *key, a)
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeHeapEntry>(this), false);
            }
        }
        let mut hash_key: HashKeyStr = {
            let mut v = rt::room!(HashKeyStr);
            _ = *Self::hash_ref::<StringHash>(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<MapSlotTypeHeapEntry>(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStr::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_string_flat_hash_map_policy(
        this: *mut Self,
        key: *const *const i8,
    ) -> pair<*mut MapSlotTypeHeapEntry, bool> {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_string_flat_hash_map_policy(this, key)
        } else {
            Self::find_or_prepare_insert_large::<
                basic_string_view<i8, CharTraitsI8>,
                MapSlotTypeHeapEntry,
                StringHash,
                basic_string_view<i8, CharTraitsI8>,
                PairStringBasicStringConstHeapEntry,
                FlatHashMapPolicyBase,
            >(this, basic_string_view::<i8, CharTraitsI8>::from_s(*key))
        }
    }

    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<MapSlotTypeHeapEntry>(src);
        let mut dst_slot = Self::to_slot::<MapSlotTypeHeapEntry>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_string_map_slot_type_ptr(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot_heap_entry(h, Self::to_slot::<MapSlotTypeHeapEntry>(slot));
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<MapSlotTypeHeapEntry>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeHeapEntry>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr_string(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_string_map_slot_type_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetBlockIndex {
    #[inline]
    pub unsafe fn destroy_with_slot(this: *mut Self, slot: *mut MapSlotTypeVariable) {
        let mut alloc_ = ZoneAllocator::<PairBlockIndex>::from_other::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicyVariable>::destroy::<ZoneAllocator<PairBlockIndex>, MapSlotTypeVariable>(
            &raw mut alloc_,
            slot,
        );
    }

    #[inline]
    pub unsafe fn transfer_block_index(this: *mut Self, to: *mut MapSlotTypeVariable, from: *mut MapSlotTypeVariable) {
        let mut alloc_ = ZoneAllocator::<PairBlockIndex>::from_other::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicyVariable>::transfer_block_index(&raw mut alloc_, to, from);
    }

    #[inline(always)]
    pub unsafe fn to_slot_variable(buf: *mut rt::c_void) -> *mut MapSlotTypeVariable { buf as *mut MapSlotTypeVariable }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_block_index(
        this: *mut Self,
        key: *const BlockIndex,
    ) -> pair<*mut MapSlotTypeVariable, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<BlockIndex, MapSlotTypeVariable, BlockIndex, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<MapSlotTypeVariable>(this),
            ) {
                return pair::with_u1(Self::single_slot::<MapSlotTypeVariable>(this), false);
            }
        }
        let mut hash_key: HashKeyBlockIndex = {
            let mut v = rt::room!(HashKeyBlockIndex);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_variable(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBlockIndex::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot_variable(src);
        let mut dst_slot = Self::to_slot_variable(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_block_index(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot(h, Self::to_slot_variable(slot));
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_variable(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeVariable>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<MapSlotTypeVariable, FlatHashMapPolicyBase>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_block_index(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetRegallocLoopInfo {
    #[inline]
    pub unsafe fn transfer_u32(
        this: *mut Self,
        to: *mut map_slot_type<u32, RegallocLoopInfo>,
        from: *mut map_slot_type<u32, RegallocLoopInfo>,
    ) {
        let mut alloc_ = AllocatorU32PairRegallocLoopInfo::new::<i8>(*Self::char_alloc_ref(this));
        CommonPolicyTraitsRegallocLoopInfo::transfer_u32_flat_hash_map_policy(&raw mut alloc_, to, from);
    }

    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<map_slot_type<u32, RegallocLoopInfo>>(src);
        let mut dst_slot = Self::to_slot::<map_slot_type<u32, RegallocLoopInfo>>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_u32(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<u32, RegallocLoopInfo>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<u32, RegallocLoopInfo>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<u32, RegallocLoopInfo>,
                        Hash<u32>,
                        pair<u32, RegallocLoopInfo>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_u32(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetNone {
    #[inline]
    pub unsafe fn transfer_none(this: *mut Self, to: *mut V<None_>, from: *mut V<None_>) {
        let mut alloc_ = ZoneAllocator::<V<None_>>::from_other::<i8>(*Self::char_alloc_ref(this));
        CommonPolicyTraitsNone::transfer_ptr_2::<ZoneAllocator<V<None_>>>(&raw mut alloc_, to, from);
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_none(this: *mut Self, key: *const V<None_>) -> PairNone {
        let mut slot = Self::single_slot::<V<None_>>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return PairNone::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<V<None_>, V<None_>, V<None_>, FlatHashSetPolicy<V<None_>>>(this, *key, slot) {
            return PairNone::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyNone = {
            let mut v = rt::room!(HashKeyNone);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyNone::get_hash),
            force_sampling,
        ));
        PairNone::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<V<None_>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<V<None_>, FlatHashSetPolicy<V<None_>>>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_none(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetU32ZoneAllocator {
    #[inline(always)]
    pub unsafe fn hash_of_ptr_u32(this: *const Self, slot: *mut u32) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<u32>>::apply_u32(
            &mut HashElementU32::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            common_policy_traits::<FlatHashSetPolicy<u32>>::element::<u32, u32, FlatHashSetPolicy<u32>>(slot),
        )
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashSetPolicy<u32>>::destroy_is_trivial() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl)
        }
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<u32>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr_u32(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetAstRawString {
    #[inline(always)]
    pub unsafe fn to_slot_i32(buf: *mut rt::c_void) -> *mut map_slot_type<*const AstRawString, i32> {
        buf as *mut map_slot_type<*const AstRawString, i32>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_ast_raw_string(
        this: *mut Self,
        key: *const *const AstRawString,
    ) -> PairAstRawStringPtrMapSlotTypePtr {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *const AstRawString,
                map_slot_type<*const AstRawString, i32>,
                *const AstRawString,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<map_slot_type<*const AstRawString, i32>>(this))
            {
                return PairAstRawStringPtrMapSlotTypePtr::with_u1(
                    Self::single_slot::<map_slot_type<*const AstRawString, i32>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyAstRawString = {
            let mut v = rt::room!(HashKeyAstRawString);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        PairAstRawStringPtrMapSlotTypePtr::with_u1(
            Self::to_slot_i32(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyAstRawString::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_i32(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*const AstRawString, i32>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<map_slot_type<*const AstRawString, i32>, FlatHashMapPolicyBase>(
                        set, old_slot,
                    );
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetInstruction {
    #[inline(always)]
    pub unsafe fn to_slot_source_position(
        buf: *mut rt::c_void,
    ) -> *mut map_slot_type<*const Instruction, SourcePosition> {
        buf as *mut map_slot_type<*const Instruction, SourcePosition>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_instruction(
        this: *mut Self,
        key: *const *const Instruction,
    ) -> PairInstruction {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *const Instruction,
                map_slot_type<*const Instruction, SourcePosition>,
                *const Instruction,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<map_slot_type<*const Instruction, SourcePosition>>(this))
            {
                return PairInstruction::with_u1(
                    Self::single_slot::<map_slot_type<*const Instruction, SourcePosition>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInstruction = {
            let mut v = rt::room!(HashKeyInstruction);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        PairInstruction::with_u1(
            Self::to_slot_source_position(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInstruction::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_source_position(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*const Instruction, SourcePosition>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<*const Instruction, SourcePosition>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetAllocateOpAllocateOp {
    #[inline(always)]
    pub unsafe fn to_slot_allocate_op(
        buf: *mut rt::c_void,
    ) -> *mut map_slot_type<*const AllocateOp, *const AllocateOp> {
        buf as *mut map_slot_type<*const AllocateOp, *const AllocateOp>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_allocate_op(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*const AllocateOp, *const AllocateOp>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<*const AllocateOp, *const AllocateOp>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetAllocateOpU32 {
    #[inline(always)]
    pub unsafe fn to_slot_u32(buf: *mut rt::c_void) -> *mut map_slot_type<*const AllocateOp, u32> {
        buf as *mut map_slot_type<*const AllocateOp, u32>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_u32(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*const AllocateOp, u32>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<map_slot_type<*const AllocateOp, u32>, FlatHashMapPolicyBase>(
                        set, old_slot,
                    );
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock {
    #[inline(always)]
    pub unsafe fn to_slot_basic_block(
        buf: *mut rt::c_void,
    ) -> *mut map_slot_type<*const BasicBlock, *const BasicBlock> {
        buf as *mut map_slot_type<*const BasicBlock, *const BasicBlock>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_basic_block_basic_block_ptr_flat_hash_map_policy(
        this: *mut Self,
        key: *const *const BasicBlock,
    ) -> PairBasicBlockPtrMapSlotTypePtr {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *const BasicBlock,
                map_slot_type<*const BasicBlock, *const BasicBlock>,
                *const BasicBlock,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<map_slot_type<*const BasicBlock, *const BasicBlock>>(this))
            {
                return PairBasicBlockPtrMapSlotTypePtr::with_u1(
                    Self::single_slot::<map_slot_type<*const BasicBlock, *const BasicBlock>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBasicBlock = {
            let mut v = rt::room!(HashKeyBasicBlock);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        PairBasicBlockPtrMapSlotTypePtr::with_u1(
            Self::to_slot_basic_block(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBasicBlock::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_basic_block(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*const BasicBlock, *const BasicBlock>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<*const BasicBlock, *const BasicBlock>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetI32PairZoneAllocator {
    #[inline(always)]
    pub unsafe fn to_slot_op_index_snapshot_table_key_doubly_threaded_list(
        buf: *mut rt::c_void,
    ) -> *mut MapSlotTypeOpIndexSnapshotTableKeyDoublyThreadedList {
        buf as *mut MapSlotTypeOpIndexSnapshotTableKeyDoublyThreadedList
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_i32(
        this: *mut Self,
        key: *const i32,
    ) -> pair<*mut MapSlotTypeOpIndexSnapshotTableKeyDoublyThreadedList, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<i32, MapSlotTypeOpIndexSnapshotTableKeyDoublyThreadedList, i32, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<MapSlotTypeOpIndexSnapshotTableKeyDoublyThreadedList>(this),
            ) {
                return pair::with_u1(
                    Self::single_slot::<MapSlotTypeOpIndexSnapshotTableKeyDoublyThreadedList>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyI32I32 = {
            let mut v = rt::room!(HashKeyI32I32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_op_index_snapshot_table_key_doubly_threaded_list(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyI32I32::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot_op_index_snapshot_table_key_doubly_threaded_list(src);
        let mut dst_slot = Self::to_slot_op_index_snapshot_table_key_doubly_threaded_list(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_map_slot_type_ptr(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_op_index_snapshot_table_key_doubly_threaded_list(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeOpIndexSnapshotTableKeyDoublyThreadedList>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        MapSlotTypeOpIndexSnapshotTableKeyDoublyThreadedList,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetOpIndexPairPairZoneAllocator {
    #[inline(always)]
    pub unsafe fn to_slot_store_observability(buf: *mut rt::c_void) -> *mut MapSlotTypeStoreObservability {
        buf as *mut MapSlotTypeStoreObservability
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_op_index_pair(
        this: *mut Self,
        key: *const pair<OpIndex, i32>,
    ) -> pair<*mut MapSlotTypeStoreObservability, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                pair<OpIndex, i32>,
                MapSlotTypeStoreObservability,
                pair<OpIndex, i32>,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeStoreObservability>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeStoreObservability>(this), false);
            }
        }
        let mut hash_key: HashKeyOpIndexPair = {
            let mut v = rt::room!(HashKeyOpIndexPair);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_store_observability(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyOpIndexPair::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot_store_observability(src);
        let mut dst_slot = Self::to_slot_store_observability(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_map_slot_type_ptr_2(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_store_observability(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeStoreObservability>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<MapSlotTypeStoreObservability, FlatHashMapPolicyBase>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_ptr_2(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetU32PairZoneAllocator {
    #[inline(always)]
    pub unsafe fn to_slot_u32(buf: *mut rt::c_void) -> *mut map_slot_type<u32, u32> {
        buf as *mut map_slot_type<u32, u32>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_u32(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<u32, u32>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<map_slot_type<u32, u32>, FlatHashMapPolicyBase>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetBlock {
    #[inline(always)]
    pub unsafe fn to_slot_block_phis(buf: *mut rt::c_void) -> *mut map_slot_type<*mut Block, BlockPhis> {
        buf as *mut map_slot_type<*mut Block, BlockPhis>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_block(
        this: *mut Self,
        key: *const *mut Block,
    ) -> PairBlockPtrMapSlotTypePtr {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<*mut Block, map_slot_type<*mut Block, BlockPhis>, *mut Block, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut Block, BlockPhis>>(this),
            ) {
                return PairBlockPtrMapSlotTypePtr::with_u1(
                    Self::single_slot::<map_slot_type<*mut Block, BlockPhis>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBlock = {
            let mut v = rt::room!(HashKeyBlock);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        PairBlockPtrMapSlotTypePtr::with_u1(
            Self::to_slot_block_phis(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBlock::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot_block_phis(src);
        let mut dst_slot = Self::to_slot_block_phis(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_map_slot_type_ptr(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_block_phis(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*mut Block, BlockPhis>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash =
                        Self::hash_of_ptr::<map_slot_type<*mut Block, BlockPhis>, FlatHashMapPolicyBase>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetOpIndexPairZoneAllocatorOpIndex {
    #[inline(always)]
    pub unsafe fn to_slot_op_index_zone_vector(buf: *mut rt::c_void) -> *mut MapSlotTypeOpIndexZoneVector {
        buf as *mut MapSlotTypeOpIndexZoneVector
    }

    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot_op_index_zone_vector(src);
        let mut dst_slot = Self::to_slot_op_index_zone_vector(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_map_slot_type_ptr(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_op_index_zone_vector(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeOpIndexZoneVector>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<MapSlotTypeOpIndexZoneVector, FlatHashMapPolicyBase>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetOpIndexPairZoneAllocatorBaseData {
    #[inline(always)]
    pub unsafe fn to_slot_base_data(buf: *mut rt::c_void) -> *mut map_slot_type<OpIndex, BaseData> {
        buf as *mut map_slot_type<OpIndex, BaseData>
    }

    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot_base_data(src);
        let mut dst_slot = Self::to_slot_base_data(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_map_slot_type_ptr(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_base_data(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<OpIndex, BaseData>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash =
                        Self::hash_of_ptr::<map_slot_type<OpIndex, BaseData>, FlatHashMapPolicyBase>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetOpIndexPairZoneAllocatorBool {
    #[inline(always)]
    pub unsafe fn to_slot_bool(buf: *mut rt::c_void) -> *mut MapSlotTypeBool { buf as *mut MapSlotTypeBool }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_bool(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeBool>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<MapSlotTypeBool, FlatHashMapPolicyBase>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetOpIndexPairZoneAllocatorMapMaskAndOr {
    #[inline(always)]
    pub unsafe fn to_slot_map_mask_and_or(buf: *mut rt::c_void) -> *mut MapSlotTypeMapMaskAndOr {
        buf as *mut MapSlotTypeMapMaskAndOr
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_map_mask_and_or(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeMapMaskAndOr>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<MapSlotTypeMapMaskAndOr, FlatHashMapPolicyBase>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetOpIndexPairZoneAllocatorValueType {
    #[inline(always)]
    pub unsafe fn to_slot_value_type(buf: *mut rt::c_void) -> *mut MapSlotTypeValueType {
        buf as *mut MapSlotTypeValueType
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_value_type(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeValueType>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<MapSlotTypeValueType, FlatHashMapPolicyBase>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetOpIndexPairZoneAllocatorStringEscapeAnalysisReducerDeduplicator {
    #[inline(always)]
    pub unsafe fn to_slot_string_escape_analysis_reducer_deduplicator(
        buf: *mut rt::c_void,
    ) -> *mut map_slot_type<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator> {
        buf as *mut map_slot_type<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_string_escape_analysis_reducer_deduplicator(old_slots);
        let new_ctrl = (*common).control();
        let new_slots =
            Self::slot_array::<map_slot_type<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetBasicBlockPtrPairZoneAllocatorPhi {
    #[inline(always)]
    pub unsafe fn to_slot_phi_ptr_pair_zone_vector_ptr(
        buf: *mut rt::c_void,
    ) -> *mut map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi> {
        buf as *mut map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_phi_ptr_pair_zone_vector_ptr(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetBasicBlockPtrPairZoneAllocatorMaybeSnapshot {
    #[inline(always)]
    pub unsafe fn to_slot_maybe_snapshot(buf: *mut rt::c_void) -> *mut MapSlotTypeMaybeSnapshot {
        buf as *mut MapSlotTypeMaybeSnapshot
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_maybe_snapshot(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeMaybeSnapshot>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<MapSlotTypeMaybeSnapshot, FlatHashMapPolicyBase>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock_2 {
    #[inline(always)]
    pub unsafe fn to_slot_basic_block(buf: *mut rt::c_void) -> *mut map_slot_type<*mut BasicBlock, *mut BasicBlock> {
        buf as *mut map_slot_type<*mut BasicBlock, *mut BasicBlock>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_basic_block(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*mut BasicBlock, *mut BasicBlock>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<*mut BasicBlock, *mut BasicBlock>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetDeoptFramePtrPairZoneAllocator {
    #[inline(always)]
    pub unsafe fn to_slot_register(buf: *mut rt::c_void) -> *mut MapSlotTypeRegister { buf as *mut MapSlotTypeRegister }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_deopt_frame(
        this: *mut Self,
        key: *const *mut DeoptFrame,
    ) -> pair<*mut MapSlotTypeRegister, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<*mut DeoptFrame, MapSlotTypeRegister, *mut DeoptFrame, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<MapSlotTypeRegister>(this),
            ) {
                return pair::with_u1(Self::single_slot::<MapSlotTypeRegister>(this), false);
            }
        }
        let mut hash_key: HashKeyDeoptFrame = {
            let mut v = rt::room!(HashKeyDeoptFrame);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_register(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyDeoptFrame::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot_register(src);
        let mut dst_slot = Self::to_slot_register(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_map_slot_type_ptr_2(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashMapPolicyRegister>::destroy_is_trivial() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl)
        }
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_register(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeRegister>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<MapSlotTypeRegister, FlatHashMapPolicyBase>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_ptr_2(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetInlinedAllocationBasicBlock {
    #[inline(always)]
    pub unsafe fn to_slot_basic_block(
        buf: *mut rt::c_void,
    ) -> *mut map_slot_type<*mut InlinedAllocation, *mut BasicBlock> {
        buf as *mut map_slot_type<*mut InlinedAllocation, *mut BasicBlock>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_basic_block(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*mut InlinedAllocation, *mut BasicBlock>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<*mut InlinedAllocation, *mut BasicBlock>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetInlinedAllocationCandidateStatus {
    #[inline(always)]
    pub unsafe fn to_slot_candidate_status(
        buf: *mut rt::c_void,
    ) -> *mut map_slot_type<*mut InlinedAllocation, CandidateStatus> {
        buf as *mut map_slot_type<*mut InlinedAllocation, CandidateStatus>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_candidate_status(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*mut InlinedAllocation, CandidateStatus>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<*mut InlinedAllocation, CandidateStatus>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetLoadTaggedField {
    #[inline(always)]
    pub unsafe fn to_slot_value_node_ptr(
        buf: *mut rt::c_void,
    ) -> *mut map_slot_type<*mut LoadTaggedField, *mut ValueNode> {
        buf as *mut map_slot_type<*mut LoadTaggedField, *mut ValueNode>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_tagged_field(
        this: *mut Self,
        key: *const *mut LoadTaggedField,
    ) -> PairLoadTaggedField {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadTaggedField,
                map_slot_type<*mut LoadTaggedField, *mut ValueNode>,
                *mut LoadTaggedField,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<map_slot_type<*mut LoadTaggedField, *mut ValueNode>>(this))
            {
                return PairLoadTaggedField::with_u1(
                    Self::single_slot::<map_slot_type<*mut LoadTaggedField, *mut ValueNode>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadTaggedField = {
            let mut v = rt::room!(HashKeyLoadTaggedField);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        PairLoadTaggedField::with_u1(
            Self::to_slot_value_node_ptr(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadTaggedField::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_value_node_ptr(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*mut LoadTaggedField, *mut ValueNode>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<*mut LoadTaggedField, *mut ValueNode>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetNodeBase {
    #[inline(always)]
    pub unsafe fn to_slot_snapshot_table_snapshot(
        buf: *mut rt::c_void,
    ) -> *mut MapSlotTypeSnapshotTableSnapshotNodeBase {
        buf as *mut MapSlotTypeSnapshotTableSnapshotNodeBase
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_abort(
        this: *mut Self,
        key: *const *mut Abort,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<*mut Abort, MapSlotTypeSnapshotTableSnapshotNodeBase, *mut Abort, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this),
            ) {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyAbort = {
            let mut v = rt::room!(HashKeyAbort);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyAbort::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_allocate_elements_array(
        this: *mut Self,
        key: *const *mut AllocateElementsArray,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut AllocateElementsArray,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut AllocateElementsArray,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyAllocateElementsArray = {
            let mut v = rt::room!(HashKeyAllocateElementsArray);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyAllocateElementsArray::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_allocation_block(
        this: *mut Self,
        key: *const *mut AllocationBlock,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut AllocationBlock,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut AllocationBlock,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyAllocationBlock = {
            let mut v = rt::room!(HashKeyAllocationBlock);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyAllocationBlock::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_arguments_elements(
        this: *mut Self,
        key: *const *mut ArgumentsElements,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ArgumentsElements,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ArgumentsElements,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyArgumentsElements = {
            let mut v = rt::room!(HashKeyArgumentsElements);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyArgumentsElements::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_arguments_length(
        this: *mut Self,
        key: *const *mut ArgumentsLength,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ArgumentsLength,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ArgumentsLength,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyArgumentsLength = {
            let mut v = rt::room!(HashKeyArgumentsLength);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyArgumentsLength::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_assert_int32(
        this: *mut Self,
        key: *const *mut AssertInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut AssertInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut AssertInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyAssertInt32 = {
            let mut v = rt::room!(HashKeyAssertInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyAssertInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_assert_peeled(
        this: *mut Self,
        key: *const *mut AssertPeeled,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut AssertPeeled,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut AssertPeeled,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyAssertPeeled = {
            let mut v = rt::room!(HashKeyAssertPeeled);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyAssertPeeled::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_assert_range_float64(
        this: *mut Self,
        key: *const *mut AssertRangeFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut AssertRangeFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut AssertRangeFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyAssertRangeFloat64 = {
            let mut v = rt::room!(HashKeyAssertRangeFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyAssertRangeFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_assert_range_int32(
        this: *mut Self,
        key: *const *mut AssertRangeInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut AssertRangeInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut AssertRangeInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyAssertRangeInt32 = {
            let mut v = rt::room!(HashKeyAssertRangeInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyAssertRangeInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_assume_map(
        this: *mut Self,
        key: *const *mut AssumeMap,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut AssumeMap,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut AssumeMap,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyAssumeMap = {
            let mut v = rt::room!(HashKeyAssumeMap);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyAssumeMap::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_assume_type(
        this: *mut Self,
        key: *const *mut AssumeType,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut AssumeType,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut AssumeType,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyAssumeType = {
            let mut v = rt::room!(HashKeyAssumeType);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyAssumeType::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_bigint_binary_operation(
        this: *mut Self,
        key: *const *mut BigIntBinaryOperation,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BigIntBinaryOperation,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BigIntBinaryOperation,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBigIntBinaryOperation = {
            let mut v = rt::room!(HashKeyBigIntBinaryOperation);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBigIntBinaryOperation::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_bigint_compare(
        this: *mut Self,
        key: *const *mut BigIntCompare,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BigIntCompare,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BigIntCompare,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBigIntCompare = {
            let mut v = rt::room!(HashKeyBigIntCompare);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBigIntCompare::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_bigint_negate(
        this: *mut Self,
        key: *const *mut BigIntNegate,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BigIntNegate,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BigIntNegate,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBigIntNegate = {
            let mut v = rt::room!(HashKeyBigIntNegate);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBigIntNegate::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_float64_compare(
        this: *mut Self,
        key: *const *mut BranchIfFloat64Compare,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfFloat64Compare,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BranchIfFloat64Compare,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBranchIfFloat64Compare = {
            let mut v = rt::room!(HashKeyBranchIfFloat64Compare);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBranchIfFloat64Compare::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_float64_is_hole(
        this: *mut Self,
        key: *const *mut BranchIfFloat64IsHole,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfFloat64IsHole,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BranchIfFloat64IsHole,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBranchIfFloat64IsHole = {
            let mut v = rt::room!(HashKeyBranchIfFloat64IsHole);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBranchIfFloat64IsHole::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_float64_is_undefined_or_hole(
        this: *mut Self,
        key: *const *mut BranchIfFloat64IsUndefinedOrHole,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfFloat64IsUndefinedOrHole,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BranchIfFloat64IsUndefinedOrHole,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBranchIfFloat64IsUndefinedOrHole = {
            let mut v = rt::room!(HashKeyBranchIfFloat64IsUndefinedOrHole);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBranchIfFloat64IsUndefinedOrHole::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_float64_to_boolean_true(
        this: *mut Self,
        key: *const *mut BranchIfFloat64ToBooleanTrue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfFloat64ToBooleanTrue,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BranchIfFloat64ToBooleanTrue,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBranchIfFloat64ToBooleanTrue = {
            let mut v = rt::room!(HashKeyBranchIfFloat64ToBooleanTrue);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBranchIfFloat64ToBooleanTrue::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_holey_float64_to_boolean_true(
        this: *mut Self,
        key: *const *mut BranchIfHoleyFloat64ToBooleanTrue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfHoleyFloat64ToBooleanTrue,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BranchIfHoleyFloat64ToBooleanTrue,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBranchIfHoleyFloat64ToBooleanTrue = {
            let mut v = rt::room!(HashKeyBranchIfHoleyFloat64ToBooleanTrue);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBranchIfHoleyFloat64ToBooleanTrue::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_int32_bitwise_and_non_zero(
        this: *mut Self,
        key: *const *mut BranchIfInt32BitwiseAndNonZero,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfInt32BitwiseAndNonZero,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BranchIfInt32BitwiseAndNonZero,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBranchIfInt32BitwiseAndNonZero = {
            let mut v = rt::room!(HashKeyBranchIfInt32BitwiseAndNonZero);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBranchIfInt32BitwiseAndNonZero::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_int32_compare(
        this: *mut Self,
        key: *const *mut BranchIfInt32Compare,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfInt32Compare,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BranchIfInt32Compare,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBranchIfInt32Compare = {
            let mut v = rt::room!(HashKeyBranchIfInt32Compare);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBranchIfInt32Compare::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_int32_to_boolean_true(
        this: *mut Self,
        key: *const *mut BranchIfInt32ToBooleanTrue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfInt32ToBooleanTrue,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BranchIfInt32ToBooleanTrue,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBranchIfInt32ToBooleanTrue = {
            let mut v = rt::room!(HashKeyBranchIfInt32ToBooleanTrue);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBranchIfInt32ToBooleanTrue::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_int_ptr_to_boolean_true(
        this: *mut Self,
        key: *const *mut BranchIfIntPtrToBooleanTrue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfIntPtrToBooleanTrue,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BranchIfIntPtrToBooleanTrue,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBranchIfIntPtrToBooleanTrue = {
            let mut v = rt::room!(HashKeyBranchIfIntPtrToBooleanTrue);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBranchIfIntPtrToBooleanTrue::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_js_receiver(
        this: *mut Self,
        key: *const *mut BranchIfJSReceiver,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfJSReceiver,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BranchIfJSReceiver,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBranchIfJSReceiver = {
            let mut v = rt::room!(HashKeyBranchIfJSReceiver);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBranchIfJSReceiver::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_reference_equal(
        this: *mut Self,
        key: *const *mut BranchIfReferenceEqual,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfReferenceEqual,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BranchIfReferenceEqual,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBranchIfReferenceEqual = {
            let mut v = rt::room!(HashKeyBranchIfReferenceEqual);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBranchIfReferenceEqual::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_root_constant(
        this: *mut Self,
        key: *const *mut BranchIfRootConstant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfRootConstant,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BranchIfRootConstant,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBranchIfRootConstant = {
            let mut v = rt::room!(HashKeyBranchIfRootConstant);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBranchIfRootConstant::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_smi(
        this: *mut Self,
        key: *const *mut BranchIfSmi,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfSmi,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BranchIfSmi,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBranchIfSmi = {
            let mut v = rt::room!(HashKeyBranchIfSmi);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBranchIfSmi::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_to_boolean_true(
        this: *mut Self,
        key: *const *mut BranchIfToBooleanTrue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfToBooleanTrue,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BranchIfToBooleanTrue,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBranchIfToBooleanTrue = {
            let mut v = rt::room!(HashKeyBranchIfToBooleanTrue);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBranchIfToBooleanTrue::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_typed_array_bounds(
        this: *mut Self,
        key: *const *mut BranchIfTypedArrayBounds,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfTypedArrayBounds,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BranchIfTypedArrayBounds,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBranchIfTypedArrayBounds = {
            let mut v = rt::room!(HashKeyBranchIfTypedArrayBounds);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBranchIfTypedArrayBounds::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_uint32_compare(
        this: *mut Self,
        key: *const *mut BranchIfUint32Compare,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfUint32Compare,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BranchIfUint32Compare,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBranchIfUint32Compare = {
            let mut v = rt::room!(HashKeyBranchIfUint32Compare);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBranchIfUint32Compare::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_undefined_or_null(
        this: *mut Self,
        key: *const *mut BranchIfUndefinedOrNull,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfUndefinedOrNull,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BranchIfUndefinedOrNull,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBranchIfUndefinedOrNull = {
            let mut v = rt::room!(HashKeyBranchIfUndefinedOrNull);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBranchIfUndefinedOrNull::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_undetectable(
        this: *mut Self,
        key: *const *mut BranchIfUndetectable,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfUndetectable,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BranchIfUndetectable,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBranchIfUndetectable = {
            let mut v = rt::room!(HashKeyBranchIfUndetectable);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBranchIfUndetectable::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_builtin_string_from_char_code(
        this: *mut Self,
        key: *const *mut BuiltinStringFromCharCode,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BuiltinStringFromCharCode,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BuiltinStringFromCharCode,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBuiltinStringFromCharCode = {
            let mut v = rt::room!(HashKeyBuiltinStringFromCharCode);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBuiltinStringFromCharCode::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_builtin_string_prototype_char_code_or_code_point_at(
        this: *mut Self,
        key: *const *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt = {
            let mut v = rt::room!(HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call(
        this: *mut Self,
        key: *const *mut Call,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<*mut Call, MapSlotTypeSnapshotTableSnapshotNodeBase, *mut Call, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this),
            ) {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCall = {
            let mut v = rt::room!(HashKeyCall);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCall::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call_builtin(
        this: *mut Self,
        key: *const *mut CallBuiltin,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CallBuiltin,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CallBuiltin,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCallBuiltin = {
            let mut v = rt::room!(HashKeyCallBuiltin);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCallBuiltin::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call_forward_varargs(
        this: *mut Self,
        key: *const *mut CallForwardVarargs,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CallForwardVarargs,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CallForwardVarargs,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCallForwardVarargs = {
            let mut v = rt::room!(HashKeyCallForwardVarargs);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCallForwardVarargs::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call_known_api_function(
        this: *mut Self,
        key: *const *mut CallKnownApiFunction,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CallKnownApiFunction,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CallKnownApiFunction,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCallKnownApiFunction = {
            let mut v = rt::room!(HashKeyCallKnownApiFunction);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCallKnownApiFunction::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call_known_builtin(
        this: *mut Self,
        key: *const *mut CallKnownBuiltin,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CallKnownBuiltin,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CallKnownBuiltin,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCallKnownBuiltin = {
            let mut v = rt::room!(HashKeyCallKnownBuiltin);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCallKnownBuiltin::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call_known_js_function(
        this: *mut Self,
        key: *const *mut CallKnownJSFunction,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CallKnownJSFunction,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CallKnownJSFunction,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCallKnownJSFunction = {
            let mut v = rt::room!(HashKeyCallKnownJSFunction);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCallKnownJSFunction::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call_runtime(
        this: *mut Self,
        key: *const *mut CallRuntime,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CallRuntime,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CallRuntime,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCallRuntime = {
            let mut v = rt::room!(HashKeyCallRuntime);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCallRuntime::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call_self(
        this: *mut Self,
        key: *const *mut CallSelf,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CallSelf,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CallSelf,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCallSelf = {
            let mut v = rt::room!(HashKeyCallSelf);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCallSelf::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call_with_array_like(
        this: *mut Self,
        key: *const *mut CallWithArrayLike,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CallWithArrayLike,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CallWithArrayLike,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCallWithArrayLike = {
            let mut v = rt::room!(HashKeyCallWithArrayLike);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCallWithArrayLike::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call_with_spread(
        this: *mut Self,
        key: *const *mut CallWithSpread,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CallWithSpread,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CallWithSpread,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCallWithSpread = {
            let mut v = rt::room!(HashKeyCallWithSpread);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCallWithSpread::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_change_float64_to_holey_float64(
        this: *mut Self,
        key: *const *mut ChangeFloat64ToHoleyFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ChangeFloat64ToHoleyFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ChangeFloat64ToHoleyFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyChangeFloat64ToHoleyFloat64 = {
            let mut v = rt::room!(HashKeyChangeFloat64ToHoleyFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyChangeFloat64ToHoleyFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_change_int32_to_float64(
        this: *mut Self,
        key: *const *mut ChangeInt32ToFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ChangeInt32ToFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ChangeInt32ToFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyChangeInt32ToFloat64 = {
            let mut v = rt::room!(HashKeyChangeInt32ToFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyChangeInt32ToFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_change_int32_to_holey_float64(
        this: *mut Self,
        key: *const *mut ChangeInt32ToHoleyFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ChangeInt32ToHoleyFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ChangeInt32ToHoleyFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyChangeInt32ToHoleyFloat64 = {
            let mut v = rt::room!(HashKeyChangeInt32ToHoleyFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyChangeInt32ToHoleyFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_change_int_ptr_to_float64(
        this: *mut Self,
        key: *const *mut ChangeIntPtrToFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ChangeIntPtrToFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ChangeIntPtrToFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyChangeIntPtrToFloat64 = {
            let mut v = rt::room!(HashKeyChangeIntPtrToFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyChangeIntPtrToFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_change_uint32_to_float64(
        this: *mut Self,
        key: *const *mut ChangeUint32ToFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ChangeUint32ToFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ChangeUint32ToFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyChangeUint32ToFloat64 = {
            let mut v = rt::room!(HashKeyChangeUint32ToFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyChangeUint32ToFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_change_uint32_to_holey_float64(
        this: *mut Self,
        key: *const *mut ChangeUint32ToHoleyFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ChangeUint32ToHoleyFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ChangeUint32ToHoleyFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyChangeUint32ToHoleyFloat64 = {
            let mut v = rt::room!(HashKeyChangeUint32ToHoleyFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyChangeUint32ToHoleyFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_cache_indices_not_cleared(
        this: *mut Self,
        key: *const *mut CheckCacheIndicesNotCleared,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckCacheIndicesNotCleared,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckCacheIndicesNotCleared,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckCacheIndicesNotCleared = {
            let mut v = rt::room!(HashKeyCheckCacheIndicesNotCleared);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckCacheIndicesNotCleared::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_construct_result(
        this: *mut Self,
        key: *const *mut CheckConstructResult,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckConstructResult,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckConstructResult,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckConstructResult = {
            let mut v = rt::room!(HashKeyCheckConstructResult);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckConstructResult::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_derived_construct_result(
        this: *mut Self,
        key: *const *mut CheckDerivedConstructResult,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckDerivedConstructResult,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckDerivedConstructResult,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckDerivedConstructResult = {
            let mut v = rt::room!(HashKeyCheckDerivedConstructResult);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckDerivedConstructResult::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_detectable_callable(
        this: *mut Self,
        key: *const *mut CheckDetectableCallable,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckDetectableCallable,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckDetectableCallable,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckDetectableCallable = {
            let mut v = rt::room!(HashKeyCheckDetectableCallable);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckDetectableCallable::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_dynamic_value(
        this: *mut Self,
        key: *const *mut CheckDynamicValue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckDynamicValue,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckDynamicValue,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckDynamicValue = {
            let mut v = rt::room!(HashKeyCheckDynamicValue);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckDynamicValue::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_float64_is_smi(
        this: *mut Self,
        key: *const *mut CheckFloat64IsSmi,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckFloat64IsSmi,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckFloat64IsSmi,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckFloat64IsSmi = {
            let mut v = rt::room!(HashKeyCheckFloat64IsSmi);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckFloat64IsSmi::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_float64_same_value(
        this: *mut Self,
        key: *const *mut CheckFloat64SameValue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckFloat64SameValue,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckFloat64SameValue,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckFloat64SameValue = {
            let mut v = rt::room!(HashKeyCheckFloat64SameValue);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckFloat64SameValue::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_heap_object(
        this: *mut Self,
        key: *const *mut CheckHeapObject,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckHeapObject,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckHeapObject,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckHeapObject = {
            let mut v = rt::room!(HashKeyCheckHeapObject);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckHeapObject::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_holey_float64_is_smi(
        this: *mut Self,
        key: *const *mut CheckHoleyFloat64IsSmi,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckHoleyFloat64IsSmi,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckHoleyFloat64IsSmi,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckHoleyFloat64IsSmi = {
            let mut v = rt::room!(HashKeyCheckHoleyFloat64IsSmi);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckHoleyFloat64IsSmi::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_holey_float64_not_hole_or_undefined(
        this: *mut Self,
        key: *const *mut CheckHoleyFloat64NotHoleOrUndefined,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckHoleyFloat64NotHoleOrUndefined,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckHoleyFloat64NotHoleOrUndefined,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckHoleyFloat64NotHoleOrUndefined = {
            let mut v = rt::room!(HashKeyCheckHoleyFloat64NotHoleOrUndefined);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckHoleyFloat64NotHoleOrUndefined::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_homomorphic_map(
        this: *mut Self,
        key: *const *mut CheckHomomorphicMap,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckHomomorphicMap,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckHomomorphicMap,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckHomomorphicMap = {
            let mut v = rt::room!(HashKeyCheckHomomorphicMap);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckHomomorphicMap::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_instance_type(
        this: *mut Self,
        key: *const *mut CheckInstanceType,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckInstanceType,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckInstanceType,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckInstanceType = {
            let mut v = rt::room!(HashKeyCheckInstanceType);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckInstanceType::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_int32_condition(
        this: *mut Self,
        key: *const *mut CheckInt32Condition,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckInt32Condition,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckInt32Condition,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckInt32Condition = {
            let mut v = rt::room!(HashKeyCheckInt32Condition);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckInt32Condition::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_int32_is_smi(
        this: *mut Self,
        key: *const *mut CheckInt32IsSmi,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckInt32IsSmi,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckInt32IsSmi,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckInt32IsSmi = {
            let mut v = rt::room!(HashKeyCheckInt32IsSmi);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckInt32IsSmi::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_int_ptr_is_smi(
        this: *mut Self,
        key: *const *mut CheckIntPtrIsSmi,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckIntPtrIsSmi,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckIntPtrIsSmi,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckIntPtrIsSmi = {
            let mut v = rt::room!(HashKeyCheckIntPtrIsSmi);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckIntPtrIsSmi::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_js_data_view_bounds(
        this: *mut Self,
        key: *const *mut CheckJSDataViewBounds,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckJSDataViewBounds,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckJSDataViewBounds,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckJSDataViewBounds = {
            let mut v = rt::room!(HashKeyCheckJSDataViewBounds);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckJSDataViewBounds::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_js_receiver_or_null_or_undefined(
        this: *mut Self,
        key: *const *mut CheckJSReceiverOrNullOrUndefined,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckJSReceiverOrNullOrUndefined,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckJSReceiverOrNullOrUndefined,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckJSReceiverOrNullOrUndefined = {
            let mut v = rt::room!(HashKeyCheckJSReceiverOrNullOrUndefined);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckJSReceiverOrNullOrUndefined::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_maglev_type(
        this: *mut Self,
        key: *const *mut CheckMaglevType,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckMaglevType,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckMaglevType,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckMaglevType = {
            let mut v = rt::room!(HashKeyCheckMaglevType);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckMaglevType::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_maps(
        this: *mut Self,
        key: *const *mut CheckMaps,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckMaps,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckMaps,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckMaps = {
            let mut v = rt::room!(HashKeyCheckMaps);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckMaps::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_maps_with_already_loaded_map(
        this: *mut Self,
        key: *const *mut CheckMapsWithAlreadyLoadedMap,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckMapsWithAlreadyLoadedMap,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckMapsWithAlreadyLoadedMap,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckMapsWithAlreadyLoadedMap = {
            let mut v = rt::room!(HashKeyCheckMapsWithAlreadyLoadedMap);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckMapsWithAlreadyLoadedMap::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_maps_with_migration(
        this: *mut Self,
        key: *const *mut CheckMapsWithMigration,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckMapsWithMigration,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckMapsWithMigration,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckMapsWithMigration = {
            let mut v = rt::room!(HashKeyCheckMapsWithMigration);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckMapsWithMigration::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_maps_with_migration_and_deopt(
        this: *mut Self,
        key: *const *mut CheckMapsWithMigrationAndDeopt,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckMapsWithMigrationAndDeopt,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckMapsWithMigrationAndDeopt,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckMapsWithMigrationAndDeopt = {
            let mut v = rt::room!(HashKeyCheckMapsWithMigrationAndDeopt);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckMapsWithMigrationAndDeopt::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_not_hole(
        this: *mut Self,
        key: *const *mut CheckNotHole,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckNotHole,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckNotHole,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckNotHole = {
            let mut v = rt::room!(HashKeyCheckNotHole);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckNotHole::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_not_undefined(
        this: *mut Self,
        key: *const *mut CheckNotUndefined,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckNotUndefined,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckNotUndefined,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckNotUndefined = {
            let mut v = rt::room!(HashKeyCheckNotUndefined);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckNotUndefined::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_number(
        this: *mut Self,
        key: *const *mut CheckNumber,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckNumber,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckNumber,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckNumber = {
            let mut v = rt::room!(HashKeyCheckNumber);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckNumber::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_smi(
        this: *mut Self,
        key: *const *mut CheckSmi,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckSmi,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckSmi,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckSmi = {
            let mut v = rt::room!(HashKeyCheckSmi);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckSmi::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_string(
        this: *mut Self,
        key: *const *mut CheckString,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckString,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckString,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckString = {
            let mut v = rt::room!(HashKeyCheckString);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckString::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_string_or_oddball(
        this: *mut Self,
        key: *const *mut CheckStringOrOddball,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckStringOrOddball,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckStringOrOddball,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckStringOrOddball = {
            let mut v = rt::room!(HashKeyCheckStringOrOddball);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckStringOrOddball::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_string_or_string_wrapper(
        this: *mut Self,
        key: *const *mut CheckStringOrStringWrapper,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckStringOrStringWrapper,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckStringOrStringWrapper,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckStringOrStringWrapper = {
            let mut v = rt::room!(HashKeyCheckStringOrStringWrapper);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckStringOrStringWrapper::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_symbol(
        this: *mut Self,
        key: *const *mut CheckSymbol,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckSymbol,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckSymbol,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckSymbol = {
            let mut v = rt::room!(HashKeyCheckSymbol);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckSymbol::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_typed_array_bounds(
        this: *mut Self,
        key: *const *mut CheckTypedArrayBounds,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckTypedArrayBounds,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckTypedArrayBounds,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckTypedArrayBounds = {
            let mut v = rt::room!(HashKeyCheckTypedArrayBounds);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckTypedArrayBounds::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_typed_array_valid(
        this: *mut Self,
        key: *const *mut CheckTypedArrayValid,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckTypedArrayValid,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckTypedArrayValid,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckTypedArrayValid = {
            let mut v = rt::room!(HashKeyCheckTypedArrayValid);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckTypedArrayValid::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_uint32_is_smi(
        this: *mut Self,
        key: *const *mut CheckUint32IsSmi,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckUint32IsSmi,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckUint32IsSmi,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckUint32IsSmi = {
            let mut v = rt::room!(HashKeyCheckUint32IsSmi);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckUint32IsSmi::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_value(
        this: *mut Self,
        key: *const *mut CheckValue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckValue,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckValue,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckValue = {
            let mut v = rt::room!(HashKeyCheckValue);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckValue::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_value_equals_int32(
        this: *mut Self,
        key: *const *mut CheckValueEqualsInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckValueEqualsInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckValueEqualsInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckValueEqualsInt32 = {
            let mut v = rt::room!(HashKeyCheckValueEqualsInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckValueEqualsInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_value_equals_string(
        this: *mut Self,
        key: *const *mut CheckValueEqualsString,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckValueEqualsString,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckValueEqualsString,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckValueEqualsString = {
            let mut v = rt::room!(HashKeyCheckValueEqualsString);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckValueEqualsString::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_float64_to_int32(
        this: *mut Self,
        key: *const *mut CheckedFloat64ToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedFloat64ToInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedFloat64ToInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedFloat64ToInt32 = {
            let mut v = rt::room!(HashKeyCheckedFloat64ToInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedFloat64ToInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_float64_to_smi_sized_int32(
        this: *mut Self,
        key: *const *mut CheckedFloat64ToSmiSizedInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedFloat64ToSmiSizedInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedFloat64ToSmiSizedInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedFloat64ToSmiSizedInt32 = {
            let mut v = rt::room!(HashKeyCheckedFloat64ToSmiSizedInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedFloat64ToSmiSizedInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_float64_to_uint32(
        this: *mut Self,
        key: *const *mut CheckedFloat64ToUint32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedFloat64ToUint32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedFloat64ToUint32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedFloat64ToUint32 = {
            let mut v = rt::room!(HashKeyCheckedFloat64ToUint32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedFloat64ToUint32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_holey_float64_to_float64(
        this: *mut Self,
        key: *const *mut CheckedHoleyFloat64ToFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedHoleyFloat64ToFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedHoleyFloat64ToFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedHoleyFloat64ToFloat64 = {
            let mut v = rt::room!(HashKeyCheckedHoleyFloat64ToFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedHoleyFloat64ToFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_holey_float64_to_int32(
        this: *mut Self,
        key: *const *mut CheckedHoleyFloat64ToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedHoleyFloat64ToInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedHoleyFloat64ToInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedHoleyFloat64ToInt32 = {
            let mut v = rt::room!(HashKeyCheckedHoleyFloat64ToInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedHoleyFloat64ToInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_holey_float64_to_smi_sized_int32(
        this: *mut Self,
        key: *const *mut CheckedHoleyFloat64ToSmiSizedInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedHoleyFloat64ToSmiSizedInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedHoleyFloat64ToSmiSizedInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedHoleyFloat64ToSmiSizedInt32 = {
            let mut v = rt::room!(HashKeyCheckedHoleyFloat64ToSmiSizedInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedHoleyFloat64ToSmiSizedInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_holey_float64_to_uint32(
        this: *mut Self,
        key: *const *mut CheckedHoleyFloat64ToUint32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedHoleyFloat64ToUint32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedHoleyFloat64ToUint32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedHoleyFloat64ToUint32 = {
            let mut v = rt::room!(HashKeyCheckedHoleyFloat64ToUint32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedHoleyFloat64ToUint32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_int32_to_uint32(
        this: *mut Self,
        key: *const *mut CheckedInt32ToUint32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedInt32ToUint32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedInt32ToUint32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedInt32ToUint32 = {
            let mut v = rt::room!(HashKeyCheckedInt32ToUint32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedInt32ToUint32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_int_ptr_to_int32(
        this: *mut Self,
        key: *const *mut CheckedIntPtrToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedIntPtrToInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedIntPtrToInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedIntPtrToInt32 = {
            let mut v = rt::room!(HashKeyCheckedIntPtrToInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedIntPtrToInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_int_ptr_to_uint32(
        this: *mut Self,
        key: *const *mut CheckedIntPtrToUint32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedIntPtrToUint32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedIntPtrToUint32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedIntPtrToUint32 = {
            let mut v = rt::room!(HashKeyCheckedIntPtrToUint32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedIntPtrToUint32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_internalized_string(
        this: *mut Self,
        key: *const *mut CheckedInternalizedString,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedInternalizedString,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedInternalizedString,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedInternalizedString = {
            let mut v = rt::room!(HashKeyCheckedInternalizedString);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedInternalizedString::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_number_or_oddball_to_float64(
        this: *mut Self,
        key: *const *mut CheckedNumberOrOddballToFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedNumberOrOddballToFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedNumberOrOddballToFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedNumberOrOddballToFloat64 = {
            let mut v = rt::room!(HashKeyCheckedNumberOrOddballToFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedNumberOrOddballToFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_number_or_oddball_to_holey_float64(
        this: *mut Self,
        key: *const *mut CheckedNumberOrOddballToHoleyFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedNumberOrOddballToHoleyFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedNumberOrOddballToHoleyFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedNumberOrOddballToHoleyFloat64 = {
            let mut v = rt::room!(HashKeyCheckedNumberOrOddballToHoleyFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedNumberOrOddballToHoleyFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_number_or_oddball_to_uint8_clamped(
        this: *mut Self,
        key: *const *mut CheckedNumberOrOddballToUint8Clamped,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedNumberOrOddballToUint8Clamped,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedNumberOrOddballToUint8Clamped,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedNumberOrOddballToUint8Clamped = {
            let mut v = rt::room!(HashKeyCheckedNumberOrOddballToUint8Clamped);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedNumberOrOddballToUint8Clamped::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_number_to_float64(
        this: *mut Self,
        key: *const *mut CheckedNumberToFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedNumberToFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedNumberToFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedNumberToFloat64 = {
            let mut v = rt::room!(HashKeyCheckedNumberToFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedNumberToFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_number_to_int32(
        this: *mut Self,
        key: *const *mut CheckedNumberToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedNumberToInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedNumberToInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedNumberToInt32 = {
            let mut v = rt::room!(HashKeyCheckedNumberToInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedNumberToInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_object_to_index(
        this: *mut Self,
        key: *const *mut CheckedObjectToIndex,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedObjectToIndex,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedObjectToIndex,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedObjectToIndex = {
            let mut v = rt::room!(HashKeyCheckedObjectToIndex);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedObjectToIndex::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_smi_decrement(
        this: *mut Self,
        key: *const *mut CheckedSmiDecrement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedSmiDecrement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedSmiDecrement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedSmiDecrement = {
            let mut v = rt::room!(HashKeyCheckedSmiDecrement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedSmiDecrement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_smi_increment(
        this: *mut Self,
        key: *const *mut CheckedSmiIncrement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedSmiIncrement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedSmiIncrement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedSmiIncrement = {
            let mut v = rt::room!(HashKeyCheckedSmiIncrement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedSmiIncrement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_smi_sized_int32(
        this: *mut Self,
        key: *const *mut CheckedSmiSizedInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedSmiSizedInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedSmiSizedInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedSmiSizedInt32 = {
            let mut v = rt::room!(HashKeyCheckedSmiSizedInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedSmiSizedInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_smi_tag_float64(
        this: *mut Self,
        key: *const *mut CheckedSmiTagFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedSmiTagFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedSmiTagFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedSmiTagFloat64 = {
            let mut v = rt::room!(HashKeyCheckedSmiTagFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedSmiTagFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_smi_tag_holey_float64(
        this: *mut Self,
        key: *const *mut CheckedSmiTagHoleyFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedSmiTagHoleyFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedSmiTagHoleyFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedSmiTagHoleyFloat64 = {
            let mut v = rt::room!(HashKeyCheckedSmiTagHoleyFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedSmiTagHoleyFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_smi_tag_int32(
        this: *mut Self,
        key: *const *mut CheckedSmiTagInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedSmiTagInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedSmiTagInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedSmiTagInt32 = {
            let mut v = rt::room!(HashKeyCheckedSmiTagInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedSmiTagInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_smi_tag_int_ptr(
        this: *mut Self,
        key: *const *mut CheckedSmiTagIntPtr,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedSmiTagIntPtr,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedSmiTagIntPtr,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedSmiTagIntPtr = {
            let mut v = rt::room!(HashKeyCheckedSmiTagIntPtr);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedSmiTagIntPtr::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_smi_tag_uint32(
        this: *mut Self,
        key: *const *mut CheckedSmiTagUint32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedSmiTagUint32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedSmiTagUint32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedSmiTagUint32 = {
            let mut v = rt::room!(HashKeyCheckedSmiTagUint32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedSmiTagUint32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_smi_untag(
        this: *mut Self,
        key: *const *mut CheckedSmiUntag,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedSmiUntag,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedSmiUntag,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedSmiUntag = {
            let mut v = rt::room!(HashKeyCheckedSmiUntag);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedSmiUntag::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_uint32_to_int32(
        this: *mut Self,
        key: *const *mut CheckedUint32ToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedUint32ToInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckedUint32ToInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckedUint32ToInt32 = {
            let mut v = rt::room!(HashKeyCheckedUint32ToInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckedUint32ToInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checkpointed_jump(
        this: *mut Self,
        key: *const *mut CheckpointedJump,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckpointedJump,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CheckpointedJump,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCheckpointedJump = {
            let mut v = rt::room!(HashKeyCheckpointedJump);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckpointedJump::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_cons_string_map(
        this: *mut Self,
        key: *const *mut ConsStringMap,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ConsStringMap,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ConsStringMap,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyConsStringMap = {
            let mut v = rt::room!(HashKeyConsStringMap);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyConsStringMap::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_constant_gap_move(
        this: *mut Self,
        key: *const *mut ConstantGapMove,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ConstantGapMove,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ConstantGapMove,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyConstantGapMove = {
            let mut v = rt::room!(HashKeyConstantGapMove);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyConstantGapMove::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_construct(
        this: *mut Self,
        key: *const *mut Construct,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Construct,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Construct,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyConstruct = {
            let mut v = rt::room!(HashKeyConstruct);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyConstruct::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_construct_forward_varargs(
        this: *mut Self,
        key: *const *mut ConstructForwardVarargs,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ConstructForwardVarargs,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ConstructForwardVarargs,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyConstructForwardVarargs = {
            let mut v = rt::room!(HashKeyConstructForwardVarargs);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyConstructForwardVarargs::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_construct_with_spread(
        this: *mut Self,
        key: *const *mut ConstructWithSpread,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ConstructWithSpread,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ConstructWithSpread,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyConstructWithSpread = {
            let mut v = rt::room!(HashKeyConstructWithSpread);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyConstructWithSpread::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_convert_hole_to_undefined(
        this: *mut Self,
        key: *const *mut ConvertHoleToUndefined,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ConvertHoleToUndefined,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ConvertHoleToUndefined,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyConvertHoleToUndefined = {
            let mut v = rt::room!(HashKeyConvertHoleToUndefined);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyConvertHoleToUndefined::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_convert_receiver(
        this: *mut Self,
        key: *const *mut ConvertReceiver,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ConvertReceiver,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ConvertReceiver,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyConvertReceiver = {
            let mut v = rt::room!(HashKeyConvertReceiver);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyConvertReceiver::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_create_array_literal(
        this: *mut Self,
        key: *const *mut CreateArrayLiteral,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CreateArrayLiteral,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CreateArrayLiteral,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCreateArrayLiteral = {
            let mut v = rt::room!(HashKeyCreateArrayLiteral);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCreateArrayLiteral::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_create_closure(
        this: *mut Self,
        key: *const *mut CreateClosure,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CreateClosure,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CreateClosure,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCreateClosure = {
            let mut v = rt::room!(HashKeyCreateClosure);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCreateClosure::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_create_fast_array_elements(
        this: *mut Self,
        key: *const *mut CreateFastArrayElements,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CreateFastArrayElements,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CreateFastArrayElements,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCreateFastArrayElements = {
            let mut v = rt::room!(HashKeyCreateFastArrayElements);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCreateFastArrayElements::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_create_function_context(
        this: *mut Self,
        key: *const *mut CreateFunctionContext,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CreateFunctionContext,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CreateFunctionContext,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCreateFunctionContext = {
            let mut v = rt::room!(HashKeyCreateFunctionContext);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCreateFunctionContext::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_create_object_literal(
        this: *mut Self,
        key: *const *mut CreateObjectLiteral,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CreateObjectLiteral,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CreateObjectLiteral,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCreateObjectLiteral = {
            let mut v = rt::room!(HashKeyCreateObjectLiteral);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCreateObjectLiteral::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_create_regexp_literal(
        this: *mut Self,
        key: *const *mut CreateRegExpLiteral,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CreateRegExpLiteral,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CreateRegExpLiteral,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCreateRegExpLiteral = {
            let mut v = rt::room!(HashKeyCreateRegExpLiteral);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCreateRegExpLiteral::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_create_shallow_array_literal(
        this: *mut Self,
        key: *const *mut CreateShallowArrayLiteral,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CreateShallowArrayLiteral,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CreateShallowArrayLiteral,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCreateShallowArrayLiteral = {
            let mut v = rt::room!(HashKeyCreateShallowArrayLiteral);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCreateShallowArrayLiteral::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_create_shallow_object_literal(
        this: *mut Self,
        key: *const *mut CreateShallowObjectLiteral,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CreateShallowObjectLiteral,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut CreateShallowObjectLiteral,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyCreateShallowObjectLiteral = {
            let mut v = rt::room!(HashKeyCreateShallowObjectLiteral);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCreateShallowObjectLiteral::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_dead(
        this: *mut Self,
        key: *const *mut Dead,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<*mut Dead, MapSlotTypeSnapshotTableSnapshotNodeBase, *mut Dead, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this),
            ) {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyDead = {
            let mut v = rt::room!(HashKeyDead);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyDead::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_dead_value(
        this: *mut Self,
        key: *const *mut DeadValue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut DeadValue,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut DeadValue,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyDeadValue = {
            let mut v = rt::room!(HashKeyDeadValue);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyDeadValue::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_debug_break(
        this: *mut Self,
        key: *const *mut DebugBreak,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut DebugBreak,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut DebugBreak,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyDebugBreak = {
            let mut v = rt::room!(HashKeyDebugBreak);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyDebugBreak::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_define_keyed_own_generic(
        this: *mut Self,
        key: *const *mut DefineKeyedOwnGeneric,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut DefineKeyedOwnGeneric,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut DefineKeyedOwnGeneric,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyDefineKeyedOwnGeneric = {
            let mut v = rt::room!(HashKeyDefineKeyedOwnGeneric);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyDefineKeyedOwnGeneric::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_define_named_own_generic(
        this: *mut Self,
        key: *const *mut DefineNamedOwnGeneric,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut DefineNamedOwnGeneric,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut DefineNamedOwnGeneric,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyDefineNamedOwnGeneric = {
            let mut v = rt::room!(HashKeyDefineNamedOwnGeneric);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyDefineNamedOwnGeneric::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_delete_property(
        this: *mut Self,
        key: *const *mut DeleteProperty,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut DeleteProperty,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut DeleteProperty,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyDeleteProperty = {
            let mut v = rt::room!(HashKeyDeleteProperty);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyDeleteProperty::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_deopt(
        this: *mut Self,
        key: *const *mut Deopt,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<*mut Deopt, MapSlotTypeSnapshotTableSnapshotNodeBase, *mut Deopt, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this),
            ) {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyDeopt = {
            let mut v = rt::room!(HashKeyDeopt);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyDeopt::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_ensure_writable_fast_elements(
        this: *mut Self,
        key: *const *mut EnsureWritableFastElements,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut EnsureWritableFastElements,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut EnsureWritableFastElements,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyEnsureWritableFastElements = {
            let mut v = rt::room!(HashKeyEnsureWritableFastElements);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyEnsureWritableFastElements::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_extend_properties_backing_store(
        this: *mut Self,
        key: *const *mut ExtendPropertiesBackingStore,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ExtendPropertiesBackingStore,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ExtendPropertiesBackingStore,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyExtendPropertiesBackingStore = {
            let mut v = rt::room!(HashKeyExtendPropertiesBackingStore);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyExtendPropertiesBackingStore::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_fast_create_closure(
        this: *mut Self,
        key: *const *mut FastCreateClosure,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut FastCreateClosure,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut FastCreateClosure,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFastCreateClosure = {
            let mut v = rt::room!(HashKeyFastCreateClosure);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFastCreateClosure::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_abs(
        this: *mut Self,
        key: *const *mut Float64Abs,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Abs,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64Abs,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64Abs = {
            let mut v = rt::room!(HashKeyFloat64Abs);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64Abs::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_add(
        this: *mut Self,
        key: *const *mut Float64Add,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Add,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64Add,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64Add = {
            let mut v = rt::room!(HashKeyFloat64Add);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64Add::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_compare(
        this: *mut Self,
        key: *const *mut Float64Compare,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Compare,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64Compare,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64Compare = {
            let mut v = rt::room!(HashKeyFloat64Compare);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64Compare::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_constant(
        this: *mut Self,
        key: *const *mut Float64Constant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Constant,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64Constant,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64Constant = {
            let mut v = rt::room!(HashKeyFloat64Constant);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64Constant::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_count_leading_zeros(
        this: *mut Self,
        key: *const *mut Float64CountLeadingZeros,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64CountLeadingZeros,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64CountLeadingZeros,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64CountLeadingZeros = {
            let mut v = rt::room!(HashKeyFloat64CountLeadingZeros);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64CountLeadingZeros::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_divide(
        this: *mut Self,
        key: *const *mut Float64Divide,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Divide,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64Divide,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64Divide = {
            let mut v = rt::room!(HashKeyFloat64Divide);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64Divide::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_exponentiate(
        this: *mut Self,
        key: *const *mut Float64Exponentiate,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Exponentiate,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64Exponentiate,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64Exponentiate = {
            let mut v = rt::room!(HashKeyFloat64Exponentiate);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64Exponentiate::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_ieee754_binary(
        this: *mut Self,
        key: *const *mut Float64Ieee754Binary,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Ieee754Binary,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64Ieee754Binary,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64Ieee754Binary = {
            let mut v = rt::room!(HashKeyFloat64Ieee754Binary);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64Ieee754Binary::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_ieee754_unary(
        this: *mut Self,
        key: *const *mut Float64Ieee754Unary,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Ieee754Unary,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64Ieee754Unary,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64Ieee754Unary = {
            let mut v = rt::room!(HashKeyFloat64Ieee754Unary);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64Ieee754Unary::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_max(
        this: *mut Self,
        key: *const *mut Float64Max,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Max,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64Max,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64Max = {
            let mut v = rt::room!(HashKeyFloat64Max);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64Max::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_min(
        this: *mut Self,
        key: *const *mut Float64Min,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Min,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64Min,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64Min = {
            let mut v = rt::room!(HashKeyFloat64Min);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64Min::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_modulus(
        this: *mut Self,
        key: *const *mut Float64Modulus,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Modulus,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64Modulus,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64Modulus = {
            let mut v = rt::room!(HashKeyFloat64Modulus);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64Modulus::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_multiply(
        this: *mut Self,
        key: *const *mut Float64Multiply,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Multiply,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64Multiply,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64Multiply = {
            let mut v = rt::room!(HashKeyFloat64Multiply);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64Multiply::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_negate(
        this: *mut Self,
        key: *const *mut Float64Negate,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Negate,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64Negate,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64Negate = {
            let mut v = rt::room!(HashKeyFloat64Negate);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64Negate::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_round(
        this: *mut Self,
        key: *const *mut Float64Round,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Round,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64Round,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64Round = {
            let mut v = rt::room!(HashKeyFloat64Round);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64Round::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_round_to_float32(
        this: *mut Self,
        key: *const *mut Float64RoundToFloat32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64RoundToFloat32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64RoundToFloat32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64RoundToFloat32 = {
            let mut v = rt::room!(HashKeyFloat64RoundToFloat32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64RoundToFloat32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_same_value(
        this: *mut Self,
        key: *const *mut Float64SameValue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64SameValue,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64SameValue,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64SameValue = {
            let mut v = rt::room!(HashKeyFloat64SameValue);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64SameValue::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_speculate_safe_add(
        this: *mut Self,
        key: *const *mut Float64SpeculateSafeAdd,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64SpeculateSafeAdd,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64SpeculateSafeAdd,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64SpeculateSafeAdd = {
            let mut v = rt::room!(HashKeyFloat64SpeculateSafeAdd);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64SpeculateSafeAdd::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_sqrt(
        this: *mut Self,
        key: *const *mut Float64Sqrt,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Sqrt,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64Sqrt,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64Sqrt = {
            let mut v = rt::room!(HashKeyFloat64Sqrt);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64Sqrt::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_subtract(
        this: *mut Self,
        key: *const *mut Float64Subtract,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Subtract,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64Subtract,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64Subtract = {
            let mut v = rt::room!(HashKeyFloat64Subtract);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64Subtract::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_to_boolean(
        this: *mut Self,
        key: *const *mut Float64ToBoolean,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64ToBoolean,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64ToBoolean,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64ToBoolean = {
            let mut v = rt::room!(HashKeyFloat64ToBoolean);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64ToBoolean::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_to_silenced_float64(
        this: *mut Self,
        key: *const *mut Float64ToSilencedFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64ToSilencedFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64ToSilencedFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64ToSilencedFloat64 = {
            let mut v = rt::room!(HashKeyFloat64ToSilencedFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64ToSilencedFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_to_string(
        this: *mut Self,
        key: *const *mut Float64ToString,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64ToString,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64ToString,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64ToString = {
            let mut v = rt::room!(HashKeyFloat64ToString);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64ToString::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_to_tagged(
        this: *mut Self,
        key: *const *mut Float64ToTagged,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64ToTagged,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64ToTagged,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64ToTagged = {
            let mut v = rt::room!(HashKeyFloat64ToTagged);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64ToTagged::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_to_uint8_clamped(
        this: *mut Self,
        key: *const *mut Float64ToUint8Clamped,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64ToUint8Clamped,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Float64ToUint8Clamped,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFloat64ToUint8Clamped = {
            let mut v = rt::room!(HashKeyFloat64ToUint8Clamped);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFloat64ToUint8Clamped::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_for_in_next(
        this: *mut Self,
        key: *const *mut ForInNext,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ForInNext,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ForInNext,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyForInNext = {
            let mut v = rt::room!(HashKeyForInNext);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyForInNext::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_for_in_prepare(
        this: *mut Self,
        key: *const *mut ForInPrepare,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ForInPrepare,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ForInPrepare,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyForInPrepare = {
            let mut v = rt::room!(HashKeyForInPrepare);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyForInPrepare::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_fulfill_promise(
        this: *mut Self,
        key: *const *mut FulfillPromise,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut FulfillPromise,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut FulfillPromise,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFulfillPromise = {
            let mut v = rt::room!(HashKeyFulfillPromise);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFulfillPromise::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_function_entry_stack_check(
        this: *mut Self,
        key: *const *mut FunctionEntryStackCheck,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut FunctionEntryStackCheck,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut FunctionEntryStackCheck,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyFunctionEntryStackCheck = {
            let mut v = rt::room!(HashKeyFunctionEntryStackCheck);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFunctionEntryStackCheck::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_gap_move(
        this: *mut Self,
        key: *const *mut GapMove,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GapMove,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GapMove,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGapMove = {
            let mut v = rt::room!(HashKeyGapMove);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGapMove::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generator_restore_register(
        this: *mut Self,
        key: *const *mut GeneratorRestoreRegister,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GeneratorRestoreRegister,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GeneratorRestoreRegister,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGeneratorRestoreRegister = {
            let mut v = rt::room!(HashKeyGeneratorRestoreRegister);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGeneratorRestoreRegister::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generator_store(
        this: *mut Self,
        key: *const *mut GeneratorStore,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GeneratorStore,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GeneratorStore,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGeneratorStore = {
            let mut v = rt::room!(HashKeyGeneratorStore);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGeneratorStore::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_add(
        this: *mut Self,
        key: *const *mut GenericAdd,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericAdd,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericAdd,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericAdd = {
            let mut v = rt::room!(HashKeyGenericAdd);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericAdd::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_bitwise_and(
        this: *mut Self,
        key: *const *mut GenericBitwiseAnd,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericBitwiseAnd,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericBitwiseAnd,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericBitwiseAnd = {
            let mut v = rt::room!(HashKeyGenericBitwiseAnd);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericBitwiseAnd::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_bitwise_not(
        this: *mut Self,
        key: *const *mut GenericBitwiseNot,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericBitwiseNot,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericBitwiseNot,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericBitwiseNot = {
            let mut v = rt::room!(HashKeyGenericBitwiseNot);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericBitwiseNot::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_bitwise_or(
        this: *mut Self,
        key: *const *mut GenericBitwiseOr,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericBitwiseOr,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericBitwiseOr,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericBitwiseOr = {
            let mut v = rt::room!(HashKeyGenericBitwiseOr);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericBitwiseOr::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_bitwise_xor(
        this: *mut Self,
        key: *const *mut GenericBitwiseXor,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericBitwiseXor,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericBitwiseXor,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericBitwiseXor = {
            let mut v = rt::room!(HashKeyGenericBitwiseXor);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericBitwiseXor::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_decrement(
        this: *mut Self,
        key: *const *mut GenericDecrement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericDecrement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericDecrement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericDecrement = {
            let mut v = rt::room!(HashKeyGenericDecrement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericDecrement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_divide(
        this: *mut Self,
        key: *const *mut GenericDivide,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericDivide,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericDivide,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericDivide = {
            let mut v = rt::room!(HashKeyGenericDivide);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericDivide::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_equal(
        this: *mut Self,
        key: *const *mut GenericEqual,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericEqual,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericEqual,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericEqual = {
            let mut v = rt::room!(HashKeyGenericEqual);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericEqual::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_exponentiate(
        this: *mut Self,
        key: *const *mut GenericExponentiate,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericExponentiate,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericExponentiate,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericExponentiate = {
            let mut v = rt::room!(HashKeyGenericExponentiate);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericExponentiate::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_greater_than(
        this: *mut Self,
        key: *const *mut GenericGreaterThan,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericGreaterThan,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericGreaterThan,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericGreaterThan = {
            let mut v = rt::room!(HashKeyGenericGreaterThan);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericGreaterThan::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_greater_than_or_equal(
        this: *mut Self,
        key: *const *mut GenericGreaterThanOrEqual,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericGreaterThanOrEqual,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericGreaterThanOrEqual,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericGreaterThanOrEqual = {
            let mut v = rt::room!(HashKeyGenericGreaterThanOrEqual);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericGreaterThanOrEqual::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_increment(
        this: *mut Self,
        key: *const *mut GenericIncrement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericIncrement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericIncrement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericIncrement = {
            let mut v = rt::room!(HashKeyGenericIncrement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericIncrement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_less_than(
        this: *mut Self,
        key: *const *mut GenericLessThan,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericLessThan,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericLessThan,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericLessThan = {
            let mut v = rt::room!(HashKeyGenericLessThan);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericLessThan::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_less_than_or_equal(
        this: *mut Self,
        key: *const *mut GenericLessThanOrEqual,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericLessThanOrEqual,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericLessThanOrEqual,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericLessThanOrEqual = {
            let mut v = rt::room!(HashKeyGenericLessThanOrEqual);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericLessThanOrEqual::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_modulus(
        this: *mut Self,
        key: *const *mut GenericModulus,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericModulus,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericModulus,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericModulus = {
            let mut v = rt::room!(HashKeyGenericModulus);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericModulus::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_multiply(
        this: *mut Self,
        key: *const *mut GenericMultiply,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericMultiply,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericMultiply,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericMultiply = {
            let mut v = rt::room!(HashKeyGenericMultiply);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericMultiply::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_negate(
        this: *mut Self,
        key: *const *mut GenericNegate,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericNegate,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericNegate,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericNegate = {
            let mut v = rt::room!(HashKeyGenericNegate);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericNegate::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_shift_left(
        this: *mut Self,
        key: *const *mut GenericShiftLeft,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericShiftLeft,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericShiftLeft,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericShiftLeft = {
            let mut v = rt::room!(HashKeyGenericShiftLeft);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericShiftLeft::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_shift_right(
        this: *mut Self,
        key: *const *mut GenericShiftRight,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericShiftRight,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericShiftRight,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericShiftRight = {
            let mut v = rt::room!(HashKeyGenericShiftRight);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericShiftRight::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_shift_right_logical(
        this: *mut Self,
        key: *const *mut GenericShiftRightLogical,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericShiftRightLogical,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericShiftRightLogical,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericShiftRightLogical = {
            let mut v = rt::room!(HashKeyGenericShiftRightLogical);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericShiftRightLogical::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_strict_equal(
        this: *mut Self,
        key: *const *mut GenericStrictEqual,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericStrictEqual,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericStrictEqual,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericStrictEqual = {
            let mut v = rt::room!(HashKeyGenericStrictEqual);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericStrictEqual::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_subtract(
        this: *mut Self,
        key: *const *mut GenericSubtract,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericSubtract,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GenericSubtract,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGenericSubtract = {
            let mut v = rt::room!(HashKeyGenericSubtract);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGenericSubtract::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_get_continuation_preserved_embedder_data(
        this: *mut Self,
        key: *const *mut GetContinuationPreservedEmbedderData,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GetContinuationPreservedEmbedderData,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GetContinuationPreservedEmbedderData,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGetContinuationPreservedEmbedderData = {
            let mut v = rt::room!(HashKeyGetContinuationPreservedEmbedderData);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGetContinuationPreservedEmbedderData::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_get_iterator(
        this: *mut Self,
        key: *const *mut GetIterator,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GetIterator,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GetIterator,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGetIterator = {
            let mut v = rt::room!(HashKeyGetIterator);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGetIterator::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_get_keyed_generic(
        this: *mut Self,
        key: *const *mut GetKeyedGeneric,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GetKeyedGeneric,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GetKeyedGeneric,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGetKeyedGeneric = {
            let mut v = rt::room!(HashKeyGetKeyedGeneric);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGetKeyedGeneric::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_get_second_returned_value(
        this: *mut Self,
        key: *const *mut GetSecondReturnedValue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GetSecondReturnedValue,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GetSecondReturnedValue,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGetSecondReturnedValue = {
            let mut v = rt::room!(HashKeyGetSecondReturnedValue);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGetSecondReturnedValue::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_get_template_object(
        this: *mut Self,
        key: *const *mut GetTemplateObject,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GetTemplateObject,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut GetTemplateObject,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyGetTemplateObject = {
            let mut v = rt::room!(HashKeyGetTemplateObject);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyGetTemplateObject::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_handle_no_heap_writes_interrupt(
        this: *mut Self,
        key: *const *mut HandleNoHeapWritesInterrupt,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut HandleNoHeapWritesInterrupt,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut HandleNoHeapWritesInterrupt,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyHandleNoHeapWritesInterrupt = {
            let mut v = rt::room!(HashKeyHandleNoHeapWritesInterrupt);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyHandleNoHeapWritesInterrupt::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_has_in_prototype_chain(
        this: *mut Self,
        key: *const *mut HasInPrototypeChain,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut HasInPrototypeChain,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut HasInPrototypeChain,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyHasInPrototypeChain = {
            let mut v = rt::room!(HashKeyHasInPrototypeChain);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyHasInPrototypeChain::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_heap_constant(
        this: *mut Self,
        key: *const *mut HeapConstant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut HeapConstant,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut HeapConstant,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyHeapConstant = {
            let mut v = rt::room!(HashKeyHeapConstant);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyHeapConstant::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_holey_float64_constant(
        this: *mut Self,
        key: *const *mut HoleyFloat64Constant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut HoleyFloat64Constant,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut HoleyFloat64Constant,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyHoleyFloat64Constant = {
            let mut v = rt::room!(HashKeyHoleyFloat64Constant);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyHoleyFloat64Constant::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_holey_float64_is_undefined_or_hole(
        this: *mut Self,
        key: *const *mut HoleyFloat64IsUndefinedOrHole,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut HoleyFloat64IsUndefinedOrHole,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut HoleyFloat64IsUndefinedOrHole,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyHoleyFloat64IsUndefinedOrHole = {
            let mut v = rt::room!(HashKeyHoleyFloat64IsUndefinedOrHole);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyHoleyFloat64IsUndefinedOrHole::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_holey_float64_to_tagged(
        this: *mut Self,
        key: *const *mut HoleyFloat64ToTagged,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut HoleyFloat64ToTagged,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut HoleyFloat64ToTagged,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyHoleyFloat64ToTagged = {
            let mut v = rt::room!(HashKeyHoleyFloat64ToTagged);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyHoleyFloat64ToTagged::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_identity(
        this: *mut Self,
        key: *const *mut Identity,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Identity,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Identity,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyIdentity = {
            let mut v = rt::room!(HashKeyIdentity);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyIdentity::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_initial_value(
        this: *mut Self,
        key: *const *mut InitialValue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut InitialValue,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut InitialValue,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInitialValue = {
            let mut v = rt::room!(HashKeyInitialValue);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInitialValue::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_abs_with_overflow(
        this: *mut Self,
        key: *const *mut Int32AbsWithOverflow,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32AbsWithOverflow,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32AbsWithOverflow,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32AbsWithOverflow = {
            let mut v = rt::room!(HashKeyInt32AbsWithOverflow);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32AbsWithOverflow::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_add(
        this: *mut Self,
        key: *const *mut Int32Add,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32Add,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32Add,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32Add = {
            let mut v = rt::room!(HashKeyInt32Add);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32Add::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_add_with_overflow(
        this: *mut Self,
        key: *const *mut Int32AddWithOverflow,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32AddWithOverflow,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32AddWithOverflow,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32AddWithOverflow = {
            let mut v = rt::room!(HashKeyInt32AddWithOverflow);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32AddWithOverflow::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_bitwise_and(
        this: *mut Self,
        key: *const *mut Int32BitwiseAnd,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32BitwiseAnd,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32BitwiseAnd,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32BitwiseAnd = {
            let mut v = rt::room!(HashKeyInt32BitwiseAnd);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32BitwiseAnd::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_bitwise_not(
        this: *mut Self,
        key: *const *mut Int32BitwiseNot,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32BitwiseNot,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32BitwiseNot,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32BitwiseNot = {
            let mut v = rt::room!(HashKeyInt32BitwiseNot);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32BitwiseNot::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_bitwise_or(
        this: *mut Self,
        key: *const *mut Int32BitwiseOr,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32BitwiseOr,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32BitwiseOr,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32BitwiseOr = {
            let mut v = rt::room!(HashKeyInt32BitwiseOr);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32BitwiseOr::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_bitwise_xor(
        this: *mut Self,
        key: *const *mut Int32BitwiseXor,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32BitwiseXor,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32BitwiseXor,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32BitwiseXor = {
            let mut v = rt::room!(HashKeyInt32BitwiseXor);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32BitwiseXor::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_compare(
        this: *mut Self,
        key: *const *mut Int32Compare,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32Compare,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32Compare,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32Compare = {
            let mut v = rt::room!(HashKeyInt32Compare);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32Compare::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_constant(
        this: *mut Self,
        key: *const *mut Int32Constant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32Constant,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32Constant,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32Constant = {
            let mut v = rt::room!(HashKeyInt32Constant);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32Constant::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_count_leading_zeros(
        this: *mut Self,
        key: *const *mut Int32CountLeadingZeros,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32CountLeadingZeros,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32CountLeadingZeros,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32CountLeadingZeros = {
            let mut v = rt::room!(HashKeyInt32CountLeadingZeros);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32CountLeadingZeros::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_decrement(
        this: *mut Self,
        key: *const *mut Int32Decrement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32Decrement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32Decrement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32Decrement = {
            let mut v = rt::room!(HashKeyInt32Decrement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32Decrement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_decrement_with_overflow(
        this: *mut Self,
        key: *const *mut Int32DecrementWithOverflow,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32DecrementWithOverflow,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32DecrementWithOverflow,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32DecrementWithOverflow = {
            let mut v = rt::room!(HashKeyInt32DecrementWithOverflow);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32DecrementWithOverflow::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_divide(
        this: *mut Self,
        key: *const *mut Int32Divide,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32Divide,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32Divide,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32Divide = {
            let mut v = rt::room!(HashKeyInt32Divide);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32Divide::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_divide_with_overflow(
        this: *mut Self,
        key: *const *mut Int32DivideWithOverflow,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32DivideWithOverflow,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32DivideWithOverflow,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32DivideWithOverflow = {
            let mut v = rt::room!(HashKeyInt32DivideWithOverflow);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32DivideWithOverflow::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_increment(
        this: *mut Self,
        key: *const *mut Int32Increment,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32Increment,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32Increment,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32Increment = {
            let mut v = rt::room!(HashKeyInt32Increment);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32Increment::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_increment_with_overflow(
        this: *mut Self,
        key: *const *mut Int32IncrementWithOverflow,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32IncrementWithOverflow,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32IncrementWithOverflow,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32IncrementWithOverflow = {
            let mut v = rt::room!(HashKeyInt32IncrementWithOverflow);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32IncrementWithOverflow::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_modulus_with_overflow(
        this: *mut Self,
        key: *const *mut Int32ModulusWithOverflow,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32ModulusWithOverflow,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32ModulusWithOverflow,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32ModulusWithOverflow = {
            let mut v = rt::room!(HashKeyInt32ModulusWithOverflow);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32ModulusWithOverflow::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_multiply(
        this: *mut Self,
        key: *const *mut Int32Multiply,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32Multiply,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32Multiply,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32Multiply = {
            let mut v = rt::room!(HashKeyInt32Multiply);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32Multiply::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_multiply_overflown_bits(
        this: *mut Self,
        key: *const *mut Int32MultiplyOverflownBits,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32MultiplyOverflownBits,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32MultiplyOverflownBits,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32MultiplyOverflownBits = {
            let mut v = rt::room!(HashKeyInt32MultiplyOverflownBits);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32MultiplyOverflownBits::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_multiply_with_overflow(
        this: *mut Self,
        key: *const *mut Int32MultiplyWithOverflow,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32MultiplyWithOverflow,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32MultiplyWithOverflow,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32MultiplyWithOverflow = {
            let mut v = rt::room!(HashKeyInt32MultiplyWithOverflow);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32MultiplyWithOverflow::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_negate_with_overflow(
        this: *mut Self,
        key: *const *mut Int32NegateWithOverflow,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32NegateWithOverflow,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32NegateWithOverflow,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32NegateWithOverflow = {
            let mut v = rt::room!(HashKeyInt32NegateWithOverflow);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32NegateWithOverflow::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_shift_left(
        this: *mut Self,
        key: *const *mut Int32ShiftLeft,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32ShiftLeft,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32ShiftLeft,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32ShiftLeft = {
            let mut v = rt::room!(HashKeyInt32ShiftLeft);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32ShiftLeft::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_shift_right(
        this: *mut Self,
        key: *const *mut Int32ShiftRight,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32ShiftRight,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32ShiftRight,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32ShiftRight = {
            let mut v = rt::room!(HashKeyInt32ShiftRight);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32ShiftRight::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_shift_right_logical(
        this: *mut Self,
        key: *const *mut Int32ShiftRightLogical,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32ShiftRightLogical,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32ShiftRightLogical,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32ShiftRightLogical = {
            let mut v = rt::room!(HashKeyInt32ShiftRightLogical);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32ShiftRightLogical::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_subtract(
        this: *mut Self,
        key: *const *mut Int32Subtract,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32Subtract,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32Subtract,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32Subtract = {
            let mut v = rt::room!(HashKeyInt32Subtract);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32Subtract::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_subtract_with_overflow(
        this: *mut Self,
        key: *const *mut Int32SubtractWithOverflow,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32SubtractWithOverflow,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32SubtractWithOverflow,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32SubtractWithOverflow = {
            let mut v = rt::room!(HashKeyInt32SubtractWithOverflow);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32SubtractWithOverflow::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_to_boolean(
        this: *mut Self,
        key: *const *mut Int32ToBoolean,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32ToBoolean,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32ToBoolean,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32ToBoolean = {
            let mut v = rt::room!(HashKeyInt32ToBoolean);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32ToBoolean::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_to_number(
        this: *mut Self,
        key: *const *mut Int32ToNumber,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32ToNumber,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32ToNumber,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32ToNumber = {
            let mut v = rt::room!(HashKeyInt32ToNumber);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32ToNumber::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_to_string(
        this: *mut Self,
        key: *const *mut Int32ToString,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32ToString,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32ToString,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32ToString = {
            let mut v = rt::room!(HashKeyInt32ToString);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32ToString::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_to_uint8_clamped(
        this: *mut Self,
        key: *const *mut Int32ToUint8Clamped,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32ToUint8Clamped,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Int32ToUint8Clamped,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyInt32ToUint8Clamped = {
            let mut v = rt::room!(HashKeyInt32ToUint8Clamped);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32ToUint8Clamped::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int_ptr_constant(
        this: *mut Self,
        key: *const *mut IntPtrConstant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut IntPtrConstant,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut IntPtrConstant,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyIntPtrConstant = {
            let mut v = rt::room!(HashKeyIntPtrConstant);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyIntPtrConstant::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int_ptr_to_boolean(
        this: *mut Self,
        key: *const *mut IntPtrToBoolean,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut IntPtrToBoolean,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut IntPtrToBoolean,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyIntPtrToBoolean = {
            let mut v = rt::room!(HashKeyIntPtrToBoolean);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyIntPtrToBoolean::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int_ptr_to_number(
        this: *mut Self,
        key: *const *mut IntPtrToNumber,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut IntPtrToNumber,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut IntPtrToNumber,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyIntPtrToNumber = {
            let mut v = rt::room!(HashKeyIntPtrToNumber);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyIntPtrToNumber::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_jump(
        this: *mut Self,
        key: *const *mut Jump,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<*mut Jump, MapSlotTypeSnapshotTableSnapshotNodeBase, *mut Jump, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this),
            ) {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyJump = {
            let mut v = rt::room!(HashKeyJump);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyJump::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_jump_loop(
        this: *mut Self,
        key: *const *mut JumpLoop,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut JumpLoop,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut JumpLoop,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyJumpLoop = {
            let mut v = rt::room!(HashKeyJumpLoop);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyJumpLoop::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_context_slot(
        this: *mut Self,
        key: *const *mut LoadContextSlot,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadContextSlot,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadContextSlot,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadContextSlot = {
            let mut v = rt::room!(HashKeyLoadContextSlot);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadContextSlot::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_context_slot_no_cells(
        this: *mut Self,
        key: *const *mut LoadContextSlotNoCells,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadContextSlotNoCells,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadContextSlotNoCells,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadContextSlotNoCells = {
            let mut v = rt::room!(HashKeyLoadContextSlotNoCells);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadContextSlotNoCells::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_data_view_byte_length(
        this: *mut Self,
        key: *const *mut LoadDataViewByteLength,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadDataViewByteLength,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadDataViewByteLength,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadDataViewByteLength = {
            let mut v = rt::room!(HashKeyLoadDataViewByteLength);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadDataViewByteLength::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_data_view_data_pointer(
        this: *mut Self,
        key: *const *mut LoadDataViewDataPointer,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadDataViewDataPointer,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadDataViewDataPointer,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadDataViewDataPointer = {
            let mut v = rt::room!(HashKeyLoadDataViewDataPointer);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadDataViewDataPointer::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_dictionary_field(
        this: *mut Self,
        key: *const *mut LoadDictionaryField,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadDictionaryField,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadDictionaryField,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadDictionaryField = {
            let mut v = rt::room!(HashKeyLoadDictionaryField);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadDictionaryField::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_double_constant_typed_array_element(
        this: *mut Self,
        key: *const *mut LoadDoubleConstantTypedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadDoubleConstantTypedArrayElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadDoubleConstantTypedArrayElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadDoubleConstantTypedArrayElement = {
            let mut v = rt::room!(HashKeyLoadDoubleConstantTypedArrayElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadDoubleConstantTypedArrayElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_double_data_view_element(
        this: *mut Self,
        key: *const *mut LoadDoubleDataViewElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadDoubleDataViewElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadDoubleDataViewElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadDoubleDataViewElement = {
            let mut v = rt::room!(HashKeyLoadDoubleDataViewElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadDoubleDataViewElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_double_typed_array_element(
        this: *mut Self,
        key: *const *mut LoadDoubleTypedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadDoubleTypedArrayElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadDoubleTypedArrayElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadDoubleTypedArrayElement = {
            let mut v = rt::room!(HashKeyLoadDoubleTypedArrayElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadDoubleTypedArrayElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_enum_cache_length(
        this: *mut Self,
        key: *const *mut LoadEnumCacheLength,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadEnumCacheLength,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadEnumCacheLength,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadEnumCacheLength = {
            let mut v = rt::room!(HashKeyLoadEnumCacheLength);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadEnumCacheLength::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_fixed_array_element(
        this: *mut Self,
        key: *const *mut LoadFixedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadFixedArrayElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadFixedArrayElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadFixedArrayElement = {
            let mut v = rt::room!(HashKeyLoadFixedArrayElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadFixedArrayElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_fixed_double_array_element(
        this: *mut Self,
        key: *const *mut LoadFixedDoubleArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadFixedDoubleArrayElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadFixedDoubleArrayElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadFixedDoubleArrayElement = {
            let mut v = rt::room!(HashKeyLoadFixedDoubleArrayElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadFixedDoubleArrayElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_float64(
        this: *mut Self,
        key: *const *mut LoadFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadFloat64 = {
            let mut v = rt::room!(HashKeyLoadFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_global(
        this: *mut Self,
        key: *const *mut LoadGlobal,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadGlobal,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadGlobal,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadGlobal = {
            let mut v = rt::room!(HashKeyLoadGlobal);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadGlobal::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_holey_fixed_double_array_element(
        this: *mut Self,
        key: *const *mut LoadHoleyFixedDoubleArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadHoleyFixedDoubleArrayElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadHoleyFixedDoubleArrayElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadHoleyFixedDoubleArrayElement = {
            let mut v = rt::room!(HashKeyLoadHoleyFixedDoubleArrayElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadHoleyFixedDoubleArrayElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_int32(
        this: *mut Self,
        key: *const *mut LoadInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadInt32 = {
            let mut v = rt::room!(HashKeyLoadInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_int32_data_view_element(
        this: *mut Self,
        key: *const *mut LoadInt32DataViewElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadInt32DataViewElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadInt32DataViewElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadInt32DataViewElement = {
            let mut v = rt::room!(HashKeyLoadInt32DataViewElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadInt32DataViewElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_named_from_super_generic(
        this: *mut Self,
        key: *const *mut LoadNamedFromSuperGeneric,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadNamedFromSuperGeneric,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadNamedFromSuperGeneric,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadNamedFromSuperGeneric = {
            let mut v = rt::room!(HashKeyLoadNamedFromSuperGeneric);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadNamedFromSuperGeneric::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_named_generic(
        this: *mut Self,
        key: *const *mut LoadNamedGeneric,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadNamedGeneric,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadNamedGeneric,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadNamedGeneric = {
            let mut v = rt::room!(HashKeyLoadNamedGeneric);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadNamedGeneric::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_signed_int_constant_typed_array_element(
        this: *mut Self,
        key: *const *mut LoadSignedIntConstantTypedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadSignedIntConstantTypedArrayElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadSignedIntConstantTypedArrayElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadSignedIntConstantTypedArrayElement = {
            let mut v = rt::room!(HashKeyLoadSignedIntConstantTypedArrayElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadSignedIntConstantTypedArrayElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_signed_int_typed_array_element(
        this: *mut Self,
        key: *const *mut LoadSignedIntTypedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadSignedIntTypedArrayElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadSignedIntTypedArrayElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadSignedIntTypedArrayElement = {
            let mut v = rt::room!(HashKeyLoadSignedIntTypedArrayElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadSignedIntTypedArrayElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_tagged_field(
        this: *mut Self,
        key: *const *mut LoadTaggedField,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadTaggedField,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadTaggedField,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadTaggedField_2 = {
            let mut v = rt::room!(HashKeyLoadTaggedField_2);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadTaggedField_2::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_tagged_field_by_field_index(
        this: *mut Self,
        key: *const *mut LoadTaggedFieldByFieldIndex,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadTaggedFieldByFieldIndex,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadTaggedFieldByFieldIndex,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadTaggedFieldByFieldIndex = {
            let mut v = rt::room!(HashKeyLoadTaggedFieldByFieldIndex);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadTaggedFieldByFieldIndex::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_typed_array_length(
        this: *mut Self,
        key: *const *mut LoadTypedArrayLength,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadTypedArrayLength,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadTypedArrayLength,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadTypedArrayLength = {
            let mut v = rt::room!(HashKeyLoadTypedArrayLength);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadTypedArrayLength::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_uint32_data_view_element(
        this: *mut Self,
        key: *const *mut LoadUint32DataViewElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadUint32DataViewElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadUint32DataViewElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadUint32DataViewElement = {
            let mut v = rt::room!(HashKeyLoadUint32DataViewElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadUint32DataViewElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_unsigned_int_constant_typed_array_element(
        this: *mut Self,
        key: *const *mut LoadUnsignedIntConstantTypedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadUnsignedIntConstantTypedArrayElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadUnsignedIntConstantTypedArrayElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadUnsignedIntConstantTypedArrayElement = {
            let mut v = rt::room!(HashKeyLoadUnsignedIntConstantTypedArrayElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadUnsignedIntConstantTypedArrayElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_unsigned_int_typed_array_element(
        this: *mut Self,
        key: *const *mut LoadUnsignedIntTypedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadUnsignedIntTypedArrayElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LoadUnsignedIntTypedArrayElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLoadUnsignedIntTypedArrayElement = {
            let mut v = rt::room!(HashKeyLoadUnsignedIntTypedArrayElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadUnsignedIntTypedArrayElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_logical_not(
        this: *mut Self,
        key: *const *mut LogicalNot,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LogicalNot,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut LogicalNot,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyLogicalNot = {
            let mut v = rt::room!(HashKeyLogicalNot);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLogicalNot::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_major_gc_for_compiler_testing(
        this: *mut Self,
        key: *const *mut MajorGCForCompilerTesting,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut MajorGCForCompilerTesting,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut MajorGCForCompilerTesting,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyMajorGCForCompilerTesting = {
            let mut v = rt::room!(HashKeyMajorGCForCompilerTesting);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyMajorGCForCompilerTesting::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_map_prototype_get(
        this: *mut Self,
        key: *const *mut MapPrototypeGet,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut MapPrototypeGet,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut MapPrototypeGet,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyMapPrototypeGet = {
            let mut v = rt::room!(HashKeyMapPrototypeGet);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyMapPrototypeGet::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_map_prototype_get_int32_key(
        this: *mut Self,
        key: *const *mut MapPrototypeGetInt32Key,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut MapPrototypeGetInt32Key,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut MapPrototypeGetInt32Key,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyMapPrototypeGetInt32Key = {
            let mut v = rt::room!(HashKeyMapPrototypeGetInt32Key);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyMapPrototypeGetInt32Key::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_maybe_grow_fast_elements(
        this: *mut Self,
        key: *const *mut MaybeGrowFastElements,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut MaybeGrowFastElements,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut MaybeGrowFastElements,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyMaybeGrowFastElements = {
            let mut v = rt::room!(HashKeyMaybeGrowFastElements);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyMaybeGrowFastElements::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_migrate_map_if_needed(
        this: *mut Self,
        key: *const *mut MigrateMapIfNeeded,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut MigrateMapIfNeeded,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut MigrateMapIfNeeded,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyMigrateMapIfNeeded = {
            let mut v = rt::room!(HashKeyMigrateMapIfNeeded);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyMigrateMapIfNeeded::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_new_cons_string(
        this: *mut Self,
        key: *const *mut NewConsString,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut NewConsString,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut NewConsString,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyNewConsString = {
            let mut v = rt::room!(HashKeyNewConsString);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyNewConsString::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_number_to_string(
        this: *mut Self,
        key: *const *mut NumberToString,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut NumberToString,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut NumberToString,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyNumberToString = {
            let mut v = rt::room!(HashKeyNumberToString);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyNumberToString::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_object_is_array(
        this: *mut Self,
        key: *const *mut ObjectIsArray,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ObjectIsArray,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ObjectIsArray,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyObjectIsArray = {
            let mut v = rt::room!(HashKeyObjectIsArray);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyObjectIsArray::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_process_wasm_argument(
        this: *mut Self,
        key: *const *mut ProcessWasmArgument,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ProcessWasmArgument,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ProcessWasmArgument,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyProcessWasmArgument = {
            let mut v = rt::room!(HashKeyProcessWasmArgument);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyProcessWasmArgument::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_reduce_interrupt_budget_for_loop(
        this: *mut Self,
        key: *const *mut ReduceInterruptBudgetForLoop,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ReduceInterruptBudgetForLoop,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ReduceInterruptBudgetForLoop,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyReduceInterruptBudgetForLoop = {
            let mut v = rt::room!(HashKeyReduceInterruptBudgetForLoop);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyReduceInterruptBudgetForLoop::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_reduce_interrupt_budget_for_return(
        this: *mut Self,
        key: *const *mut ReduceInterruptBudgetForReturn,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ReduceInterruptBudgetForReturn,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ReduceInterruptBudgetForReturn,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyReduceInterruptBudgetForReturn = {
            let mut v = rt::room!(HashKeyReduceInterruptBudgetForReturn);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyReduceInterruptBudgetForReturn::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_register_input(
        this: *mut Self,
        key: *const *mut RegisterInput,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut RegisterInput,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut RegisterInput,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyRegisterInput = {
            let mut v = rt::room!(HashKeyRegisterInput);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyRegisterInput::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_rest_length(
        this: *mut Self,
        key: *const *mut RestLength,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut RestLength,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut RestLength,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyRestLength = {
            let mut v = rt::room!(HashKeyRestLength);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyRestLength::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_retain(
        this: *mut Self,
        key: *const *mut Retain,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<*mut Retain, MapSlotTypeSnapshotTableSnapshotNodeBase, *mut Retain, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this),
            ) {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyRetain = {
            let mut v = rt::room!(HashKeyRetain);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyRetain::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_return(
        this: *mut Self,
        key: *const *mut Return,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<*mut Return, MapSlotTypeSnapshotTableSnapshotNodeBase, *mut Return, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this),
            ) {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyReturn = {
            let mut v = rt::room!(HashKeyReturn);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyReturn::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_returned_value(
        this: *mut Self,
        key: *const *mut ReturnedValue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ReturnedValue,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ReturnedValue,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyReturnedValue = {
            let mut v = rt::room!(HashKeyReturnedValue);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyReturnedValue::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_root_constant(
        this: *mut Self,
        key: *const *mut RootConstant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut RootConstant,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut RootConstant,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyRootConstant = {
            let mut v = rt::room!(HashKeyRootConstant);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyRootConstant::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_set_continuation_preserved_embedder_data(
        this: *mut Self,
        key: *const *mut SetContinuationPreservedEmbedderData,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut SetContinuationPreservedEmbedderData,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut SetContinuationPreservedEmbedderData,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeySetContinuationPreservedEmbedderData = {
            let mut v = rt::room!(HashKeySetContinuationPreservedEmbedderData);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeySetContinuationPreservedEmbedderData::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_set_keyed_generic(
        this: *mut Self,
        key: *const *mut SetKeyedGeneric,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut SetKeyedGeneric,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut SetKeyedGeneric,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeySetKeyedGeneric = {
            let mut v = rt::room!(HashKeySetKeyedGeneric);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeySetKeyedGeneric::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_set_named_generic(
        this: *mut Self,
        key: *const *mut SetNamedGeneric,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut SetNamedGeneric,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut SetNamedGeneric,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeySetNamedGeneric = {
            let mut v = rt::room!(HashKeySetNamedGeneric);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeySetNamedGeneric::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_set_pending_message(
        this: *mut Self,
        key: *const *mut SetPendingMessage,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut SetPendingMessage,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut SetPendingMessage,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeySetPendingMessage = {
            let mut v = rt::room!(HashKeySetPendingMessage);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeySetPendingMessage::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_set_prototype_has(
        this: *mut Self,
        key: *const *mut SetPrototypeHas,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut SetPrototypeHas,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut SetPrototypeHas,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeySetPrototypeHas = {
            let mut v = rt::room!(HashKeySetPrototypeHas);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeySetPrototypeHas::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_smi_constant(
        this: *mut Self,
        key: *const *mut SmiConstant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut SmiConstant,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut SmiConstant,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeySmiConstant = {
            let mut v = rt::room!(HashKeySmiConstant);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeySmiConstant::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_smi_to_string(
        this: *mut Self,
        key: *const *mut SmiToString,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut SmiToString,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut SmiToString,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeySmiToString = {
            let mut v = rt::room!(HashKeySmiToString);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeySmiToString::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_context_slot_with_write_barrier(
        this: *mut Self,
        key: *const *mut StoreContextSlotWithWriteBarrier,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreContextSlotWithWriteBarrier,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreContextSlotWithWriteBarrier,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreContextSlotWithWriteBarrier = {
            let mut v = rt::room!(HashKeyStoreContextSlotWithWriteBarrier);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreContextSlotWithWriteBarrier::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_double_constant_typed_array_element(
        this: *mut Self,
        key: *const *mut StoreDoubleConstantTypedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreDoubleConstantTypedArrayElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreDoubleConstantTypedArrayElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreDoubleConstantTypedArrayElement = {
            let mut v = rt::room!(HashKeyStoreDoubleConstantTypedArrayElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreDoubleConstantTypedArrayElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_double_data_view_element(
        this: *mut Self,
        key: *const *mut StoreDoubleDataViewElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreDoubleDataViewElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreDoubleDataViewElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreDoubleDataViewElement = {
            let mut v = rt::room!(HashKeyStoreDoubleDataViewElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreDoubleDataViewElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_double_typed_array_element(
        this: *mut Self,
        key: *const *mut StoreDoubleTypedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreDoubleTypedArrayElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreDoubleTypedArrayElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreDoubleTypedArrayElement = {
            let mut v = rt::room!(HashKeyStoreDoubleTypedArrayElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreDoubleTypedArrayElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_fixed_array_element_no_write_barrier(
        this: *mut Self,
        key: *const *mut StoreFixedArrayElementNoWriteBarrier,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreFixedArrayElementNoWriteBarrier,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreFixedArrayElementNoWriteBarrier,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreFixedArrayElementNoWriteBarrier = {
            let mut v = rt::room!(HashKeyStoreFixedArrayElementNoWriteBarrier);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreFixedArrayElementNoWriteBarrier::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_fixed_array_element_with_write_barrier(
        this: *mut Self,
        key: *const *mut StoreFixedArrayElementWithWriteBarrier,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreFixedArrayElementWithWriteBarrier,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreFixedArrayElementWithWriteBarrier,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreFixedArrayElementWithWriteBarrier = {
            let mut v = rt::room!(HashKeyStoreFixedArrayElementWithWriteBarrier);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreFixedArrayElementWithWriteBarrier::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_fixed_double_array_element(
        this: *mut Self,
        key: *const *mut StoreFixedDoubleArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreFixedDoubleArrayElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreFixedDoubleArrayElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreFixedDoubleArrayElement = {
            let mut v = rt::room!(HashKeyStoreFixedDoubleArrayElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreFixedDoubleArrayElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_fixed_double_array_hole(
        this: *mut Self,
        key: *const *mut StoreFixedDoubleArrayHole,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreFixedDoubleArrayHole,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreFixedDoubleArrayHole,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreFixedDoubleArrayHole = {
            let mut v = rt::room!(HashKeyStoreFixedDoubleArrayHole);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreFixedDoubleArrayHole::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_fixed_holey_double_array_element(
        this: *mut Self,
        key: *const *mut StoreFixedHoleyDoubleArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreFixedHoleyDoubleArrayElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreFixedHoleyDoubleArrayElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreFixedHoleyDoubleArrayElement = {
            let mut v = rt::room!(HashKeyStoreFixedHoleyDoubleArrayElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreFixedHoleyDoubleArrayElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_float64(
        this: *mut Self,
        key: *const *mut StoreFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreFloat64 = {
            let mut v = rt::room!(HashKeyStoreFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_float64_context_cell(
        this: *mut Self,
        key: *const *mut StoreFloat64ContextCell,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreFloat64ContextCell,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreFloat64ContextCell,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreFloat64ContextCell = {
            let mut v = rt::room!(HashKeyStoreFloat64ContextCell);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreFloat64ContextCell::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_global(
        this: *mut Self,
        key: *const *mut StoreGlobal,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreGlobal,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreGlobal,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreGlobal = {
            let mut v = rt::room!(HashKeyStoreGlobal);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreGlobal::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_in_array_literal_generic(
        this: *mut Self,
        key: *const *mut StoreInArrayLiteralGeneric,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreInArrayLiteralGeneric,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreInArrayLiteralGeneric,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreInArrayLiteralGeneric = {
            let mut v = rt::room!(HashKeyStoreInArrayLiteralGeneric);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreInArrayLiteralGeneric::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_int32(
        this: *mut Self,
        key: *const *mut StoreInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreInt32 = {
            let mut v = rt::room!(HashKeyStoreInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_int32_context_cell(
        this: *mut Self,
        key: *const *mut StoreInt32ContextCell,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreInt32ContextCell,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreInt32ContextCell,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreInt32ContextCell = {
            let mut v = rt::room!(HashKeyStoreInt32ContextCell);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreInt32ContextCell::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_int32_data_view_element(
        this: *mut Self,
        key: *const *mut StoreInt32DataViewElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreInt32DataViewElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreInt32DataViewElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreInt32DataViewElement = {
            let mut v = rt::room!(HashKeyStoreInt32DataViewElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreInt32DataViewElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_int_constant_typed_array_element(
        this: *mut Self,
        key: *const *mut StoreIntConstantTypedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreIntConstantTypedArrayElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreIntConstantTypedArrayElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreIntConstantTypedArrayElement = {
            let mut v = rt::room!(HashKeyStoreIntConstantTypedArrayElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreIntConstantTypedArrayElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_int_typed_array_element(
        this: *mut Self,
        key: *const *mut StoreIntTypedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreIntTypedArrayElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreIntTypedArrayElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreIntTypedArrayElement = {
            let mut v = rt::room!(HashKeyStoreIntTypedArrayElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreIntTypedArrayElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_map(
        this: *mut Self,
        key: *const *mut StoreMap,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreMap,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreMap,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreMap = {
            let mut v = rt::room!(HashKeyStoreMap);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreMap::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_smi_context_cell(
        this: *mut Self,
        key: *const *mut StoreSmiContextCell,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreSmiContextCell,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreSmiContextCell,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreSmiContextCell = {
            let mut v = rt::room!(HashKeyStoreSmiContextCell);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreSmiContextCell::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_tagged_field_no_write_barrier(
        this: *mut Self,
        key: *const *mut StoreTaggedFieldNoWriteBarrier,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreTaggedFieldNoWriteBarrier,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreTaggedFieldNoWriteBarrier,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreTaggedFieldNoWriteBarrier = {
            let mut v = rt::room!(HashKeyStoreTaggedFieldNoWriteBarrier);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreTaggedFieldNoWriteBarrier::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_tagged_field_with_write_barrier(
        this: *mut Self,
        key: *const *mut StoreTaggedFieldWithWriteBarrier,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreTaggedFieldWithWriteBarrier,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreTaggedFieldWithWriteBarrier,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreTaggedFieldWithWriteBarrier = {
            let mut v = rt::room!(HashKeyStoreTaggedFieldWithWriteBarrier);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreTaggedFieldWithWriteBarrier::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_trusted_pointer_field_with_write_barrier(
        this: *mut Self,
        key: *const *mut StoreTrustedPointerFieldWithWriteBarrier,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreTrustedPointerFieldWithWriteBarrier,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StoreTrustedPointerFieldWithWriteBarrier,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStoreTrustedPointerFieldWithWriteBarrier = {
            let mut v = rt::room!(HashKeyStoreTrustedPointerFieldWithWriteBarrier);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreTrustedPointerFieldWithWriteBarrier::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_at(
        this: *mut Self,
        key: *const *mut StringAt,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StringAt,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StringAt,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStringAt = {
            let mut v = rt::room!(HashKeyStringAt);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStringAt::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_concat(
        this: *mut Self,
        key: *const *mut StringConcat,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StringConcat,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StringConcat,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStringConcat = {
            let mut v = rt::room!(HashKeyStringConcat);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStringConcat::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_equal(
        this: *mut Self,
        key: *const *mut StringEqual,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StringEqual,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StringEqual,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStringEqual = {
            let mut v = rt::room!(HashKeyStringEqual);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStringEqual::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_index_of(
        this: *mut Self,
        key: *const *mut StringIndexOf,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StringIndexOf,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StringIndexOf,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStringIndexOf = {
            let mut v = rt::room!(HashKeyStringIndexOf);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStringIndexOf::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_length(
        this: *mut Self,
        key: *const *mut StringLength,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StringLength,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StringLength,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStringLength = {
            let mut v = rt::room!(HashKeyStringLength);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStringLength::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_locale_compare_intl(
        this: *mut Self,
        key: *const *mut StringLocaleCompareIntl,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StringLocaleCompareIntl,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StringLocaleCompareIntl,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStringLocaleCompareIntl = {
            let mut v = rt::room!(HashKeyStringLocaleCompareIntl);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStringLocaleCompareIntl::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_slice(
        this: *mut Self,
        key: *const *mut StringSlice,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StringSlice,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StringSlice,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStringSlice = {
            let mut v = rt::room!(HashKeyStringSlice);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStringSlice::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_substring(
        this: *mut Self,
        key: *const *mut StringSubstring,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StringSubstring,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut StringSubstring,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyStringSubstring = {
            let mut v = rt::room!(HashKeyStringSubstring);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStringSubstring::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_switch(
        this: *mut Self,
        key: *const *mut Switch,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<*mut Switch, MapSlotTypeSnapshotTableSnapshotNodeBase, *mut Switch, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this),
            ) {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeySwitch = {
            let mut v = rt::room!(HashKeySwitch);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeySwitch::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_tagged_count_leading_zeros(
        this: *mut Self,
        key: *const *mut TaggedCountLeadingZeros,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TaggedCountLeadingZeros,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TaggedCountLeadingZeros,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTaggedCountLeadingZeros = {
            let mut v = rt::room!(HashKeyTaggedCountLeadingZeros);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTaggedCountLeadingZeros::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_tagged_equal(
        this: *mut Self,
        key: *const *mut TaggedEqual,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TaggedEqual,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TaggedEqual,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTaggedEqual = {
            let mut v = rt::room!(HashKeyTaggedEqual);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTaggedEqual::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_tagged_index_constant(
        this: *mut Self,
        key: *const *mut TaggedIndexConstant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TaggedIndexConstant,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TaggedIndexConstant,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTaggedIndexConstant = {
            let mut v = rt::room!(HashKeyTaggedIndexConstant);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTaggedIndexConstant::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_tagged_not_equal(
        this: *mut Self,
        key: *const *mut TaggedNotEqual,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TaggedNotEqual,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TaggedNotEqual,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTaggedNotEqual = {
            let mut v = rt::room!(HashKeyTaggedNotEqual);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTaggedNotEqual::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_test_instance_of(
        this: *mut Self,
        key: *const *mut TestInstanceOf,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TestInstanceOf,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TestInstanceOf,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTestInstanceOf = {
            let mut v = rt::room!(HashKeyTestInstanceOf);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTestInstanceOf::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_test_type_of(
        this: *mut Self,
        key: *const *mut TestTypeOf,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TestTypeOf,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TestTypeOf,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTestTypeOf = {
            let mut v = rt::room!(HashKeyTestTypeOf);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTestTypeOf::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_test_undetectable(
        this: *mut Self,
        key: *const *mut TestUndetectable,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TestUndetectable,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TestUndetectable,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTestUndetectable = {
            let mut v = rt::room!(HashKeyTestUndetectable);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTestUndetectable::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_throw(
        this: *mut Self,
        key: *const *mut Throw,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<*mut Throw, MapSlotTypeSnapshotTableSnapshotNodeBase, *mut Throw, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this),
            ) {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyThrow = {
            let mut v = rt::room!(HashKeyThrow);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyThrow::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_throw_if_not_callable(
        this: *mut Self,
        key: *const *mut ThrowIfNotCallable,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ThrowIfNotCallable,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ThrowIfNotCallable,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyThrowIfNotCallable = {
            let mut v = rt::room!(HashKeyThrowIfNotCallable);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyThrowIfNotCallable::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_throw_if_not_super_constructor(
        this: *mut Self,
        key: *const *mut ThrowIfNotSuperConstructor,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ThrowIfNotSuperConstructor,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ThrowIfNotSuperConstructor,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyThrowIfNotSuperConstructor = {
            let mut v = rt::room!(HashKeyThrowIfNotSuperConstructor);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyThrowIfNotSuperConstructor::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_throw_reference_error_if_tdz_hole(
        this: *mut Self,
        key: *const *mut ThrowReferenceErrorIfTdzHole,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ThrowReferenceErrorIfTdzHole,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ThrowReferenceErrorIfTdzHole,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyThrowReferenceErrorIfTdzHole = {
            let mut v = rt::room!(HashKeyThrowReferenceErrorIfTdzHole);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyThrowReferenceErrorIfTdzHole::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_throw_super_already_called_if_not_tdz_hole(
        this: *mut Self,
        key: *const *mut ThrowSuperAlreadyCalledIfNotTdzHole,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ThrowSuperAlreadyCalledIfNotTdzHole,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ThrowSuperAlreadyCalledIfNotTdzHole,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyThrowSuperAlreadyCalledIfNotTdzHole = {
            let mut v = rt::room!(HashKeyThrowSuperAlreadyCalledIfNotTdzHole);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyThrowSuperAlreadyCalledIfNotTdzHole::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_throw_super_not_called_if_tdz_hole(
        this: *mut Self,
        key: *const *mut ThrowSuperNotCalledIfTdzHole,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ThrowSuperNotCalledIfTdzHole,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ThrowSuperNotCalledIfTdzHole,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyThrowSuperNotCalledIfTdzHole = {
            let mut v = rt::room!(HashKeyThrowSuperNotCalledIfTdzHole);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyThrowSuperNotCalledIfTdzHole::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_to_boolean(
        this: *mut Self,
        key: *const *mut ToBoolean,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ToBoolean,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ToBoolean,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyToBoolean = {
            let mut v = rt::room!(HashKeyToBoolean);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyToBoolean::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_to_boolean_logical_not(
        this: *mut Self,
        key: *const *mut ToBooleanLogicalNot,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ToBooleanLogicalNot,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ToBooleanLogicalNot,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyToBooleanLogicalNot = {
            let mut v = rt::room!(HashKeyToBooleanLogicalNot);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyToBooleanLogicalNot::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_to_name(
        this: *mut Self,
        key: *const *mut ToName,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<*mut ToName, MapSlotTypeSnapshotTableSnapshotNodeBase, *mut ToName, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this),
            ) {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyToName = {
            let mut v = rt::room!(HashKeyToName);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyToName::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_to_number_or_numeric(
        this: *mut Self,
        key: *const *mut ToNumberOrNumeric,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ToNumberOrNumeric,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ToNumberOrNumeric,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyToNumberOrNumeric = {
            let mut v = rt::room!(HashKeyToNumberOrNumeric);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyToNumberOrNumeric::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_to_object(
        this: *mut Self,
        key: *const *mut ToObject,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ToObject,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ToObject,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyToObject = {
            let mut v = rt::room!(HashKeyToObject);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyToObject::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_to_string(
        this: *mut Self,
        key: *const *mut ToString,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ToString,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut ToString,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyToString = {
            let mut v = rt::room!(HashKeyToString);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyToString::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_transition_and_store_array_element(
        this: *mut Self,
        key: *const *mut TransitionAndStoreArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TransitionAndStoreArrayElement,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TransitionAndStoreArrayElement,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTransitionAndStoreArrayElement = {
            let mut v = rt::room!(HashKeyTransitionAndStoreArrayElement);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTransitionAndStoreArrayElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_transition_elements_kind(
        this: *mut Self,
        key: *const *mut TransitionElementsKind,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TransitionElementsKind,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TransitionElementsKind,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTransitionElementsKind = {
            let mut v = rt::room!(HashKeyTransitionElementsKind);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTransitionElementsKind::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_transition_elements_kind_or_check_map(
        this: *mut Self,
        key: *const *mut TransitionElementsKindOrCheckMap,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TransitionElementsKindOrCheckMap,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TransitionElementsKindOrCheckMap,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTransitionElementsKindOrCheckMap = {
            let mut v = rt::room!(HashKeyTransitionElementsKindOrCheckMap);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTransitionElementsKindOrCheckMap::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_trap(
        this: *mut Self,
        key: *const *mut Trap,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<*mut Trap, MapSlotTypeSnapshotTableSnapshotNodeBase, *mut Trap, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this),
            ) {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTrap = {
            let mut v = rt::room!(HashKeyTrap);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTrap::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_truncate_checked_number_as_safe_int_to_int32(
        this: *mut Self,
        key: *const *mut TruncateCheckedNumberAsSafeIntToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TruncateCheckedNumberAsSafeIntToInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TruncateCheckedNumberAsSafeIntToInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTruncateCheckedNumberAsSafeIntToInt32 = {
            let mut v = rt::room!(HashKeyTruncateCheckedNumberAsSafeIntToInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTruncateCheckedNumberAsSafeIntToInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_truncate_checked_number_or_oddball_to_int32(
        this: *mut Self,
        key: *const *mut TruncateCheckedNumberOrOddballToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TruncateCheckedNumberOrOddballToInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TruncateCheckedNumberOrOddballToInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTruncateCheckedNumberOrOddballToInt32 = {
            let mut v = rt::room!(HashKeyTruncateCheckedNumberOrOddballToInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTruncateCheckedNumberOrOddballToInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_truncate_float64_as_safe_int_to_int32(
        this: *mut Self,
        key: *const *mut TruncateFloat64AsSafeIntToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TruncateFloat64AsSafeIntToInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TruncateFloat64AsSafeIntToInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTruncateFloat64AsSafeIntToInt32 = {
            let mut v = rt::room!(HashKeyTruncateFloat64AsSafeIntToInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTruncateFloat64AsSafeIntToInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_truncate_float64_to_int32(
        this: *mut Self,
        key: *const *mut TruncateFloat64ToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TruncateFloat64ToInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TruncateFloat64ToInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTruncateFloat64ToInt32 = {
            let mut v = rt::room!(HashKeyTruncateFloat64ToInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTruncateFloat64ToInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_truncate_holey_float64_as_safe_int_to_int32(
        this: *mut Self,
        key: *const *mut TruncateHoleyFloat64AsSafeIntToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TruncateHoleyFloat64AsSafeIntToInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TruncateHoleyFloat64AsSafeIntToInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTruncateHoleyFloat64AsSafeIntToInt32 = {
            let mut v = rt::room!(HashKeyTruncateHoleyFloat64AsSafeIntToInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTruncateHoleyFloat64AsSafeIntToInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_truncate_holey_float64_to_int32(
        this: *mut Self,
        key: *const *mut TruncateHoleyFloat64ToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TruncateHoleyFloat64ToInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TruncateHoleyFloat64ToInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTruncateHoleyFloat64ToInt32 = {
            let mut v = rt::room!(HashKeyTruncateHoleyFloat64ToInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTruncateHoleyFloat64ToInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_truncate_uint32_to_int32(
        this: *mut Self,
        key: *const *mut TruncateUint32ToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TruncateUint32ToInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TruncateUint32ToInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTruncateUint32ToInt32 = {
            let mut v = rt::room!(HashKeyTruncateUint32ToInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTruncateUint32ToInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_truncate_unsafe_number_as_safe_int_to_int32(
        this: *mut Self,
        key: *const *mut TruncateUnsafeNumberAsSafeIntToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TruncateUnsafeNumberAsSafeIntToInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TruncateUnsafeNumberAsSafeIntToInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTruncateUnsafeNumberAsSafeIntToInt32 = {
            let mut v = rt::room!(HashKeyTruncateUnsafeNumberAsSafeIntToInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTruncateUnsafeNumberAsSafeIntToInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_truncate_unsafe_number_or_oddball_to_int32(
        this: *mut Self,
        key: *const *mut TruncateUnsafeNumberOrOddballToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TruncateUnsafeNumberOrOddballToInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TruncateUnsafeNumberOrOddballToInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTruncateUnsafeNumberOrOddballToInt32 = {
            let mut v = rt::room!(HashKeyTruncateUnsafeNumberOrOddballToInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTruncateUnsafeNumberOrOddballToInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_trusted_constant(
        this: *mut Self,
        key: *const *mut TrustedConstant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TrustedConstant,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TrustedConstant,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTrustedConstant = {
            let mut v = rt::room!(HashKeyTrustedConstant);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTrustedConstant::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_turbofan_static_assert(
        this: *mut Self,
        key: *const *mut TurbofanStaticAssert,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TurbofanStaticAssert,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut TurbofanStaticAssert,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyTurbofanStaticAssert = {
            let mut v = rt::room!(HashKeyTurbofanStaticAssert);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTurbofanStaticAssert::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_uint32_constant(
        this: *mut Self,
        key: *const *mut Uint32Constant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Uint32Constant,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Uint32Constant,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyUint32Constant = {
            let mut v = rt::room!(HashKeyUint32Constant);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUint32Constant::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_uint32_to_number(
        this: *mut Self,
        key: *const *mut Uint32ToNumber,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Uint32ToNumber,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Uint32ToNumber,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyUint32ToNumber = {
            let mut v = rt::room!(HashKeyUint32ToNumber);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUint32ToNumber::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_uint32_to_uint8_clamped(
        this: *mut Self,
        key: *const *mut Uint32ToUint8Clamped,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Uint32ToUint8Clamped,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut Uint32ToUint8Clamped,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyUint32ToUint8Clamped = {
            let mut v = rt::room!(HashKeyUint32ToUint8Clamped);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUint32ToUint8Clamped::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_float64_to_holey_float64(
        this: *mut Self,
        key: *const *mut UnsafeFloat64ToHoleyFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeFloat64ToHoleyFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut UnsafeFloat64ToHoleyFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyUnsafeFloat64ToHoleyFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeFloat64ToHoleyFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUnsafeFloat64ToHoleyFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_float64_to_int32(
        this: *mut Self,
        key: *const *mut UnsafeFloat64ToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeFloat64ToInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut UnsafeFloat64ToInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyUnsafeFloat64ToInt32 = {
            let mut v = rt::room!(HashKeyUnsafeFloat64ToInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUnsafeFloat64ToInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_holey_float64_to_float64(
        this: *mut Self,
        key: *const *mut UnsafeHoleyFloat64ToFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeHoleyFloat64ToFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut UnsafeHoleyFloat64ToFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyUnsafeHoleyFloat64ToFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeHoleyFloat64ToFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUnsafeHoleyFloat64ToFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_holey_float64_to_int32(
        this: *mut Self,
        key: *const *mut UnsafeHoleyFloat64ToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeHoleyFloat64ToInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut UnsafeHoleyFloat64ToInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyUnsafeHoleyFloat64ToInt32 = {
            let mut v = rt::room!(HashKeyUnsafeHoleyFloat64ToInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUnsafeHoleyFloat64ToInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_int32_to_uint32(
        this: *mut Self,
        key: *const *mut UnsafeInt32ToUint32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeInt32ToUint32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut UnsafeInt32ToUint32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyUnsafeInt32ToUint32 = {
            let mut v = rt::room!(HashKeyUnsafeInt32ToUint32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUnsafeInt32ToUint32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_number_or_oddball_to_float64(
        this: *mut Self,
        key: *const *mut UnsafeNumberOrOddballToFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeNumberOrOddballToFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut UnsafeNumberOrOddballToFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyUnsafeNumberOrOddballToFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeNumberOrOddballToFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUnsafeNumberOrOddballToFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_number_or_oddball_to_holey_float64(
        this: *mut Self,
        key: *const *mut UnsafeNumberOrOddballToHoleyFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeNumberOrOddballToHoleyFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut UnsafeNumberOrOddballToHoleyFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyUnsafeNumberOrOddballToHoleyFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeNumberOrOddballToHoleyFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUnsafeNumberOrOddballToHoleyFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_number_to_float64(
        this: *mut Self,
        key: *const *mut UnsafeNumberToFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeNumberToFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut UnsafeNumberToFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyUnsafeNumberToFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeNumberToFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUnsafeNumberToFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_smi_tag_float64(
        this: *mut Self,
        key: *const *mut UnsafeSmiTagFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeSmiTagFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut UnsafeSmiTagFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyUnsafeSmiTagFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeSmiTagFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUnsafeSmiTagFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_smi_tag_holey_float64(
        this: *mut Self,
        key: *const *mut UnsafeSmiTagHoleyFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeSmiTagHoleyFloat64,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut UnsafeSmiTagHoleyFloat64,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyUnsafeSmiTagHoleyFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeSmiTagHoleyFloat64);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUnsafeSmiTagHoleyFloat64::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_smi_tag_int32(
        this: *mut Self,
        key: *const *mut UnsafeSmiTagInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeSmiTagInt32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut UnsafeSmiTagInt32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyUnsafeSmiTagInt32 = {
            let mut v = rt::room!(HashKeyUnsafeSmiTagInt32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUnsafeSmiTagInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_smi_tag_int_ptr(
        this: *mut Self,
        key: *const *mut UnsafeSmiTagIntPtr,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeSmiTagIntPtr,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut UnsafeSmiTagIntPtr,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyUnsafeSmiTagIntPtr = {
            let mut v = rt::room!(HashKeyUnsafeSmiTagIntPtr);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUnsafeSmiTagIntPtr::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_smi_tag_uint32(
        this: *mut Self,
        key: *const *mut UnsafeSmiTagUint32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeSmiTagUint32,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut UnsafeSmiTagUint32,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyUnsafeSmiTagUint32 = {
            let mut v = rt::room!(HashKeyUnsafeSmiTagUint32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUnsafeSmiTagUint32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_smi_untag(
        this: *mut Self,
        key: *const *mut UnsafeSmiUntag,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeSmiUntag,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut UnsafeSmiUntag,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyUnsafeSmiUntag = {
            let mut v = rt::room!(HashKeyUnsafeSmiUntag);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUnsafeSmiUntag::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unwrap_string_wrapper(
        this: *mut Self,
        key: *const *mut UnwrapStringWrapper,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnwrapStringWrapper,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut UnwrapStringWrapper,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyUnwrapStringWrapper = {
            let mut v = rt::room!(HashKeyUnwrapStringWrapper);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUnwrapStringWrapper::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_update_js_array_length(
        this: *mut Self,
        key: *const *mut UpdateJSArrayLength,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UpdateJSArrayLength,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut UpdateJSArrayLength,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyUpdateJSArrayLength = {
            let mut v = rt::room!(HashKeyUpdateJSArrayLength);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUpdateJSArrayLength::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_virtual_object(
        this: *mut Self,
        key: *const *mut VirtualObject,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut VirtualObject,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut VirtualObject,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyVirtualObject = {
            let mut v = rt::room!(HashKeyVirtualObject);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyVirtualObject::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_weak_map_prototype_get(
        this: *mut Self,
        key: *const *mut WeakMapPrototypeGet,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut WeakMapPrototypeGet,
                MapSlotTypeSnapshotTableSnapshotNodeBase,
                *mut WeakMapPrototypeGet,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this))
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeSnapshotTableSnapshotNodeBase>(this), false);
            }
        }
        let mut hash_key: HashKeyWeakMapPrototypeGet = {
            let mut v = rt::room!(HashKeyWeakMapPrototypeGet);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot_snapshot_table_snapshot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyWeakMapPrototypeGet::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_snapshot_table_snapshot(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeSnapshotTableSnapshotNodeBase>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<MapSlotTypeSnapshotTableSnapshotNodeBase, FlatHashMapPolicyBase>(
                        set, old_slot,
                    );
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetObjectField {
    #[inline(always)]
    pub unsafe fn to_slot_key(buf: *mut rt::c_void) -> *mut map_slot_type<ObjectField, SnapshotTableKeyObjectField> {
        buf as *mut map_slot_type<ObjectField, SnapshotTableKeyObjectField>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_object_field(
        this: *mut Self,
        key: *const ObjectField,
    ) -> PairObjectField {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                ObjectField,
                map_slot_type<ObjectField, SnapshotTableKeyObjectField>,
                ObjectField,
                FlatHashMapPolicyBase,
            >(
                this, *key, Self::single_slot::<map_slot_type<ObjectField, SnapshotTableKeyObjectField>>(this)
            ) {
                return PairObjectField::with_u1(
                    Self::single_slot::<map_slot_type<ObjectField, SnapshotTableKeyObjectField>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyObjectField = {
            let mut v = rt::room!(HashKeyObjectField);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        PairObjectField::with_u1(
            Self::to_slot_key(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyObjectField::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_key(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<ObjectField, SnapshotTableKeyObjectField>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<ObjectField, SnapshotTableKeyObjectField>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_ptr_3::<true>(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetPhiPtrPairZoneAllocatorValueNode {
    #[inline(always)]
    pub unsafe fn to_slot_value_node_ptr_snapshot_table_key(buf: *mut rt::c_void) -> *mut MapSlotTypeValueNode {
        buf as *mut MapSlotTypeValueNode
    }

    #[inline]
    pub unsafe fn unchecked_deref_const_iterator(
        it: RawHashSetConstIteratorPhiPtrFlatHashMapPolicyValueNode,
    ) -> *const PairPhiPtr {
        it.unchecked_deref()
    }

    #[inline]
    pub unsafe fn unchecked_equals_const_iterator(
        a: RawHashSetConstIteratorPhiPtrFlatHashMapPolicyValueNode,
        b: RawHashSetConstIteratorPhiPtrFlatHashMapPolicyValueNode,
    ) -> bool {
        a.unchecked_equals(b)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_value_node_ptr_snapshot_table_key(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeValueNode>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<MapSlotTypeValueNode, FlatHashMapPolicyBase>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetPhiPtrPairZoneAllocatorPhi {
    #[inline(always)]
    pub unsafe fn to_slot_phi_ptr(buf: *mut rt::c_void) -> *mut map_slot_type<*mut Phi, *mut Phi> {
        buf as *mut map_slot_type<*mut Phi, *mut Phi>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_phi_ptr(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*mut Phi, *mut Phi>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash =
                        Self::hash_of_ptr::<map_slot_type<*mut Phi, *mut Phi>, FlatHashMapPolicyBase>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetValueNodePtrPairZoneAllocatorIsize {
    #[inline(always)]
    pub unsafe fn to_slot_isize(buf: *mut rt::c_void) -> *mut map_slot_type<*mut ValueNode, isize> {
        buf as *mut map_slot_type<*mut ValueNode, isize>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_isize(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*mut ValueNode, isize>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash =
                        Self::hash_of_ptr::<map_slot_type<*mut ValueNode, isize>, FlatHashMapPolicyBase>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetValueNodePtrPairZoneAllocatorBasicBlock {
    #[inline(always)]
    pub unsafe fn to_slot_basic_block(buf: *mut rt::c_void) -> *mut map_slot_type<*mut ValueNode, *mut BasicBlock> {
        buf as *mut map_slot_type<*mut ValueNode, *mut BasicBlock>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_basic_block(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*mut ValueNode, *mut BasicBlock>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<map_slot_type<*mut ValueNode, *mut BasicBlock>, FlatHashMapPolicyBase>(
                        set, old_slot,
                    );
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetValueNodePtrPairZoneAllocatorValueNode {
    #[inline(always)]
    pub unsafe fn to_slot_value_node_ptr(buf: *mut rt::c_void) -> *mut map_slot_type<*mut ValueNode, *mut ValueNode> {
        buf as *mut map_slot_type<*mut ValueNode, *mut ValueNode>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_phi_value_node(
        this: *mut Self,
        key: *const *mut Phi,
    ) -> PairValueNodePtrMapSlotTypePtr_3 {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<*mut Phi, map_slot_type<*mut ValueNode, *mut ValueNode>, *mut Phi, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut ValueNode, *mut ValueNode>>(this),
            ) {
                return PairValueNodePtrMapSlotTypePtr_3::with_u1(
                    Self::single_slot::<map_slot_type<*mut ValueNode, *mut ValueNode>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyPhi_2 = {
            let mut v = rt::room!(HashKeyPhi_2);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        PairValueNodePtrMapSlotTypePtr_3::with_u1(
            Self::to_slot_value_node_ptr(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyPhi_2::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot_value_node_ptr(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*mut ValueNode, *mut ValueNode>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<map_slot_type<*mut ValueNode, *mut ValueNode>, FlatHashMapPolicyBase>(
                        set, old_slot,
                    );
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl raw_hash_set<FlatHashSetPolicy<*mut HeapObjectHeader>> {
    #[inline]
    pub unsafe fn move_common_heap_object_header(
        rhs_is_full_soo: bool,
        rhs_alloc: *mut allocator<i8>,
        lhs: *mut CommonFields,
        rhs: *mut CommonFields,
    ) {
        if common_policy_traits::<FlatHashSetPolicy<*mut HeapObjectHeader>>::transfer_uses_memcpy::<true>()
            || !rhs_is_full_soo
        {
            *lhs = *rhs;
        } else {
            CommonFields::move_non_heap_or_soo_fields(lhs, rhs);
            common_policy_traits::<FlatHashSetPolicy<*mut HeapObjectHeader>>::transfer_ptr::<allocator<i8>>(
                rhs_alloc,
                Self::to_slot::<*mut HeapObjectHeader>(CommonFields::soo_data_mut(lhs)),
                Self::to_slot::<*mut HeapObjectHeader>(CommonFields::soo_data_mut(rhs)),
            );
        }
    }

    #[inline]
    pub unsafe fn assign_impl_heap_object_header(this: *mut Self, that: *mut Self) -> *mut Self {
        // We don't bother checking for this/that aliasing. We just need to avoid
        // breaking the invariants in that case.
        Self::destructor_impl_4(this);
        Self::move_common_heap_object_header(
            Self::is_full_soo::<*mut HeapObjectHeader>(that),
            Self::char_alloc_ref(that),
            Self::common(this),
            Self::common(that),
        );
        copy_alloc(Self::char_alloc_ref(this), Self::char_alloc_ref(that), rt::zeroed!(integral_constant<bool>));
        *Self::common(that) = CommonFields::create_default_soo_enabled();
        this
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_heap_object_header(
        this: *mut Self,
        key: *const *mut HeapObjectHeader,
    ) -> pair<*mut *mut HeapObjectHeader, bool> {
        let mut slot = Self::single_slot::<*mut HeapObjectHeader>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            *mut HeapObjectHeader,
            *mut HeapObjectHeader,
            *mut HeapObjectHeader,
            HashEqEq<*mut HeapObjectHeader>,
            *mut HeapObjectHeader,
            FlatHashSetPolicy<*mut HeapObjectHeader>,
        >(this, *key, slot)
        {
            return pair::<*mut *mut HeapObjectHeader, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyHeapObjectHeader_3 = {
            let mut v = rt::room!(HashKeyHeapObjectHeader_3);
            _ = *Self::hash_ref::<HashEqHash<*mut HeapObjectHeader>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*mut HeapObjectHeader>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyHeapObjectHeader_3::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashSetPolicy<*mut HeapObjectHeader>>::destroy_is_trivial_allocator() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl)
        }
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<*mut HeapObjectHeader>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*mut HeapObjectHeader>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        *mut HeapObjectHeader,
                        HashEqHash<*mut HeapObjectHeader>,
                        *mut HeapObjectHeader,
                        FlatHashSetPolicy<*mut HeapObjectHeader>,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetU32 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_wasm_code_pointer(
        this: *mut Self,
        key: *const WasmCodePointer,
    ) -> PairWasmCodePointer {
        let mut slot = Self::single_slot::<map_slot_type<WasmCodePointer, u32>>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return PairWasmCodePointer::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            WasmCodePointer,
            map_slot_type<WasmCodePointer, u32>,
            WasmCodePointer,
            equal_to<WasmCodePointer>,
            pair<WasmCodePointer, u32>,
            FlatHashMapPolicyBase,
        >(this, *key, slot)
        {
            return PairWasmCodePointer::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyWasmCodePointer = {
            let mut v = rt::room!(HashKeyWasmCodePointer);
            _ = *Self::hash_ref::<Hash<WasmCodePointer>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<map_slot_type<WasmCodePointer, u32>>(
            grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyWasmCodePointer::get_hash),
                force_sampling,
            ),
        );
        PairWasmCodePointer::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn unchecked_deref_const_iterator(
        it: RawHashSetConstIteratorWasmCodePointer,
    ) -> *const pair<WasmCodePointer, u32> {
        it.unchecked_deref()
    }

    #[inline]
    pub unsafe fn unchecked_equals_const_iterator(
        a: RawHashSetConstIteratorWasmCodePointer,
        b: RawHashSetConstIteratorWasmCodePointer,
    ) -> bool {
        a.unchecked_equals(b)
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<WasmCodePointer, u32>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<WasmCodePointer, u32>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<WasmCodePointer, u32>,
                        Hash<WasmCodePointer>,
                        pair<WasmCodePointer, u32>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl raw_hash_set<FlatHashSetPolicy<*const AstRawString>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_ast_raw_string(
        this: *mut Self,
        key: *const *const AstRawString,
    ) -> pair<*mut *const AstRawString, bool> {
        let mut slot = Self::single_slot::<*const AstRawString>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            *const AstRawString,
            *const AstRawString,
            *const AstRawString,
            HashEqEq<*const AstRawString>,
            *const AstRawString,
            FlatHashSetPolicy<*const AstRawString>,
        >(this, *key, slot)
        {
            return pair::<*mut *const AstRawString, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyAstRawString = {
            let mut v = rt::room!(HashKeyAstRawString);
            _ = *Self::hash_ref::<HashEqHash<*const AstRawString>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*const AstRawString>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyAstRawString::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<*const AstRawString>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*const AstRawString>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        *const AstRawString,
                        HashEqHash<*const AstRawString>,
                        *const AstRawString,
                        FlatHashSetPolicy<*const AstRawString>,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl raw_hash_set<FlatHashSetPolicy<*const PackNode>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_pack_node(
        this: *mut Self,
        key: *const *const PackNode,
    ) -> pair<*mut *const PackNode, bool> {
        let mut slot = Self::single_slot::<*const PackNode>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            *const PackNode,
            *const PackNode,
            *const PackNode,
            HashEqEq<*const PackNode>,
            *const PackNode,
            FlatHashSetPolicy<*const PackNode>,
        >(this, *key, slot)
        {
            return pair::<*mut *const PackNode, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyPackNode = {
            let mut v = rt::room!(HashKeyPackNode);
            _ = *Self::hash_ref::<HashEqHash<*const PackNode>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*const PackNode>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyPackNode::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<*const PackNode>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*const PackNode>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        *const PackNode,
                        HashEqHash<*const PackNode>,
                        *const PackNode,
                        FlatHashSetPolicy<*const PackNode>,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl raw_hash_set<FlatHashSetPolicy<*mut Isolate>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_isolate(
        this: *mut Self,
        key: *const *mut Isolate,
    ) -> pair<*mut *mut Isolate, bool> {
        let mut slot = Self::single_slot::<*mut Isolate>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            *mut Isolate,
            *mut Isolate,
            *mut Isolate,
            HashEqEq<*mut Isolate>,
            *mut Isolate,
            FlatHashSetPolicy<*mut Isolate>,
        >(this, *key, slot)
        {
            return pair::<*mut *mut Isolate, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyIsolate = {
            let mut v = rt::room!(HashKeyIsolate);
            _ = *Self::hash_ref::<HashEqHash<*mut Isolate>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*mut Isolate>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyIsolate::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<*mut Isolate>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*mut Isolate>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        *mut Isolate,
                        HashEqHash<*mut Isolate>,
                        *mut Isolate,
                        FlatHashSetPolicy<*mut Isolate>,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl raw_hash_set<FlatHashSetPolicy<*mut NormalPage>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_normal_page(
        this: *mut Self,
        key: *const *mut NormalPage,
    ) -> pair<*mut *mut NormalPage, bool> {
        let mut slot = Self::single_slot::<*mut NormalPage>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            *mut NormalPage,
            *mut NormalPage,
            *mut NormalPage,
            HashEqEq<*mut NormalPage>,
            *mut NormalPage,
            FlatHashSetPolicy<*mut NormalPage>,
        >(this, *key, slot)
        {
            return pair::<*mut *mut NormalPage, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyNormalPage = {
            let mut v = rt::room!(HashKeyNormalPage);
            _ = *Self::hash_ref::<HashEqHash<*mut NormalPage>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*mut NormalPage>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyNormalPage::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashSetPolicy<*mut NormalPage>>::destroy_is_trivial_allocator() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl)
        }
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<*mut NormalPage>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*mut NormalPage>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        *mut NormalPage,
                        HashEqHash<*mut NormalPage>,
                        *mut NormalPage,
                        FlatHashSetPolicy<*mut NormalPage>,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetBasicBlockPtrZoneAllocator {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_basic_block(
        this: *mut Self,
        key: *const *mut BasicBlock,
    ) -> pair<*mut *mut BasicBlock, bool> {
        let mut slot = Self::single_slot::<*mut BasicBlock>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<*mut BasicBlock, *mut BasicBlock, *mut BasicBlock, FlatHashSetPolicy<*mut BasicBlock>>(
            this, *key, slot,
        ) {
            return pair::<*mut *mut BasicBlock, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyBasicBlock_2 = {
            let mut v = rt::room!(HashKeyBasicBlock_2);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyBasicBlock_2::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*mut BasicBlock>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<*mut BasicBlock, FlatHashSetPolicy<*mut BasicBlock>>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetDeoptFramePtrZoneAllocator {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_deopt_frame(
        this: *mut Self,
        key: *const *mut DeoptFrame,
    ) -> pair<*mut *mut DeoptFrame, bool> {
        let mut slot = Self::single_slot::<*mut DeoptFrame>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<*mut DeoptFrame, *mut DeoptFrame, *mut DeoptFrame, FlatHashSetPolicy<*mut DeoptFrame>>(
            this, *key, slot,
        ) {
            return pair::<*mut *mut DeoptFrame, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyDeoptFrame = {
            let mut v = rt::room!(HashKeyDeoptFrame);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyDeoptFrame::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashSetPolicy<*mut DeoptFrame>>::destroy_is_trivial() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl)
        }
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*mut DeoptFrame>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<*mut DeoptFrame, FlatHashSetPolicy<*mut DeoptFrame>>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetPhiPtrZoneAllocator {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_phi(this: *mut Self, key: *const *mut Phi) -> pair<*mut *mut Phi, bool> {
        let mut slot = Self::single_slot::<*mut Phi>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<*mut Phi, *mut Phi, *mut Phi, FlatHashSetPolicy<*mut Phi>>(this, *key, slot) {
            return pair::<*mut *mut Phi, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyPhi = {
            let mut v = rt::room!(HashKeyPhi);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyPhi::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*mut Phi>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<*mut Phi, FlatHashSetPolicy<*mut Phi>>(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl raw_hash_set<FlatHashSetPolicy<*mut VirtualObject>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_virtual_object(
        this: *mut Self,
        key: *const *mut VirtualObject,
    ) -> pair<*mut *mut VirtualObject, bool> {
        let mut slot = Self::single_slot::<*mut VirtualObject>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            *mut VirtualObject,
            *mut VirtualObject,
            *mut VirtualObject,
            HashEqEq<*mut VirtualObject>,
            *mut VirtualObject,
            FlatHashSetPolicy<*mut VirtualObject>,
        >(this, *key, slot)
        {
            return pair::<*mut *mut VirtualObject, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyVirtualObject_2 = {
            let mut v = rt::room!(HashKeyVirtualObject_2);
            _ = *Self::hash_ref::<HashEqHash<*mut VirtualObject>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*mut VirtualObject>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyVirtualObject_2::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<*mut VirtualObject>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*mut VirtualObject>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        *mut VirtualObject,
                        HashEqHash<*mut VirtualObject>,
                        *mut VirtualObject,
                        FlatHashSetPolicy<*mut VirtualObject>,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetNodeInfo {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_node_base(
        this: *mut Self,
        key: *const *const NodeBase,
    ) -> PairNodeBasePtrMapSlotTypePtr {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>>(this);
            if Self::equal_to::<
                *const NodeBase,
                map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>,
                *const NodeBase,
                HashEqEq<*const NodeBase>,
                pair<*const NodeBase, MaglevGraphLabellerNodeInfo>,
                FlatHashMapPolicyBase,
            >(this, *key, a)
            {
                return PairNodeBasePtrMapSlotTypePtr::with_u1(
                    Self::single_slot::<map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyNodeBase = {
            let mut v = rt::room!(HashKeyNodeBase);
            _ = *Self::hash_ref::<HashEqHash<*const NodeBase>>(this);
            v.key = *key;
            v
        };
        PairNodeBasePtrMapSlotTypePtr::with_u1(
            Self::to_slot::<map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>>(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyNodeBase::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_node_base(
        this: *mut Self,
        key: *const *const NodeBase,
    ) -> PairNodeBasePtrMapSlotTypePtr {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_node_base(this, key)
        } else {
            Self::find_or_prepare_insert_large::<
                *const NodeBase,
                map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>,
                HashEqHash<*const NodeBase>,
                *const NodeBase,
                (),
                (),
            >(this, *key)
        }
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots =
            Self::slot_array::<map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>,
                        HashEqHash<*const NodeBase>,
                        pair<*const NodeBase, MaglevGraphLabellerNodeInfo>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_ptr_map_slot_type_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl raw_hash_set<FlatHashMapPolicySnapshotTableSnapshotU32> {
    #[inline]
    pub unsafe fn unchecked_equals(
        a: raw_hash_set_iterator<FlatHashMapPolicySnapshotTableSnapshotU32, MapSlotTypeSnapshotTableSnapshotU32>,
        b: raw_hash_set_iterator<FlatHashMapPolicySnapshotTableSnapshotU32, MapSlotTypeSnapshotTableSnapshotU32>,
    ) -> bool {
        a.unchecked_equals(b)
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<MapSlotTypeSnapshotTableSnapshotU32>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeSnapshotTableSnapshotU32>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        MapSlotTypeSnapshotTableSnapshotU32,
                        Hash<u32>,
                        PairU32ConstSnapshotTableSnapshot,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl raw_hash_set<FlatHashMapPolicyGapMoveTargets> {
    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<MapSlotTypeGapMoveTargets>(src);
        let mut dst_slot = Self::to_slot::<MapSlotTypeGapMoveTargets>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_i32(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<MapSlotTypeGapMoveTargets, PairI32ConstGapMoveTargets>(
            h,
            Self::to_slot::<MapSlotTypeGapMoveTargets>(slot),
        );
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<MapSlotTypeGapMoveTargets>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeGapMoveTargets>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        MapSlotTypeGapMoveTargets,
                        Hash<i32>,
                        PairI32ConstGapMoveTargets,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_i32(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetGapMoveTargets {
    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<map_slot_type<i32, GapMoveTargetsRegister>>(src);
        let mut dst_slot = Self::to_slot::<map_slot_type<i32, GapMoveTargetsRegister>>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_i32(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<map_slot_type<i32, GapMoveTargetsRegister>, pair<i32, GapMoveTargetsRegister>>(
            h,
            Self::to_slot::<map_slot_type<i32, GapMoveTargetsRegister>>(slot),
        );
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<i32, GapMoveTargetsRegister>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<i32, GapMoveTargetsRegister>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<i32, GapMoveTargetsRegister>,
                        Hash<i32>,
                        pair<i32, GapMoveTargetsRegister>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_i32(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl raw_hash_set<FlatHashMapPolicyGapMoveTargets_2> {
    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<MapSlotTypeGapMoveTargets_2>(src);
        let mut dst_slot = Self::to_slot::<MapSlotTypeGapMoveTargets_2>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_i32(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<MapSlotTypeGapMoveTargets_2, PairI32ConstGapMoveTargets_2>(
            h,
            Self::to_slot::<MapSlotTypeGapMoveTargets_2>(slot),
        );
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<MapSlotTypeGapMoveTargets_2>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeGapMoveTargets_2>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        MapSlotTypeGapMoveTargets_2,
                        Hash<i32>,
                        PairI32ConstGapMoveTargets_2,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_i32(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetPooledVirtualMemory {
    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<map_slot_type<*mut Isolate, VectorPooledVirtualMemory>>(src);
        let mut dst_slot = Self::to_slot::<map_slot_type<*mut Isolate, VectorPooledVirtualMemory>>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_map_slot_type_ptr_2(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<
            map_slot_type<*mut Isolate, VectorPooledVirtualMemory>,
            pair<*mut Isolate, VectorPooledVirtualMemory>,
        >(h, Self::to_slot::<map_slot_type<*mut Isolate, VectorPooledVirtualMemory>>(slot));
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if CommonPolicyTraitsPooledVirtualMemory::destroy_is_trivial() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl)
        }
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<*mut Isolate, VectorPooledVirtualMemory>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*mut Isolate, VectorPooledVirtualMemory>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<*mut Isolate, VectorPooledVirtualMemory>,
                        HashEqHash<*mut Isolate>,
                        pair<*mut Isolate, VectorPooledVirtualMemory>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_ptr_2(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetPooledPage {
    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<map_slot_type<*mut Isolate, VectorPooledPage>>(src);
        let mut dst_slot = Self::to_slot::<map_slot_type<*mut Isolate, VectorPooledPage>>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_map_slot_type_ptr_2(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<map_slot_type<*mut Isolate, VectorPooledPage>, pair<*mut Isolate, VectorPooledPage>>(
            h,
            Self::to_slot::<map_slot_type<*mut Isolate, VectorPooledPage>>(slot),
        );
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if CommonPolicyTraitsPooledPage::destroy_is_trivial() { None } else { Some(Self::destroy_slot_fn_impl) }
    }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<*mut Isolate, VectorPooledPage>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*mut Isolate, VectorPooledPage>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<*mut Isolate, VectorPooledPage>,
                        HashEqHash<*mut Isolate>,
                        pair<*mut Isolate, VectorPooledPage>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_ptr_2(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetTraceDescriptor {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<*const HeapObjectHeader, TraceDescriptor>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*const HeapObjectHeader, TraceDescriptor>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<*const HeapObjectHeader, TraceDescriptor>,
                        HashEqHash<*const HeapObjectHeader>,
                        pair<*const HeapObjectHeader, TraceDescriptor>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_ptr_map_slot_type_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetWrapperInfo {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<*const HeapObjectHeader, WrapperInfo>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*const HeapObjectHeader, WrapperInfo>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<*const HeapObjectHeader, WrapperInfo>,
                        HashEqHash<*const HeapObjectHeader>,
                        pair<*const HeapObjectHeader, WrapperInfo>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_ptr_map_slot_type_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetHeapEntryHeapObjectHeader {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<*const HeapObjectHeader, *mut HeapEntry>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*const HeapObjectHeader, *mut HeapEntry>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<*const HeapObjectHeader, *mut HeapEntry>,
                        HashEqHash<*const HeapObjectHeader>,
                        pair<*const HeapObjectHeader, *mut HeapEntry>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetHeapEntryI32 {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<i32, *mut HeapEntry>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<i32, *mut HeapEntry>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let mut begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_ptr::<
                        map_slot_type<i32, *mut HeapEntry>,
                        Hash<i32>,
                        pair<i32, *mut HeapEntry>,
                        FlatHashMapPolicyBase,
                    >(set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

pub static GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_PTR_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*const HeapObjectHeader, TraceDescriptor>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_heap_object_header),
        transfer_n: Some(transfer_n_relocatable_24),
        alloc_policy: P_24_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetTraceDescriptor::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_NONE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<V<None_>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_none),
    transfer_n: Some(transfer_n_relocatable_4),
    alloc_policy: S_P_FLAT_HASH_SET_POLICY_RAW_HASH_SET_2.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(RawHashSetNone::transfer_unprobed_elements_to_next_capacity_fn),
});

pub static GET_POLICY_FUNCTIONS_VALUE_PHI_PTR_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypeValueNode>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_phi),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetPhiPtrPairZoneAllocatorValueNode::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_MUTABLE_PAGE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<*mut MutablePage, UniquePtrTypedSlots>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_mutable_page),
    transfer_n: Some(RawHashSetMutablePage::transfer_n_slots_fn),
    alloc_policy: P_16_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetMutablePage::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_NODE_BASE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_node_base),
    transfer_n: Some(transfer_n_relocatable_48),
    alloc_policy: P_48_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetNodeInfo::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_WASM_CODE_POINTER: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<WasmCodePointer, u32>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_wasm_code_pointer),
    transfer_n: Some(transfer_n_relocatable),
    alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_2.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(RawHashSetU32::transfer_unprobed_elements_to_next_capacity_fn),
});

pub static GET_POLICY_FUNCTIONS_VALUE_STRING: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<MapSlotTypeHeapEntry>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_string),
    transfer_n: Some(raw_hash_set::<FlatHashMapPolicyHeapEntry>::transfer_n_slots_fn),
    alloc_policy: P_32_24_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set::<FlatHashMapPolicyHeapEntry>::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<OpIndex, BlockIndex>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_op_index),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_4.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetOpIndexPairZoneAllocatorBlockIndex::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut ValueNode, *mut ValueNode>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_value_node),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetValueNodePtrPairZoneAllocatorValueNode::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<MapSlotTypeHeapObject>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_heap_object),
    transfer_n: Some(RawHashSetHeapObject::transfer_n_slots_fn),
    alloc_policy: P_40_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetHeapObject::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_PTR_FLAT_HASH_MAP_POLICY_3: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*const HeapObjectHeader, WrapperInfo>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_heap_object_header),
        transfer_n: Some(transfer_n_relocatable_32),
        alloc_policy: P_32_8_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetWrapperInfo::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_4: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_basic_block_2),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetBasicBlockPtrPairZoneAllocatorPhi::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_NODE_BASE_HASH_EQ_HASH: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypeSnapshotTableSnapshotNodeBase>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_node_base_2),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetNodeBase::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_4: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypeBool>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_op_index),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_3.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetOpIndexPairZoneAllocatorBool::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_JS_OBJECT: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<TaggedUnion<UnionCppHeapExternalObject>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_js_object),
    transfer_n: Some(transfer_n_relocatable),
    alloc_policy: P_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetJSObject::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*const BasicBlock, *const BasicBlock>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_basic_block),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_ISOLATE_PTR_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut Isolate, VectorPooledPage>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_isolate),
        transfer_n: Some(RawHashSetPooledPage::transfer_n_slots_fn),
        alloc_policy: P_32_8_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetPooledPage::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_4: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypeGapMoveTargets_2>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_i32),
        transfer_n: Some(raw_hash_set::<FlatHashMapPolicyGapMoveTargets_2>::transfer_n_slots_fn),
        alloc_policy: P_48_4_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set::<FlatHashMapPolicyGapMoveTargets_2>::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_DEOPT_FRAME_PTR_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypeRegister>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_deopt_frame),
        transfer_n: Some(RawHashSetDeoptFramePtrPairZoneAllocator::transfer_n_slots_fn),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetDeoptFramePtrPairZoneAllocator::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_MEMORY_ADDRESS: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_memory_address),
    transfer_n: Some(transfer_n_relocatable_24),
    alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_5.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetMemoryAddress::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_INLINED_ALLOCATION_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut InlinedAllocation, CandidateStatus>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_inlined_allocation),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetInlinedAllocationCandidateStatus::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_BASE_PAGE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<*mut BasePage, isize>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_base_page),
    transfer_n: Some(transfer_n_relocatable_16),
    alloc_policy: P_16_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetBasePage::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_3: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypeOpIndexZoneVector>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_op_index),
        transfer_n: Some(RawHashSetOpIndexPairZoneAllocatorOpIndex::transfer_n_slots_fn),
        alloc_policy: S_P_OP_INDEX.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetOpIndexPairZoneAllocatorOpIndex::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_V_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypeElidedStringPart>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_string_v),
        transfer_n: Some(RawHashSetString::transfer_n_slots_fn),
        alloc_policy: S_P_STRING.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetString::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<i32, *mut HeapEntry>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_i32),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: P_16_4_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetHeapEntryI32::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_USIZE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<MapSlotTypeHeapNumber>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_usize),
    transfer_n: Some(transfer_n_relocatable_16),
    alloc_policy: P_16_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set::<FlatHashMapPolicyHeapNumber>::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_ISOLATE_PTR_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut Isolate, VectorPooledVirtualMemory>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_isolate),
        transfer_n: Some(RawHashSetPooledVirtualMemory::transfer_n_slots_fn),
        alloc_policy: P_32_8_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetPooledVirtualMemory::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_7: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_op_index), transfer_n: Some(transfer_n_relocatable_16), alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_3.p() as *const AllocPolicy, transfer_unprobed_elements_to_next_capacity: Some(RawHashSetOpIndexPairZoneAllocatorStringEscapeAnalysisReducerDeduplicator::transfer_unprobed_elements_to_next_capacity_fn) });

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_I32: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypeOpIndexSnapshotTableKeyDoublyThreadedList>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_i32),
        transfer_n: Some(RawHashSetI32PairZoneAllocator::transfer_n_slots_fn),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_3.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetI32PairZoneAllocator::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_ALLOCATE_OP: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<*const AllocateOp, u32>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_allocate_op),
    transfer_n: Some(transfer_n_relocatable_16),
    alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetAllocateOpU32::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY_3: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypeSnapshotTableSnapshotU32>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_u32),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: P_16_4_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set::<FlatHashMapPolicySnapshotTableSnapshotU32>::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_PAIR_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypeStoreObservability>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_op_index_pair),
        transfer_n: Some(RawHashSetOpIndexPairPairZoneAllocator::transfer_n_slots_fn),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetOpIndexPairPairZoneAllocator::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_INSTRUCTION: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<*const Instruction, SourcePosition>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_instruction),
    transfer_n: Some(transfer_n_relocatable_16),
    alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetInstruction::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut ValueNode, isize>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_value_node),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetValueNodePtrPairZoneAllocatorIsize::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_3: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<i32, GapMoveTargetsRegister>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_i32),
        transfer_n: Some(RawHashSetGapMoveTargets::transfer_n_slots_fn),
        alloc_policy: P_48_4_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetGapMoveTargets::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<OpIndex, BaseData>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_op_index),
        transfer_n: Some(RawHashSetOpIndexPairZoneAllocatorBaseData::transfer_n_slots_fn),
        alloc_policy: S_P_OP_INDEX_2.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetOpIndexPairZoneAllocatorBaseData::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_AST_RAW_STRING_PTR_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*const AstRawString, i32>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_ast_raw_string),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetAstRawString::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY_3: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut ValueNode, *mut BasicBlock>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_value_node),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetValueNodePtrPairZoneAllocatorBasicBlock::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY_U32: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<u32, u32>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_u32),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_4.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetU32PairZoneAllocator::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<u32, RegallocLoopInfo>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_u32),
        transfer_n: Some(RawHashSetRegallocLoopInfo::transfer_n_slots_fn),
        alloc_policy: P_40_4_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetRegallocLoopInfo::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut BasicBlock, *mut BasicBlock>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_basic_block_2),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock_2::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_INLINED_ALLOCATION: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut InlinedAllocation, *mut BasicBlock>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_inlined_allocation),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetInlinedAllocationBasicBlock::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_3: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypeMaybeSnapshot>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_basic_block_2),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetBasicBlockPtrPairZoneAllocatorMaybeSnapshot::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_5: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypeMapMaskAndOr>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_op_index),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_3.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetOpIndexPairZoneAllocatorMapMaskAndOr::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypeGapMoveTargets>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_i32),
        transfer_n: Some(raw_hash_set::<FlatHashMapPolicyGapMoveTargets>::transfer_n_slots_fn),
        alloc_policy: P_48_4_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set::<FlatHashMapPolicyGapMoveTargets>::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_BLOCK: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<*mut Block, BlockPhis>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_block),
    transfer_n: Some(RawHashSetBlock::transfer_n_slots_fn),
    alloc_policy: S_P_BLOCK.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(RawHashSetBlock::transfer_unprobed_elements_to_next_capacity_fn),
});

pub static GET_POLICY_FUNCTIONS_VALUE_ALLOCATE_OP_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<*const AllocateOp, *const AllocateOp>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_allocate_op),
    transfer_n: Some(transfer_n_relocatable_16),
    alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetAllocateOpAllocateOp::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_PHI_PTR_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut Phi, *mut Phi>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_phi),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetPhiPtrPairZoneAllocatorPhi::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_OBJECT_FIELD: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<ObjectField, SnapshotTableKeyObjectField>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_object_field),
    transfer_n: Some(transfer_n_relocatable_24),
    alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_5.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetObjectField::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_BLOCK_INDEX: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<MapSlotTypeVariable>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_block_index),
    transfer_n: Some(RawHashSetBlockIndex::transfer_n_slots_fn),
    alloc_policy: S_P_BLOCK_INDEX.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetBlockIndex::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_6: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypeValueType>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_op_index),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_3.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetOpIndexPairZoneAllocatorValueType::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_LOAD_TAGGED_FIELD: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<*mut LoadTaggedField, *mut ValueNode>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_load_tagged_field),
    transfer_n: Some(transfer_n_relocatable_16),
    alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetLoadTaggedField::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_TAGGED_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<Tagged<String>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_string_tagged),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: P_8_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetString_2::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<u32, *mut HeapEntry>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_u32),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: P_16_4_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetHeapEntryU32::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_PTR_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*const HeapObjectHeader, *mut HeapEntry>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_heap_object_header),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: P_16_8_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetHeapEntryHeapObjectHeader::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_PACK_NODE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<*const PackNode>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_pack_node),
    transfer_n: Some(transfer_n_relocatable),
    alloc_policy: P_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set::<FlatHashSetPolicy<*const PackNode>>::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_AST_RAW_STRING_PTR_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<*const AstRawString>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_ast_raw_string),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: P_8_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set::<FlatHashSetPolicy<*const AstRawString>>::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_PTR_FLAT_HASH_SET_POLICY_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<*const HeapObjectHeader>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_heap_object_header),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: P_8_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set::<FlatHashSetPolicy<*const HeapObjectHeader>>::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_PHI_PTR_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<*mut Phi>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_phi),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: S_P_PTR_FLAT_HASH_SET_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetPhiPtrZoneAllocator::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_PTR_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<*mut BasicBlock>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_basic_block_2),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: S_P_PTR_FLAT_HASH_SET_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetBasicBlockPtrZoneAllocator::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_PTR_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<*mut ValueNode>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_value_node),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: S_P_PTR_FLAT_HASH_SET_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetValueNodePtrZoneAllocator::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_ISOLATE_PTR_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<*mut Isolate>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_isolate),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: P_8_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set::<FlatHashSetPolicy<*mut Isolate>>::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_NORMAL_PAGE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<*mut NormalPage>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_normal_page),
    transfer_n: Some(transfer_n_relocatable),
    alloc_policy: P_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set::<FlatHashSetPolicy<*mut NormalPage>>::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_DEOPT_FRAME_PTR_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<*mut DeoptFrame>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_deopt_frame),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: S_P_PTR_FLAT_HASH_SET_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetDeoptFramePtrZoneAllocator::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_VIRTUAL_OBJECT: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<*mut VirtualObject>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_virtual_object),
    transfer_n: Some(transfer_n_relocatable),
    alloc_policy: P_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set::<FlatHashSetPolicy<*mut VirtualObject>>::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_PTR_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<*mut HeapObjectHeader>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_heap_object_header_2),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: P_8_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<i32>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_i32),
        transfer_n: Some(transfer_n_relocatable_4),
        alloc_policy: S_P_FLAT_HASH_SET_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set::<FlatHashSetPolicy<i32>>::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<u32>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_u32),
        transfer_n: Some(transfer_n_relocatable_4),
        alloc_policy: S_P_FLAT_HASH_SET_POLICY_RAW_HASH_SET_2.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetU32ZoneAllocator::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

impl HashtableFreeFunctionsAccess {
    #[inline]
    pub unsafe fn erase_if(
        pred: *mut FilterSampledObjectsClosure,
        mut c: *mut raw_hash_set<FlatHashSetPolicy<*mut HeapObjectHeader>>,
    ) -> usize {
        if raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::empty(c) {
            return 0;
        }
        if raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::is_small(c) {
            let it =
                raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::single_iterator::<*mut HeapObjectHeader>(c);
            if !FilterSampledObjectsClosure::call(
                pred,
                *RawHashSetIteratorHeapObjectHeaderPtrFlatHashSetPolicy_2::deref(&raw const it),
            ) {
                return 0;
            }
            raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::erase_meta_only_small::<*mut HeapObjectHeader>(c);
            return 1;
        }
        raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::size(c);
        let mut num_deleted: usize = 0;
        iterate_over_full_slots(
            raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::common(c),
            size_of::<*mut HeapObjectHeader>(),
            FunctionRef_14::new::<
                *mut HashtableFreeFunctionsAccessEraseIfClosure,
                HashtableFreeFunctionsAccessEraseIfClosure,
            >(&mut HashtableFreeFunctionsAccessEraseIfClosure {
                pred,
                c: &raw mut c,
                num_deleted: &raw mut num_deleted,
            }),
        );
        // NOTE: iterate_over_full_slots allow removal of the current element, so we
        // verify the size additionally here.
        num_deleted
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashtableFreeFunctionsAccessEraseIfClosure {
    pub pred: *mut FilterSampledObjectsClosure,
    pub c: *mut *mut raw_hash_set<FlatHashSetPolicy<*mut HeapObjectHeader>>,
    pub num_deleted: *mut usize,
}

impl HashtableFreeFunctionsAccessEraseIfClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, ctrl: *const ctrl_t, slot_void: *mut rt::c_void) {
        let slot = slot_void as *mut *mut HeapObjectHeader;
        if FilterSampledObjectsClosure::call(
            (*this).pred,
            *common_policy_traits::<FlatHashSetPolicy<*mut HeapObjectHeader>>::element::<
                *mut HeapObjectHeader,
                *mut HeapObjectHeader,
                FlatHashSetPolicy<*mut HeapObjectHeader>,
            >(slot),
        ) {
            erase_meta_only_large(
                raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::common(*(*this).c),
                rt::ptr_diff(ctrl, raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::control(*(*this).c))
                    as usize,
                size_of::<*mut HeapObjectHeader>(),
            );
            *(*this).num_deleted = (*(*this).num_deleted).wrapping_add(1);
        }
    }
}

/// Erases all elements that satisfy the predicate `pred` from the container `c`.
pub unsafe fn erase_if(
    pred: *mut FilterSampledObjectsClosure,
    c: *mut raw_hash_set<FlatHashSetPolicy<*mut HeapObjectHeader>>,
) -> usize {
    HashtableFreeFunctionsAccess::erase_if(pred, c)
}
