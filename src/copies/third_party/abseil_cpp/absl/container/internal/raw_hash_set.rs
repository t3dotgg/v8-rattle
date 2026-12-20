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
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::functional::equal_to;
use crate::lib::memory::{AllocatorHeapObjectTagged, allocator, allocator_traits, default_delete, unique_ptr};
use crate::lib::optional::OptionalVariable;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{
    PairDeoptFrame, PairHeapObject, PairI32MapSlotType, PairIsolatePtrPooledPage, PairIsolatePtrPooledVirtualMemory,
    PairMutablePage, PairNodeBase, PairOpIndexPair, PairRawHashSetIteratorBool_2, PairRawHashSetIteratorBool_8, pair,
    piecewise_construct_t,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
use crate::src::base::small_vector::SmallVector;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    BaseData, MapMaskAndOr, MemoryAddress, OffsetListTraits,
};
use crate::src::compiler::turboshaft::operations::AllocateOp;
use crate::src::compiler::turboshaft::snapshot_table::{
    Key, MaybeSnapshot, NoKeyData, SnapshotTableKey, SnapshotTableKeyOpIndex, SnapshotTableKeyStoreObservability,
    SnapshotTableSnapshot,
};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducerDeduplicator;
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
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
use crate::src::handles::handles::Handle;
use crate::src::heap::cppgc_internal::heap_base::FilterSampledObjectsClosure;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_js::cpp_snapshot::WrapperInfo;
use crate::src::heap::mutable_page::{HashMutablePage, MutablePage};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::slot_set::TypedSlots;
use crate::src::interpreter::bytecode_register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::{GapMoveTargets, GapMoveTargetsRegister};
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
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::objects::{KeyEqualSafe, ObjectHasher};
use crate::src::objects::string::{ExternalString, String};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedUnion};
use crate::src::objects::union::UnionCppGCManagedBase;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::wasm::turboshaft_graph_interface::BlockPhis;
use crate::src::wasm::value_type::ValueType;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::ZoneVector;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapPolicyBase, FlatHashMapPolicyPooledPage, FlatHashMapPolicyPooledVirtualMemory,
    FlatHashMapPolicyTypedSlots,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    CommonPolicyTraitsHeapObject, CommonPolicyTraitsRegister, common_policy_traits,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    AlignedType, HashElement, HashKey, HashKeyAbort, HashKeyAllocateElementsArray, HashKeyAllocationBlock,
    HashKeyArgumentsElements, HashKeyArgumentsLength, HashKeyAssertInt32, HashKeyAssertPeeled,
    HashKeyAssertRangeFloat64, HashKeyAssertRangeInt32, HashKeyAssumeMap, HashKeyAssumeType, HashKeyAstRawString,
    HashKeyBasePage, HashKeyBasicBlock, HashKeyBasicBlock_2, HashKeyBigIntBinaryOperation, HashKeyBigIntCompare,
    HashKeyBigIntNegate, HashKeyBlock, HashKeyBlockIndex, HashKeyBranchIfFloat64Compare, HashKeyBranchIfFloat64IsHole,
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
    HashKeyHasInPrototypeChain, HashKeyHeapConstant, HashKeyHeapObjectHeader, HashKeyHeapObjectHeader_2,
    HashKeyHeapObjectHeader_3, HashKeyHoleyFloat64Constant, HashKeyHoleyFloat64IsUndefinedOrHole,
    HashKeyHoleyFloat64ToTagged, HashKeyI32I32, HashKeyIdentity, HashKeyInitialValue, HashKeyInstruction,
    HashKeyInt32AbsWithOverflow, HashKeyInt32Add, HashKeyInt32AddWithOverflow, HashKeyInt32BitwiseAnd,
    HashKeyInt32BitwiseNot, HashKeyInt32BitwiseOr, HashKeyInt32BitwiseXor, HashKeyInt32Compare, HashKeyInt32Constant,
    HashKeyInt32CountLeadingZeros, HashKeyInt32Decrement, HashKeyInt32DecrementWithOverflow, HashKeyInt32Divide,
    HashKeyInt32DivideWithOverflow, HashKeyInt32Increment, HashKeyInt32IncrementWithOverflow,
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
    HashKeyMaybeGrowFastElements, HashKeyMemoryAddress, HashKeyMigrateMapIfNeeded, HashKeyNewConsString,
    HashKeyNodeBase, HashKeyNone, HashKeyNormalPage, HashKeyNumberToString, HashKeyObjectField, HashKeyObjectIsArray,
    HashKeyOpIndex, HashKeyOpIndexPair, HashKeyPackNode, HashKeyPhi, HashKeyPhi_2, HashKeyProcessWasmArgument,
    HashKeyReduceInterruptBudgetForLoop, HashKeyReduceInterruptBudgetForReturn, HashKeyRegisterInput,
    HashKeyRestLength, HashKeyRetain, HashKeyReturn, HashKeyReturnedValue, HashKeyRootConstant,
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
    HashKeyStoreTrustedPointerFieldWithWriteBarrier, HashKeyStringAt, HashKeyStringConcat, HashKeyStringEqual,
    HashKeyStringIndexOf, HashKeyStringLength, HashKeyStringLocaleCompareIntl, HashKeyStringSlice,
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
    HashKeyVirtualObject_2, HashKeyWasmCodePointer, HashKeyWeakMapPrototypeGet, HashtableTypeInfo,
    MapSlotTypeElidedStringPart, MapSlotTypePhi, MapSlotTypePooledPage, MapSlotTypePooledVirtualMemory,
    MapSlotTypeTypedSlots, allocate, deallocate, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::hash_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    AllocPolicy, AllocPolicyP, CommonFields, CustomAllocPolicy, DtorPolicy, EmplaceDecomposable,
    HashtableFreeFunctionsAccess, PolicyFunctions, RawHashSetAllocateOp, RawHashSetBaseData, RawHashSetBasePage,
    RawHashSetBasicBlockBasicBlockFlatHashMapPolicy, RawHashSetBasicBlockBasicBlockFlatHashMapPolicy_2,
    RawHashSetBasicBlockBasicBlockFlatHashSetPolicy, RawHashSetBasicBlockInlinedAllocation,
    RawHashSetBasicBlockValueNode, RawHashSetBlockIndex, RawHashSetBlockPhis, RawHashSetBool,
    RawHashSetCandidateStatus, RawHashSetDeoptFrame, RawHashSetElidedStringPart, RawHashSetHash, RawHashSetHeapObject,
    RawHashSetI32, RawHashSetIsize, RawHashSetIteratorHeapObject, RawHashSetIteratorMemoryAddress,
    RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex, RawHashSetIteratorPhiFlatHashMapPolicyValueNode,
    RawHashSetIteratorStringTagged, RawHashSetIteratorU32FlatHashMapPolicySnapshotTableSnapshot,
    RawHashSetIteratorUsizeFlatHashMapPolicyHeapNumber, RawHashSetIteratorValueNodeFlatHashSetPolicy,
    RawHashSetIteratorWasmCodePointer, RawHashSetJSObject, RawHashSetKey, RawHashSetMapMaskAndOr,
    RawHashSetMaybeSnapshot, RawHashSetNone, RawHashSetObjectHasher, RawHashSetOpIndexDoublyThreadedList,
    RawHashSetOpIndexSnapshotTableKey, RawHashSetOpIndexZoneVector, RawHashSetPhiFlatHashMapPolicy,
    RawHashSetPhiFlatHashSetPolicy, RawHashSetPhiPair, RawHashSetRegister, RawHashSetSnapshotTableSnapshot,
    RawHashSetSourcePosition, RawHashSetStoreObservability, RawHashSetStringEscapeAnalysisReducerDeduplicator,
    RawHashSetU32AllocateOp, RawHashSetU32U32FlatHashMapPolicy, RawHashSetU32U32FlatHashSetPolicy,
    RawHashSetValueNodeLoadTaggedField, RawHashSetValueNodeSnapshotTableKey,
    RawHashSetValueNodeValueNodeFlatHashMapPolicy, RawHashSetValueNodeValueNodeFlatHashSetPolicy, RawHashSetValueType,
    RawHashSetVariable, copy, destruct, destruct_with_dealloc_and_alloc_no_soo_enabled, erase_meta_only_large,
    erase_meta_only_small, full_soo_tag_t, grow_soo_table_to_next_capacity_and_prepare_insert, iterate_over_full_slots,
    ne, ne_2, non_soo_tag_t, prepare_insert_small_non_soo, raw_hash_set_2, raw_hash_set_const_iterator,
    raw_hash_set_iterator, reserve_table_to_fit_new_size, swisstable_generations_enabled, transfer_n_relocatable,
    unregister_and_dealloc_backing_array,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use rt::offset_of;

pub unsafe fn copy_alloc(lhs: *mut allocator<i8>, rhs: *mut allocator<i8>, p3: false_type) {}

impl CommonFields {
    #[inline]
    pub unsafe fn create_default_no_soo_enabled() -> Self { Self::from_non_soo_tag_t(non_soo_tag_t { _empty: 0 }) }
}

/// Allocates `n` bytes for a backing array.
pub unsafe fn allocate_backing_array_4_allocator(alloc_: *mut rt::c_void, n: usize) -> *mut rt::c_void {
    allocate::<allocator<i8>, allocator<AlignedType4>, i8, AlignedType4>(alloc_ as *mut allocator<i8>, n)
}

pub unsafe fn allocate_backing_array_4_zone_allocator(alloc_: *mut rt::c_void, n: usize) -> *mut rt::c_void {
    allocate::<ZoneAllocator<i8>, ZoneAllocator<AlignedType4>, i8, AlignedType4>(alloc_ as *mut ZoneAllocator<i8>, n)
}

pub unsafe fn allocate_backing_array_8(alloc_: *mut rt::c_void, n: usize) -> *mut rt::c_void {
    allocate::<ZoneAllocator<i8>, ZoneAllocator<AlignedType<8>>, i8, AlignedType<8>>(
        alloc_ as *mut ZoneAllocator<i8>,
        n,
    )
}

pub unsafe fn deallocate_backing_array_4_allocator(alloc_: *mut rt::c_void, backing_array: *mut rt::c_void, n: usize) {
    deallocate::<i8, AlignedType4>(alloc_ as *mut allocator<i8>, backing_array, n);
}

pub unsafe fn deallocate_backing_array_4_zone_allocator(
    alloc_: *mut rt::c_void,
    backing_array: *mut rt::c_void,
    n: usize,
) {
}

pub unsafe fn deallocate_backing_array_8(alloc_: *mut rt::c_void, backing_array: *mut rt::c_void, n: usize) {}

impl AllocPolicyP<16, 4, 16> {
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

pub static P_16_4_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP::<16, 4, 16>::P);

impl AllocPolicyP<16, 8, 16> {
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

pub static P_16_8_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP::<16, 8, 16>::P);

impl AllocPolicyP<24, 8, 24> {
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

pub static P_24_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP::<24, 8, 24>::P);

impl AllocPolicyP<32, 24, 32> {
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

pub static P_32_24_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP::<32, 24, 32>::P);

impl AllocPolicyP<32, 8, 32> {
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

pub static P_32_8_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP::<32, 8, 32>::P);

impl AllocPolicyP<40, 4, 40> {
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

pub static P_40_4_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP::<40, 4, 40>::P);

impl AllocPolicyP<40, 8, 40> {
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

pub static P_40_8_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP::<40, 8, 40>::P);

impl AllocPolicyP<48, 4, 48> {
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

pub static P_48_4_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP::<48, 4, 48>::P);

impl AllocPolicyP<48, 8, 48> {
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

pub static P_48_8_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP::<48, 8, 48>::P);

impl AllocPolicyP<8, 8, 8> {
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

pub static P_8_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP::<8, 8, 8>::P);

pub static S_P_AST_RAW_STRING: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetI32, alloc_) - offset_of!(RawHashSetI32, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_INSTRUCTION: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetSourcePosition, alloc_) - offset_of!(RawHashSetSourcePosition, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_ALLOCATE_OP: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetAllocateOp, alloc_) - offset_of!(RawHashSetAllocateOp, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_ALLOCATE_OP_2: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetU32AllocateOp, alloc_) - offset_of!(RawHashSetU32AllocateOp, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetBasicBlockBasicBlockFlatHashMapPolicy, alloc_)
        - offset_of!(RawHashSetBasicBlockBasicBlockFlatHashMapPolicy, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_FLAT_HASH_MAP_POLICY: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_: Some(allocate_backing_array_4_allocator),
    dealloc: Some(deallocate_backing_array_4_allocator),
});

pub static S_P_I32: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetOpIndexDoublyThreadedList, alloc_)
        - offset_of!(RawHashSetOpIndexDoublyThreadedList, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_OP_INDEX_PAIR: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetStoreObservability, alloc_) - offset_of!(RawHashSetStoreObservability, common))
        as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_U32_FLAT_HASH_MAP_POLICY: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetU32U32FlatHashMapPolicy, alloc_)
        - offset_of!(RawHashSetU32U32FlatHashMapPolicy, common)) as u32,
    alloc_: Some(allocate_backing_array_4_zone_allocator),
    dealloc: Some(deallocate_backing_array_4_zone_allocator),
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
    alloc_offset: (offset_of!(RawHashSetBlockPhis, alloc_) - offset_of!(RawHashSetBlockPhis, common)) as u32,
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
    alloc_offset: (offset_of!(RawHashSetVariable, alloc_) - offset_of!(RawHashSetVariable, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_MEMORY_ADDRESS: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetOpIndexSnapshotTableKey, alloc_)
        - offset_of!(RawHashSetOpIndexSnapshotTableKey, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_OP_INDEX_FLAT_HASH_MAP_POLICY: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetOpIndexZoneVector, alloc_) - offset_of!(RawHashSetOpIndexZoneVector, common))
        as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_2: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetBaseData, alloc_) - offset_of!(RawHashSetBaseData, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_3: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetBlockIndex, alloc_) - offset_of!(RawHashSetBlockIndex, common)) as u32,
    alloc_: Some(allocate_backing_array_4_zone_allocator),
    dealloc: Some(deallocate_backing_array_4_zone_allocator),
});

pub static S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_4: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetBool, alloc_) - offset_of!(RawHashSetBool, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_5: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetMapMaskAndOr, alloc_) - offset_of!(RawHashSetMapMaskAndOr, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_6: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetValueType, alloc_) - offset_of!(RawHashSetValueType, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_7: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetStringEscapeAnalysisReducerDeduplicator, alloc_)
        - offset_of!(RawHashSetStringEscapeAnalysisReducerDeduplicator, common)) as u32,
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
    alloc_offset: (offset_of!(RawHashSetElidedStringPart, alloc_) - offset_of!(RawHashSetElidedStringPart, common))
        as u32,
    alloc_: Some(allocate_backing_array_4_zone_allocator),
    dealloc: Some(deallocate_backing_array_4_zone_allocator),
});

pub static S_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_2: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetPhiPair, alloc_) - offset_of!(RawHashSetPhiPair, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_3: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetMaybeSnapshot, alloc_) - offset_of!(RawHashSetMaybeSnapshot, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_4: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetBasicBlockBasicBlockFlatHashMapPolicy_2, alloc_)
        - offset_of!(RawHashSetBasicBlockBasicBlockFlatHashMapPolicy_2, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_DEOPT_FRAME_FLAT_HASH_MAP_POLICY: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetRegister, alloc_) - offset_of!(RawHashSetRegister, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_INLINED_ALLOCATION: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetBasicBlockInlinedAllocation, alloc_)
        - offset_of!(RawHashSetBasicBlockInlinedAllocation, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_INLINED_ALLOCATION_2: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetCandidateStatus, alloc_) - offset_of!(RawHashSetCandidateStatus, common))
        as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_LOAD_TAGGED_FIELD: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetValueNodeLoadTaggedField, alloc_)
        - offset_of!(RawHashSetValueNodeLoadTaggedField, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_NODE_BASE: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetSnapshotTableSnapshot, alloc_)
        - offset_of!(RawHashSetSnapshotTableSnapshot, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_OBJECT_FIELD: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetKey, alloc_) - offset_of!(RawHashSetKey, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_PHI_FLAT_HASH_MAP_POLICY: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetValueNodeSnapshotTableKey, alloc_)
        - offset_of!(RawHashSetValueNodeSnapshotTableKey, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_PHI_FLAT_HASH_MAP_POLICY_2: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetPhiFlatHashMapPolicy, alloc_)
        - offset_of!(RawHashSetPhiFlatHashMapPolicy, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_VALUE_NODE_FLAT_HASH_MAP_POLICY: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetIsize, alloc_) - offset_of!(RawHashSetIsize, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_VALUE_NODE_FLAT_HASH_MAP_POLICY_2: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetBasicBlockValueNode, alloc_)
        - offset_of!(RawHashSetBasicBlockValueNode, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_VALUE_NODE_FLAT_HASH_MAP_POLICY_3: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetValueNodeValueNodeFlatHashMapPolicy, alloc_)
        - offset_of!(RawHashSetValueNodeValueNodeFlatHashMapPolicy, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_FLAT_HASH_SET_POLICY: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_: Some(allocate_backing_array_4_allocator),
    dealloc: Some(deallocate_backing_array_4_allocator),
});

pub static S_P_U32_FLAT_HASH_SET_POLICY: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetU32U32FlatHashSetPolicy, alloc_)
        - offset_of!(RawHashSetU32U32FlatHashSetPolicy, common)) as u32,
    alloc_: Some(allocate_backing_array_4_zone_allocator),
    dealloc: Some(deallocate_backing_array_4_zone_allocator),
});

pub static S_P_NONE: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetNone, alloc_) - offset_of!(RawHashSetNone, common)) as u32,
    alloc_: Some(allocate_backing_array_4_zone_allocator),
    dealloc: Some(deallocate_backing_array_4_zone_allocator),
});

pub static S_P_BASIC_BLOCK_FLAT_HASH_SET_POLICY: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetBasicBlockBasicBlockFlatHashSetPolicy, alloc_)
        - offset_of!(RawHashSetBasicBlockBasicBlockFlatHashSetPolicy, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_DEOPT_FRAME_FLAT_HASH_SET_POLICY: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetDeoptFrame, alloc_) - offset_of!(RawHashSetDeoptFrame, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_PHI_FLAT_HASH_SET_POLICY: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetPhiFlatHashSetPolicy, alloc_)
        - offset_of!(RawHashSetPhiFlatHashSetPolicy, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

pub static S_P_VALUE_NODE_FLAT_HASH_SET_POLICY: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetValueNodeValueNodeFlatHashSetPolicy, alloc_)
        - offset_of!(RawHashSetValueNodeValueNodeFlatHashSetPolicy, common)) as u32,
    alloc_: Some(allocate_backing_array_8),
    dealloc: Some(deallocate_backing_array_8),
});

impl AllocPolicy {
    #[inline]
    pub unsafe fn get_ref_deopt_frame_flat_hash_map_policy() -> *const Self {
        S_P_DEOPT_FRAME_FLAT_HASH_MAP_POLICY.p() as *const Self
    }

    #[inline]
    pub unsafe fn get_ref_u32() -> *const Self { S_P_U32_FLAT_HASH_SET_POLICY.p() as *const Self }

    #[inline]
    pub unsafe fn get_ref_deopt_frame_flat_hash_set_policy() -> *const Self {
        S_P_DEOPT_FRAME_FLAT_HASH_SET_POLICY.p() as *const Self
    }

    #[inline]
    pub unsafe fn get_ref_value_node() -> *const Self { S_P_VALUE_NODE_FLAT_HASH_SET_POLICY.p() as *const Self }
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

pub static R_P_PHI_FLAT_HASH_MAP_POLICY_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>>() - 1) as u16,
    destroy_slot: Some(RawHashSetValueNodeSnapshotTableKey::destroy_slot_fn_impl),
});

pub static R_P_MUTABLE_PAGE: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeTypedSlots>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeTypedSlots>() - 1) as u16,
    destroy_slot: Some(RawHashSetHash::<FlatHashMapPolicyTypedSlots, HashMutablePage>::destroy_slot_fn_impl),
});

pub static R_P_STRING_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<string, *mut HeapEntry>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<string, *mut HeapEntry>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashMapPolicy<string, *mut HeapEntry>>::destroy_slot_fn_impl),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<OpIndex, BlockIndex>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<OpIndex, BlockIndex>>() - 1) as u16,
    destroy_slot: Some(RawHashSetBlockIndex::destroy_slot_fn_impl),
});

pub static R_P_VALUE_NODE_FLAT_HASH_MAP_POLICY_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut ValueNode, *mut ValueNode>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut ValueNode, *mut ValueNode>>() - 1) as u16,
    destroy_slot: Some(RawHashSetValueNodeValueNodeFlatHashMapPolicy::destroy_slot_fn_impl),
});

pub static R_P_HEAP_OBJECT: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>() - 1) as u16,
    destroy_slot: Some(RawHashSetHeapObject::destroy_slot_fn_impl),
});

pub static R_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_4: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypePhi>() as u32,
    slot_align_mask: (align_of::<MapSlotTypePhi>() - 1) as u16,
    destroy_slot: Some(RawHashSetPhiPair::destroy_slot_fn_impl),
});

pub static R_P_NODE_BASE: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>()
        - 1) as u16,
    destroy_slot: Some(RawHashSetSnapshotTableSnapshot::destroy_slot_fn_impl),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_4: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>>() - 1) as u16,
    destroy_slot: Some(RawHashSetBool::destroy_slot_fn_impl),
});

pub static R_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*const BasicBlock, *const BasicBlock>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*const BasicBlock, *const BasicBlock>>() - 1) as u16,
    destroy_slot: Some(RawHashSetBasicBlockBasicBlockFlatHashMapPolicy::destroy_slot_fn_impl),
});

pub static R_P_ISOLATE: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypePooledPage>() as u32,
    slot_align_mask: (align_of::<MapSlotTypePooledPage>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashMapPolicyPooledPage>::destroy_slot_fn_impl),
});

pub static R_P_I32_3: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<i32, GapMoveTargets<XMMRegister>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<i32, GapMoveTargets<XMMRegister>>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargets<XMMRegister>>>::destroy_slot_fn_impl),
});

pub static R_P_MEMORY_ADDRESS: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>() - 1) as u16,
    destroy_slot: Some(RawHashSetOpIndexSnapshotTableKey::destroy_slot_fn_impl),
});

pub static R_P_INLINED_ALLOCATION_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut InlinedAllocation, CandidateStatus>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut InlinedAllocation, CandidateStatus>>() - 1) as u16,
    destroy_slot: Some(RawHashSetCandidateStatus::destroy_slot_fn_impl),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_3: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<OpIndex, ZoneVector<OpIndex>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<OpIndex, ZoneVector<OpIndex>>>() - 1) as u16,
    destroy_slot: Some(RawHashSetOpIndexZoneVector::destroy_slot_fn_impl),
});

pub static R_P_STRING: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeElidedStringPart>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeElidedStringPart>() - 1) as u16,
    destroy_slot: Some(RawHashSetElidedStringPart::destroy_slot_fn_impl),
});

pub static R_P_ISOLATE_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypePooledVirtualMemory>() as u32,
    slot_align_mask: (align_of::<MapSlotTypePooledVirtualMemory>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashMapPolicyPooledVirtualMemory>::destroy_slot_fn_impl),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_7: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>>() - 1) as u16,
    destroy_slot: Some(RawHashSetStringEscapeAnalysisReducerDeduplicator::destroy_slot_fn_impl),
});

pub static R_P_I32_4: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>>()
        - 1) as u16,
    destroy_slot: Some(RawHashSetOpIndexDoublyThreadedList::destroy_slot_fn_impl),
});

pub static R_P_ALLOCATE_OP: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*const AllocateOp, u32>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*const AllocateOp, u32>>() - 1) as u16,
    destroy_slot: Some(RawHashSetU32AllocateOp::destroy_slot_fn_impl),
});

pub static R_P_OP_INDEX_PAIR: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>>() - 1) as u16,
    destroy_slot: Some(RawHashSetStoreObservability::destroy_slot_fn_impl),
});

pub static R_P_VALUE_NODE_FLAT_HASH_MAP_POLICY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut ValueNode, isize>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut ValueNode, isize>>() - 1) as u16,
    destroy_slot: Some(RawHashSetIsize::destroy_slot_fn_impl),
});

pub static R_P_I32_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<i32, GapMoveTargetsRegister>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<i32, GapMoveTargetsRegister>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargetsRegister>>::destroy_slot_fn_impl),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<OpIndex, BaseData>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<OpIndex, BaseData>>() - 1) as u16,
    destroy_slot: Some(RawHashSetBaseData::destroy_slot_fn_impl),
});

pub static R_P_AST_RAW_STRING: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*const AstRawString, i32>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*const AstRawString, i32>>() - 1) as u16,
    destroy_slot: Some(RawHashSetI32::destroy_slot_fn_impl),
});

pub static R_P_VALUE_NODE_FLAT_HASH_MAP_POLICY_3: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut ValueNode, *mut BasicBlock>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut ValueNode, *mut BasicBlock>>() - 1) as u16,
    destroy_slot: Some(RawHashSetBasicBlockValueNode::destroy_slot_fn_impl),
});

pub static R_P_U32: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<u32, u32>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<u32, u32>>() - 1) as u16,
    destroy_slot: Some(RawHashSetU32U32FlatHashMapPolicy::destroy_slot_fn_impl),
});

pub static R_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut BasicBlock, *mut BasicBlock>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut BasicBlock, *mut BasicBlock>>() - 1) as u16,
    destroy_slot: Some(RawHashSetBasicBlockBasicBlockFlatHashMapPolicy_2::destroy_slot_fn_impl),
});

pub static R_P_INLINED_ALLOCATION: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut InlinedAllocation, *mut BasicBlock>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut InlinedAllocation, *mut BasicBlock>>() - 1) as u16,
    destroy_slot: Some(RawHashSetBasicBlockInlinedAllocation::destroy_slot_fn_impl),
});

pub static R_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_3: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut BasicBlock, MaybeSnapshot<*mut ValueNode, ObjectField>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut BasicBlock, MaybeSnapshot<*mut ValueNode, ObjectField>>>() - 1)
        as u16,
    destroy_slot: Some(RawHashSetMaybeSnapshot::destroy_slot_fn_impl),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_5: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>>() - 1) as u16,
    destroy_slot: Some(RawHashSetMapMaskAndOr::destroy_slot_fn_impl),
});

pub static R_P_I32: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<i32, GapMoveTargets<Register>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<i32, GapMoveTargets<Register>>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargets<Register>>>::destroy_slot_fn_impl),
});

pub static R_P_BLOCK: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut Block, BlockPhis>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut Block, BlockPhis>>() - 1) as u16,
    destroy_slot: Some(RawHashSetBlockPhis::destroy_slot_fn_impl),
});

pub static R_P_ALLOCATE_OP_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*const AllocateOp, *const AllocateOp>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*const AllocateOp, *const AllocateOp>>() - 1) as u16,
    destroy_slot: Some(RawHashSetAllocateOp::destroy_slot_fn_impl),
});

pub static R_P_PHI_FLAT_HASH_MAP_POLICY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut Phi, *mut Phi>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut Phi, *mut Phi>>() - 1) as u16,
    destroy_slot: Some(RawHashSetPhiFlatHashMapPolicy::destroy_slot_fn_impl),
});

pub static R_P_OBJECT_FIELD: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<ObjectField, Key>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<ObjectField, Key>>() - 1) as u16,
    destroy_slot: Some(RawHashSetKey::destroy_slot_fn_impl),
});

pub static R_P_BLOCK_INDEX: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<BlockIndex, OptionalVariable>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<BlockIndex, OptionalVariable>>() - 1) as u16,
    destroy_slot: Some(RawHashSetVariable::destroy_slot_fn_impl),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_6: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>>() - 1) as u16,
    destroy_slot: Some(RawHashSetValueType::destroy_slot_fn_impl),
});

pub static R_P_LOAD_TAGGED_FIELD: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut LoadTaggedField, *mut ValueNode>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut LoadTaggedField, *mut ValueNode>>() - 1) as u16,
    destroy_slot: Some(RawHashSetValueNodeLoadTaggedField::destroy_slot_fn_impl),
});

pub static R_P_PHI_FLAT_HASH_SET_POLICY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<*mut Phi>() as u32,
    slot_align_mask: (align_of::<*mut Phi>() - 1) as u16,
    destroy_slot: Some(RawHashSetPhiFlatHashSetPolicy::destroy_slot_fn_impl),
});

pub static R_P_BASIC_BLOCK_FLAT_HASH_SET_POLICY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<*mut BasicBlock>() as u32,
    slot_align_mask: (align_of::<*mut BasicBlock>() - 1) as u16,
    destroy_slot: Some(RawHashSetBasicBlockBasicBlockFlatHashSetPolicy::destroy_slot_fn_impl),
});

pub static R_P_VALUE_NODE_FLAT_HASH_SET_POLICY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<*mut ValueNode>() as u32,
    slot_align_mask: (align_of::<*mut ValueNode>() - 1) as u16,
    destroy_slot: Some(RawHashSetValueNodeValueNodeFlatHashSetPolicy::destroy_slot_fn_impl),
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
    pub unsafe fn deref(this: *const Self) -> *mut pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>> {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }

    /// PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *mut pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>> {
        Self::assert_is_full(this, c"operator->".as_ptr());
        Self::deref(this)
    }

    /// Dereferences the iterator without ABSL Hardening iterator invalidation
    /// checks.
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *mut pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>> {
        CommonPolicyTraitsHeapObject::element::<
            map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
            pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
            FlatHashMapPolicy<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
        >(self.slot)
    }
}

impl raw_hash_set_iterator<FlatHashSetPolicy<i32>, i32> {
    /// PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::inc(this);
        tmp
    }
}

impl raw_hash_set_const_iterator<RawHashSetIteratorStringTagged> {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.inner.unchecked_equals(b.inner) }
}

impl raw_hash_set_const_iterator<RawHashSetIteratorWasmCodePointer> {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *const pair<WasmCodePointer, u32> { self.inner.unchecked_deref() }
}

impl raw_hash_set_const_iterator<RawHashSetIteratorPhiFlatHashMapPolicyValueNode> {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *const pair<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>> {
        self.inner.unchecked_deref()
    }
}

impl raw_hash_set_const_iterator<RawHashSetIteratorHeapObject> {
    #[inline]
    pub unsafe fn slot(self) -> *mut map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>> {
        self.inner.slot()
    }
}

impl EmplaceDecomposable<RawHashSetOpIndexSnapshotTableKey> {
    #[inline]
    pub unsafe fn call_memory_address(
        this: *const Self,
        key: *const MemoryAddress,
        args: *mut MemoryAddress,
        args_2: *mut SnapshotTableKeyOpIndex,
    ) -> pair<RawHashSetIteratorMemoryAddress, bool> {
        let res = RawHashSetOpIndexSnapshotTableKey::find_or_prepare_insert_memory_address((*this).s, key);
        if res.second {
            RawHashSetOpIndexSnapshotTableKey::emplace_at::<
                *mut MemoryAddress,
                SnapshotTableKeyOpIndex,
                MemoryAddress,
                SnapshotTableKeyOpIndex,
            >((*this).s, res.first, args, args_2);
        }
        pair::with_u1(
            RawHashSetOpIndexSnapshotTableKey::non_iterable_iterator_at_slot::<
                map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>,
            >((*this).s, res.first),
            res.second,
        )
    }
}

impl EmplaceDecomposable<RawHashSetValueNodeValueNodeFlatHashSetPolicy> {
    #[inline]
    pub unsafe fn call_hash_eq_eq(
        this: *const Self,
        key: *const *mut Phi,
        args: *const *mut Phi,
    ) -> pair<RawHashSetIteratorValueNodeFlatHashSetPolicy, bool> {
        let res = RawHashSetValueNodeValueNodeFlatHashSetPolicy::find_or_prepare_insert::<
            *mut Phi,
            *mut ValueNode,
            (),
            FlatHashSetPolicy<*mut ValueNode>,
        >((*this).s, key);
        if res.second {
            RawHashSetValueNodeValueNodeFlatHashSetPolicy::emplace_at_value_node((*this).s, res.first, *args);
        }
        pair::with_u1(
            RawHashSetValueNodeValueNodeFlatHashSetPolicy::non_iterable_iterator_at_slot::<*mut ValueNode>(
                (*this).s,
                res.first,
            ),
            res.second,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InsertSlot {
    pub s: *mut raw_hash_set_2<FlatHashSetPolicy<i32>>,
    /// Constructed slot. Either moved into place or destroyed.
    pub slot: *mut i32,
}

#[cfg(not(feature = "libv8.so"))]
impl InsertSlot {
    #[inline]
    pub unsafe fn call(this: *mut Self, key: *const i32, p2: *mut i32) -> PairRawHashSetIteratorBool_8 {
        let res = raw_hash_set_2::<FlatHashSetPolicy<i32>>::find_or_prepare_insert::<
            i32,
            i32,
            i32,
            Hash<i32>,
            (),
            FlatHashSetPolicy<i32>,
            (),
        >((*this).s, key);
        if res.second {
            raw_hash_set_2::<FlatHashSetPolicy<i32>>::transfer((*this).s, res.first, (*this).slot);
        }
        PairRawHashSetIteratorBool_8::with_u1(
            raw_hash_set_2::<FlatHashSetPolicy<i32>>::non_iterable_iterator_at_slot::<i32>((*this).s, res.first),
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
            common: if common_policy_traits::<FlatHashMapPolicy<*mut BasePage, isize>>::transfer_uses_memcpy::<true>()
                || !Self::is_full_soo(that)
            {
                *Self::common_mut(that)
            } else {
                CommonFields::new_full_soo_tag_t(
                    full_soo_tag_t { _empty: 0 },
                    (*Self::common_mut(that)).soo_has_tried_sampling(),
                )
            },
            _of: std::marker::PhantomData,
        };
        _ = *Self::hash_ref_mut(that);
        _ = *Self::eq_ref_mut(that);
        _ = *Self::char_alloc_ref(that);
        *Self::common_mut(that) = CommonFields::create_default_no_soo_enabled();
        this
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        slot: *mut map_slot_type<*mut BasePage, isize>,
        args: *const *mut BasePage,
        args_2: *mut isize,
    ) {
        let mut alloc_ = allocator::<pair<*mut BasePage, isize>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<*mut BasePage, isize>>::construct_2::<
            allocator<pair<*mut BasePage, isize>>,
            *const *mut BasePage,
            isize,
            *const *mut BasePage,
            isize,
        >(&raw mut alloc_, slot, args, args_2);
    }

    #[inline]
    pub unsafe fn transfer_base_page(
        this: *mut Self,
        to: *mut map_slot_type<*mut BasePage, isize>,
        from: *mut map_slot_type<*mut BasePage, isize>,
    ) {
        let mut alloc_ = allocator::<pair<*mut BasePage, isize>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<*mut BasePage, isize>>::transfer_allocator_2(
            &raw mut alloc_,
            to,
            from,
        );
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_base_page(
        this: *mut Self,
        key: *const *mut BasePage,
    ) -> pair<*mut map_slot_type<*mut BasePage, isize>, bool> {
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
                return pair::with_u1(Self::single_slot::<map_slot_type<*mut BasePage, isize>>(this), false);
            }
        }
        let mut hash_key: HashKeyBasePage = {
            let mut v = rt::room!(HashKeyBasePage);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<*mut BasePage, isize>>(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBasePage::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn eq_ref_mut(this: *mut Self) -> *mut HashEqEq<*mut BasePage> {
        &raw mut (*this).common as *mut HashEqEq<*mut BasePage>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashMapPolicy<*mut BasePage, isize>>::destroy_is_trivial_allocator() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl)
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            pair<*mut BasePage, isize>,
            FlatHashMapPolicyBase,
            FlatHashMapPolicy<*mut BasePage, isize>,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }

    #[inline]
    pub unsafe fn get_dtor_policy_base_page() -> *const DtorPolicy { DtorPolicy::get_trivial_destruct_ref::<16, 8>() }
}

impl RawHashSetJSObject {
    #[inline]
    pub unsafe fn is_soo(this: *const Self) -> bool {
        Self::soo_enabled::<TaggedUnion<UnionCppGCManagedBase>>() && Self::maybe_invalid_capacity(this).is_small()
    }

    #[inline]
    pub unsafe fn is_full_soo(this: *const Self) -> bool { Self::is_soo(this) && !Self::empty_when_small(this) }

    #[inline(never)]
    pub unsafe fn new_move(that: *mut Self) -> Self {
        let this = Self {
            common:
                if common_policy_traits::<FlatHashSetPolicy<TaggedUnion<UnionCppGCManagedBase>>>::transfer_uses_memcpy::<
                    true,
                >() || !Self::is_full_soo(that)
                {
                    *Self::common_mut(that)
                } else {
                    CommonFields::new_full_soo_tag_t(
                        full_soo_tag_t { _empty: 0 },
                        (*Self::common_mut(that)).soo_has_tried_sampling(),
                    )
                },
            _of: std::marker::PhantomData,
        };
        _ = *Self::hash_ref_mut(that);
        _ = *Self::eq_ref_mut(that);
        _ = *Self::char_alloc_ref(that);
        *Self::common_mut(that) = CommonFields::create_default_soo_enabled();
        this
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_cpp_gc_managed_base(
        this: *mut Self,
        key: *const Tagged<CppGCManagedBase>,
    ) -> pair<*mut TaggedUnion<UnionCppGCManagedBase>, bool> {
        let mut slot = Self::single_slot::<TaggedUnion<UnionCppGCManagedBase>>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            Tagged<CppGCManagedBase>,
            TaggedUnion<UnionCppGCManagedBase>,
            TaggedUnion<UnionCppGCManagedBase>,
            FlatHashSetPolicy<TaggedUnion<UnionCppGCManagedBase>>,
        >(this, *key, slot)
        {
            return pair::<*mut TaggedUnion<UnionCppGCManagedBase>, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyCppGCManagedBase = {
            let mut v = rt::room!(HashKeyCppGCManagedBase);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<TaggedUnion<UnionCppGCManagedBase>>(
            grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCppGCManagedBase::get_hash),
                force_sampling,
            ),
        );
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_cpp_heap_external_object(
        this: *mut Self,
        key: *const Tagged<CppHeapExternalObject>,
    ) -> pair<*mut TaggedUnion<UnionCppGCManagedBase>, bool> {
        let mut slot = Self::single_slot::<TaggedUnion<UnionCppGCManagedBase>>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            Tagged<CppHeapExternalObject>,
            TaggedUnion<UnionCppGCManagedBase>,
            TaggedUnion<UnionCppGCManagedBase>,
            FlatHashSetPolicy<TaggedUnion<UnionCppGCManagedBase>>,
        >(this, *key, slot)
        {
            return pair::<*mut TaggedUnion<UnionCppGCManagedBase>, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyCppHeapExternalObject = {
            let mut v = rt::room!(HashKeyCppHeapExternalObject);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<TaggedUnion<UnionCppGCManagedBase>>(
            grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCppHeapExternalObject::get_hash),
                force_sampling,
            ),
        );
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_external_string(
        this: *mut Self,
        key: *const Tagged<ExternalString>,
    ) -> pair<*mut TaggedUnion<UnionCppGCManagedBase>, bool> {
        let mut slot = Self::single_slot::<TaggedUnion<UnionCppGCManagedBase>>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            Tagged<ExternalString>,
            TaggedUnion<UnionCppGCManagedBase>,
            TaggedUnion<UnionCppGCManagedBase>,
            FlatHashSetPolicy<TaggedUnion<UnionCppGCManagedBase>>,
        >(this, *key, slot)
        {
            return pair::<*mut TaggedUnion<UnionCppGCManagedBase>, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyExternalString = {
            let mut v = rt::room!(HashKeyExternalString);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<TaggedUnion<UnionCppGCManagedBase>>(
            grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyExternalString::get_hash),
                force_sampling,
            ),
        );
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_js_object(
        this: *mut Self,
        key: *const Tagged<JSObject>,
    ) -> pair<*mut TaggedUnion<UnionCppGCManagedBase>, bool> {
        let mut slot = Self::single_slot::<TaggedUnion<UnionCppGCManagedBase>>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            Tagged<JSObject>,
            TaggedUnion<UnionCppGCManagedBase>,
            TaggedUnion<UnionCppGCManagedBase>,
            FlatHashSetPolicy<TaggedUnion<UnionCppGCManagedBase>>,
        >(this, *key, slot)
        {
            return pair::<*mut TaggedUnion<UnionCppGCManagedBase>, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyJSObject = {
            let mut v = rt::room!(HashKeyJSObject);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<TaggedUnion<UnionCppGCManagedBase>>(
            grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyJSObject::get_hash),
                force_sampling,
            ),
        );
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn eq_ref_mut(this: *mut Self) -> *mut KeyEqualSafe { &raw mut (*this).common as *mut KeyEqualSafe }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            TaggedUnion<UnionCppGCManagedBase>,
            TaggedUnion<UnionCppGCManagedBase>,
            FlatHashSetPolicy<TaggedUnion<UnionCppGCManagedBase>>,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<i32>> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, that: *const Self) {
        Self::construct(
            this,
            that,
            allocator_traits::<allocator<i32>>::select_on_container_copy_construction(allocator::<i32>::new::<i8>(
                *Self::char_alloc_ref(that),
            )),
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, that: *const Self, a: allocator<i32>) {
        Self::construct_with_reservation_size::<Hash<i32>, equal_to<i32>, true>(
            this,
            0,
            *Self::hash_ref::<Hash<i32>>(that),
            *Self::eq_ref::<equal_to<i32>>(that),
            a,
        );
        copy(Self::common_mut(this), Self::get_policy_functions(), Self::common(that), Some(Self::copy_slot_fn));
    }

    /// Moves elements from `src` into `this`.
    /// If the element already exists in `this`, it is left unmodified in `src`.
    #[inline]
    pub unsafe fn merge_mut(this: *mut Self, src: *mut Self) {
        // NOLINT
        // Returns whether insertion took place.
        let insert_slot = move |src_slot: *mut i32| {
            hash_policy_traits::<FlatHashSetPolicy<i32>>::apply_i32_insert_slot(
                &mut InsertSlot { s: this, slot: src_slot },
                common_policy_traits::<FlatHashSetPolicy<i32>>::element::<i32, i32, FlatHashSetPolicy<i32>>(src_slot),
            )
            .second
        };
        if Self::is_small(src) {
            if Self::empty_when_small(src) {
                return;
            }
            if insert_slot(Self::single_slot::<i32>(src)) {
                Self::erase_meta_only_small::<i32>(src);
            }
            return;
        }
        let mut it = Self::begin_mut::<i32>(src);
        let e = Self::end_mut::<i32>(src);
        while ne::<FlatHashSetPolicy<i32>, i32>(&raw const it, &raw const e) {
            let next = iterator::next(it, 1);
            if insert_slot(it.slot()) {
                Self::erase_meta_only_large::<i32>(
                    src,
                    raw_hash_set_const_iterator::<raw_hash_set_iterator<FlatHashSetPolicy<i32>, i32>>::new(it),
                );
            }
            it = next;
        }
    }

    #[inline]
    pub unsafe fn merge(this: *mut Self, src: *mut Self) {
        // NOLINT
        Self::merge_mut(this, src);
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr_i32(this: *const Self, slot: *mut i32) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<i32>>::apply_i32_i32(
            &mut HashElement::<Hash<i32>, true, 0>::new(
                *Self::hash_ref::<Hash<i32>>(this),
                (*Self::common(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicy<i32>>::element::<i32, i32, FlatHashSetPolicy<i32>>(slot),
        )
    }

    #[inline]
    pub unsafe fn char_alloc_ref(this: *const Self) -> *const allocator<i8> {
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

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<i32>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetBlockIndex {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, that: *mut Self) -> *mut Self {
        // TODO(sbenza): We should only use the operations from the noexcept clause
        // to make sure we actually adhere to that contract.
        // NOLINTNEXTLINE: not returning *this for performance.
        Self::move_assign(this, that, rt::zeroed!(false_type))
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
        hash_policy_traits::<FlatHashMapPolicy<OpIndex, BlockIndex>>::apply_flat_hash_map_policy::<
            EmplaceDecomposable<Self>,
            pair<RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex, bool>,
            OpIndex,
            BlockIndex,
        >(&mut EmplaceDecomposable::<Self> { s: this }, args)
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, n: usize) {
        if n > Self::default_capacity::<map_slot_type<OpIndex, BlockIndex>>() {
            reserve_table_to_fit_new_size(Self::common_mut(this), Self::get_policy_functions(), n);
        }
    }

    /// Casting directly from e.g. char* to slot_type* can cause compilation errors
    /// on objective-C. This function converts to void* first, avoiding the issue.
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<OpIndex, BlockIndex> {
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
        if common_policy_traits::<FlatHashMapPolicy<OpIndex, BlockIndex>>::transfer_uses_memcpy::<true>()
            || !rhs_is_full_soo
        {
            *lhs = *rhs;
        } else {
            CommonFields::move_non_heap_or_soo_fields(lhs, rhs);
            common_policy_traits::<FlatHashMapPolicy<OpIndex, BlockIndex>>::transfer::<
                ZoneAllocator<i8>,
                map_slot_type<OpIndex, BlockIndex>,
                FlatHashMapPolicy<OpIndex, BlockIndex>,
                true,
            >(
                rhs_alloc,
                Self::to_slot(CommonFields::soo_data_mut(lhs)),
                Self::to_slot(CommonFields::soo_data_mut(rhs)),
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
            Self::char_alloc_ref_mut(that),
            Self::common_mut(this),
            Self::common_mut(that),
        );
        Hash::<OpIndex>::assign(Self::hash_ref_mut(this), *Self::hash_ref_mut(that));
        equal_to::<OpIndex>::assign(Self::eq_ref_mut(this), *Self::eq_ref_mut(that));
        *Self::common_mut(that) = CommonFields::create_default_soo_enabled();
        this
    }

    #[inline]
    pub unsafe fn move_elements_allocs_unequal(this: *mut Self, that: *mut Self) -> *mut Self {
        let size = Self::size(that);
        if size == 0 {
            return this;
        }
        Self::reserve(this, size);
        let mut it = Self::begin_mut::<map_slot_type<OpIndex, BlockIndex>>(that);
        while ne_2::<
            FlatHashMapPolicy<OpIndex, BlockIndex>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            pair<OpIndex, BlockIndex>,
            map_slot_type<OpIndex, BlockIndex>,
        >(&raw const it, &Self::end_mut::<map_slot_type<OpIndex, BlockIndex>>(that))
        {
            Self::insert(
                this,
                common_policy_traits::<FlatHashMapPolicy<OpIndex, BlockIndex>>::element::<
                    map_slot_type<OpIndex, BlockIndex>,
                    pair<OpIndex, BlockIndex>,
                    FlatHashMapPolicy<OpIndex, BlockIndex>,
                >(it.slot()),
            );
            RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex::inc(&raw mut it);
        }
        if !Self::is_soo::<map_slot_type<OpIndex, BlockIndex>>(that) {
            unregister_and_dealloc_backing_array(
                Self::common_mut(that),
                Self::get_dtor_policy(),
                Self::get_dealloc_backing_array_fn(),
                Self::char_alloc_ref_mut(that) as *mut rt::c_void,
            );
        }
        *Self::common_mut(that) = CommonFields::create_default_soo_enabled();
        this
    }

    #[inline]
    pub unsafe fn move_assign(this: *mut Self, that: *mut Self, p2: false_type) -> *mut Self {
        if (*Self::char_alloc_ref_mut(this)).eq(*Self::char_alloc_ref_mut(that)) {
            return Self::assign_impl(this, that);
        }
        // Aliasing can't happen here because allocs would compare equal above.
        Self::destructor_impl(this);
        // destructor_impl() leaves common() pointing at the freed backing array
        // (or at the stale small-table state), so reset it to the default state
        // before re-inserting elements.
        *Self::common_mut(this) = CommonFields::create_default_soo_enabled();
        // We can't take over that's memory so we need to move each element.
        // While moving elements, this should have that's hash/eq so copy hash/eq
        // before moving elements.
        Hash::<OpIndex>::assign(Self::hash_ref_mut(this), *Self::hash_ref_mut(that));
        equal_to::<OpIndex>::assign(Self::eq_ref_mut(this), *Self::eq_ref_mut(that));
        Self::move_elements_allocs_unequal(this, that)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo(
        this: *mut Self,
        key: *const OpIndex,
    ) -> pair<*mut map_slot_type<OpIndex, BlockIndex>, bool> {
        let mut slot = Self::single_slot::<map_slot_type<OpIndex, BlockIndex>>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<OpIndex, map_slot_type<OpIndex, BlockIndex>, OpIndex, FlatHashMapPolicyBase>(
            this, *key, slot,
        ) {
            return pair::<*mut map_slot_type<OpIndex, BlockIndex>, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyOpIndex = {
            let mut v = rt::room!(HashKeyOpIndex);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyOpIndex::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<OpIndex, BlockIndex>, ()>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetElidedStringPart {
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
            Self::common_mut(this),
            Self::get_dtor_policy(),
            Self::get_dealloc_backing_array_fn(),
            Self::char_alloc_ref_mut(this) as *mut rt::c_void,
        );
    }

    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut MapSlotTypeElidedStringPart {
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
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStringV::get_hash),
            )),
            true,
        )
    }

    pub unsafe fn transfer_n_slots_fn_by_pointer(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        count: usize,
    ) {
        Self::transfer_n_slots_fn(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<MapSlotTypeElidedStringPart, FlatHashMapPolicyBase>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetObjectHasher {
    #[inline]
    pub unsafe fn end(this: *const Self) -> raw_hash_set_const_iterator<RawHashSetIteratorStringTagged> {
        raw_hash_set_const_iterator::<RawHashSetIteratorStringTagged>::new(Self::end_mut::<Tagged<String>>(
            this as *mut Self,
        ))
    }

    #[inline]
    pub unsafe fn find_string(
        this: *const Self,
        key: *const Tagged<String>,
    ) -> raw_hash_set_const_iterator<RawHashSetIteratorStringTagged> {
        raw_hash_set_const_iterator::<RawHashSetIteratorStringTagged>::new(Self::find::<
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
        !Self::find_string(this, key).unchecked_equals(Self::end(this))
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_string(
        this: *mut Self,
        key: *const Tagged<String>,
    ) -> pair<*mut Tagged<String>, bool> {
        let mut slot = Self::single_slot::<Tagged<String>>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<Tagged<String>, Tagged<String>, Tagged<String>, FlatHashSetPolicy<Tagged<String>>>(
            this, *key, slot,
        ) {
            return pair::<*mut Tagged<String>, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyStringTagged = {
            let mut v = rt::room!(HashKeyStringTagged);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<Tagged<String>>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyStringTagged::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            Tagged<String>,
            Tagged<String>,
            FlatHashSetPolicy<Tagged<String>>,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetValueNodeValueNodeFlatHashSetPolicy {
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
    #[inline]
    pub unsafe fn insert_value_phi(
        this: *mut Self,
        value: *const *mut Phi,
    ) -> pair<RawHashSetIteratorValueNodeFlatHashSetPolicy, bool> {
        Self::emplace_phi(this, value)
    }

    #[inline]
    pub unsafe fn emplace_phi(
        this: *mut Self,
        args: *const *mut Phi,
    ) -> pair<RawHashSetIteratorValueNodeFlatHashSetPolicy, bool> {
        hash_policy_traits::<FlatHashSetPolicy<*mut ValueNode>>::apply_value_node(
            &mut EmplaceDecomposable::<Self> { s: this },
            args,
        )
    }

    #[inline]
    pub unsafe fn construct_ptr_value_node(this: *mut Self, slot: *mut *mut ValueNode, args: *mut Phi) {
        let mut alloc_ = ZoneAllocator::<*mut ValueNode>::from_other::<i8>(*Self::char_alloc_ref_mut(this));
        common_policy_traits::<FlatHashSetPolicy<*mut ValueNode>>::construct_value_node(&raw mut alloc_, slot, args);
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const *mut Phi) -> pair<*mut *mut ValueNode, bool> {
        let mut slot = Self::single_slot::<*mut ValueNode>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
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
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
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
                CommonFields::set_full_soo(Self::common_mut(this));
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
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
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

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<*mut ValueNode, FlatHashSetPolicy<*mut ValueNode>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<usize, Handle<HeapNumber>>> {
    /// This overload kicks in when the argument is an rvalue of init_type. Its
    /// purpose is to handle brace-init-list arguments.
    ///
    ///   flat_hash_map<std::string, int> s;
    ///   s.insert({"abc", 42});
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        mut value: pair<usize, Handle<HeapNumber>>,
    ) -> pair<RawHashSetIteratorUsizeFlatHashMapPolicyHeapNumber, bool> {
        Self::emplace_2::<
            *mut pair<usize, Handle<HeapNumber>>,
            map_slot_type<usize, Handle<HeapNumber>>,
            FlatHashMapPolicyBase,
            pair<usize, Handle<HeapNumber>>,
            (),
        >(this, &raw mut value)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<usize, Handle<HeapNumber>>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<*const HeapObjectHeader>> {
    #[inline]
    pub unsafe fn insert_heap_object_header(
        this: *mut Self,
        mut value: *const HeapObjectHeader,
    ) -> PairRawHashSetIteratorBool_2 {
        Self::emplace::<*const HeapObjectHeader, FlatHashSetPolicy<*const HeapObjectHeader>>(this, &raw mut value)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_heap_object_header(
        this: *mut Self,
        key: *const *const HeapObjectHeader,
    ) -> pair<*mut *const HeapObjectHeader, bool> {
        let mut slot = Self::single_slot::<*const HeapObjectHeader>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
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
            _ = *Self::hash_ref_mut::<HashEqHash<*const HeapObjectHeader>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*const HeapObjectHeader>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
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
                CommonFields::set_full_soo(Self::common_mut(this));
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
            _ = *Self::hash_ref_mut::<HashEqHash<*const HeapObjectHeader>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*const HeapObjectHeader>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyHeapObjectHeader_2::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<*const HeapObjectHeader>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetHeapObject {
    /// This overload is necessary because otherwise erase<K>(const K&) would be
    /// a better match if non-const iterator is passed as an argument.
    #[inline]
    pub unsafe fn erase(this: *mut Self, it: RawHashSetIteratorHeapObject) {
        RawHashSetIteratorHeapObject::assert_is_full(&raw const it, c"erase()".as_ptr());
        Self::destroy_with_slot(this, it.slot());
        Self::erase_meta_only(this, raw_hash_set_const_iterator::<RawHashSetIteratorHeapObject>::new(it));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        slot: *mut map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1<*const TaggedHeapObject>,
        args_3: *mut tuple_0,
    ) {
        let mut alloc_ = AllocatorHeapObjectTagged::new::<i8>(*Self::char_alloc_ref(this));
        CommonPolicyTraitsHeapObject::construct_heap_object(&raw mut alloc_, slot, args, args_2, args_3);
    }

    #[inline]
    pub unsafe fn destroy_with_slot(
        this: *mut Self,
        slot: *mut map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
    ) {
        let mut alloc_ = AllocatorHeapObjectTagged::new::<i8>(*Self::char_alloc_ref(this));
        CommonPolicyTraitsHeapObject::destroy::<
            AllocatorHeapObjectTagged,
            map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
        >(&raw mut alloc_, slot);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn transfer(
        this: *mut Self,
        to: *mut map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
        from: *mut map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
    ) {
        let mut alloc_ = AllocatorHeapObjectTagged::new::<i8>(*Self::char_alloc_ref(this));
        CommonPolicyTraitsHeapObject::transfer_allocator::<8>(&raw mut alloc_, to, from);
    }

    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if swisstable_generations_enabled() && Self::maybe_invalid_capacity(this).is_moved_from() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        destruct::<false>(Self::common_mut(this), Self::get_dtor_policy());
    }

    /// Erases, but does not destroy, the value pointed to by `it`.
    ///
    /// This merely updates the pertinent control byte. This can be used in
    /// conjunction with Policy::transfer to move the object to another place.
    #[inline]
    pub unsafe fn erase_meta_only(this: *mut Self, it: raw_hash_set_const_iterator<RawHashSetIteratorHeapObject>) {
        if Self::is_small(this) {
            Self::erase_meta_only_small(this);
            return;
        }
        Self::erase_meta_only_large(this, it);
    }

    #[inline]
    pub unsafe fn erase_meta_only_small(this: *mut Self) {
        erase_meta_only_small(
            Self::common_mut(this),
            Self::soo_enabled::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(),
            size_of::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(),
        );
    }

    #[inline]
    pub unsafe fn erase_meta_only_large(
        this: *mut Self,
        it: raw_hash_set_const_iterator<RawHashSetIteratorHeapObject>,
    ) {
        // `it` can be non-iterable iterator, so we can't use
        // it.control().
        erase_meta_only_large(
            Self::common_mut(this),
            rt::ptr_diff(
                it.slot(),
                Self::slot_array::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(
                    this,
                    Self::capacity(this),
                ),
            ) as usize,
            size_of::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(),
        );
    }

    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, key: TaggedHeapObject) -> usize {
        HashElement::<ObjectHasher, false, 8>::new(*Self::hash_ref(this), (*Self::common(this)).seed().seed())
            .call_heap_object(key)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small(this: *mut Self, key: *const TaggedHeapObject) -> PairHeapObject {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(this);
            if Self::equal_to::<
                TaggedHeapObject,
                map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
                pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
                FlatHashMapPolicyBase,
            >(this, *key, a)
            {
                return PairHeapObject::with_u1(
                    Self::single_slot::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKey<ObjectHasher, TaggedHeapObject, false, 8> = {
            let mut v = rt::room!(HashKey<ObjectHasher, TaggedHeapObject, false, 8>);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairHeapObject::with_u1(
            Self::to_slot::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(
                prepare_insert_small_non_soo(
                    Self::common_mut(this),
                    Self::get_policy_functions(),
                    &raw mut hash_key as *mut rt::c_void,
                    Some(<HashKey<ObjectHasher, TaggedHeapObject, false, 8>>::get_hash),
                ),
            ),
            true,
        )
    }

    #[inline]
    pub unsafe fn emplace_at(
        this: *mut Self,
        slot: *mut map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1<*const TaggedHeapObject>,
        args_3: *mut tuple_0,
    ) {
        Self::construct(this, slot, args, args_2, args_3);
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
        let mut src_slot = Self::to_slot::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(src);
        let mut dst_slot = Self::to_slot::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot(
            h,
            Self::to_slot::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(slot),
        );
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if CommonPolicyTraitsHeapObject::destroy_is_trivial() { None } else { Some(Self::destroy_slot_fn_impl) }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
            pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
            FlatHashMapPolicyBase,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }

    #[inline]
    pub unsafe fn get_dtor_policy() -> *const DtorPolicy { DtorPolicy::get_ref::<Self>() }
}

impl raw_hash_set_2<FlatHashMapPolicy<u32, *mut HeapEntry>> {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, n: usize) {
        if n > Self::default_capacity::<map_slot_type<u32, *mut HeapEntry>>() {
            reserve_table_to_fit_new_size(Self::common_mut(this), Self::get_policy_functions(), n);
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<u32, *mut HeapEntry>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetOpIndexSnapshotTableKey {
    /// The API of find() has one extension: the type of the key argument doesn't
    /// have to be key_type. This is so called heterogeneous key support.
    #[inline]
    pub unsafe fn find_mut_memory_address(
        this: *mut Self,
        key: *const MemoryAddress,
    ) -> RawHashSetIteratorMemoryAddress {
        if Self::is_small(this) {
            return Self::find_small_memory_address(this, key);
        }
        Self::find_large::<
            *const MemoryAddress,
            map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>,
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
                map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>,
                MemoryAddress,
                FlatHashMapPolicyBase,
            >(
                this, key, Self::single_slot::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>(this)
            )
        {
            Self::end_mut::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>(this)
        } else {
            Self::single_iterator::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>(this)
        }
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr_memory_address(
        this: *const Self,
        slot: *mut map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>,
    ) -> usize {
        hash_policy_traits::<FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyOpIndex>>::apply_flat_hash_map_policy::<
            HashElement<Hash<MemoryAddress>, true, 0>,
            usize,
            *const MemoryAddress,
            *mut SnapshotTableKeyOpIndex,
        >(
            &mut HashElement::<Hash<MemoryAddress>, true, 0>::new(
                *Self::hash_ref(this),
                (*Self::common(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyOpIndex>>::element::<
                map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>,
                pair<MemoryAddress, SnapshotTableKeyOpIndex>,
                FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyOpIndex>,
            >(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex> {
        buf as *mut map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_memory_address(
        this: *mut Self,
        key: *const MemoryAddress,
    ) -> pair<*mut map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *const MemoryAddress,
                map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>,
                MemoryAddress,
                FlatHashMapPolicyBase,
            >(this, key, Self::single_slot::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>(this))
            {
                return pair::with_u1(
                    Self::single_slot::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyMemoryAddress = {
            let mut v = rt::room!(HashKeyMemoryAddress);
            _ = *Self::hash_ref_mut(this);
            v.key = key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> pair<*mut map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>, bool> {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_memory_address(this, key)
        } else {
            Self::find_or_prepare_insert_large::<
                *const MemoryAddress,
                map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>,
                MemoryAddress,
                FlatHashMapPolicyBase,
            >(this, key)
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>, ()>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetHash<FlatHashMapPolicyTypedSlots, HashMutablePage> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        slot: *mut MapSlotTypeTypedSlots,
        args: *const *mut MutablePage,
        args_2: *mut unique_ptr<TypedSlots, default_delete<TypedSlots>>,
    ) {
        let mut alloc_ = allocator::<PairMutablePage>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicyTypedSlots>::construct_allocator::<*mut MutablePage>(
            &raw mut alloc_,
            slot,
            args,
            args_2,
        );
    }

    #[inline]
    pub unsafe fn destroy_with_slot(this: *mut Self, slot: *mut MapSlotTypeTypedSlots) {
        let mut alloc_ = allocator::<PairMutablePage>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicyTypedSlots>::destroy::<allocator<PairMutablePage>, MapSlotTypeTypedSlots>(
            &raw mut alloc_,
            slot,
        );
    }

    #[inline]
    pub unsafe fn transfer(this: *mut Self, to: *mut MapSlotTypeTypedSlots, from: *mut MapSlotTypeTypedSlots) {
        let mut alloc_ = allocator::<PairMutablePage>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicyTypedSlots>::transfer::<
            allocator<PairMutablePage>,
            MapSlotTypeTypedSlots,
            FlatHashMapPolicyTypedSlots,
            false,
        >(&raw mut alloc_, to, from);
    }

    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, key: *mut MutablePage) -> usize {
        HashElement::<HashMutablePage, false, 8>::new(*Self::hash_ref(this), (*Self::common(this)).seed().seed())
            .call_mutable_page(key)
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr(this: *const Self, slot: *mut MapSlotTypeTypedSlots) -> usize {
        hash_policy_traits::<FlatHashMapPolicyTypedSlots>::apply::<
            HashElement<HashMutablePage, false, 8>,
            *mut PairMutablePage,
            usize,
            FlatHashMapPolicyBase,
            HashElement<HashMutablePage, false, 8>,
            *mut PairMutablePage,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            HashElement::<HashMutablePage, false, 8>::new(*Self::hash_ref(this), (*Self::common(this)).seed().seed()),
            common_policy_traits::<FlatHashMapPolicyTypedSlots>::element::<
                MapSlotTypeTypedSlots,
                PairMutablePage,
                FlatHashMapPolicyTypedSlots,
            >(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut MutablePage,
    ) -> pair<*mut MapSlotTypeTypedSlots, bool> {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<MapSlotTypeTypedSlots>(this);
            if Self::equal_to::<
                *mut MutablePage,
                MapSlotTypeTypedSlots,
                *mut MutablePage,
                HashEqEq<*mut MutablePage>,
                PairMutablePage,
                FlatHashMapPolicyTypedSlots,
                FlatHashMapPolicyBase,
            >(this, *key, a)
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeTypedSlots>(this), false);
            }
        }
        let mut hash_key: HashKey<HashMutablePage, *mut MutablePage, false, 8> = {
            let mut v = rt::room!(HashKey<HashMutablePage, *mut MutablePage, false, 8>);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<MapSlotTypeTypedSlots>(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(<HashKey<HashMutablePage, *mut MutablePage, false, 8>>::get_hash),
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
        let mut src_slot = Self::to_slot::<MapSlotTypeTypedSlots>(src);
        let mut dst_slot = Self::to_slot::<MapSlotTypeTypedSlots>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot(h, Self::to_slot::<MapSlotTypeTypedSlots>(slot));
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashMapPolicyTypedSlots>::destroy_is_trivial() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl)
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<(), (), ()>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetValueNodeValueNodeFlatHashMapPolicy {
    #[inline]
    pub unsafe fn construct_ptr_phi(
        this: *mut Self,
        slot: *mut map_slot_type<*mut ValueNode, *mut ValueNode>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1_2<*mut *mut Phi>,
        args_3: *mut tuple_0,
    ) {
        let mut alloc_ =
            ZoneAllocator::<pair<*mut ValueNode, *mut ValueNode>>::from_other::<i8>(*Self::char_alloc_ref_mut(this));
        common_policy_traits::<FlatHashMapPolicy<*mut ValueNode, *mut ValueNode>>::construct_phi(
            &raw mut alloc_,
            slot,
            args,
            args_2,
            args_3,
        );
    }

    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*mut ValueNode, *mut ValueNode> {
        buf as *mut map_slot_type<*mut ValueNode, *mut ValueNode>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_phi(
        this: *mut Self,
        key: *const *mut Phi,
    ) -> pair<*mut map_slot_type<*mut ValueNode, *mut ValueNode>, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<*mut Phi, map_slot_type<*mut ValueNode, *mut ValueNode>, *mut Phi, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut ValueNode, *mut ValueNode>>(this),
            ) {
                return pair::with_u1(Self::single_slot::<map_slot_type<*mut ValueNode, *mut ValueNode>>(this), false);
            }
        }
        let mut hash_key: HashKeyPhi_2 = {
            let mut v = rt::room!(HashKeyPhi_2);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyPhi_2::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn emplace_at_hash_eq_hash(
        this: *mut Self,
        slot: *mut map_slot_type<*mut ValueNode, *mut ValueNode>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1_2<*mut *mut Phi>,
        args_3: *mut tuple_0,
    ) {
        Self::construct_ptr_phi(this, slot, args, args_2, args_3);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<*mut ValueNode, *mut ValueNode>,
            FlatHashMapPolicyBase,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<string, *mut HeapEntry>> {
    #[inline]
    pub unsafe fn destroy_with_slot_heap_entry(this: *mut Self, slot: *mut map_slot_type<string, *mut HeapEntry>) {
        let mut alloc_ = allocator::<pair<string, *mut HeapEntry>>::new::<i8>(*Self::char_alloc_ref_mut(this));
        common_policy_traits::<FlatHashMapPolicy<string, *mut HeapEntry>>::destroy_string(&raw mut alloc_, slot);
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_flat_hash_map_policy(
        this: *mut Self,
        key: *const *const i8,
    ) -> pair<*mut map_slot_type<string, *mut HeapEntry>, bool> {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<map_slot_type<string, *mut HeapEntry>>(this);
            if Self::equal_to_2::<
                *const i8,
                map_slot_type<string, *mut HeapEntry>,
                StringEq,
                pair<string, *mut HeapEntry>,
                FlatHashMapPolicyBase,
            >(this, *key, a)
            {
                return pair::with_u1(Self::single_slot::<map_slot_type<string, *mut HeapEntry>>(this), false);
            }
        }
        let mut hash_key: HashKey<StringHash, *const i8, true, 0> = {
            let mut v = rt::room!(HashKey<StringHash, *const i8, true, 0>);
            _ = *Self::hash_ref_mut::<StringHash>(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<string, *mut HeapEntry>>(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(<HashKey<StringHash, *const i8, true, 0>>::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_string_flat_hash_map_policy(
        this: *mut Self,
        key: *const *const i8,
    ) -> pair<*mut map_slot_type<string, *mut HeapEntry>, bool> {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_string_flat_hash_map_policy(this, key)
        } else {
            Self::find_or_prepare_insert_large::<
                string_view,
                map_slot_type<string, *mut HeapEntry>,
                StringHash,
                string_view,
                pair<string, *mut HeapEntry>,
                FlatHashMapPolicyBase,
            >(this, string_view::from_s(*key))
        }
    }

    pub unsafe fn transfer_n_slots_fn_by_pointer(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        count: usize,
    ) {
        Self::transfer_n_slots_fn::<map_slot_type<string, *mut HeapEntry>>(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot_heap_entry(h, Self::to_slot::<map_slot_type<string, *mut HeapEntry>>(slot));
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<string, *mut HeapEntry>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetVariable {
    #[inline]
    pub unsafe fn destroy_with_slot(this: *mut Self, slot: *mut map_slot_type<BlockIndex, OptionalVariable>) {
        let mut alloc_ =
            ZoneAllocator::<pair<BlockIndex, OptionalVariable>>::from_other::<i8>(*Self::char_alloc_ref_mut(this));
        common_policy_traits::<FlatHashMapPolicy<BlockIndex, OptionalVariable>>::destroy::<
            ZoneAllocator<pair<BlockIndex, OptionalVariable>>,
            map_slot_type<BlockIndex, OptionalVariable>,
        >(&raw mut alloc_, slot);
    }

    #[inline]
    pub unsafe fn transfer_block_index(
        this: *mut Self,
        to: *mut map_slot_type<BlockIndex, OptionalVariable>,
        from: *mut map_slot_type<BlockIndex, OptionalVariable>,
    ) {
        let mut alloc_ =
            ZoneAllocator::<pair<BlockIndex, OptionalVariable>>::from_other::<i8>(*Self::char_alloc_ref_mut(this));
        common_policy_traits::<FlatHashMapPolicy<BlockIndex, OptionalVariable>>::transfer_block_index(
            &raw mut alloc_,
            to,
            from,
        );
    }

    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<BlockIndex, OptionalVariable> {
        buf as *mut map_slot_type<BlockIndex, OptionalVariable>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_block_index(
        this: *mut Self,
        key: *const BlockIndex,
    ) -> pair<*mut map_slot_type<BlockIndex, OptionalVariable>, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                BlockIndex,
                map_slot_type<BlockIndex, OptionalVariable>,
                BlockIndex,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<map_slot_type<BlockIndex, OptionalVariable>>(this))
            {
                return pair::with_u1(Self::single_slot::<map_slot_type<BlockIndex, OptionalVariable>>(this), false);
            }
        }
        let mut hash_key: HashKeyBlockIndex = {
            let mut v = rt::room!(HashKeyBlockIndex);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBlockIndex::get_hash),
            )),
            true,
        )
    }

    pub unsafe fn transfer_n_slots_fn_by_pointer(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        count: usize,
    ) {
        Self::transfer_n_slots_fn(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot(h, Self::to_slot(slot));
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<BlockIndex, OptionalVariable>, ()>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<u32, RegallocLoopInfo>> {
    #[inline]
    pub unsafe fn transfer_u32(
        this: *mut Self,
        to: *mut map_slot_type<u32, RegallocLoopInfo>,
        from: *mut map_slot_type<u32, RegallocLoopInfo>,
    ) {
        let mut alloc_ = allocator::<pair<u32, RegallocLoopInfo>>::new::<i8>(*Self::char_alloc_ref_mut(this));
        common_policy_traits::<FlatHashMapPolicy<u32, RegallocLoopInfo>>::transfer_u32_flat_hash_map_policy(
            &raw mut alloc_,
            to,
            from,
        );
    }

    pub unsafe fn transfer_n_slots_fn_by_pointer(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        count: usize,
    ) {
        Self::transfer_n_slots_fn::<map_slot_type<u32, RegallocLoopInfo>>(set, dst, src, count)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<u32, RegallocLoopInfo>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetNone {
    #[inline]
    pub unsafe fn transfer_none(this: *mut Self, to: *mut V<None_>, from: *mut V<None_>) {
        let mut alloc_ = ZoneAllocator::<V<None_>>::from_other::<i8>(*Self::char_alloc_ref_mut(this));
        common_policy_traits::<FlatHashSetPolicy<V<None_>>>::transfer_3::<ZoneAllocator<V<None_>>>(
            &raw mut alloc_,
            to,
            from,
        );
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const V<None_>) -> pair<*mut V<None_>, bool> {
        let mut slot = Self::single_slot::<V<None_>>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<V<None_>, V<None_>, V<None_>, FlatHashSetPolicy<V<None_>>>(this, *key, slot) {
            return pair::<*mut V<None_>, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyNone = {
            let mut v = rt::room!(HashKeyNone);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyNone::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<V<None_>, FlatHashSetPolicy<V<None_>>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetU32U32FlatHashSetPolicy {
    #[inline(always)]
    pub unsafe fn hash_of_ptr_u32(this: *const Self, slot: *mut u32) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<u32>>::apply_u32(
            &mut HashElement::<Hash<u32>, true, 0>::new(*Self::hash_ref(this), (*Self::common(this)).seed().seed()),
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

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<u32, ()>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetI32 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*const AstRawString, i32> {
        buf as *mut map_slot_type<*const AstRawString, i32>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_ast_raw_string(
        this: *mut Self,
        key: *const *const AstRawString,
    ) -> pair<*mut map_slot_type<*const AstRawString, i32>, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *const AstRawString,
                map_slot_type<*const AstRawString, i32>,
                *const AstRawString,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<map_slot_type<*const AstRawString, i32>>(this))
            {
                return pair::with_u1(Self::single_slot::<map_slot_type<*const AstRawString, i32>>(this), false);
            }
        }
        let mut hash_key: HashKeyAstRawString = {
            let mut v = rt::room!(HashKeyAstRawString);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyAstRawString::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<*const AstRawString, i32>,
            FlatHashMapPolicyBase,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetSourcePosition {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*const Instruction, SourcePosition> {
        buf as *mut map_slot_type<*const Instruction, SourcePosition>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_instruction(
        this: *mut Self,
        key: *const *const Instruction,
    ) -> pair<*mut map_slot_type<*const Instruction, SourcePosition>, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *const Instruction,
                map_slot_type<*const Instruction, SourcePosition>,
                *const Instruction,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<map_slot_type<*const Instruction, SourcePosition>>(this))
            {
                return pair::with_u1(
                    Self::single_slot::<map_slot_type<*const Instruction, SourcePosition>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInstruction = {
            let mut v = rt::room!(HashKeyInstruction);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInstruction::get_hash),
            )),
            true,
        )
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<*const Instruction, SourcePosition>,
            FlatHashMapPolicyBase,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetAllocateOp {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*const AllocateOp, *const AllocateOp> {
        buf as *mut map_slot_type<*const AllocateOp, *const AllocateOp>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<*const AllocateOp, *const AllocateOp>,
            FlatHashMapPolicyBase,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetU32AllocateOp {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*const AllocateOp, u32> {
        buf as *mut map_slot_type<*const AllocateOp, u32>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<*const AllocateOp, u32>,
            FlatHashMapPolicyBase,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetBasicBlockBasicBlockFlatHashMapPolicy {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*const BasicBlock, *const BasicBlock> {
        buf as *mut map_slot_type<*const BasicBlock, *const BasicBlock>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_basic_block(
        this: *mut Self,
        key: *const *const BasicBlock,
    ) -> pair<*mut map_slot_type<*const BasicBlock, *const BasicBlock>, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *const BasicBlock,
                map_slot_type<*const BasicBlock, *const BasicBlock>,
                *const BasicBlock,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<map_slot_type<*const BasicBlock, *const BasicBlock>>(this))
            {
                return pair::with_u1(
                    Self::single_slot::<map_slot_type<*const BasicBlock, *const BasicBlock>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBasicBlock = {
            let mut v = rt::room!(HashKeyBasicBlock);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBasicBlock::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<*const BasicBlock, *const BasicBlock>,
            FlatHashMapPolicyBase,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetOpIndexDoublyThreadedList {
    #[inline(always)]
    pub unsafe fn to_slot(
        buf: *mut rt::c_void,
    ) -> *mut map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>> {
        buf as *mut map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_i32(this: *mut Self, key: *const i32) -> PairI32MapSlotType {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                i32,
                map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
                i32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>>(
                    this,
                ),
            ) {
                return PairI32MapSlotType::with_u1(
                    Self::single_slot::<
                        map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
                    >(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyI32I32 = {
            let mut v = rt::room!(HashKeyI32I32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairI32MapSlotType::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyI32I32::get_hash),
            )),
            true,
        )
    }

    pub unsafe fn transfer_n_slots_fn_by_pointer(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        count: usize,
    ) {
        Self::transfer_n_slots_fn(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
            (),
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetStoreObservability {
    #[inline(always)]
    pub unsafe fn to_slot(
        buf: *mut rt::c_void,
    ) -> *mut map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability> {
        buf as *mut map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_op_index_pair(
        this: *mut Self,
        key: *const pair<OpIndex, i32>,
    ) -> PairOpIndexPair {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                pair<OpIndex, i32>,
                map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>,
                pair<OpIndex, i32>,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>>(this),
            ) {
                return PairOpIndexPair::with_u1(
                    Self::single_slot::<map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyOpIndexPair = {
            let mut v = rt::room!(HashKeyOpIndexPair);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairOpIndexPair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyOpIndexPair::get_hash),
            )),
            true,
        )
    }

    pub unsafe fn transfer_n_slots_fn_by_pointer(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        count: usize,
    ) {
        Self::transfer_n_slots_fn(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>,
            (),
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetU32U32FlatHashMapPolicy {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<u32, u32> { buf as *mut map_slot_type<u32, u32> }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<u32, u32>, ()>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetBlockPhis {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*mut Block, BlockPhis> {
        buf as *mut map_slot_type<*mut Block, BlockPhis>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_block(
        this: *mut Self,
        key: *const *mut Block,
    ) -> pair<*mut map_slot_type<*mut Block, BlockPhis>, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<*mut Block, map_slot_type<*mut Block, BlockPhis>, *mut Block, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut Block, BlockPhis>>(this),
            ) {
                return pair::with_u1(Self::single_slot::<map_slot_type<*mut Block, BlockPhis>>(this), false);
            }
        }
        let mut hash_key: HashKeyBlock = {
            let mut v = rt::room!(HashKeyBlock);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBlock::get_hash),
            )),
            true,
        )
    }

    pub unsafe fn transfer_n_slots_fn_by_pointer(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        count: usize,
    ) {
        Self::transfer_n_slots_fn(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<*mut Block, BlockPhis>,
            FlatHashMapPolicyBase,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetOpIndexZoneVector {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<OpIndex, ZoneVector<OpIndex>> {
        buf as *mut map_slot_type<OpIndex, ZoneVector<OpIndex>>
    }

    pub unsafe fn transfer_n_slots_fn_by_pointer(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        count: usize,
    ) {
        Self::transfer_n_slots_fn(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<OpIndex, ZoneVector<OpIndex>>, ()>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetBaseData {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<OpIndex, BaseData> {
        buf as *mut map_slot_type<OpIndex, BaseData>
    }

    pub unsafe fn transfer_n_slots_fn_by_pointer(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        count: usize,
    ) {
        Self::transfer_n_slots_fn(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<OpIndex, BaseData>, ()>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetBool {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>> {
        buf as *mut map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>,
            (),
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetMapMaskAndOr {
    #[inline(always)]
    pub unsafe fn to_slot(
        buf: *mut rt::c_void,
    ) -> *mut map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>> {
        buf as *mut map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
            (),
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetValueType {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>> {
        buf as *mut map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
            (),
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetStringEscapeAnalysisReducerDeduplicator {
    #[inline(always)]
    pub unsafe fn to_slot(
        buf: *mut rt::c_void,
    ) -> *mut map_slot_type<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator> {
        buf as *mut map_slot_type<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>,
            (),
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetPhiPair {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut MapSlotTypePhi { buf as *mut MapSlotTypePhi }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<MapSlotTypePhi, FlatHashMapPolicyBase>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetMaybeSnapshot {
    #[inline(always)]
    pub unsafe fn to_slot(
        buf: *mut rt::c_void,
    ) -> *mut map_slot_type<*mut BasicBlock, MaybeSnapshot<*mut ValueNode, ObjectField>> {
        buf as *mut map_slot_type<*mut BasicBlock, MaybeSnapshot<*mut ValueNode, ObjectField>>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<*mut BasicBlock, MaybeSnapshot<*mut ValueNode, ObjectField>>,
            FlatHashMapPolicyBase,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetBasicBlockBasicBlockFlatHashMapPolicy_2 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*mut BasicBlock, *mut BasicBlock> {
        buf as *mut map_slot_type<*mut BasicBlock, *mut BasicBlock>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<*mut BasicBlock, *mut BasicBlock>,
            FlatHashMapPolicyBase,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetRegister {
    #[inline(always)]
    pub unsafe fn to_slot(
        buf: *mut rt::c_void,
    ) -> *mut map_slot_type<*mut DeoptFrame, pair<bytecode_register::Register, i32>> {
        buf as *mut map_slot_type<*mut DeoptFrame, pair<bytecode_register::Register, i32>>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_deopt_frame(
        this: *mut Self,
        key: *const *mut DeoptFrame,
    ) -> PairDeoptFrame {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut DeoptFrame,
                map_slot_type<*mut DeoptFrame, pair<bytecode_register::Register, i32>>,
                *mut DeoptFrame,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut DeoptFrame, pair<bytecode_register::Register, i32>>>(this),
            ) {
                return PairDeoptFrame::with_u1(
                    Self::single_slot::<map_slot_type<*mut DeoptFrame, pair<bytecode_register::Register, i32>>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyDeoptFrame = {
            let mut v = rt::room!(HashKeyDeoptFrame);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairDeoptFrame::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyDeoptFrame::get_hash),
            )),
            true,
        )
    }

    pub unsafe fn transfer_n_slots_fn_by_pointer(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        count: usize,
    ) {
        Self::transfer_n_slots_fn(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if CommonPolicyTraitsRegister::destroy_is_trivial() { None } else { Some(Self::destroy_slot_fn_impl) }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<*mut DeoptFrame, pair<bytecode_register::Register, i32>>,
            FlatHashMapPolicyBase,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetBasicBlockInlinedAllocation {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*mut InlinedAllocation, *mut BasicBlock> {
        buf as *mut map_slot_type<*mut InlinedAllocation, *mut BasicBlock>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<*mut InlinedAllocation, *mut BasicBlock>,
            FlatHashMapPolicyBase,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetCandidateStatus {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*mut InlinedAllocation, CandidateStatus> {
        buf as *mut map_slot_type<*mut InlinedAllocation, CandidateStatus>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<*mut InlinedAllocation, CandidateStatus>,
            FlatHashMapPolicyBase,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetValueNodeLoadTaggedField {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*mut LoadTaggedField, *mut ValueNode> {
        buf as *mut map_slot_type<*mut LoadTaggedField, *mut ValueNode>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_tagged_field(
        this: *mut Self,
        key: *const *mut LoadTaggedField,
    ) -> pair<*mut map_slot_type<*mut LoadTaggedField, *mut ValueNode>, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadTaggedField,
                map_slot_type<*mut LoadTaggedField, *mut ValueNode>,
                *mut LoadTaggedField,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<map_slot_type<*mut LoadTaggedField, *mut ValueNode>>(this))
            {
                return pair::with_u1(
                    Self::single_slot::<map_slot_type<*mut LoadTaggedField, *mut ValueNode>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadTaggedField = {
            let mut v = rt::room!(HashKeyLoadTaggedField);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadTaggedField::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<*mut LoadTaggedField, *mut ValueNode>,
            FlatHashMapPolicyBase,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetSnapshotTableSnapshot {
    #[inline(always)]
    pub unsafe fn to_slot(
        buf: *mut rt::c_void,
    ) -> *mut map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>> {
        buf as *mut map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_abort(this: *mut Self, key: *const *mut Abort) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Abort,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Abort,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyAbort = {
            let mut v = rt::room!(HashKeyAbort);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut AllocateElementsArray,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut AllocateElementsArray,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyAllocateElementsArray = {
            let mut v = rt::room!(HashKeyAllocateElementsArray);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut AllocationBlock,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut AllocationBlock,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyAllocationBlock = {
            let mut v = rt::room!(HashKeyAllocationBlock);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ArgumentsElements,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ArgumentsElements,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyArgumentsElements = {
            let mut v = rt::room!(HashKeyArgumentsElements);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ArgumentsLength,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ArgumentsLength,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyArgumentsLength = {
            let mut v = rt::room!(HashKeyArgumentsLength);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut AssertInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut AssertInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyAssertInt32 = {
            let mut v = rt::room!(HashKeyAssertInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut AssertPeeled,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut AssertPeeled,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyAssertPeeled = {
            let mut v = rt::room!(HashKeyAssertPeeled);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut AssertRangeFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut AssertRangeFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyAssertRangeFloat64 = {
            let mut v = rt::room!(HashKeyAssertRangeFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut AssertRangeInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut AssertRangeInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyAssertRangeInt32 = {
            let mut v = rt::room!(HashKeyAssertRangeInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyAssertRangeInt32::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_assume_map(this: *mut Self, key: *const *mut AssumeMap) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut AssumeMap,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut AssumeMap,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyAssumeMap = {
            let mut v = rt::room!(HashKeyAssumeMap);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut AssumeType,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut AssumeType,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyAssumeType = {
            let mut v = rt::room!(HashKeyAssumeType);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BigIntBinaryOperation,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BigIntBinaryOperation,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBigIntBinaryOperation = {
            let mut v = rt::room!(HashKeyBigIntBinaryOperation);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BigIntCompare,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BigIntCompare,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBigIntCompare = {
            let mut v = rt::room!(HashKeyBigIntCompare);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BigIntNegate,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BigIntNegate,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBigIntNegate = {
            let mut v = rt::room!(HashKeyBigIntNegate);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfFloat64Compare,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BranchIfFloat64Compare,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBranchIfFloat64Compare = {
            let mut v = rt::room!(HashKeyBranchIfFloat64Compare);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfFloat64IsHole,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BranchIfFloat64IsHole,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBranchIfFloat64IsHole = {
            let mut v = rt::room!(HashKeyBranchIfFloat64IsHole);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfFloat64IsUndefinedOrHole,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BranchIfFloat64IsUndefinedOrHole,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBranchIfFloat64IsUndefinedOrHole = {
            let mut v = rt::room!(HashKeyBranchIfFloat64IsUndefinedOrHole);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfFloat64ToBooleanTrue,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BranchIfFloat64ToBooleanTrue,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBranchIfFloat64ToBooleanTrue = {
            let mut v = rt::room!(HashKeyBranchIfFloat64ToBooleanTrue);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfHoleyFloat64ToBooleanTrue,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BranchIfHoleyFloat64ToBooleanTrue,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBranchIfHoleyFloat64ToBooleanTrue = {
            let mut v = rt::room!(HashKeyBranchIfHoleyFloat64ToBooleanTrue);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfInt32BitwiseAndNonZero,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BranchIfInt32BitwiseAndNonZero,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBranchIfInt32BitwiseAndNonZero = {
            let mut v = rt::room!(HashKeyBranchIfInt32BitwiseAndNonZero);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfInt32Compare,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BranchIfInt32Compare,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBranchIfInt32Compare = {
            let mut v = rt::room!(HashKeyBranchIfInt32Compare);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfInt32ToBooleanTrue,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BranchIfInt32ToBooleanTrue,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBranchIfInt32ToBooleanTrue = {
            let mut v = rt::room!(HashKeyBranchIfInt32ToBooleanTrue);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfIntPtrToBooleanTrue,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BranchIfIntPtrToBooleanTrue,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBranchIfIntPtrToBooleanTrue = {
            let mut v = rt::room!(HashKeyBranchIfIntPtrToBooleanTrue);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfJSReceiver,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BranchIfJSReceiver,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBranchIfJSReceiver = {
            let mut v = rt::room!(HashKeyBranchIfJSReceiver);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfReferenceEqual,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BranchIfReferenceEqual,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBranchIfReferenceEqual = {
            let mut v = rt::room!(HashKeyBranchIfReferenceEqual);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfRootConstant,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BranchIfRootConstant,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBranchIfRootConstant = {
            let mut v = rt::room!(HashKeyBranchIfRootConstant);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfSmi,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BranchIfSmi,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBranchIfSmi = {
            let mut v = rt::room!(HashKeyBranchIfSmi);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfToBooleanTrue,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BranchIfToBooleanTrue,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBranchIfToBooleanTrue = {
            let mut v = rt::room!(HashKeyBranchIfToBooleanTrue);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfTypedArrayBounds,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BranchIfTypedArrayBounds,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBranchIfTypedArrayBounds = {
            let mut v = rt::room!(HashKeyBranchIfTypedArrayBounds);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfUint32Compare,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BranchIfUint32Compare,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBranchIfUint32Compare = {
            let mut v = rt::room!(HashKeyBranchIfUint32Compare);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfUndefinedOrNull,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BranchIfUndefinedOrNull,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBranchIfUndefinedOrNull = {
            let mut v = rt::room!(HashKeyBranchIfUndefinedOrNull);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BranchIfUndetectable,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BranchIfUndetectable,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBranchIfUndetectable = {
            let mut v = rt::room!(HashKeyBranchIfUndetectable);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BuiltinStringFromCharCode,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BuiltinStringFromCharCode,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBuiltinStringFromCharCode = {
            let mut v = rt::room!(HashKeyBuiltinStringFromCharCode);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt = {
            let mut v = rt::room!(HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call(this: *mut Self, key: *const *mut Call) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Call,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Call,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCall = {
            let mut v = rt::room!(HashKeyCall);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CallBuiltin,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CallBuiltin,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCallBuiltin = {
            let mut v = rt::room!(HashKeyCallBuiltin);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CallForwardVarargs,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CallForwardVarargs,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCallForwardVarargs = {
            let mut v = rt::room!(HashKeyCallForwardVarargs);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CallKnownApiFunction,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CallKnownApiFunction,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCallKnownApiFunction = {
            let mut v = rt::room!(HashKeyCallKnownApiFunction);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CallKnownBuiltin,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CallKnownBuiltin,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCallKnownBuiltin = {
            let mut v = rt::room!(HashKeyCallKnownBuiltin);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CallKnownJSFunction,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CallKnownJSFunction,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCallKnownJSFunction = {
            let mut v = rt::room!(HashKeyCallKnownJSFunction);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CallRuntime,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CallRuntime,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCallRuntime = {
            let mut v = rt::room!(HashKeyCallRuntime);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCallRuntime::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call_self(this: *mut Self, key: *const *mut CallSelf) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CallSelf,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CallSelf,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCallSelf = {
            let mut v = rt::room!(HashKeyCallSelf);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CallWithArrayLike,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CallWithArrayLike,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCallWithArrayLike = {
            let mut v = rt::room!(HashKeyCallWithArrayLike);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CallWithSpread,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CallWithSpread,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCallWithSpread = {
            let mut v = rt::room!(HashKeyCallWithSpread);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ChangeFloat64ToHoleyFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ChangeFloat64ToHoleyFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyChangeFloat64ToHoleyFloat64 = {
            let mut v = rt::room!(HashKeyChangeFloat64ToHoleyFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ChangeInt32ToFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ChangeInt32ToFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyChangeInt32ToFloat64 = {
            let mut v = rt::room!(HashKeyChangeInt32ToFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ChangeInt32ToHoleyFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ChangeInt32ToHoleyFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyChangeInt32ToHoleyFloat64 = {
            let mut v = rt::room!(HashKeyChangeInt32ToHoleyFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ChangeIntPtrToFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ChangeIntPtrToFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyChangeIntPtrToFloat64 = {
            let mut v = rt::room!(HashKeyChangeIntPtrToFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ChangeUint32ToFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ChangeUint32ToFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyChangeUint32ToFloat64 = {
            let mut v = rt::room!(HashKeyChangeUint32ToFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ChangeUint32ToHoleyFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ChangeUint32ToHoleyFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyChangeUint32ToHoleyFloat64 = {
            let mut v = rt::room!(HashKeyChangeUint32ToHoleyFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckCacheIndicesNotCleared,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckCacheIndicesNotCleared,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckCacheIndicesNotCleared = {
            let mut v = rt::room!(HashKeyCheckCacheIndicesNotCleared);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckConstructResult,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckConstructResult,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckConstructResult = {
            let mut v = rt::room!(HashKeyCheckConstructResult);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckDerivedConstructResult,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckDerivedConstructResult,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckDerivedConstructResult = {
            let mut v = rt::room!(HashKeyCheckDerivedConstructResult);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckDetectableCallable,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckDetectableCallable,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckDetectableCallable = {
            let mut v = rt::room!(HashKeyCheckDetectableCallable);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckDynamicValue,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckDynamicValue,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckDynamicValue = {
            let mut v = rt::room!(HashKeyCheckDynamicValue);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckFloat64IsSmi,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckFloat64IsSmi,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckFloat64IsSmi = {
            let mut v = rt::room!(HashKeyCheckFloat64IsSmi);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckFloat64SameValue,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckFloat64SameValue,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckFloat64SameValue = {
            let mut v = rt::room!(HashKeyCheckFloat64SameValue);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckHeapObject,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckHeapObject,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckHeapObject = {
            let mut v = rt::room!(HashKeyCheckHeapObject);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckHoleyFloat64IsSmi,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckHoleyFloat64IsSmi,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckHoleyFloat64IsSmi = {
            let mut v = rt::room!(HashKeyCheckHoleyFloat64IsSmi);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckHoleyFloat64NotHoleOrUndefined,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckHoleyFloat64NotHoleOrUndefined,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckHoleyFloat64NotHoleOrUndefined = {
            let mut v = rt::room!(HashKeyCheckHoleyFloat64NotHoleOrUndefined);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckHomomorphicMap,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckHomomorphicMap,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckHomomorphicMap = {
            let mut v = rt::room!(HashKeyCheckHomomorphicMap);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckInstanceType,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckInstanceType,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckInstanceType = {
            let mut v = rt::room!(HashKeyCheckInstanceType);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckInt32Condition,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckInt32Condition,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckInt32Condition = {
            let mut v = rt::room!(HashKeyCheckInt32Condition);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckInt32IsSmi,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckInt32IsSmi,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckInt32IsSmi = {
            let mut v = rt::room!(HashKeyCheckInt32IsSmi);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckIntPtrIsSmi,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckIntPtrIsSmi,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckIntPtrIsSmi = {
            let mut v = rt::room!(HashKeyCheckIntPtrIsSmi);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckJSDataViewBounds,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckJSDataViewBounds,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckJSDataViewBounds = {
            let mut v = rt::room!(HashKeyCheckJSDataViewBounds);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckJSReceiverOrNullOrUndefined,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckJSReceiverOrNullOrUndefined,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckJSReceiverOrNullOrUndefined = {
            let mut v = rt::room!(HashKeyCheckJSReceiverOrNullOrUndefined);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckMaglevType,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckMaglevType,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckMaglevType = {
            let mut v = rt::room!(HashKeyCheckMaglevType);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckMaglevType::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_maps(this: *mut Self, key: *const *mut CheckMaps) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckMaps,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckMaps,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckMaps = {
            let mut v = rt::room!(HashKeyCheckMaps);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckMapsWithAlreadyLoadedMap,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckMapsWithAlreadyLoadedMap,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckMapsWithAlreadyLoadedMap = {
            let mut v = rt::room!(HashKeyCheckMapsWithAlreadyLoadedMap);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckMapsWithMigration,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckMapsWithMigration,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckMapsWithMigration = {
            let mut v = rt::room!(HashKeyCheckMapsWithMigration);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckMapsWithMigrationAndDeopt,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckMapsWithMigrationAndDeopt,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckMapsWithMigrationAndDeopt = {
            let mut v = rt::room!(HashKeyCheckMapsWithMigrationAndDeopt);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckNotHole,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckNotHole,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckNotHole = {
            let mut v = rt::room!(HashKeyCheckNotHole);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckNotUndefined,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckNotUndefined,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckNotUndefined = {
            let mut v = rt::room!(HashKeyCheckNotUndefined);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckNumber,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckNumber,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckNumber = {
            let mut v = rt::room!(HashKeyCheckNumber);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCheckNumber::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_smi(this: *mut Self, key: *const *mut CheckSmi) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckSmi,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckSmi,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckSmi = {
            let mut v = rt::room!(HashKeyCheckSmi);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckString,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckString,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckString = {
            let mut v = rt::room!(HashKeyCheckString);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckStringOrOddball,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckStringOrOddball,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckStringOrOddball = {
            let mut v = rt::room!(HashKeyCheckStringOrOddball);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckStringOrStringWrapper,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckStringOrStringWrapper,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckStringOrStringWrapper = {
            let mut v = rt::room!(HashKeyCheckStringOrStringWrapper);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckSymbol,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckSymbol,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckSymbol = {
            let mut v = rt::room!(HashKeyCheckSymbol);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckTypedArrayBounds,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckTypedArrayBounds,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckTypedArrayBounds = {
            let mut v = rt::room!(HashKeyCheckTypedArrayBounds);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckTypedArrayValid,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckTypedArrayValid,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckTypedArrayValid = {
            let mut v = rt::room!(HashKeyCheckTypedArrayValid);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckUint32IsSmi,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckUint32IsSmi,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckUint32IsSmi = {
            let mut v = rt::room!(HashKeyCheckUint32IsSmi);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckValue,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckValue,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckValue = {
            let mut v = rt::room!(HashKeyCheckValue);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckValueEqualsInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckValueEqualsInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckValueEqualsInt32 = {
            let mut v = rt::room!(HashKeyCheckValueEqualsInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckValueEqualsString,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckValueEqualsString,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckValueEqualsString = {
            let mut v = rt::room!(HashKeyCheckValueEqualsString);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedFloat64ToInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedFloat64ToInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedFloat64ToInt32 = {
            let mut v = rt::room!(HashKeyCheckedFloat64ToInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedFloat64ToSmiSizedInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedFloat64ToSmiSizedInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedFloat64ToSmiSizedInt32 = {
            let mut v = rt::room!(HashKeyCheckedFloat64ToSmiSizedInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedFloat64ToUint32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedFloat64ToUint32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedFloat64ToUint32 = {
            let mut v = rt::room!(HashKeyCheckedFloat64ToUint32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedHoleyFloat64ToFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedHoleyFloat64ToFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedHoleyFloat64ToFloat64 = {
            let mut v = rt::room!(HashKeyCheckedHoleyFloat64ToFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedHoleyFloat64ToInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedHoleyFloat64ToInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedHoleyFloat64ToInt32 = {
            let mut v = rt::room!(HashKeyCheckedHoleyFloat64ToInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedHoleyFloat64ToSmiSizedInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedHoleyFloat64ToSmiSizedInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedHoleyFloat64ToSmiSizedInt32 = {
            let mut v = rt::room!(HashKeyCheckedHoleyFloat64ToSmiSizedInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedHoleyFloat64ToUint32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedHoleyFloat64ToUint32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedHoleyFloat64ToUint32 = {
            let mut v = rt::room!(HashKeyCheckedHoleyFloat64ToUint32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedInt32ToUint32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedInt32ToUint32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedInt32ToUint32 = {
            let mut v = rt::room!(HashKeyCheckedInt32ToUint32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedIntPtrToInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedIntPtrToInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedIntPtrToInt32 = {
            let mut v = rt::room!(HashKeyCheckedIntPtrToInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedIntPtrToUint32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedIntPtrToUint32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedIntPtrToUint32 = {
            let mut v = rt::room!(HashKeyCheckedIntPtrToUint32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedInternalizedString,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedInternalizedString,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedInternalizedString = {
            let mut v = rt::room!(HashKeyCheckedInternalizedString);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedNumberOrOddballToFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedNumberOrOddballToFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedNumberOrOddballToFloat64 = {
            let mut v = rt::room!(HashKeyCheckedNumberOrOddballToFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedNumberOrOddballToHoleyFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedNumberOrOddballToHoleyFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedNumberOrOddballToHoleyFloat64 = {
            let mut v = rt::room!(HashKeyCheckedNumberOrOddballToHoleyFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedNumberOrOddballToUint8Clamped,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedNumberOrOddballToUint8Clamped,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedNumberOrOddballToUint8Clamped = {
            let mut v = rt::room!(HashKeyCheckedNumberOrOddballToUint8Clamped);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedNumberToFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedNumberToFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedNumberToFloat64 = {
            let mut v = rt::room!(HashKeyCheckedNumberToFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedNumberToInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedNumberToInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedNumberToInt32 = {
            let mut v = rt::room!(HashKeyCheckedNumberToInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedObjectToIndex,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedObjectToIndex,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedObjectToIndex = {
            let mut v = rt::room!(HashKeyCheckedObjectToIndex);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedSmiDecrement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedSmiDecrement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedSmiDecrement = {
            let mut v = rt::room!(HashKeyCheckedSmiDecrement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedSmiIncrement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedSmiIncrement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedSmiIncrement = {
            let mut v = rt::room!(HashKeyCheckedSmiIncrement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedSmiSizedInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedSmiSizedInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedSmiSizedInt32 = {
            let mut v = rt::room!(HashKeyCheckedSmiSizedInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedSmiTagFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedSmiTagFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedSmiTagFloat64 = {
            let mut v = rt::room!(HashKeyCheckedSmiTagFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedSmiTagHoleyFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedSmiTagHoleyFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedSmiTagHoleyFloat64 = {
            let mut v = rt::room!(HashKeyCheckedSmiTagHoleyFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedSmiTagInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedSmiTagInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedSmiTagInt32 = {
            let mut v = rt::room!(HashKeyCheckedSmiTagInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedSmiTagIntPtr,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedSmiTagIntPtr,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedSmiTagIntPtr = {
            let mut v = rt::room!(HashKeyCheckedSmiTagIntPtr);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedSmiTagUint32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedSmiTagUint32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedSmiTagUint32 = {
            let mut v = rt::room!(HashKeyCheckedSmiTagUint32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedSmiUntag,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedSmiUntag,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedSmiUntag = {
            let mut v = rt::room!(HashKeyCheckedSmiUntag);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckedUint32ToInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckedUint32ToInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckedUint32ToInt32 = {
            let mut v = rt::room!(HashKeyCheckedUint32ToInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CheckpointedJump,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CheckpointedJump,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCheckpointedJump = {
            let mut v = rt::room!(HashKeyCheckpointedJump);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ConsStringMap,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ConsStringMap,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyConsStringMap = {
            let mut v = rt::room!(HashKeyConsStringMap);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ConstantGapMove,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ConstantGapMove,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyConstantGapMove = {
            let mut v = rt::room!(HashKeyConstantGapMove);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyConstantGapMove::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_construct(this: *mut Self, key: *const *mut Construct) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Construct,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Construct,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyConstruct = {
            let mut v = rt::room!(HashKeyConstruct);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ConstructForwardVarargs,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ConstructForwardVarargs,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyConstructForwardVarargs = {
            let mut v = rt::room!(HashKeyConstructForwardVarargs);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ConstructWithSpread,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ConstructWithSpread,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyConstructWithSpread = {
            let mut v = rt::room!(HashKeyConstructWithSpread);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ConvertHoleToUndefined,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ConvertHoleToUndefined,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyConvertHoleToUndefined = {
            let mut v = rt::room!(HashKeyConvertHoleToUndefined);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ConvertReceiver,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ConvertReceiver,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyConvertReceiver = {
            let mut v = rt::room!(HashKeyConvertReceiver);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CreateArrayLiteral,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CreateArrayLiteral,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCreateArrayLiteral = {
            let mut v = rt::room!(HashKeyCreateArrayLiteral);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CreateClosure,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CreateClosure,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCreateClosure = {
            let mut v = rt::room!(HashKeyCreateClosure);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CreateFastArrayElements,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CreateFastArrayElements,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCreateFastArrayElements = {
            let mut v = rt::room!(HashKeyCreateFastArrayElements);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CreateFunctionContext,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CreateFunctionContext,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCreateFunctionContext = {
            let mut v = rt::room!(HashKeyCreateFunctionContext);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CreateObjectLiteral,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CreateObjectLiteral,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCreateObjectLiteral = {
            let mut v = rt::room!(HashKeyCreateObjectLiteral);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CreateRegExpLiteral,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CreateRegExpLiteral,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCreateRegExpLiteral = {
            let mut v = rt::room!(HashKeyCreateRegExpLiteral);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CreateShallowArrayLiteral,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CreateShallowArrayLiteral,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCreateShallowArrayLiteral = {
            let mut v = rt::room!(HashKeyCreateShallowArrayLiteral);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut CreateShallowObjectLiteral,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut CreateShallowObjectLiteral,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyCreateShallowObjectLiteral = {
            let mut v = rt::room!(HashKeyCreateShallowObjectLiteral);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyCreateShallowObjectLiteral::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_dead(this: *mut Self, key: *const *mut Dead) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Dead,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Dead,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyDead = {
            let mut v = rt::room!(HashKeyDead);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyDead::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_dead_value(this: *mut Self, key: *const *mut DeadValue) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut DeadValue,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut DeadValue,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyDeadValue = {
            let mut v = rt::room!(HashKeyDeadValue);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut DebugBreak,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut DebugBreak,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyDebugBreak = {
            let mut v = rt::room!(HashKeyDebugBreak);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut DefineKeyedOwnGeneric,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut DefineKeyedOwnGeneric,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyDefineKeyedOwnGeneric = {
            let mut v = rt::room!(HashKeyDefineKeyedOwnGeneric);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut DefineNamedOwnGeneric,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut DefineNamedOwnGeneric,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyDefineNamedOwnGeneric = {
            let mut v = rt::room!(HashKeyDefineNamedOwnGeneric);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut DeleteProperty,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut DeleteProperty,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyDeleteProperty = {
            let mut v = rt::room!(HashKeyDeleteProperty);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyDeleteProperty::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_deopt(this: *mut Self, key: *const *mut Deopt) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Deopt,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Deopt,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyDeopt = {
            let mut v = rt::room!(HashKeyDeopt);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut EnsureWritableFastElements,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut EnsureWritableFastElements,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyEnsureWritableFastElements = {
            let mut v = rt::room!(HashKeyEnsureWritableFastElements);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ExtendPropertiesBackingStore,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ExtendPropertiesBackingStore,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyExtendPropertiesBackingStore = {
            let mut v = rt::room!(HashKeyExtendPropertiesBackingStore);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut FastCreateClosure,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut FastCreateClosure,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFastCreateClosure = {
            let mut v = rt::room!(HashKeyFastCreateClosure);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Abs,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64Abs,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64Abs = {
            let mut v = rt::room!(HashKeyFloat64Abs);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Add,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64Add,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64Add = {
            let mut v = rt::room!(HashKeyFloat64Add);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Compare,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64Compare,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64Compare = {
            let mut v = rt::room!(HashKeyFloat64Compare);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Constant,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64Constant,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64Constant = {
            let mut v = rt::room!(HashKeyFloat64Constant);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64CountLeadingZeros,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64CountLeadingZeros,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64CountLeadingZeros = {
            let mut v = rt::room!(HashKeyFloat64CountLeadingZeros);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Divide,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64Divide,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64Divide = {
            let mut v = rt::room!(HashKeyFloat64Divide);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Exponentiate,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64Exponentiate,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64Exponentiate = {
            let mut v = rt::room!(HashKeyFloat64Exponentiate);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Ieee754Binary,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64Ieee754Binary,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64Ieee754Binary = {
            let mut v = rt::room!(HashKeyFloat64Ieee754Binary);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Ieee754Unary,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64Ieee754Unary,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64Ieee754Unary = {
            let mut v = rt::room!(HashKeyFloat64Ieee754Unary);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Max,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64Max,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64Max = {
            let mut v = rt::room!(HashKeyFloat64Max);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Min,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64Min,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64Min = {
            let mut v = rt::room!(HashKeyFloat64Min);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Modulus,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64Modulus,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64Modulus = {
            let mut v = rt::room!(HashKeyFloat64Modulus);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Multiply,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64Multiply,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64Multiply = {
            let mut v = rt::room!(HashKeyFloat64Multiply);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Negate,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64Negate,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64Negate = {
            let mut v = rt::room!(HashKeyFloat64Negate);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Round,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64Round,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64Round = {
            let mut v = rt::room!(HashKeyFloat64Round);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64RoundToFloat32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64RoundToFloat32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64RoundToFloat32 = {
            let mut v = rt::room!(HashKeyFloat64RoundToFloat32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64SameValue,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64SameValue,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64SameValue = {
            let mut v = rt::room!(HashKeyFloat64SameValue);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64SpeculateSafeAdd,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64SpeculateSafeAdd,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64SpeculateSafeAdd = {
            let mut v = rt::room!(HashKeyFloat64SpeculateSafeAdd);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Sqrt,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64Sqrt,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64Sqrt = {
            let mut v = rt::room!(HashKeyFloat64Sqrt);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64Subtract,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64Subtract,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64Subtract = {
            let mut v = rt::room!(HashKeyFloat64Subtract);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64ToBoolean,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64ToBoolean,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64ToBoolean = {
            let mut v = rt::room!(HashKeyFloat64ToBoolean);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64ToSilencedFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64ToSilencedFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64ToSilencedFloat64 = {
            let mut v = rt::room!(HashKeyFloat64ToSilencedFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64ToString,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64ToString,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64ToString = {
            let mut v = rt::room!(HashKeyFloat64ToString);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64ToTagged,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64ToTagged,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64ToTagged = {
            let mut v = rt::room!(HashKeyFloat64ToTagged);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Float64ToUint8Clamped,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Float64ToUint8Clamped,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFloat64ToUint8Clamped = {
            let mut v = rt::room!(HashKeyFloat64ToUint8Clamped);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ForInNext,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ForInNext,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyForInNext = {
            let mut v = rt::room!(HashKeyForInNext);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ForInPrepare,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ForInPrepare,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyForInPrepare = {
            let mut v = rt::room!(HashKeyForInPrepare);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut FulfillPromise,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut FulfillPromise,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFulfillPromise = {
            let mut v = rt::room!(HashKeyFulfillPromise);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut FunctionEntryStackCheck,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut FunctionEntryStackCheck,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFunctionEntryStackCheck = {
            let mut v = rt::room!(HashKeyFunctionEntryStackCheck);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFunctionEntryStackCheck::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_gap_move(this: *mut Self, key: *const *mut GapMove) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GapMove,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GapMove,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGapMove = {
            let mut v = rt::room!(HashKeyGapMove);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GeneratorRestoreRegister,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GeneratorRestoreRegister,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGeneratorRestoreRegister = {
            let mut v = rt::room!(HashKeyGeneratorRestoreRegister);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GeneratorStore,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GeneratorStore,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGeneratorStore = {
            let mut v = rt::room!(HashKeyGeneratorStore);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericAdd,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericAdd,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericAdd = {
            let mut v = rt::room!(HashKeyGenericAdd);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericBitwiseAnd,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericBitwiseAnd,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericBitwiseAnd = {
            let mut v = rt::room!(HashKeyGenericBitwiseAnd);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericBitwiseNot,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericBitwiseNot,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericBitwiseNot = {
            let mut v = rt::room!(HashKeyGenericBitwiseNot);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericBitwiseOr,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericBitwiseOr,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericBitwiseOr = {
            let mut v = rt::room!(HashKeyGenericBitwiseOr);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericBitwiseXor,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericBitwiseXor,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericBitwiseXor = {
            let mut v = rt::room!(HashKeyGenericBitwiseXor);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericDecrement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericDecrement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericDecrement = {
            let mut v = rt::room!(HashKeyGenericDecrement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericDivide,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericDivide,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericDivide = {
            let mut v = rt::room!(HashKeyGenericDivide);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericEqual,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericEqual,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericEqual = {
            let mut v = rt::room!(HashKeyGenericEqual);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericExponentiate,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericExponentiate,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericExponentiate = {
            let mut v = rt::room!(HashKeyGenericExponentiate);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericGreaterThan,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericGreaterThan,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericGreaterThan = {
            let mut v = rt::room!(HashKeyGenericGreaterThan);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericGreaterThanOrEqual,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericGreaterThanOrEqual,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericGreaterThanOrEqual = {
            let mut v = rt::room!(HashKeyGenericGreaterThanOrEqual);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericIncrement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericIncrement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericIncrement = {
            let mut v = rt::room!(HashKeyGenericIncrement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericLessThan,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericLessThan,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericLessThan = {
            let mut v = rt::room!(HashKeyGenericLessThan);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericLessThanOrEqual,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericLessThanOrEqual,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericLessThanOrEqual = {
            let mut v = rt::room!(HashKeyGenericLessThanOrEqual);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericModulus,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericModulus,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericModulus = {
            let mut v = rt::room!(HashKeyGenericModulus);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericMultiply,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericMultiply,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericMultiply = {
            let mut v = rt::room!(HashKeyGenericMultiply);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericNegate,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericNegate,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericNegate = {
            let mut v = rt::room!(HashKeyGenericNegate);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericShiftLeft,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericShiftLeft,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericShiftLeft = {
            let mut v = rt::room!(HashKeyGenericShiftLeft);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericShiftRight,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericShiftRight,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericShiftRight = {
            let mut v = rt::room!(HashKeyGenericShiftRight);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericShiftRightLogical,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericShiftRightLogical,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericShiftRightLogical = {
            let mut v = rt::room!(HashKeyGenericShiftRightLogical);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericStrictEqual,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericStrictEqual,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericStrictEqual = {
            let mut v = rt::room!(HashKeyGenericStrictEqual);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GenericSubtract,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GenericSubtract,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGenericSubtract = {
            let mut v = rt::room!(HashKeyGenericSubtract);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GetContinuationPreservedEmbedderData,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GetContinuationPreservedEmbedderData,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGetContinuationPreservedEmbedderData = {
            let mut v = rt::room!(HashKeyGetContinuationPreservedEmbedderData);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GetIterator,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GetIterator,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGetIterator = {
            let mut v = rt::room!(HashKeyGetIterator);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GetKeyedGeneric,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GetKeyedGeneric,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGetKeyedGeneric = {
            let mut v = rt::room!(HashKeyGetKeyedGeneric);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GetSecondReturnedValue,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GetSecondReturnedValue,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGetSecondReturnedValue = {
            let mut v = rt::room!(HashKeyGetSecondReturnedValue);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut GetTemplateObject,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut GetTemplateObject,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyGetTemplateObject = {
            let mut v = rt::room!(HashKeyGetTemplateObject);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut HandleNoHeapWritesInterrupt,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut HandleNoHeapWritesInterrupt,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyHandleNoHeapWritesInterrupt = {
            let mut v = rt::room!(HashKeyHandleNoHeapWritesInterrupt);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut HasInPrototypeChain,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut HasInPrototypeChain,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyHasInPrototypeChain = {
            let mut v = rt::room!(HashKeyHasInPrototypeChain);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut HeapConstant,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut HeapConstant,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyHeapConstant = {
            let mut v = rt::room!(HashKeyHeapConstant);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut HoleyFloat64Constant,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut HoleyFloat64Constant,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyHoleyFloat64Constant = {
            let mut v = rt::room!(HashKeyHoleyFloat64Constant);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut HoleyFloat64IsUndefinedOrHole,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut HoleyFloat64IsUndefinedOrHole,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyHoleyFloat64IsUndefinedOrHole = {
            let mut v = rt::room!(HashKeyHoleyFloat64IsUndefinedOrHole);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut HoleyFloat64ToTagged,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut HoleyFloat64ToTagged,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyHoleyFloat64ToTagged = {
            let mut v = rt::room!(HashKeyHoleyFloat64ToTagged);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyHoleyFloat64ToTagged::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_identity(this: *mut Self, key: *const *mut Identity) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Identity,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Identity,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyIdentity = {
            let mut v = rt::room!(HashKeyIdentity);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut InitialValue,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut InitialValue,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInitialValue = {
            let mut v = rt::room!(HashKeyInitialValue);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32AbsWithOverflow,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32AbsWithOverflow,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32AbsWithOverflow = {
            let mut v = rt::room!(HashKeyInt32AbsWithOverflow);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInt32AbsWithOverflow::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_add(this: *mut Self, key: *const *mut Int32Add) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32Add,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32Add,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32Add = {
            let mut v = rt::room!(HashKeyInt32Add);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32AddWithOverflow,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32AddWithOverflow,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32AddWithOverflow = {
            let mut v = rt::room!(HashKeyInt32AddWithOverflow);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32BitwiseAnd,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32BitwiseAnd,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32BitwiseAnd = {
            let mut v = rt::room!(HashKeyInt32BitwiseAnd);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32BitwiseNot,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32BitwiseNot,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32BitwiseNot = {
            let mut v = rt::room!(HashKeyInt32BitwiseNot);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32BitwiseOr,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32BitwiseOr,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32BitwiseOr = {
            let mut v = rt::room!(HashKeyInt32BitwiseOr);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32BitwiseXor,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32BitwiseXor,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32BitwiseXor = {
            let mut v = rt::room!(HashKeyInt32BitwiseXor);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32Compare,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32Compare,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32Compare = {
            let mut v = rt::room!(HashKeyInt32Compare);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32Constant,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32Constant,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32Constant = {
            let mut v = rt::room!(HashKeyInt32Constant);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32CountLeadingZeros,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32CountLeadingZeros,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32CountLeadingZeros = {
            let mut v = rt::room!(HashKeyInt32CountLeadingZeros);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32Decrement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32Decrement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32Decrement = {
            let mut v = rt::room!(HashKeyInt32Decrement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32DecrementWithOverflow,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32DecrementWithOverflow,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32DecrementWithOverflow = {
            let mut v = rt::room!(HashKeyInt32DecrementWithOverflow);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32Divide,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32Divide,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32Divide = {
            let mut v = rt::room!(HashKeyInt32Divide);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32DivideWithOverflow,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32DivideWithOverflow,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32DivideWithOverflow = {
            let mut v = rt::room!(HashKeyInt32DivideWithOverflow);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32Increment,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32Increment,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32Increment = {
            let mut v = rt::room!(HashKeyInt32Increment);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32IncrementWithOverflow,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32IncrementWithOverflow,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32IncrementWithOverflow = {
            let mut v = rt::room!(HashKeyInt32IncrementWithOverflow);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32ModulusWithOverflow,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32ModulusWithOverflow,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32ModulusWithOverflow = {
            let mut v = rt::room!(HashKeyInt32ModulusWithOverflow);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32Multiply,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32Multiply,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32Multiply = {
            let mut v = rt::room!(HashKeyInt32Multiply);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32MultiplyOverflownBits,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32MultiplyOverflownBits,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32MultiplyOverflownBits = {
            let mut v = rt::room!(HashKeyInt32MultiplyOverflownBits);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32MultiplyWithOverflow,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32MultiplyWithOverflow,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32MultiplyWithOverflow = {
            let mut v = rt::room!(HashKeyInt32MultiplyWithOverflow);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32NegateWithOverflow,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32NegateWithOverflow,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32NegateWithOverflow = {
            let mut v = rt::room!(HashKeyInt32NegateWithOverflow);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32ShiftLeft,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32ShiftLeft,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32ShiftLeft = {
            let mut v = rt::room!(HashKeyInt32ShiftLeft);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32ShiftRight,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32ShiftRight,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32ShiftRight = {
            let mut v = rt::room!(HashKeyInt32ShiftRight);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32ShiftRightLogical,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32ShiftRightLogical,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32ShiftRightLogical = {
            let mut v = rt::room!(HashKeyInt32ShiftRightLogical);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32Subtract,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32Subtract,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32Subtract = {
            let mut v = rt::room!(HashKeyInt32Subtract);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32SubtractWithOverflow,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32SubtractWithOverflow,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32SubtractWithOverflow = {
            let mut v = rt::room!(HashKeyInt32SubtractWithOverflow);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32ToBoolean,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32ToBoolean,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32ToBoolean = {
            let mut v = rt::room!(HashKeyInt32ToBoolean);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32ToNumber,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32ToNumber,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32ToNumber = {
            let mut v = rt::room!(HashKeyInt32ToNumber);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32ToString,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32ToString,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32ToString = {
            let mut v = rt::room!(HashKeyInt32ToString);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Int32ToUint8Clamped,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Int32ToUint8Clamped,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyInt32ToUint8Clamped = {
            let mut v = rt::room!(HashKeyInt32ToUint8Clamped);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut IntPtrConstant,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut IntPtrConstant,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyIntPtrConstant = {
            let mut v = rt::room!(HashKeyIntPtrConstant);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut IntPtrToBoolean,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut IntPtrToBoolean,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyIntPtrToBoolean = {
            let mut v = rt::room!(HashKeyIntPtrToBoolean);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut IntPtrToNumber,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut IntPtrToNumber,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyIntPtrToNumber = {
            let mut v = rt::room!(HashKeyIntPtrToNumber);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyIntPtrToNumber::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_jump(this: *mut Self, key: *const *mut Jump) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Jump,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Jump,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyJump = {
            let mut v = rt::room!(HashKeyJump);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyJump::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_jump_loop(this: *mut Self, key: *const *mut JumpLoop) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut JumpLoop,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut JumpLoop,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyJumpLoop = {
            let mut v = rt::room!(HashKeyJumpLoop);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadContextSlot,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadContextSlot,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadContextSlot = {
            let mut v = rt::room!(HashKeyLoadContextSlot);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadContextSlotNoCells,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadContextSlotNoCells,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadContextSlotNoCells = {
            let mut v = rt::room!(HashKeyLoadContextSlotNoCells);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadDataViewByteLength,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadDataViewByteLength,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadDataViewByteLength = {
            let mut v = rt::room!(HashKeyLoadDataViewByteLength);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadDataViewDataPointer,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadDataViewDataPointer,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadDataViewDataPointer = {
            let mut v = rt::room!(HashKeyLoadDataViewDataPointer);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadDictionaryField,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadDictionaryField,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadDictionaryField = {
            let mut v = rt::room!(HashKeyLoadDictionaryField);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadDoubleConstantTypedArrayElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadDoubleConstantTypedArrayElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadDoubleConstantTypedArrayElement = {
            let mut v = rt::room!(HashKeyLoadDoubleConstantTypedArrayElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadDoubleDataViewElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadDoubleDataViewElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadDoubleDataViewElement = {
            let mut v = rt::room!(HashKeyLoadDoubleDataViewElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadDoubleTypedArrayElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadDoubleTypedArrayElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadDoubleTypedArrayElement = {
            let mut v = rt::room!(HashKeyLoadDoubleTypedArrayElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadEnumCacheLength,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadEnumCacheLength,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadEnumCacheLength = {
            let mut v = rt::room!(HashKeyLoadEnumCacheLength);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadFixedArrayElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadFixedArrayElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadFixedArrayElement = {
            let mut v = rt::room!(HashKeyLoadFixedArrayElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadFixedDoubleArrayElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadFixedDoubleArrayElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadFixedDoubleArrayElement = {
            let mut v = rt::room!(HashKeyLoadFixedDoubleArrayElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadFloat64 = {
            let mut v = rt::room!(HashKeyLoadFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadGlobal,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadGlobal,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadGlobal = {
            let mut v = rt::room!(HashKeyLoadGlobal);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadHoleyFixedDoubleArrayElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadHoleyFixedDoubleArrayElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadHoleyFixedDoubleArrayElement = {
            let mut v = rt::room!(HashKeyLoadHoleyFixedDoubleArrayElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyLoadHoleyFixedDoubleArrayElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_int32(this: *mut Self, key: *const *mut LoadInt32) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadInt32 = {
            let mut v = rt::room!(HashKeyLoadInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadInt32DataViewElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadInt32DataViewElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadInt32DataViewElement = {
            let mut v = rt::room!(HashKeyLoadInt32DataViewElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadNamedFromSuperGeneric,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadNamedFromSuperGeneric,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadNamedFromSuperGeneric = {
            let mut v = rt::room!(HashKeyLoadNamedFromSuperGeneric);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadNamedGeneric,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadNamedGeneric,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadNamedGeneric = {
            let mut v = rt::room!(HashKeyLoadNamedGeneric);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadSignedIntConstantTypedArrayElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadSignedIntConstantTypedArrayElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadSignedIntConstantTypedArrayElement = {
            let mut v = rt::room!(HashKeyLoadSignedIntConstantTypedArrayElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadSignedIntTypedArrayElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadSignedIntTypedArrayElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadSignedIntTypedArrayElement = {
            let mut v = rt::room!(HashKeyLoadSignedIntTypedArrayElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadTaggedField,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadTaggedField,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadTaggedField_2 = {
            let mut v = rt::room!(HashKeyLoadTaggedField_2);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadTaggedFieldByFieldIndex,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadTaggedFieldByFieldIndex,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadTaggedFieldByFieldIndex = {
            let mut v = rt::room!(HashKeyLoadTaggedFieldByFieldIndex);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadTypedArrayLength,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadTypedArrayLength,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadTypedArrayLength = {
            let mut v = rt::room!(HashKeyLoadTypedArrayLength);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadUint32DataViewElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadUint32DataViewElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadUint32DataViewElement = {
            let mut v = rt::room!(HashKeyLoadUint32DataViewElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadUnsignedIntConstantTypedArrayElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadUnsignedIntConstantTypedArrayElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadUnsignedIntConstantTypedArrayElement = {
            let mut v = rt::room!(HashKeyLoadUnsignedIntConstantTypedArrayElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LoadUnsignedIntTypedArrayElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LoadUnsignedIntTypedArrayElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLoadUnsignedIntTypedArrayElement = {
            let mut v = rt::room!(HashKeyLoadUnsignedIntTypedArrayElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut LogicalNot,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut LogicalNot,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyLogicalNot = {
            let mut v = rt::room!(HashKeyLogicalNot);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut MajorGCForCompilerTesting,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut MajorGCForCompilerTesting,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyMajorGCForCompilerTesting = {
            let mut v = rt::room!(HashKeyMajorGCForCompilerTesting);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut MapPrototypeGet,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut MapPrototypeGet,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyMapPrototypeGet = {
            let mut v = rt::room!(HashKeyMapPrototypeGet);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut MapPrototypeGetInt32Key,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut MapPrototypeGetInt32Key,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyMapPrototypeGetInt32Key = {
            let mut v = rt::room!(HashKeyMapPrototypeGetInt32Key);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut MaybeGrowFastElements,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut MaybeGrowFastElements,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyMaybeGrowFastElements = {
            let mut v = rt::room!(HashKeyMaybeGrowFastElements);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut MigrateMapIfNeeded,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut MigrateMapIfNeeded,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyMigrateMapIfNeeded = {
            let mut v = rt::room!(HashKeyMigrateMapIfNeeded);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut NewConsString,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut NewConsString,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyNewConsString = {
            let mut v = rt::room!(HashKeyNewConsString);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut NumberToString,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut NumberToString,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyNumberToString = {
            let mut v = rt::room!(HashKeyNumberToString);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ObjectIsArray,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ObjectIsArray,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyObjectIsArray = {
            let mut v = rt::room!(HashKeyObjectIsArray);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ProcessWasmArgument,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ProcessWasmArgument,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyProcessWasmArgument = {
            let mut v = rt::room!(HashKeyProcessWasmArgument);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ReduceInterruptBudgetForLoop,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ReduceInterruptBudgetForLoop,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyReduceInterruptBudgetForLoop = {
            let mut v = rt::room!(HashKeyReduceInterruptBudgetForLoop);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ReduceInterruptBudgetForReturn,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ReduceInterruptBudgetForReturn,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyReduceInterruptBudgetForReturn = {
            let mut v = rt::room!(HashKeyReduceInterruptBudgetForReturn);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut RegisterInput,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut RegisterInput,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyRegisterInput = {
            let mut v = rt::room!(HashKeyRegisterInput);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut RestLength,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut RestLength,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyRestLength = {
            let mut v = rt::room!(HashKeyRestLength);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyRestLength::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_retain(this: *mut Self, key: *const *mut Retain) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Retain,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Retain,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyRetain = {
            let mut v = rt::room!(HashKeyRetain);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyRetain::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_return(this: *mut Self, key: *const *mut Return) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Return,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Return,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyReturn = {
            let mut v = rt::room!(HashKeyReturn);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ReturnedValue,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ReturnedValue,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyReturnedValue = {
            let mut v = rt::room!(HashKeyReturnedValue);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut RootConstant,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut RootConstant,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyRootConstant = {
            let mut v = rt::room!(HashKeyRootConstant);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut SetContinuationPreservedEmbedderData,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut SetContinuationPreservedEmbedderData,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeySetContinuationPreservedEmbedderData = {
            let mut v = rt::room!(HashKeySetContinuationPreservedEmbedderData);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut SetKeyedGeneric,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut SetKeyedGeneric,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeySetKeyedGeneric = {
            let mut v = rt::room!(HashKeySetKeyedGeneric);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut SetNamedGeneric,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut SetNamedGeneric,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeySetNamedGeneric = {
            let mut v = rt::room!(HashKeySetNamedGeneric);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut SetPendingMessage,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut SetPendingMessage,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeySetPendingMessage = {
            let mut v = rt::room!(HashKeySetPendingMessage);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut SetPrototypeHas,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut SetPrototypeHas,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeySetPrototypeHas = {
            let mut v = rt::room!(HashKeySetPrototypeHas);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut SmiConstant,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut SmiConstant,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeySmiConstant = {
            let mut v = rt::room!(HashKeySmiConstant);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut SmiToString,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut SmiToString,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeySmiToString = {
            let mut v = rt::room!(HashKeySmiToString);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreContextSlotWithWriteBarrier,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreContextSlotWithWriteBarrier,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreContextSlotWithWriteBarrier = {
            let mut v = rt::room!(HashKeyStoreContextSlotWithWriteBarrier);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreDoubleConstantTypedArrayElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreDoubleConstantTypedArrayElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreDoubleConstantTypedArrayElement = {
            let mut v = rt::room!(HashKeyStoreDoubleConstantTypedArrayElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreDoubleDataViewElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreDoubleDataViewElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreDoubleDataViewElement = {
            let mut v = rt::room!(HashKeyStoreDoubleDataViewElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreDoubleTypedArrayElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreDoubleTypedArrayElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreDoubleTypedArrayElement = {
            let mut v = rt::room!(HashKeyStoreDoubleTypedArrayElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreFixedArrayElementNoWriteBarrier,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreFixedArrayElementNoWriteBarrier,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreFixedArrayElementNoWriteBarrier = {
            let mut v = rt::room!(HashKeyStoreFixedArrayElementNoWriteBarrier);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreFixedArrayElementWithWriteBarrier,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreFixedArrayElementWithWriteBarrier,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreFixedArrayElementWithWriteBarrier = {
            let mut v = rt::room!(HashKeyStoreFixedArrayElementWithWriteBarrier);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreFixedDoubleArrayElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreFixedDoubleArrayElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreFixedDoubleArrayElement = {
            let mut v = rt::room!(HashKeyStoreFixedDoubleArrayElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreFixedDoubleArrayHole,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreFixedDoubleArrayHole,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreFixedDoubleArrayHole = {
            let mut v = rt::room!(HashKeyStoreFixedDoubleArrayHole);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreFixedHoleyDoubleArrayElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreFixedHoleyDoubleArrayElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreFixedHoleyDoubleArrayElement = {
            let mut v = rt::room!(HashKeyStoreFixedHoleyDoubleArrayElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreFloat64 = {
            let mut v = rt::room!(HashKeyStoreFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreFloat64ContextCell,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreFloat64ContextCell,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreFloat64ContextCell = {
            let mut v = rt::room!(HashKeyStoreFloat64ContextCell);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreGlobal,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreGlobal,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreGlobal = {
            let mut v = rt::room!(HashKeyStoreGlobal);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreInArrayLiteralGeneric,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreInArrayLiteralGeneric,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreInArrayLiteralGeneric = {
            let mut v = rt::room!(HashKeyStoreInArrayLiteralGeneric);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreInt32 = {
            let mut v = rt::room!(HashKeyStoreInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreInt32ContextCell,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreInt32ContextCell,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreInt32ContextCell = {
            let mut v = rt::room!(HashKeyStoreInt32ContextCell);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreInt32DataViewElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreInt32DataViewElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreInt32DataViewElement = {
            let mut v = rt::room!(HashKeyStoreInt32DataViewElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreIntConstantTypedArrayElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreIntConstantTypedArrayElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreIntConstantTypedArrayElement = {
            let mut v = rt::room!(HashKeyStoreIntConstantTypedArrayElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreIntTypedArrayElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreIntTypedArrayElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreIntTypedArrayElement = {
            let mut v = rt::room!(HashKeyStoreIntTypedArrayElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreIntTypedArrayElement::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_map(this: *mut Self, key: *const *mut StoreMap) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreMap,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreMap,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreMap = {
            let mut v = rt::room!(HashKeyStoreMap);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreSmiContextCell,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreSmiContextCell,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreSmiContextCell = {
            let mut v = rt::room!(HashKeyStoreSmiContextCell);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreTaggedFieldNoWriteBarrier,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreTaggedFieldNoWriteBarrier,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreTaggedFieldNoWriteBarrier = {
            let mut v = rt::room!(HashKeyStoreTaggedFieldNoWriteBarrier);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreTaggedFieldWithWriteBarrier,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreTaggedFieldWithWriteBarrier,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreTaggedFieldWithWriteBarrier = {
            let mut v = rt::room!(HashKeyStoreTaggedFieldWithWriteBarrier);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StoreTrustedPointerFieldWithWriteBarrier,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StoreTrustedPointerFieldWithWriteBarrier,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStoreTrustedPointerFieldWithWriteBarrier = {
            let mut v = rt::room!(HashKeyStoreTrustedPointerFieldWithWriteBarrier);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStoreTrustedPointerFieldWithWriteBarrier::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_at(this: *mut Self, key: *const *mut StringAt) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StringAt,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StringAt,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStringAt = {
            let mut v = rt::room!(HashKeyStringAt);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StringConcat,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StringConcat,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStringConcat = {
            let mut v = rt::room!(HashKeyStringConcat);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StringEqual,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StringEqual,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStringEqual = {
            let mut v = rt::room!(HashKeyStringEqual);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StringIndexOf,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StringIndexOf,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStringIndexOf = {
            let mut v = rt::room!(HashKeyStringIndexOf);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StringLength,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StringLength,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStringLength = {
            let mut v = rt::room!(HashKeyStringLength);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StringLocaleCompareIntl,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StringLocaleCompareIntl,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStringLocaleCompareIntl = {
            let mut v = rt::room!(HashKeyStringLocaleCompareIntl);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StringSlice,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StringSlice,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStringSlice = {
            let mut v = rt::room!(HashKeyStringSlice);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut StringSubstring,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut StringSubstring,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStringSubstring = {
            let mut v = rt::room!(HashKeyStringSubstring);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStringSubstring::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_switch(this: *mut Self, key: *const *mut Switch) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Switch,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Switch,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeySwitch = {
            let mut v = rt::room!(HashKeySwitch);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TaggedCountLeadingZeros,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TaggedCountLeadingZeros,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTaggedCountLeadingZeros = {
            let mut v = rt::room!(HashKeyTaggedCountLeadingZeros);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TaggedEqual,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TaggedEqual,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTaggedEqual = {
            let mut v = rt::room!(HashKeyTaggedEqual);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TaggedIndexConstant,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TaggedIndexConstant,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTaggedIndexConstant = {
            let mut v = rt::room!(HashKeyTaggedIndexConstant);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TaggedNotEqual,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TaggedNotEqual,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTaggedNotEqual = {
            let mut v = rt::room!(HashKeyTaggedNotEqual);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TestInstanceOf,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TestInstanceOf,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTestInstanceOf = {
            let mut v = rt::room!(HashKeyTestInstanceOf);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TestTypeOf,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TestTypeOf,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTestTypeOf = {
            let mut v = rt::room!(HashKeyTestTypeOf);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TestUndetectable,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TestUndetectable,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTestUndetectable = {
            let mut v = rt::room!(HashKeyTestUndetectable);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTestUndetectable::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_throw(this: *mut Self, key: *const *mut Throw) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Throw,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Throw,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyThrow = {
            let mut v = rt::room!(HashKeyThrow);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ThrowIfNotCallable,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ThrowIfNotCallable,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyThrowIfNotCallable = {
            let mut v = rt::room!(HashKeyThrowIfNotCallable);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ThrowIfNotSuperConstructor,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ThrowIfNotSuperConstructor,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyThrowIfNotSuperConstructor = {
            let mut v = rt::room!(HashKeyThrowIfNotSuperConstructor);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ThrowReferenceErrorIfTdzHole,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ThrowReferenceErrorIfTdzHole,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyThrowReferenceErrorIfTdzHole = {
            let mut v = rt::room!(HashKeyThrowReferenceErrorIfTdzHole);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ThrowSuperAlreadyCalledIfNotTdzHole,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ThrowSuperAlreadyCalledIfNotTdzHole,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyThrowSuperAlreadyCalledIfNotTdzHole = {
            let mut v = rt::room!(HashKeyThrowSuperAlreadyCalledIfNotTdzHole);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ThrowSuperNotCalledIfTdzHole,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ThrowSuperNotCalledIfTdzHole,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyThrowSuperNotCalledIfTdzHole = {
            let mut v = rt::room!(HashKeyThrowSuperNotCalledIfTdzHole);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyThrowSuperNotCalledIfTdzHole::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_to_boolean(this: *mut Self, key: *const *mut ToBoolean) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ToBoolean,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ToBoolean,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyToBoolean = {
            let mut v = rt::room!(HashKeyToBoolean);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ToBooleanLogicalNot,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ToBooleanLogicalNot,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyToBooleanLogicalNot = {
            let mut v = rt::room!(HashKeyToBooleanLogicalNot);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyToBooleanLogicalNot::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_to_name(this: *mut Self, key: *const *mut ToName) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ToName,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ToName,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyToName = {
            let mut v = rt::room!(HashKeyToName);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ToNumberOrNumeric,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ToNumberOrNumeric,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyToNumberOrNumeric = {
            let mut v = rt::room!(HashKeyToNumberOrNumeric);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyToNumberOrNumeric::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_to_object(this: *mut Self, key: *const *mut ToObject) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ToObject,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ToObject,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyToObject = {
            let mut v = rt::room!(HashKeyToObject);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyToObject::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_to_string(this: *mut Self, key: *const *mut ToString) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut ToString,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut ToString,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyToString = {
            let mut v = rt::room!(HashKeyToString);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TransitionAndStoreArrayElement,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TransitionAndStoreArrayElement,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTransitionAndStoreArrayElement = {
            let mut v = rt::room!(HashKeyTransitionAndStoreArrayElement);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TransitionElementsKind,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TransitionElementsKind,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTransitionElementsKind = {
            let mut v = rt::room!(HashKeyTransitionElementsKind);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TransitionElementsKindOrCheckMap,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TransitionElementsKindOrCheckMap,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTransitionElementsKindOrCheckMap = {
            let mut v = rt::room!(HashKeyTransitionElementsKindOrCheckMap);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyTransitionElementsKindOrCheckMap::get_hash),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_trap(this: *mut Self, key: *const *mut Trap) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Trap,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Trap,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTrap = {
            let mut v = rt::room!(HashKeyTrap);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TruncateCheckedNumberAsSafeIntToInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TruncateCheckedNumberAsSafeIntToInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTruncateCheckedNumberAsSafeIntToInt32 = {
            let mut v = rt::room!(HashKeyTruncateCheckedNumberAsSafeIntToInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TruncateCheckedNumberOrOddballToInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TruncateCheckedNumberOrOddballToInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTruncateCheckedNumberOrOddballToInt32 = {
            let mut v = rt::room!(HashKeyTruncateCheckedNumberOrOddballToInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TruncateFloat64AsSafeIntToInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TruncateFloat64AsSafeIntToInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTruncateFloat64AsSafeIntToInt32 = {
            let mut v = rt::room!(HashKeyTruncateFloat64AsSafeIntToInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TruncateFloat64ToInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TruncateFloat64ToInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTruncateFloat64ToInt32 = {
            let mut v = rt::room!(HashKeyTruncateFloat64ToInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TruncateHoleyFloat64AsSafeIntToInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TruncateHoleyFloat64AsSafeIntToInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTruncateHoleyFloat64AsSafeIntToInt32 = {
            let mut v = rt::room!(HashKeyTruncateHoleyFloat64AsSafeIntToInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TruncateHoleyFloat64ToInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TruncateHoleyFloat64ToInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTruncateHoleyFloat64ToInt32 = {
            let mut v = rt::room!(HashKeyTruncateHoleyFloat64ToInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TruncateUint32ToInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TruncateUint32ToInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTruncateUint32ToInt32 = {
            let mut v = rt::room!(HashKeyTruncateUint32ToInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TruncateUnsafeNumberAsSafeIntToInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TruncateUnsafeNumberAsSafeIntToInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTruncateUnsafeNumberAsSafeIntToInt32 = {
            let mut v = rt::room!(HashKeyTruncateUnsafeNumberAsSafeIntToInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TruncateUnsafeNumberOrOddballToInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TruncateUnsafeNumberOrOddballToInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTruncateUnsafeNumberOrOddballToInt32 = {
            let mut v = rt::room!(HashKeyTruncateUnsafeNumberOrOddballToInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TrustedConstant,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TrustedConstant,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTrustedConstant = {
            let mut v = rt::room!(HashKeyTrustedConstant);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut TurbofanStaticAssert,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut TurbofanStaticAssert,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyTurbofanStaticAssert = {
            let mut v = rt::room!(HashKeyTurbofanStaticAssert);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Uint32Constant,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Uint32Constant,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyUint32Constant = {
            let mut v = rt::room!(HashKeyUint32Constant);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Uint32ToNumber,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Uint32ToNumber,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyUint32ToNumber = {
            let mut v = rt::room!(HashKeyUint32ToNumber);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut Uint32ToUint8Clamped,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut Uint32ToUint8Clamped,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyUint32ToUint8Clamped = {
            let mut v = rt::room!(HashKeyUint32ToUint8Clamped);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeFloat64ToHoleyFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut UnsafeFloat64ToHoleyFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyUnsafeFloat64ToHoleyFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeFloat64ToHoleyFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeFloat64ToInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut UnsafeFloat64ToInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyUnsafeFloat64ToInt32 = {
            let mut v = rt::room!(HashKeyUnsafeFloat64ToInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeHoleyFloat64ToFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut UnsafeHoleyFloat64ToFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyUnsafeHoleyFloat64ToFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeHoleyFloat64ToFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeHoleyFloat64ToInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut UnsafeHoleyFloat64ToInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyUnsafeHoleyFloat64ToInt32 = {
            let mut v = rt::room!(HashKeyUnsafeHoleyFloat64ToInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeInt32ToUint32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut UnsafeInt32ToUint32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyUnsafeInt32ToUint32 = {
            let mut v = rt::room!(HashKeyUnsafeInt32ToUint32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeNumberOrOddballToFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut UnsafeNumberOrOddballToFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyUnsafeNumberOrOddballToFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeNumberOrOddballToFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeNumberOrOddballToHoleyFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut UnsafeNumberOrOddballToHoleyFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyUnsafeNumberOrOddballToHoleyFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeNumberOrOddballToHoleyFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeNumberToFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut UnsafeNumberToFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyUnsafeNumberToFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeNumberToFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeSmiTagFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut UnsafeSmiTagFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyUnsafeSmiTagFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeSmiTagFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeSmiTagHoleyFloat64,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut UnsafeSmiTagHoleyFloat64,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyUnsafeSmiTagHoleyFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeSmiTagHoleyFloat64);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeSmiTagInt32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut UnsafeSmiTagInt32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyUnsafeSmiTagInt32 = {
            let mut v = rt::room!(HashKeyUnsafeSmiTagInt32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeSmiTagIntPtr,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut UnsafeSmiTagIntPtr,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyUnsafeSmiTagIntPtr = {
            let mut v = rt::room!(HashKeyUnsafeSmiTagIntPtr);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeSmiTagUint32,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut UnsafeSmiTagUint32,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyUnsafeSmiTagUint32 = {
            let mut v = rt::room!(HashKeyUnsafeSmiTagUint32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnsafeSmiUntag,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut UnsafeSmiUntag,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyUnsafeSmiUntag = {
            let mut v = rt::room!(HashKeyUnsafeSmiUntag);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UnwrapStringWrapper,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut UnwrapStringWrapper,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyUnwrapStringWrapper = {
            let mut v = rt::room!(HashKeyUnwrapStringWrapper);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut UpdateJSArrayLength,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut UpdateJSArrayLength,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyUpdateJSArrayLength = {
            let mut v = rt::room!(HashKeyUpdateJSArrayLength);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut VirtualObject,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut VirtualObject,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyVirtualObject = {
            let mut v = rt::room!(HashKeyVirtualObject);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> PairNodeBase {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut WeakMapPrototypeGet,
                map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
                *mut WeakMapPrototypeGet,
                FlatHashMapPolicyBase,
            >(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                    this,
                ),
            ) {
                return PairNodeBase::with_u1(
                    Self::single_slot::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>(
                        this,
                    ),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyWeakMapPrototypeGet = {
            let mut v = rt::room!(HashKeyWeakMapPrototypeGet);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyWeakMapPrototypeGet::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
            FlatHashMapPolicyBase,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetKey {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<ObjectField, Key> {
        buf as *mut map_slot_type<ObjectField, Key>
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_object_field(
        this: *mut Self,
        key: *const ObjectField,
    ) -> pair<*mut map_slot_type<ObjectField, Key>, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<ObjectField, map_slot_type<ObjectField, Key>, ObjectField, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<map_slot_type<ObjectField, Key>>(this),
            ) {
                return pair::with_u1(Self::single_slot::<map_slot_type<ObjectField, Key>>(this), false);
            }
        }
        let mut hash_key: HashKeyObjectField = {
            let mut v = rt::room!(HashKeyObjectField);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyObjectField::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<ObjectField, Key>, ()>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetValueNodeSnapshotTableKey {
    #[inline(always)]
    pub unsafe fn to_slot(
        buf: *mut rt::c_void,
    ) -> *mut map_slot_type<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>> {
        buf as *mut map_slot_type<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>
    }

    #[inline]
    pub unsafe fn unchecked_deref_const_iterator(
        it: raw_hash_set_const_iterator<RawHashSetIteratorPhiFlatHashMapPolicyValueNode>,
    ) -> *const pair<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>> {
        it.unchecked_deref()
    }

    #[inline]
    pub unsafe fn unchecked_equals_const_iterator(
        a: raw_hash_set_const_iterator<RawHashSetIteratorPhiFlatHashMapPolicyValueNode>,
        b: raw_hash_set_const_iterator<RawHashSetIteratorPhiFlatHashMapPolicyValueNode>,
    ) -> bool {
        a.unchecked_equals(b)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>,
            FlatHashMapPolicyBase,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetPhiFlatHashMapPolicy {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*mut Phi, *mut Phi> {
        buf as *mut map_slot_type<*mut Phi, *mut Phi>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<*mut Phi, *mut Phi>, FlatHashMapPolicyBase>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetIsize {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*mut ValueNode, isize> {
        buf as *mut map_slot_type<*mut ValueNode, isize>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<*mut ValueNode, isize>,
            FlatHashMapPolicyBase,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl RawHashSetBasicBlockValueNode {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*mut ValueNode, *mut BasicBlock> {
        buf as *mut map_slot_type<*mut ValueNode, *mut BasicBlock>
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<*mut ValueNode, *mut BasicBlock>,
            FlatHashMapPolicyBase,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<*mut HeapObjectHeader>> {
    #[inline]
    pub unsafe fn move_common(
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
            common_policy_traits::<FlatHashSetPolicy<*mut HeapObjectHeader>>::transfer_2::<allocator<i8>>(
                rhs_alloc,
                Self::to_slot::<*mut HeapObjectHeader>(CommonFields::soo_data_mut(lhs)),
                Self::to_slot::<*mut HeapObjectHeader>(CommonFields::soo_data_mut(rhs)),
            );
        }
    }

    #[inline]
    pub unsafe fn assign_impl(this: *mut Self, that: *mut Self) -> *mut Self {
        // We don't bother checking for this/that aliasing. We just need to avoid
        // breaking the invariants in that case.
        Self::destructor_impl_2(this);
        Self::move_common(
            Self::is_full_soo::<*mut HeapObjectHeader>(that),
            Self::char_alloc_ref_mut(that),
            Self::common_mut(this),
            Self::common_mut(that),
        );
        copy_alloc(Self::char_alloc_ref_mut(this), Self::char_alloc_ref_mut(that), rt::zeroed!(false_type));
        *Self::common_mut(that) = CommonFields::create_default_soo_enabled();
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
                CommonFields::set_full_soo(Self::common_mut(this));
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
            _ = *Self::hash_ref_mut::<HashEqHash<*mut HeapObjectHeader>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*mut HeapObjectHeader>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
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

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<*mut HeapObjectHeader>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<WasmCodePointer, u32>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_wasm_code_pointer(
        this: *mut Self,
        key: *const WasmCodePointer,
    ) -> pair<*mut map_slot_type<WasmCodePointer, u32>, bool> {
        let mut slot = Self::single_slot::<map_slot_type<WasmCodePointer, u32>>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
                return pair::with_u1(slot, true);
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
            return pair::<*mut map_slot_type<WasmCodePointer, u32>, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyWasmCodePointer = {
            let mut v = rt::room!(HashKeyWasmCodePointer);
            _ = *Self::hash_ref_mut::<Hash<WasmCodePointer>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<map_slot_type<WasmCodePointer, u32>>(
            grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyWasmCodePointer::get_hash),
                force_sampling,
            ),
        );
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn unchecked_deref_const_iterator(
        it: raw_hash_set_const_iterator<RawHashSetIteratorWasmCodePointer>,
    ) -> *const pair<WasmCodePointer, u32> {
        it.unchecked_deref()
    }

    #[inline]
    pub unsafe fn unchecked_equals_const_iterator(
        a: raw_hash_set_const_iterator<RawHashSetIteratorWasmCodePointer>,
        b: raw_hash_set_const_iterator<RawHashSetIteratorWasmCodePointer>,
    ) -> bool {
        a.unchecked_equals(b)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<WasmCodePointer, u32>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<*const AstRawString>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_ast_raw_string(
        this: *mut Self,
        key: *const *const AstRawString,
    ) -> pair<*mut *const AstRawString, bool> {
        let mut slot = Self::single_slot::<*const AstRawString>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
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
            _ = *Self::hash_ref_mut::<HashEqHash<*const AstRawString>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*const AstRawString>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyAstRawString::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<*const AstRawString>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<*const PackNode>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_pack_node(
        this: *mut Self,
        key: *const *const PackNode,
    ) -> pair<*mut *const PackNode, bool> {
        let mut slot = Self::single_slot::<*const PackNode>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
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
            _ = *Self::hash_ref_mut::<HashEqHash<*const PackNode>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*const PackNode>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyPackNode::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<*const PackNode>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<*mut Isolate>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_isolate(
        this: *mut Self,
        key: *const *mut Isolate,
    ) -> pair<*mut *mut Isolate, bool> {
        let mut slot = Self::single_slot::<*mut Isolate>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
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
            _ = *Self::hash_ref_mut::<HashEqHash<*mut Isolate>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*mut Isolate>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyIsolate::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<*mut Isolate>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<*mut NormalPage>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_normal_page(
        this: *mut Self,
        key: *const *mut NormalPage,
    ) -> pair<*mut *mut NormalPage, bool> {
        let mut slot = Self::single_slot::<*mut NormalPage>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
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
            _ = *Self::hash_ref_mut::<HashEqHash<*mut NormalPage>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*mut NormalPage>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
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

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<*mut NormalPage>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetBasicBlockBasicBlockFlatHashSetPolicy {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo(
        this: *mut Self,
        key: *const *mut BasicBlock,
    ) -> pair<*mut *mut BasicBlock, bool> {
        let mut slot = Self::single_slot::<*mut BasicBlock>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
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
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyBasicBlock_2::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<*mut BasicBlock, FlatHashSetPolicy<*mut BasicBlock>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetDeoptFrame {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo(
        this: *mut Self,
        key: *const *mut DeoptFrame,
    ) -> pair<*mut *mut DeoptFrame, bool> {
        let mut slot = Self::single_slot::<*mut DeoptFrame>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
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
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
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

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<*mut DeoptFrame, FlatHashSetPolicy<*mut DeoptFrame>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetPhiFlatHashSetPolicy {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const *mut Phi) -> pair<*mut *mut Phi, bool> {
        let mut slot = Self::single_slot::<*mut Phi>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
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
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyPhi::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<*mut Phi, FlatHashSetPolicy<*mut Phi>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<*mut VirtualObject>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_virtual_object(
        this: *mut Self,
        key: *const *mut VirtualObject,
    ) -> pair<*mut *mut VirtualObject, bool> {
        let mut slot = Self::single_slot::<*mut VirtualObject>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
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
            _ = *Self::hash_ref_mut::<HashEqHash<*mut VirtualObject>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*mut VirtualObject>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyVirtualObject_2::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<*mut VirtualObject>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<*const NodeBase, MaglevGraphLabellerNodeInfo>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_node_base(
        this: *mut Self,
        key: *const *const NodeBase,
    ) -> pair<*mut map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>, bool> {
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
                return pair::with_u1(
                    Self::single_slot::<map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyNodeBase = {
            let mut v = rt::room!(HashKeyNodeBase);
            _ = *Self::hash_ref_mut::<HashEqHash<*const NodeBase>>(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>>(prepare_insert_small_non_soo(
                Self::common_mut(this),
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
    ) -> pair<*mut map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>, bool> {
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

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<u32, SnapshotTableSnapshot<*mut ValueNode>>> {
    #[inline]
    pub unsafe fn unchecked_equals(
        a: RawHashSetIteratorU32FlatHashMapPolicySnapshotTableSnapshot,
        b: RawHashSetIteratorU32FlatHashMapPolicySnapshotTableSnapshot,
    ) -> bool {
        a.unchecked_equals(b)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<u32, SnapshotTableSnapshot<*mut ValueNode>>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargets<Register>>> {
    pub unsafe fn transfer_n_slots_fn_by_pointer(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        count: usize,
    ) {
        Self::transfer_n_slots_fn::<map_slot_type<i32, GapMoveTargets<Register>>>(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<map_slot_type<i32, GapMoveTargets<Register>>, pair<i32, GapMoveTargets<Register>>>(
            h,
            Self::to_slot::<map_slot_type<i32, GapMoveTargets<Register>>>(slot),
        );
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<i32, GapMoveTargets<Register>>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargetsRegister>> {
    pub unsafe fn transfer_n_slots_fn_by_pointer(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        count: usize,
    ) {
        Self::transfer_n_slots_fn::<map_slot_type<i32, GapMoveTargetsRegister>>(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<map_slot_type<i32, GapMoveTargetsRegister>, pair<i32, GapMoveTargetsRegister>>(
            h,
            Self::to_slot::<map_slot_type<i32, GapMoveTargetsRegister>>(slot),
        );
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<i32, GapMoveTargetsRegister>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargets<XMMRegister>>> {
    pub unsafe fn transfer_n_slots_fn_by_pointer(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        count: usize,
    ) {
        Self::transfer_n_slots_fn::<map_slot_type<i32, GapMoveTargets<XMMRegister>>>(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<
            map_slot_type<i32, GapMoveTargets<XMMRegister>>,
            pair<i32, GapMoveTargets<XMMRegister>>,
        >(h, Self::to_slot::<map_slot_type<i32, GapMoveTargets<XMMRegister>>>(slot));
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<i32, GapMoveTargets<XMMRegister>>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicyPooledVirtualMemory> {
    pub unsafe fn transfer_n_slots_fn_by_pointer(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        count: usize,
    ) {
        Self::transfer_n_slots_fn::<MapSlotTypePooledVirtualMemory>(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<MapSlotTypePooledVirtualMemory, PairIsolatePtrPooledVirtualMemory>(
            h,
            Self::to_slot::<MapSlotTypePooledVirtualMemory>(slot),
        );
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashMapPolicyPooledVirtualMemory>::destroy_is_trivial() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl)
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<MapSlotTypePooledVirtualMemory>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicyPooledPage> {
    pub unsafe fn transfer_n_slots_fn_by_pointer(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        count: usize,
    ) {
        Self::transfer_n_slots_fn::<MapSlotTypePooledPage>(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<MapSlotTypePooledPage, PairIsolatePtrPooledPage>(
            h,
            Self::to_slot::<MapSlotTypePooledPage>(slot),
        );
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashMapPolicyPooledPage>::destroy_is_trivial() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl)
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<MapSlotTypePooledPage>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>> {
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<*const HeapObjectHeader, TraceDescriptor>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<*const HeapObjectHeader, WrapperInfo>> {
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<*const HeapObjectHeader, WrapperInfo>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>> {
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<*const HeapObjectHeader, *mut HeapEntry>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<i32, *mut HeapEntry>> {
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<i32, *mut HeapEntry>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

pub static GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<*const HeapObjectHeader, TraceDescriptor>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_heap_object_header), transfer_n: Some(transfer_n_relocatable_24), alloc_policy: P_24_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_NONE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<V<None_>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_none),
    transfer_n: Some(transfer_n_relocatable_4),
    alloc_policy: S_P_NONE.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetNone::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_PHI_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_phi),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_PHI_FLAT_HASH_MAP_POLICY.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetValueNodeSnapshotTableKey::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_MUTABLE_PAGE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<MapSlotTypeTypedSlots>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_mutable_page), transfer_n: Some(RawHashSetHash::<FlatHashMapPolicyTypedSlots, HashMutablePage>::transfer_n_slots_fn), alloc_policy: P_16_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(RawHashSetHash::<FlatHashMapPolicyTypedSlots, HashMutablePage>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_NODE_BASE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_node_base), transfer_n: Some(transfer_n_relocatable_48), alloc_policy: P_48_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<*const NodeBase, MaglevGraphLabellerNodeInfo>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_WASM_CODE_POINTER: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<WasmCodePointer, u32>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_wasm_code_pointer), transfer_n: Some(transfer_n_relocatable), alloc_policy: S_P_FLAT_HASH_MAP_POLICY.p() as *const AllocPolicy, transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<WasmCodePointer, u32>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_STRING: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<string, *mut HeapEntry>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_string), transfer_n: Some(raw_hash_set_2::<FlatHashMapPolicy<string, *mut HeapEntry>>::transfer_n_slots_fn_by_pointer), alloc_policy: P_32_24_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<string, *mut HeapEntry>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<OpIndex, BlockIndex>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_op_index),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_3.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetBlockIndex::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut ValueNode, *mut ValueNode>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_value_node),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_VALUE_NODE_FLAT_HASH_MAP_POLICY_3.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetValueNodeValueNodeFlatHashMapPolicy::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_heap_object),
    transfer_n: Some(RawHashSetHeapObject::transfer_n_slots_fn),
    alloc_policy: P_40_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetHeapObject::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_FLAT_HASH_MAP_POLICY_3: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<*const HeapObjectHeader, WrapperInfo>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_heap_object_header), transfer_n: Some(transfer_n_relocatable_32), alloc_policy: P_32_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<*const HeapObjectHeader, WrapperInfo>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_4: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypePhi>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_basic_block_2),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_2.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetPhiPair::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_NODE_BASE_HASH_EQ_HASH: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_node_base_2),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_NODE_BASE.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetSnapshotTableSnapshot::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_4: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_op_index),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_4.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetBool::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_JS_OBJECT: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<TaggedUnion<UnionCppGCManagedBase>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_js_object),
    transfer_n: Some(transfer_n_relocatable),
    alloc_policy: P_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetJSObject::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*const BasicBlock, *const BasicBlock>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_basic_block),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetBasicBlockBasicBlockFlatHashMapPolicy::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_ISOLATE_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypePooledPage>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_isolate),
        transfer_n: Some(raw_hash_set_2::<FlatHashMapPolicyPooledPage>::transfer_n_slots_fn_by_pointer),
        alloc_policy: P_32_8_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set_2::<FlatHashMapPolicyPooledPage>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_4: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<i32, GapMoveTargets<XMMRegister>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_i32), transfer_n: Some(raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargets<XMMRegister>>>::transfer_n_slots_fn_by_pointer), alloc_policy: P_48_4_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargets<XMMRegister>>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_DEOPT_FRAME_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut DeoptFrame, pair<bytecode_register::Register, i32>>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_deopt_frame),
        transfer_n: Some(RawHashSetRegister::transfer_n_slots_fn_by_pointer),
        alloc_policy: S_P_DEOPT_FRAME_FLAT_HASH_MAP_POLICY.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetRegister::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_MEMORY_ADDRESS: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_memory_address),
    transfer_n: Some(transfer_n_relocatable_24),
    alloc_policy: S_P_MEMORY_ADDRESS.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetOpIndexSnapshotTableKey::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_INLINED_ALLOCATION_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut InlinedAllocation, CandidateStatus>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_inlined_allocation),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_INLINED_ALLOCATION_2.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetCandidateStatus::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_BASE_PAGE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<*mut BasePage, isize>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_base_page),
    transfer_n: Some(transfer_n_relocatable_16),
    alloc_policy: P_16_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetBasePage::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_3: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<OpIndex, ZoneVector<OpIndex>>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_op_index),
        transfer_n: Some(RawHashSetOpIndexZoneVector::transfer_n_slots_fn_by_pointer),
        alloc_policy: S_P_OP_INDEX_FLAT_HASH_MAP_POLICY.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetOpIndexZoneVector::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_V: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<MapSlotTypeElidedStringPart>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_string_v),
    transfer_n: Some(RawHashSetElidedStringPart::transfer_n_slots_fn_by_pointer),
    alloc_policy: S_P_STRING.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetElidedStringPart::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<i32, *mut HeapEntry>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_i32), transfer_n: Some(transfer_n_relocatable_16), alloc_policy: P_16_4_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<i32, *mut HeapEntry>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_USIZE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<usize, Handle<HeapNumber>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_usize), transfer_n: Some(transfer_n_relocatable_16), alloc_policy: P_16_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<usize, Handle<HeapNumber>>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_ISOLATE_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<MapSlotTypePooledVirtualMemory>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_isolate), transfer_n: Some(raw_hash_set_2::<FlatHashMapPolicyPooledVirtualMemory>::transfer_n_slots_fn_by_pointer), alloc_policy: P_32_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicyPooledVirtualMemory>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_7: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_op_index), transfer_n: Some(transfer_n_relocatable_16), alloc_policy: S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_7.p() as *const AllocPolicy, transfer_unprobed_elements_to_next_capacity: Some(RawHashSetStringEscapeAnalysisReducerDeduplicator::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_I32: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>>()
            as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_i32),
        transfer_n: Some(RawHashSetOpIndexDoublyThreadedList::transfer_n_slots_fn_by_pointer),
        alloc_policy: S_P_I32.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetOpIndexDoublyThreadedList::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_ALLOCATE_OP: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<*const AllocateOp, u32>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_allocate_op),
    transfer_n: Some(transfer_n_relocatable_16),
    alloc_policy: S_P_ALLOCATE_OP_2.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetU32AllocateOp::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY_3: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<u32, SnapshotTableSnapshot<*mut ValueNode>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_u32), transfer_n: Some(transfer_n_relocatable_16), alloc_policy: P_16_4_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<u32, SnapshotTableSnapshot<*mut ValueNode>>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_PAIR: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_op_index_pair),
    transfer_n: Some(RawHashSetStoreObservability::transfer_n_slots_fn_by_pointer),
    alloc_policy: S_P_OP_INDEX_PAIR.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetStoreObservability::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_INSTRUCTION: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<*const Instruction, SourcePosition>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_instruction),
    transfer_n: Some(transfer_n_relocatable_16),
    alloc_policy: S_P_INSTRUCTION.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetSourcePosition::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut ValueNode, isize>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_value_node),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_VALUE_NODE_FLAT_HASH_MAP_POLICY.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetIsize::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_3: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<i32, GapMoveTargetsRegister>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_i32), transfer_n: Some(raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargetsRegister>>::transfer_n_slots_fn_by_pointer), alloc_policy: P_48_4_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargetsRegister>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<OpIndex, BaseData>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_op_index),
        transfer_n: Some(RawHashSetBaseData::transfer_n_slots_fn_by_pointer),
        alloc_policy: S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_2.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetBaseData::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_AST_RAW_STRING_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*const AstRawString, i32>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_ast_raw_string),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_AST_RAW_STRING.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetI32::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_FLAT_HASH_MAP_POLICY_3: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut ValueNode, *mut BasicBlock>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_value_node),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_VALUE_NODE_FLAT_HASH_MAP_POLICY_2.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetBasicBlockValueNode::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY_U32: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<u32, u32>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_u32),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: S_P_U32_FLAT_HASH_MAP_POLICY.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetU32U32FlatHashMapPolicy::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<u32, RegallocLoopInfo>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_u32), transfer_n: Some(raw_hash_set_2::<FlatHashMapPolicy<u32, RegallocLoopInfo>>::transfer_n_slots_fn_by_pointer), alloc_policy: P_40_4_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<u32, RegallocLoopInfo>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<*mut BasicBlock, *mut BasicBlock>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_basic_block_2), transfer_n: Some(transfer_n_relocatable_16), alloc_policy: S_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_4.p() as *const AllocPolicy, transfer_unprobed_elements_to_next_capacity: Some(RawHashSetBasicBlockBasicBlockFlatHashMapPolicy_2::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_INLINED_ALLOCATION: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut InlinedAllocation, *mut BasicBlock>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_inlined_allocation),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_INLINED_ALLOCATION.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetBasicBlockInlinedAllocation::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_3: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut BasicBlock, MaybeSnapshot<*mut ValueNode, ObjectField>>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_basic_block_2),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_3.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetMaybeSnapshot::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_5: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_op_index),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_5.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetMapMaskAndOr::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<i32, GapMoveTargets<Register>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_i32), transfer_n: Some(raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargets<Register>>>::transfer_n_slots_fn_by_pointer), alloc_policy: P_48_4_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargets<Register>>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_BLOCK: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<*mut Block, BlockPhis>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_block),
    transfer_n: Some(RawHashSetBlockPhis::transfer_n_slots_fn_by_pointer),
    alloc_policy: S_P_BLOCK.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetBlockPhis::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_ALLOCATE_OP_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<*const AllocateOp, *const AllocateOp>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_allocate_op),
    transfer_n: Some(transfer_n_relocatable_16),
    alloc_policy: S_P_ALLOCATE_OP.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetAllocateOp::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_PHI_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut Phi, *mut Phi>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_phi),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_PHI_FLAT_HASH_MAP_POLICY_2.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetPhiFlatHashMapPolicy::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_OBJECT_FIELD: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<ObjectField, Key>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_object_field),
    transfer_n: Some(transfer_n_relocatable_24),
    alloc_policy: S_P_OBJECT_FIELD.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetKey::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_BLOCK_INDEX: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<BlockIndex, OptionalVariable>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_block_index),
    transfer_n: Some(RawHashSetVariable::transfer_n_slots_fn_by_pointer),
    alloc_policy: S_P_BLOCK_INDEX.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetVariable::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_6: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_op_index),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_6.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetValueType::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_LOAD_TAGGED_FIELD: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<*mut LoadTaggedField, *mut ValueNode>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_load_tagged_field),
    transfer_n: Some(transfer_n_relocatable_16),
    alloc_policy: S_P_LOAD_TAGGED_FIELD.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetValueNodeLoadTaggedField::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_TAGGED: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<Tagged<String>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_string_tagged),
    transfer_n: Some(transfer_n_relocatable),
    alloc_policy: P_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetObjectHasher::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<u32, *mut HeapEntry>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_u32), transfer_n: Some(transfer_n_relocatable_16), alloc_policy: P_16_4_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<u32, *mut HeapEntry>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<*const HeapObjectHeader, *mut HeapEntry>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_heap_object_header), transfer_n: Some(transfer_n_relocatable_16), alloc_policy: P_16_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_PACK_NODE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<*const PackNode>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_pack_node),
    transfer_n: Some(transfer_n_relocatable),
    alloc_policy: P_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_2::<FlatHashSetPolicy<*const PackNode>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_AST_RAW_STRING_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<*const AstRawString>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_ast_raw_string), transfer_n: Some(transfer_n_relocatable), alloc_policy: P_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<*const AstRawString>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_FLAT_HASH_SET_POLICY_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<*const HeapObjectHeader>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_heap_object_header), transfer_n: Some(transfer_n_relocatable), alloc_policy: P_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<*const HeapObjectHeader>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_PHI_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<*mut Phi>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_phi),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: S_P_PHI_FLAT_HASH_SET_POLICY.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetPhiFlatHashSetPolicy::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<*mut BasicBlock>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_basic_block_2),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: S_P_BASIC_BLOCK_FLAT_HASH_SET_POLICY.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetBasicBlockBasicBlockFlatHashSetPolicy::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<*mut ValueNode>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_value_node),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: S_P_VALUE_NODE_FLAT_HASH_SET_POLICY.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetValueNodeValueNodeFlatHashSetPolicy::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_ISOLATE_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<*mut Isolate>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_isolate), transfer_n: Some(transfer_n_relocatable), alloc_policy: P_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<*mut Isolate>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_NORMAL_PAGE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<*mut NormalPage>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_normal_page),
    transfer_n: Some(transfer_n_relocatable),
    alloc_policy: P_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_2::<FlatHashSetPolicy<*mut NormalPage>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_DEOPT_FRAME_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<*mut DeoptFrame>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_deopt_frame),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: S_P_DEOPT_FRAME_FLAT_HASH_SET_POLICY.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetDeoptFrame::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_VIRTUAL_OBJECT: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<*mut VirtualObject>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_virtual_object), transfer_n: Some(transfer_n_relocatable), alloc_policy: P_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<*mut VirtualObject>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<*mut HeapObjectHeader>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_heap_object_header_2), transfer_n: Some(transfer_n_relocatable), alloc_policy: P_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<*mut HeapObjectHeader>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<i32>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_i32),
        transfer_n: Some(transfer_n_relocatable_4),
        alloc_policy: S_P_FLAT_HASH_SET_POLICY.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set_2::<FlatHashSetPolicy<i32>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<u32>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_u32),
        transfer_n: Some(transfer_n_relocatable_4),
        alloc_policy: S_P_U32_FLAT_HASH_SET_POLICY.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetU32U32FlatHashSetPolicy::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

impl HashtableFreeFunctionsAccess {
    #[inline]
    pub unsafe fn erase_if(
        pred: *mut FilterSampledObjectsClosure,
        mut c: *mut raw_hash_set_2<FlatHashSetPolicy<*mut HeapObjectHeader>>,
    ) -> usize {
        if raw_hash_set_2::<FlatHashSetPolicy<*mut HeapObjectHeader>>::empty(c) {
            return 0;
        }
        if raw_hash_set_2::<FlatHashSetPolicy<*mut HeapObjectHeader>>::is_small(c) {
            let it =
                raw_hash_set_2::<FlatHashSetPolicy<*mut HeapObjectHeader>>::single_iterator::<*mut HeapObjectHeader>(c);
            if !FilterSampledObjectsClosure::call(
                pred,
                *raw_hash_set_iterator::<FlatHashSetPolicy<*mut HeapObjectHeader>, *mut HeapObjectHeader>::deref(
                    &raw const it,
                ),
            ) {
                return 0;
            }
            raw_hash_set_2::<FlatHashSetPolicy<*mut HeapObjectHeader>>::erase_meta_only_small::<*mut HeapObjectHeader>(
                c,
            );
            return 1;
        }
        raw_hash_set_2::<FlatHashSetPolicy<*mut HeapObjectHeader>>::size(c);
        let mut num_deleted: usize = 0;
        iterate_over_full_slots(
            raw_hash_set_2::<FlatHashSetPolicy<*mut HeapObjectHeader>>::common_mut(c),
            size_of::<*mut HeapObjectHeader>(),
            FunctionRef::<unsafe fn(usize, *const ctrl_t, *mut rt::c_void)>::new::<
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
    pub c: *mut *mut raw_hash_set_2<FlatHashSetPolicy<*mut HeapObjectHeader>>,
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
                raw_hash_set_2::<FlatHashSetPolicy<*mut HeapObjectHeader>>::common_mut(*(*this).c),
                rt::ptr_diff(ctrl, raw_hash_set_2::<FlatHashSetPolicy<*mut HeapObjectHeader>>::control(*(*this).c))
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
    c: *mut raw_hash_set_2<FlatHashSetPolicy<*mut HeapObjectHeader>>,
) -> usize {
    HashtableFreeFunctionsAccess::erase_if(pred, c)
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../../../../embed/src/copies/third_party/abseil_cpp/absl/container/internal/raw_hash_set.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
