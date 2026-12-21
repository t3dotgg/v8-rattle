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

use std::marker::PhantomData;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::lib::absl::base::prefetch::prefetch_to_local_cache;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::functional::equal_to;
use crate::lib::memory::{AllocatorHeapObjectTagged, allocator, allocator_traits, default_delete, unique_ptr};
use crate::lib::optional::OptionalVariable;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{
    PairBasicBlock, PairDeoptFrame, PairHeapObject, PairI32MapSlotType, PairIsolatePtrPooledPage,
    PairIsolatePtrPooledVirtualMemory, PairMutablePage, PairNodeBase, PairOpIndexPair, PairPhiPair,
    PairRawHashSetIteratorBool_2, PairRawHashSetIteratorBool_7, pair, piecewise_construct_t,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
use crate::src::base::small_vector::SmallVector;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::backend::instruction_selector::InstructionSelectorSum;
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
    AlignedType4, type_erased_apply_to_slot_fn_plain_allocate_op, type_erased_apply_to_slot_fn_plain_ast_raw_string,
    type_erased_apply_to_slot_fn_plain_base_page, type_erased_apply_to_slot_fn_plain_basic_block,
    type_erased_apply_to_slot_fn_plain_basic_block_2, type_erased_apply_to_slot_fn_plain_block,
    type_erased_apply_to_slot_fn_plain_block_index, type_erased_apply_to_slot_fn_plain_deopt_frame,
    type_erased_apply_to_slot_fn_plain_heap_object, type_erased_apply_to_slot_fn_plain_heap_object_header,
    type_erased_apply_to_slot_fn_plain_heap_object_header_2, type_erased_apply_to_slot_fn_plain_i32,
    type_erased_apply_to_slot_fn_plain_inlined_allocation, type_erased_apply_to_slot_fn_plain_instruction,
    type_erased_apply_to_slot_fn_plain_isolate, type_erased_apply_to_slot_fn_plain_js_object,
    type_erased_apply_to_slot_fn_plain_load_tagged_field, type_erased_apply_to_slot_fn_plain_memory_address,
    type_erased_apply_to_slot_fn_plain_mutable_page, type_erased_apply_to_slot_fn_plain_node_base,
    type_erased_apply_to_slot_fn_plain_node_base_2, type_erased_apply_to_slot_fn_plain_none,
    type_erased_apply_to_slot_fn_plain_normal_page, type_erased_apply_to_slot_fn_plain_object_field,
    type_erased_apply_to_slot_fn_plain_op_index, type_erased_apply_to_slot_fn_plain_op_index_pair,
    type_erased_apply_to_slot_fn_plain_pack_node, type_erased_apply_to_slot_fn_plain_phi,
    type_erased_apply_to_slot_fn_plain_phi_pair, type_erased_apply_to_slot_fn_plain_string,
    type_erased_apply_to_slot_fn_plain_string_tagged, type_erased_apply_to_slot_fn_plain_string_v,
    type_erased_apply_to_slot_fn_plain_u32, type_erased_apply_to_slot_fn_plain_usize,
    type_erased_apply_to_slot_fn_plain_value_node, type_erased_apply_to_slot_fn_plain_value_node_pair,
    type_erased_apply_to_slot_fn_plain_virtual_object, type_erased_apply_to_slot_fn_plain_wasm_code_pointer,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_2;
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
    FlatHashMapPolicy, FlatHashMapPolicyBase, FlatHashMapPolicyBasicBlock, FlatHashMapPolicyPhi,
    FlatHashMapPolicyPooledPage, FlatHashMapPolicyPooledVirtualMemory, FlatHashMapPolicyTypedSlots,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    CommonPolicyTraitsHeapObject, CommonPolicyTraitsPhi, CommonPolicyTraitsRegister, common_policy_traits,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    AlignedType, HashElement, HashKey, HashKeyAbort, HashKeyAllocateElementsArray, HashKeyAllocationBlock,
    HashKeyArgumentsElements, HashKeyArgumentsLength, HashKeyAssertInt32, HashKeyAssertPeeled,
    HashKeyAssertRangeFloat64, HashKeyAssertRangeInt32, HashKeyAssumeMap, HashKeyAssumeType, HashKeyAstRawString,
    HashKeyBasePage, HashKeyBasicBlock, HashKeyBigIntBinaryOperation, HashKeyBigIntCompare, HashKeyBigIntNegate,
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
    HashKeyHasInPrototypeChain, HashKeyHeapConstant, HashKeyHeapObjectHeader, HashKeyHoleyFloat64Constant,
    HashKeyHoleyFloat64IsUndefinedOrHole, HashKeyHoleyFloat64ToTagged, HashKeyI32I32, HashKeyIdentity,
    HashKeyInitialValue, HashKeyInlinedAllocation, HashKeyInstruction, HashKeyInt32AbsWithOverflow, HashKeyInt32Add,
    HashKeyInt32AddWithOverflow, HashKeyInt32BitwiseAnd, HashKeyInt32BitwiseNot, HashKeyInt32BitwiseOr,
    HashKeyInt32BitwiseXor, HashKeyInt32Compare, HashKeyInt32Constant, HashKeyInt32CountLeadingZeros,
    HashKeyInt32Decrement, HashKeyInt32DecrementWithOverflow, HashKeyInt32Divide, HashKeyInt32DivideWithOverflow,
    HashKeyInt32Increment, HashKeyInt32IncrementWithOverflow, HashKeyInt32ModulusWithOverflow, HashKeyInt32Multiply,
    HashKeyInt32MultiplyOverflownBits, HashKeyInt32MultiplyWithOverflow, HashKeyInt32NegateWithOverflow,
    HashKeyInt32ShiftLeft, HashKeyInt32ShiftRight, HashKeyInt32ShiftRightLogical, HashKeyInt32Subtract,
    HashKeyInt32SubtractWithOverflow, HashKeyInt32ToBoolean, HashKeyInt32ToNumber, HashKeyInt32ToString,
    HashKeyInt32ToUint8Clamped, HashKeyIntPtrConstant, HashKeyIntPtrToBoolean, HashKeyIntPtrToNumber, HashKeyIsolate,
    HashKeyJSObject, HashKeyJump, HashKeyJumpLoop, HashKeyLoadContextSlot, HashKeyLoadContextSlotNoCells,
    HashKeyLoadDataViewByteLength, HashKeyLoadDataViewDataPointer, HashKeyLoadDictionaryField,
    HashKeyLoadDoubleConstantTypedArrayElement, HashKeyLoadDoubleDataViewElement, HashKeyLoadDoubleTypedArrayElement,
    HashKeyLoadEnumCacheLength, HashKeyLoadFixedArrayElement, HashKeyLoadFixedDoubleArrayElement, HashKeyLoadFloat64,
    HashKeyLoadGlobal, HashKeyLoadHoleyFixedDoubleArrayElement, HashKeyLoadInt32, HashKeyLoadInt32DataViewElement,
    HashKeyLoadNamedFromSuperGeneric, HashKeyLoadNamedGeneric, HashKeyLoadSignedIntConstantTypedArrayElement,
    HashKeyLoadSignedIntTypedArrayElement, HashKeyLoadTaggedField, HashKeyLoadTaggedFieldByFieldIndex,
    HashKeyLoadTaggedField_2, HashKeyLoadTypedArrayLength, HashKeyLoadUint32DataViewElement,
    HashKeyLoadUnsignedIntConstantTypedArrayElement, HashKeyLoadUnsignedIntTypedArrayElement, HashKeyLogicalNot,
    HashKeyMajorGCForCompilerTesting, HashKeyMapPrototypeGet, HashKeyMapPrototypeGetInt32Key,
    HashKeyMaybeGrowFastElements, HashKeyMemoryAddress, HashKeyMigrateMapIfNeeded, HashKeyNewConsString,
    HashKeyNodeBase, HashKeyNone, HashKeyNormalPage, HashKeyNumberToString, HashKeyObjectField, HashKeyObjectIsArray,
    HashKeyOpIndex, HashKeyOpIndexPair, HashKeyPackNode, HashKeyPhi, HashKeyPhiPair, HashKeyPhi_2,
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
    HashKeyUnwrapStringWrapper, HashKeyUpdateJSArrayLength, HashKeyValueNode, HashKeyValueNodePair,
    HashKeyVirtualObject, HashKeyVirtualObject_2, HashKeyWasmCodePointer, HashKeyWeakMapPrototypeGet,
    HashtableTypeInfo, MapSlotTypeBasicBlock, MapSlotTypeElidedStringPart, MapSlotTypePhi, MapSlotTypePooledPage,
    MapSlotTypePooledVirtualMemory, MapSlotTypeTypedSlots, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::hash_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::{GroupSse2Impl, ctrl_t};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    AllocPolicy, AllocPolicyP, CommonFields, CustomAllocPolicy, DtorPolicy, EmplaceDecomposable,
    HashtableFreeFunctionsAccess, PolicyFunctions, ProbeCapacity, RawHashSetAllocateOp, RawHashSetBaseData,
    RawHashSetBasePage, RawHashSetBasicBlockBasicBlockFlatHashMapPolicy,
    RawHashSetBasicBlockBasicBlockFlatHashSetPolicy, RawHashSetBasicBlockInlinedAllocation,
    RawHashSetBasicBlockValueNode, RawHashSetBasicBlockZoneVector, RawHashSetBlockIndex, RawHashSetBlockPhis,
    RawHashSetBool, RawHashSetCandidateStatus, RawHashSetConstIteratorHeapObject,
    RawHashSetConstIteratorPhiFlatHashMapPolicyValueNode, RawHashSetConstIteratorStringTagged,
    RawHashSetConstIteratorWasmCodePointer, RawHashSetDeoptFrame, RawHashSetElidedStringPart, RawHashSetHash,
    RawHashSetHeapObject, RawHashSetI32, RawHashSetInstructionSelectorSum, RawHashSetIsize, RawHashSetIteratorBasePage,
    RawHashSetIteratorBlock, RawHashSetIteratorHash, RawHashSetIteratorHeapObject,
    RawHashSetIteratorHeapObjectHeaderWrapperInfo, RawHashSetIteratorMemoryAddress,
    RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex, RawHashSetIteratorValueNodeFlatHashSetPolicy,
    RawHashSetJSObject, RawHashSetKey, RawHashSetMapMaskAndOr, RawHashSetMaybeSnapshot, RawHashSetNone,
    RawHashSetObjectHasher, RawHashSetOpIndexDoublyThreadedList, RawHashSetOpIndexSnapshotTableKey,
    RawHashSetOpIndexZoneVector, RawHashSetPhi, RawHashSetPhiFlatHashMapPolicy, RawHashSetPhiFlatHashSetPolicy,
    RawHashSetPhiPair, RawHashSetRegister, RawHashSetSnapshotTableSnapshot, RawHashSetSourcePosition,
    RawHashSetStoreObservability, RawHashSetStringEscapeAnalysisReducerDeduplicator, RawHashSetU32AllocateOp,
    RawHashSetU32U32FlatHashMapPolicy, RawHashSetU32U32FlatHashSetPolicy, RawHashSetValueNodeLoadTaggedField,
    RawHashSetValueNodeSnapshotTableKey, RawHashSetValueNodeValueNodeFlatHashMapPolicy,
    RawHashSetValueNodeValueNodeFlatHashSetPolicy, RawHashSetValueType, RawHashSetVariable, RawHashSetVirtualObject,
    allocate_backing_array, copy, deallocate_backing_array, deallocate_backing_array_i8, destruct,
    destruct_with_dealloc_and_alloc_no_soo_enabled, erase_meta_only_large, erase_meta_only_small, full_soo_tag_t,
    grow_soo_table_to_next_capacity_and_prepare_insert, iterate_over_full_slots, ne, ne_2, non_soo_tag_t,
    prepare_insert_large, prepare_insert_large_generations_enabled, prepare_insert_small_non_soo, probe,
    raw_hash_set_2, raw_hash_set_const_iterator, raw_hash_set_iterator, reserve_table_to_fit_new_size,
    swisstable_generations_enabled, transfer_n_relocatable, transfer_n_relocatable_plain,
    unregister_and_dealloc_backing_array,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn copy_alloc(lhs: Ptr<allocator<i8>>, rhs: Ptr<allocator<i8>>, p3: false_type) {}

impl CommonFields {
    #[inline]
    pub unsafe fn create_default_no_soo_enabled() -> Self { Self::from_non_soo_tag_t(non_soo_tag_t { _empty: 0 }) }
}

pub unsafe fn allocate_backing_array_plain_4_allocator(p0: *mut rt::c_void, p1: usize) -> *mut rt::c_void {
    allocate_backing_array::<allocator<i8>, allocator<AlignedType4>, _>(Ptr::new(p0), p1).raw()
}

pub unsafe fn allocate_backing_array_plain_4_zone_allocator(p0: *mut rt::c_void, p1: usize) -> *mut rt::c_void {
    allocate_backing_array::<ZoneAllocator<i8>, ZoneAllocator<AlignedType4>, _>(Ptr::new(p0), p1).raw()
}

pub unsafe fn allocate_backing_array_plain_8(p0: *mut rt::c_void, p1: usize) -> *mut rt::c_void {
    allocate_backing_array::<ZoneAllocator<i8>, ZoneAllocator<AlignedType<8>>, _>(Ptr::new(p0), p1).raw()
}

pub unsafe fn deallocate_backing_array_plain_4_allocator(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: usize) {
    deallocate_backing_array::<AlignedType4>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn deallocate_backing_array_plain_4_zone_allocator(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: usize) {
    deallocate_backing_array_i8(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn deallocate_backing_array_plain_8(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: usize) {
    deallocate_backing_array_i8(Ptr::new(p0), Ptr::new(p1), p2)
}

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

impl AllocPolicyP<24, 16, 24> {
    pub const P: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 24,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 0,
            key_size: 16,
            value_size: 24,
        },
    };
}

pub static P_24_16_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP::<24, 16, 24>::P);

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

pub static P_24_8_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP::<24, 8, 24>::P);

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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_4_allocator),
    dealloc: Some(deallocate_backing_array_plain_4_allocator),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
});

pub static S_P_VALUE_NODE_PAIR: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
    base: AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 48,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 2,
            key_size: 16,
            value_size: 48,
        },
    },
    alloc_offset: (offset_of!(RawHashSetBasicBlockZoneVector, alloc_)
        - offset_of!(RawHashSetBasicBlockZoneVector, common)) as u32,
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_4_zone_allocator),
    dealloc: Some(deallocate_backing_array_plain_4_zone_allocator),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
});

pub static S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_2: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
    base: AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 12,
            slot_align_mask: 3,
            soo_enabled: false,
            bits: 2,
            key_size: 4,
            value_size: 12,
        },
    },
    alloc_offset: (offset_of!(RawHashSetInstructionSelectorSum, alloc_)
        - offset_of!(RawHashSetInstructionSelectorSum, common)) as u32,
    alloc_: Some(allocate_backing_array_plain_4_zone_allocator),
    dealloc: Some(deallocate_backing_array_plain_4_zone_allocator),
});

pub static S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_3: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
});

pub static S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_4: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_: Some(allocate_backing_array_plain_4_zone_allocator),
    dealloc: Some(deallocate_backing_array_plain_4_zone_allocator),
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
    alloc_offset: (offset_of!(RawHashSetBool, alloc_) - offset_of!(RawHashSetBool, common)) as u32,
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_offset: (offset_of!(RawHashSetMapMaskAndOr, alloc_) - offset_of!(RawHashSetMapMaskAndOr, common)) as u32,
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_offset: (offset_of!(RawHashSetValueType, alloc_) - offset_of!(RawHashSetValueType, common)) as u32,
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
});

pub static S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_8: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_4_zone_allocator),
    dealloc: Some(deallocate_backing_array_plain_4_zone_allocator),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_offset: (offset_of!(RawHashSetBasicBlockBasicBlockFlatHashMapPolicy, alloc_)
        - offset_of!(RawHashSetBasicBlockBasicBlockFlatHashMapPolicy, common)) as u32,
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_4_allocator),
    dealloc: Some(deallocate_backing_array_plain_4_allocator),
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
    alloc_: Some(allocate_backing_array_plain_4_zone_allocator),
    dealloc: Some(deallocate_backing_array_plain_4_zone_allocator),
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
    alloc_: Some(allocate_backing_array_plain_4_zone_allocator),
    dealloc: Some(deallocate_backing_array_plain_4_zone_allocator),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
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
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
});

pub static S_P_VIRTUAL_OBJECT: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_offset: (offset_of!(RawHashSetVirtualObject, alloc_) - offset_of!(RawHashSetVirtualObject, common)) as u32,
    alloc_: Some(allocate_backing_array_plain_8),
    dealloc: Some(deallocate_backing_array_plain_8),
});

impl AllocPolicy {
    #[inline]
    pub unsafe fn get_ref_value_node_pair() -> Ptr<Self> { S_P_VALUE_NODE_PAIR.p().cast() }

    #[inline]
    pub unsafe fn get_ref_deopt_frame_flat_hash_map_policy() -> Ptr<Self> {
        S_P_DEOPT_FRAME_FLAT_HASH_MAP_POLICY.p().cast()
    }

    #[inline]
    pub unsafe fn get_ref_u32() -> Ptr<Self> { S_P_U32_FLAT_HASH_SET_POLICY.p().cast() }

    #[inline]
    pub unsafe fn get_ref_deopt_frame_flat_hash_set_policy() -> Ptr<Self> {
        S_P_DEOPT_FRAME_FLAT_HASH_SET_POLICY.p().cast()
    }

    #[inline]
    pub unsafe fn get_ref_value_node_flat_hash_set_policy() -> Ptr<Self> {
        S_P_VALUE_NODE_FLAT_HASH_SET_POLICY.p().cast()
    }
}

impl DtorPolicy {
    #[inline]
    pub unsafe fn get_ref_basic_block() -> Ptr<Self> { Self::r_raw_hash_set_basic_block() }

    /// Code below is aimed to optimize linker input size. Destructors are being
    /// instantiated way more often than other functions, so we make a small effort
    /// to minimize the name length of static variables.
    #[inline]
    pub unsafe fn r_16() -> Ptr<Self> { R_P_16.p() }

    #[inline]
    pub unsafe fn r_24() -> Ptr<Self> { R_P_24.p() }

    #[inline]
    pub unsafe fn r_32() -> Ptr<Self> { R_P_32.p() }

    #[inline]
    pub unsafe fn r_40() -> Ptr<Self> { R_P_40.p() }

    #[inline]
    pub unsafe fn r_48() -> Ptr<Self> { R_P_48.p() }

    #[inline]
    pub unsafe fn r_4() -> Ptr<Self> { R_P_4.p() }

    #[inline]
    pub unsafe fn r_12_() -> Ptr<Self> { R_P_12_.p() }

    #[inline]
    pub unsafe fn r_16_() -> Ptr<Self> { R_P_16_.p() }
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

pub static R_P_12_: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy { slot_size: 8, slot_align_mask: 4 - 1, destroy_slot: None });

pub static R_P_16_: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy { slot_size: 8, slot_align_mask: 8 - 1, destroy_slot: None });

impl DtorPolicy {
    #[inline]
    pub unsafe fn r_raw_hash_set_basic_block() -> Ptr<Self> { R_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY.p() }
}

pub static R_P_VALUE_NODE_PAIR: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeBasicBlock>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeBasicBlock>() - 1) as u16,
    destroy_slot: Some(RawHashSetBasicBlockZoneVector::destroy_slot_fn_impl_plain_basic_block_zone_vector),
});

pub static R_P_NONE: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<V<None_>>() as u32,
    slot_align_mask: (align_of::<V<None_>>() - 1) as u16,
    destroy_slot: Some(RawHashSetNone::destroy_slot_fn_impl_plain_none),
});

pub static R_P_PHI_FLAT_HASH_MAP_POLICY_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>>() - 1) as u16,
    destroy_slot: Some(RawHashSetValueNodeSnapshotTableKey::destroy_slot_fn_impl_plain_value_node_snapshot_table_key),
});

pub static R_P_MUTABLE_PAGE: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeTypedSlots>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeTypedSlots>() - 1) as u16,
    destroy_slot: Some(RawHashSetHash::<FlatHashMapPolicyTypedSlots, HashMutablePage>::destroy_slot_fn_impl_plain),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_4: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<OpIndex, InstructionSelectorSum>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<OpIndex, InstructionSelectorSum>>() - 1) as u16,
    destroy_slot: Some(RawHashSetInstructionSelectorSum::destroy_slot_fn_impl_plain_instruction_selector_sum),
});

pub static R_P_STRING_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<string, Ptr<HeapEntry>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<string, Ptr<HeapEntry>>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashMapPolicy<string, Ptr<HeapEntry>>>::destroy_slot_fn_impl_plain),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<OpIndex, BlockIndex>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<OpIndex, BlockIndex>>() - 1) as u16,
    destroy_slot: Some(RawHashSetBlockIndex::destroy_slot_fn_impl_plain_block_index),
});

pub static R_P_VALUE_NODE_FLAT_HASH_MAP_POLICY_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<Ptr<ValueNode>, Ptr<ValueNode>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<Ptr<ValueNode>, Ptr<ValueNode>>>() - 1) as u16,
    destroy_slot: Some(RawHashSetValueNodeValueNodeFlatHashMapPolicy::destroy_slot_fn_impl_plain_value_node),
});

pub static R_P_HEAP_OBJECT: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>() - 1) as u16,
    destroy_slot: Some(RawHashSetHeapObject::destroy_slot_fn_impl_plain),
});

pub static R_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_4: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypePhi>() as u32,
    slot_align_mask: (align_of::<MapSlotTypePhi>() - 1) as u16,
    destroy_slot: Some(RawHashSetPhiPair::destroy_slot_fn_impl_plain_phi_pair),
});

pub static R_P_NODE_BASE: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>()
        - 1) as u16,
    destroy_slot: Some(RawHashSetSnapshotTableSnapshot::destroy_slot_fn_impl_plain_snapshot_table_snapshot),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_5: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>>() - 1) as u16,
    destroy_slot: Some(RawHashSetBool::destroy_slot_fn_impl_plain_bool),
});

pub static R_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy { slot_size: size_of::<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>() as u32, slot_align_mask: (align_of::<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>() - 1) as u16, destroy_slot: Some(RawHashSetBasicBlockBasicBlockFlatHashMapPolicy::destroy_slot_fn_impl_plain_basic_block_basic_block_flat_hash_map_policy) });

pub static R_P_ISOLATE: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypePooledPage>() as u32,
    slot_align_mask: (align_of::<MapSlotTypePooledPage>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashMapPolicyPooledPage>::destroy_slot_fn_impl_plain),
});

pub static R_P_I32_3: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<i32, GapMoveTargets<XMMRegister>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<i32, GapMoveTargets<XMMRegister>>>() - 1) as u16,
    destroy_slot: Some(
        raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargets<XMMRegister>>>::destroy_slot_fn_impl_plain,
    ),
});

pub static R_P_MEMORY_ADDRESS: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>() - 1) as u16,
    destroy_slot: Some(RawHashSetOpIndexSnapshotTableKey::destroy_slot_fn_impl_plain_op_index_snapshot_table_key),
});

pub static R_P_INLINED_ALLOCATION_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<Ptr<InlinedAllocation>, CandidateStatus>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<Ptr<InlinedAllocation>, CandidateStatus>>() - 1) as u16,
    destroy_slot: Some(RawHashSetCandidateStatus::destroy_slot_fn_impl_plain_candidate_status),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_3: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<OpIndex, ZoneVector<OpIndex>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<OpIndex, ZoneVector<OpIndex>>>() - 1) as u16,
    destroy_slot: Some(RawHashSetOpIndexZoneVector::destroy_slot_fn_impl_plain_op_index_zone_vector),
});

pub static R_P_STRING: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeElidedStringPart>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeElidedStringPart>() - 1) as u16,
    destroy_slot: Some(RawHashSetElidedStringPart::destroy_slot_fn_impl_plain_elided_string_part),
});

pub static R_P_ISOLATE_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypePooledVirtualMemory>() as u32,
    slot_align_mask: (align_of::<MapSlotTypePooledVirtualMemory>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashMapPolicyPooledVirtualMemory>::destroy_slot_fn_impl_plain),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_8: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy { slot_size: size_of::<map_slot_type<OpIndex, Ptr<StringEscapeAnalysisReducerDeduplicator>>>() as u32, slot_align_mask: (align_of::<map_slot_type<OpIndex, Ptr<StringEscapeAnalysisReducerDeduplicator>>>() - 1) as u16, destroy_slot: Some(RawHashSetStringEscapeAnalysisReducerDeduplicator::destroy_slot_fn_impl_plain_string_escape_analysis_reducer_deduplicator) });

pub static R_P_I32_4: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>>()
        - 1) as u16,
    destroy_slot: Some(RawHashSetOpIndexDoublyThreadedList::destroy_slot_fn_impl_plain_op_index_doubly_threaded_list),
});

pub static R_P_ALLOCATE_OP: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<Ptr<AllocateOp>, u32>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<Ptr<AllocateOp>, u32>>() - 1) as u16,
    destroy_slot: Some(RawHashSetU32AllocateOp::destroy_slot_fn_impl_plain_u32),
});

pub static R_P_OP_INDEX_PAIR: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>>() - 1) as u16,
    destroy_slot: Some(RawHashSetStoreObservability::destroy_slot_fn_impl_plain_store_observability),
});

pub static R_P_VALUE_NODE_FLAT_HASH_MAP_POLICY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<Ptr<ValueNode>, isize>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<Ptr<ValueNode>, isize>>() - 1) as u16,
    destroy_slot: Some(RawHashSetIsize::destroy_slot_fn_impl_plain_isize),
});

pub static R_P_I32_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<i32, GapMoveTargetsRegister>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<i32, GapMoveTargetsRegister>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargetsRegister>>::destroy_slot_fn_impl_plain),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<OpIndex, BaseData>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<OpIndex, BaseData>>() - 1) as u16,
    destroy_slot: Some(RawHashSetBaseData::destroy_slot_fn_impl_plain_base_data),
});

pub static R_P_AST_RAW_STRING: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<Ptr<AstRawString>, i32>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<Ptr<AstRawString>, i32>>() - 1) as u16,
    destroy_slot: Some(RawHashSetI32::destroy_slot_fn_impl_plain_i32),
});

pub static R_P_VALUE_NODE_FLAT_HASH_MAP_POLICY_3: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<Ptr<ValueNode>, Ptr<BasicBlock>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<Ptr<ValueNode>, Ptr<BasicBlock>>>() - 1) as u16,
    destroy_slot: Some(RawHashSetBasicBlockValueNode::destroy_slot_fn_impl_plain_basic_block_value_node),
});

pub static R_P_U32: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<u32, u32>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<u32, u32>>() - 1) as u16,
    destroy_slot: Some(RawHashSetU32U32FlatHashMapPolicy::destroy_slot_fn_impl_plain_u32),
});

pub static R_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy { slot_size: size_of::<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>() as u32, slot_align_mask: (align_of::<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>() - 1) as u16, destroy_slot: Some(RawHashSetBasicBlockBasicBlockFlatHashMapPolicy::destroy_slot_fn_impl_plain_basic_block_basic_block_flat_hash_map_policy_2) });

pub static R_P_INLINED_ALLOCATION: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<Ptr<InlinedAllocation>, Ptr<BasicBlock>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<Ptr<InlinedAllocation>, Ptr<BasicBlock>>>() - 1) as u16,
    destroy_slot: Some(
        RawHashSetBasicBlockInlinedAllocation::destroy_slot_fn_impl_plain_basic_block_inlined_allocation,
    ),
});

pub static R_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_3: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<Ptr<BasicBlock>, MaybeSnapshot<Ptr<ValueNode>, ObjectField>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<Ptr<BasicBlock>, MaybeSnapshot<Ptr<ValueNode>, ObjectField>>>() - 1)
        as u16,
    destroy_slot: Some(RawHashSetMaybeSnapshot::destroy_slot_fn_impl_plain_maybe_snapshot),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_6: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>>() - 1) as u16,
    destroy_slot: Some(RawHashSetMapMaskAndOr::destroy_slot_fn_impl_plain_map_mask_and_or),
});

pub static R_P_I32: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<i32, GapMoveTargets<Register>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<i32, GapMoveTargets<Register>>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargets<Register>>>::destroy_slot_fn_impl_plain),
});

pub static R_P_BLOCK: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<Ptr<Block>, BlockPhis>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<Ptr<Block>, BlockPhis>>() - 1) as u16,
    destroy_slot: Some(RawHashSetBlockPhis::destroy_slot_fn_impl_plain_block_phis),
});

pub static R_P_ALLOCATE_OP_2: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<Ptr<AllocateOp>, Ptr<AllocateOp>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<Ptr<AllocateOp>, Ptr<AllocateOp>>>() - 1) as u16,
    destroy_slot: Some(RawHashSetAllocateOp::destroy_slot_fn_impl_plain_allocate_op),
});

pub static R_P_PHI_FLAT_HASH_MAP_POLICY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<Ptr<Phi>, Ptr<Phi>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<Ptr<Phi>, Ptr<Phi>>>() - 1) as u16,
    destroy_slot: Some(RawHashSetPhiFlatHashMapPolicy::destroy_slot_fn_impl_plain_phi),
});

pub static R_P_OBJECT_FIELD: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<ObjectField, Key>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<ObjectField, Key>>() - 1) as u16,
    destroy_slot: Some(RawHashSetKey::destroy_slot_fn_impl_plain_key),
});

pub static R_P_BLOCK_INDEX: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<BlockIndex, OptionalVariable>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<BlockIndex, OptionalVariable>>() - 1) as u16,
    destroy_slot: Some(RawHashSetVariable::destroy_slot_fn_impl_plain_variable),
});

pub static R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_7: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>>() - 1) as u16,
    destroy_slot: Some(RawHashSetValueType::destroy_slot_fn_impl_plain_value_type),
});

pub static R_P_LOAD_TAGGED_FIELD: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<Ptr<LoadTaggedField>, Ptr<ValueNode>>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<Ptr<LoadTaggedField>, Ptr<ValueNode>>>() - 1) as u16,
    destroy_slot: Some(RawHashSetValueNodeLoadTaggedField::destroy_slot_fn_impl_plain_value_node),
});

pub static R_P_PHI_FLAT_HASH_SET_POLICY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<Ptr<Phi>>() as u32,
    slot_align_mask: (align_of::<Ptr<Phi>>() - 1) as u16,
    destroy_slot: Some(RawHashSetPhiFlatHashSetPolicy::destroy_slot_fn_impl_plain_phi),
});

pub static R_P_BASIC_BLOCK_FLAT_HASH_SET_POLICY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy { slot_size: size_of::<Ptr<BasicBlock>>() as u32, slot_align_mask: (align_of::<Ptr<BasicBlock>>() - 1) as u16, destroy_slot: Some(RawHashSetBasicBlockBasicBlockFlatHashSetPolicy::destroy_slot_fn_impl_plain_basic_block_basic_block_flat_hash_set_policy) });

pub static R_P_VALUE_NODE_FLAT_HASH_SET_POLICY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<Ptr<ValueNode>>() as u32,
    slot_align_mask: (align_of::<Ptr<ValueNode>>() - 1) as u16,
    destroy_slot: Some(RawHashSetValueNodeValueNodeFlatHashSetPolicy::destroy_slot_fn_impl_plain_value_node),
});

pub static R_P_VIRTUAL_OBJECT: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<Ptr<VirtualObject>>() as u32,
    slot_align_mask: (align_of::<Ptr<VirtualObject>>() - 1) as u16,
    destroy_slot: Some(RawHashSetVirtualObject::destroy_slot_fn_impl_plain_virtual_object),
});

pub unsafe fn transfer_n_relocatable_plain_12(
    p0: *mut rt::c_void,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
    p3: usize,
) {
    transfer_n_relocatable::<12>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
}

pub unsafe fn transfer_n_relocatable_plain_16(
    p0: *mut rt::c_void,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
    p3: usize,
) {
    transfer_n_relocatable::<16>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
}

pub unsafe fn transfer_n_relocatable_plain_24(
    p0: *mut rt::c_void,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
    p3: usize,
) {
    transfer_n_relocatable::<24>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
}

pub unsafe fn transfer_n_relocatable_plain_32(
    p0: *mut rt::c_void,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
    p3: usize,
) {
    transfer_n_relocatable::<32>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
}

pub unsafe fn transfer_n_relocatable_plain_48(
    p0: *mut rt::c_void,
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
    p3: usize,
) {
    transfer_n_relocatable::<48>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
}

pub unsafe fn transfer_n_relocatable_plain_4(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
    transfer_n_relocatable::<4>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
}

impl RawHashSetIteratorHeapObject {
    /// PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>> {
        self.assert_is_full(c"operator->".p());
        self.deref::<pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>()
    }
}

impl raw_hash_set_iterator<FlatHashSetPolicy<i32>, i32> {
    /// PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn post_inc(&self, p1: i32) -> Self {
        let tmp = *self;
        self.inc();
        tmp
    }
}

rt::leads!(RawHashSetIteratorBasePage => pair<Ptr<BasePage>, isize>, |this| this.arrow::<pair<Ptr<BasePage>, isize>, FlatHashMapPolicy<Ptr<BasePage>, isize>>());

rt::leads!(RawHashSetIteratorHash<FlatHashMapPolicyTypedSlots, HashMutablePage, MapSlotTypeTypedSlots> => PairMutablePage, |this| this.arrow::<PairMutablePage, FlatHashMapPolicyTypedSlots>());

rt::leads!(RawHashSetIteratorHeapObject => pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>, |this| this.arrow());

impl RawHashSetConstIteratorStringTagged {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.inner.unchecked_equals(b.inner) }
}

impl RawHashSetConstIteratorWasmCodePointer {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> Ptr<pair<WasmCodePointer, u32>> {
        self.inner.unchecked_deref::<pair<WasmCodePointer, u32>>()
    }
}

impl RawHashSetConstIteratorPhiFlatHashMapPolicyValueNode {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> Ptr<pair<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>> {
        self.inner.unchecked_deref()
    }
}

impl RawHashSetConstIteratorHeapObject {
    #[inline]
    pub unsafe fn slot(self) -> Ptr<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>> {
        self.inner.slot()
    }
}

impl EmplaceDecomposable<RawHashSetOpIndexSnapshotTableKey> {
    #[inline]
    pub unsafe fn call_memory_address(
        &self,
        key: Ptr<MemoryAddress>,
        args: Ptr<MemoryAddress>,
        args_2: Ptr<SnapshotTableKeyOpIndex>,
    ) -> pair<RawHashSetIteratorMemoryAddress, bool> {
        let res = self.s.find_or_prepare_insert_memory_address(key);
        if res.second {
            self.s.emplace_at::<MemoryAddress, SnapshotTableKeyOpIndex, _, _>(res.first, args, args_2);
        }
        pair::with_u1(self.s.non_iterable_iterator_at_slot(res.first), res.second)
    }
}

impl EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>> {
    #[inline]
    pub unsafe fn call_heap_object_header(
        &self,
        key: Ptr<Ptr<HeapObjectHeader>>,
        args: Ptr<Ptr<HeapObjectHeader>>,
    ) -> PairRawHashSetIteratorBool_2 {
        let res = self.s.find_or_prepare_insert_heap_object_header(key);
        if res.second {
            self.s.emplace_at::<Ptr<Ptr<HeapObjectHeader>>, _>(res.first, *args);
        }
        PairRawHashSetIteratorBool_2::with_u1(self.s.non_iterable_iterator_at_slot(res.first), res.second)
    }

    #[inline]
    pub unsafe fn call_heap_object_header_move(
        &self,
        key: Ptr<Ptr<HeapObjectHeader>>,
        args: Ptr<Ptr<HeapObjectHeader>>,
    ) -> PairRawHashSetIteratorBool_2 {
        let res = self.s.find_or_prepare_insert_heap_object_header_2(key);
        if res.second {
            self.s.emplace_at::<Ptr<HeapObjectHeader>, _>(res.first, *args);
        }
        PairRawHashSetIteratorBool_2::with_u1(self.s.non_iterable_iterator_at_slot(res.first), res.second)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InsertSlot {
    pub s: Ptr<raw_hash_set_2<FlatHashSetPolicy<i32>>>,
    /// Constructed slot. Either moved into place or destroyed.
    pub slot: Ptr<i32>,
}

impl InsertSlot {
    #[inline]
    pub unsafe fn call(&self, key: Ptr<i32>, p2: Ptr<i32>) -> PairRawHashSetIteratorBool_7 {
        let res = self.s.find_or_prepare_insert::<_, i32, Hash<i32>>(key);
        if res.second {
            self.s.transfer::<i32, i32>(res.first, self.slot);
        }
        PairRawHashSetIteratorBool_7::with_u1(self.s.non_iterable_iterator_at_slot(res.first), res.second)
    }
}

impl RawHashSetBasePage {
    /// Whether this table is in SOO mode or non-SOO mode.
    #[inline]
    pub unsafe fn is_soo(&self) -> bool {
        Self::soo_enabled::<map_slot_type<Ptr<BasePage>, isize>>() && self.maybe_invalid_capacity().is_small()
    }

    #[inline]
    pub unsafe fn is_full_soo(&self) -> bool { self.is_soo() && !self.empty_when_small() }

    #[inline(never)]
    pub unsafe fn new_move(that: Ptr<Self>) -> Self {
        let this = Self {
            common: if common_policy_traits::<FlatHashMapPolicy<Ptr<BasePage>, isize>>::transfer_uses_memcpy::<true>()
                || !that.is_full_soo()
            {
                *that.common_mut()
            } else {
                CommonFields::new_full_soo_tag_t(
                    full_soo_tag_t { _empty: 0 },
                    that.common_mut().soo_has_tried_sampling(),
                )
            },
            _of: PhantomData,
        };
        _ = *that.hash_ref_mut();
        _ = *that.eq_ref_mut();
        _ = *that.char_alloc_ref();
        *that.common_mut().m() = CommonFields::create_default_no_soo_enabled();
        this
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        slot: Ptr<map_slot_type<Ptr<BasePage>, isize>>,
        args: Ptr<Ptr<BasePage>>,
        args_2: Ptr<isize>,
    ) {
        let mut alloc_ = allocator::<pair<Ptr<BasePage>, isize>>::new(*self.char_alloc_ref());
        common_policy_traits::construct_3::<_, Ptr<Ptr<BasePage>>, isize, _, _>(alloc_.p(), slot, args, args_2);
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_base_page(
        &self,
        key: Ptr<Ptr<BasePage>>,
    ) -> pair<Ptr<map_slot_type<Ptr<BasePage>, isize>>, bool> {
        if !self.empty_when_small() {
            let a = self.single_slot::<map_slot_type<Ptr<BasePage>, isize>>();
            if self.equal_to::<Ptr<BasePage>, _, _, HashEqEq<Ptr<BasePage>>, pair<Ptr<BasePage>, isize>, FlatHashMapPolicy<Ptr<BasePage>, isize>, FlatHashMapPolicyBase>(*key, a) {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<BasePage>, isize>>(), false);
            }
        }
        let mut hash_key: HashKeyBasePage = {
            let mut v = rt::room!(HashKeyBasePage);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<Ptr<BasePage>, isize>>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBasePage::get_hash_plain_base_page),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn eq_ref_mut(&self) -> Ptr<HashEqEq<Ptr<BasePage>>> { self.common.p().cast() }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl_base_page(set: Ptr<rt::c_void>, slot: Ptr<rt::c_void>) {}

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl_base_page(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashMapPolicy<Ptr<BasePage>, isize>>::destroy_is_trivial_allocator() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl_plain)
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            pair<Ptr<BasePage>, isize>,
            FlatHashMapPolicyBase,
            FlatHashMapPolicy<Ptr<BasePage>, isize>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }

    #[inline]
    pub unsafe fn get_dtor_policy_base_page() -> Ptr<DtorPolicy> { DtorPolicy::get_trivial_destruct_ref::<16, 8>() }
}

impl RawHashSetJSObject {
    #[inline]
    pub unsafe fn is_soo(&self) -> bool {
        Self::soo_enabled::<TaggedUnion<UnionCppGCManagedBase>>() && self.maybe_invalid_capacity().is_small()
    }

    #[inline]
    pub unsafe fn is_full_soo(&self) -> bool { self.is_soo() && !self.empty_when_small() }

    #[inline(never)]
    pub unsafe fn new_move(that: Ptr<Self>) -> Self {
        let this = Self {
            common:
                if common_policy_traits::<FlatHashSetPolicy<TaggedUnion<UnionCppGCManagedBase>>>::transfer_uses_memcpy::<
                    true,
                >() || !that.is_full_soo()
                {
                    *that.common_mut()
                } else {
                    CommonFields::new_full_soo_tag_t(
                        full_soo_tag_t { _empty: 0 },
                        that.common_mut().soo_has_tried_sampling(),
                    )
                },
            _of: PhantomData,
        };
        _ = *that.hash_ref_mut();
        _ = *that.eq_ref_mut();
        _ = *that.char_alloc_ref();
        *that.common_mut().m() = CommonFields::create_default_soo_enabled();
        this
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_cpp_gc_managed_base(
        &self,
        key: Ptr<Tagged<CppGCManagedBase>>,
    ) -> pair<Ptr<TaggedUnion<UnionCppGCManagedBase>>, bool> {
        let mut slot = self.single_slot::<TaggedUnion<UnionCppGCManagedBase>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<_, _, TaggedUnion<UnionCppGCManagedBase>>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyCppGCManagedBase = {
            let mut v = rt::room!(HashKeyCppGCManagedBase);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<TaggedUnion<UnionCppGCManagedBase>>(
            grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCppGCManagedBase::get_hash_plain_cpp_gc_managed_base),
                force_sampling,
            ),
        );
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_cpp_heap_external_object(
        &self,
        key: Ptr<Tagged<CppHeapExternalObject>>,
    ) -> pair<Ptr<TaggedUnion<UnionCppGCManagedBase>>, bool> {
        let mut slot = self.single_slot::<TaggedUnion<UnionCppGCManagedBase>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<_, _, TaggedUnion<UnionCppGCManagedBase>>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyCppHeapExternalObject = {
            let mut v = rt::room!(HashKeyCppHeapExternalObject);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<TaggedUnion<UnionCppGCManagedBase>>(
            grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCppHeapExternalObject::get_hash_plain_cpp_heap_external_object),
                force_sampling,
            ),
        );
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_external_string(
        &self,
        key: Ptr<Tagged<ExternalString>>,
    ) -> pair<Ptr<TaggedUnion<UnionCppGCManagedBase>>, bool> {
        let mut slot = self.single_slot::<TaggedUnion<UnionCppGCManagedBase>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<_, _, TaggedUnion<UnionCppGCManagedBase>>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyExternalString = {
            let mut v = rt::room!(HashKeyExternalString);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<TaggedUnion<UnionCppGCManagedBase>>(
            grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyExternalString::get_hash_plain_external_string),
                force_sampling,
            ),
        );
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_js_object(
        &self,
        key: Ptr<Tagged<JSObject>>,
    ) -> pair<Ptr<TaggedUnion<UnionCppGCManagedBase>>, bool> {
        let mut slot = self.single_slot::<TaggedUnion<UnionCppGCManagedBase>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<_, _, TaggedUnion<UnionCppGCManagedBase>>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyJSObject = {
            let mut v = rt::room!(HashKeyJSObject);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<TaggedUnion<UnionCppGCManagedBase>>(
            grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyJSObject::get_hash_plain_js_object),
                force_sampling,
            ),
        );
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn eq_ref_mut(&self) -> Ptr<KeyEqualSafe> { self.common.p().cast() }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            TaggedUnion<UnionCppGCManagedBase>,
            TaggedUnion<UnionCppGCManagedBase>,
            FlatHashSetPolicy<TaggedUnion<UnionCppGCManagedBase>>,
            TaggedUnion<UnionCppGCManagedBase>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetBasicBlockBasicBlockFlatHashMapPolicy {
    #[inline]
    pub unsafe fn construct_with_reservation_size_basic_block(
        &self,
        reservation_size: usize,
        hash: HashEqHash<Ptr<BasicBlock>>,
        eq: HashEqEq<Ptr<BasicBlock>>,
        alloc_: ZoneAllocator<pair<Ptr<BasicBlock>, Ptr<BasicBlock>>>,
    ) {
        self.m().common = CommonFields::create_default_no_soo_enabled();
        self.m().alloc_ = ZoneAllocator::<i8>::from_other(alloc_);
        if reservation_size > Self::default_capacity::<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>() {
            reserve_table_to_fit_new_size(
                self.common_mut(),
                Self::get_policy_functions_basic_block(),
                reservation_size,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.destructor_impl(); }

    #[inline]
    pub unsafe fn destructor_impl(&self) {
        if swisstable_generations_enabled() && self.maybe_invalid_capacity().is_moved_from() {
            return;
        }
        if self.capacity() == 0 {
            return;
        }
        destruct_with_dealloc_and_alloc_no_soo_enabled(
            self.common_mut(),
            Self::get_dtor_policy_basic_block(),
            Self::get_dealloc_backing_array_fn(),
            self.char_alloc_ref_mut().cast(),
        );
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_basic_block_flat_hash_map_policy(
        &self,
        key: Ptr<Ptr<BasicBlock>>,
    ) -> pair<Ptr<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>, bool> {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BasicBlock>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>(),
            ) {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>(), false);
            }
        }
        let mut hash_key: HashKeyBasicBlock = {
            let mut v = rt::room!(HashKeyBasicBlock);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBasicBlock::get_hash_plain_basic_block),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_basic_block_flat_hash_map_policy_2(
        &self,
        key: Ptr<Ptr<BasicBlock>>,
    ) -> pair<Ptr<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>, bool> {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BasicBlock>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>(),
            ) {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>(), false);
            }
        }
        let mut hash_key: HashKeyBasicBlock = {
            let mut v = rt::room!(HashKeyBasicBlock);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions_basic_block(),
                hash_key.p().cast(),
                Some(HashKeyBasicBlock::get_hash_plain_basic_block_2),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_flat_hash_map_policy(
        &self,
        key: Ptr<BasicBlock>,
    ) -> pair<Ptr<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>, bool> {
        self.prefetch_heap_block();
        let hash = self.hash_of::<Ptr<BasicBlock>, _>(key);
        let cap = self.capacity();
        let seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = raw_hash_set::h2(hash);
        let ctrl = self.control();
        let slot_array = self.slot_array::<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>(cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(seq.offset()));
            prefetch_to_local_cache(slot_array.add(seq.offset()).cast());
            // Predict one iteration (common case for insert-hit).
            let match_ = g.match_(h2);
            if match_.to_bool() {
                loop {
                    let slot = slot_array.add(seq.offset_with_usize(match_.deref() as usize));
                    if self.equal_to::<Ptr<BasicBlock>, _, _, ()>(key, slot) {
                        return pair::with_u1(slot, false);
                    }
                    if !match_.inc().to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.mask_empty();
            if mask_empty.to_bool() {
                let target_group_offset = seq.offset();
                let slot: Ptr<rt::c_void> = if swisstable_generations_enabled() {
                    prepare_insert_large_generations_enabled(
                        self.common_mut(),
                        Self::get_policy_functions_basic_block(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        FunctionRef::<unsafe fn(usize, usize) -> usize>::from_hash_eq_hash_4(Ptr::to(&mut {
                            let mut v = rt::room!(HashKeyBasicBlock);
                            _ = *self.hash_ref_mut();
                            v.key = key;
                            v
                        })),
                    )
                } else {
                    prepare_insert_large(
                        self.common_mut(),
                        Self::get_policy_functions_basic_block(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::with_u1(Self::to_slot(slot), true);
            }
            seq.next();
        }
    }

    /// Attempts to find `key` in the table; if it isn't found, returns an iterator
    /// where the value can be inserted into, with the control byte already set to
    /// `key`'s H2. Returns a bool indicating whether an insertion can take place.
    #[inline]
    pub unsafe fn find_or_prepare_insert_basic_block_flat_hash_map_policy(
        &self,
        key: Ptr<Ptr<BasicBlock>>,
    ) -> pair<Ptr<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>, bool> {
        if self.is_small() {
            self.find_or_prepare_insert_small_basic_block_flat_hash_map_policy(key)
        } else {
            self.find_or_prepare_insert_large::<_, map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>, Ptr<BasicBlock>, ()>(*key)
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_basic_block_flat_hash_map_policy_2(
        &self,
        key: Ptr<Ptr<BasicBlock>>,
    ) -> pair<Ptr<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>, bool> {
        if self.is_small() {
            self.find_or_prepare_insert_small_basic_block_flat_hash_map_policy_2(key)
        } else {
            self.find_or_prepare_insert_large_flat_hash_map_policy(*key)
        }
    }

    pub unsafe fn destroy_slot_fn_impl_plain_basic_block_basic_block_flat_hash_map_policy(
        p0: *mut rt::c_void,
        p1: *mut rt::c_void,
    ) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn destroy_slot_fn_impl_plain_basic_block_basic_block_flat_hash_map_policy_2(
        p0: *mut rt::c_void,
        p1: *mut rt::c_void,
    ) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_basic_block_basic_block_flat_hash_map_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_basic_block_basic_block_flat_hash_map_policy_2(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }

    #[inline]
    pub unsafe fn get_dtor_policy_basic_block() -> Ptr<DtorPolicy> { DtorPolicy::get_ref_basic_block() }

    #[inline]
    pub unsafe fn get_policy_functions_basic_block() -> Ptr<PolicyFunctions> {
        GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_FLAT_HASH_MAP_POLICY.p()
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<i32>> {
    #[inline]
    pub unsafe fn construct_copy(&self, that: Ptr<Self>) {
        self.construct(
            that,
            allocator_traits::select_on_container_copy_construction(allocator::<i32>::new(*that.char_alloc_ref())),
        );
    }

    #[inline]
    pub unsafe fn construct(&self, that: Ptr<Self>, a: allocator<i32>) {
        self.construct_with_reservation_size::<_, _, true>(
            0,
            *that.hash_ref::<Hash<i32>>(),
            *that.eq_ref::<equal_to<i32>>(),
            a,
        );
        copy(self.common_mut(), Self::get_policy_functions(), that.common(), Some(Self::copy_slot_fn_plain));
    }

    /// Moves elements from `src` into `this`.
    /// If the element already exists in `this`, it is left unmodified in `src`.
    #[inline]
    pub unsafe fn merge_mut(&self, src: Ptr<Self>) {
        // NOLINT
        // Returns whether insertion took place.
        let insert_slot = move |src_slot: Ptr<i32>| {
            hash_policy_traits::<FlatHashSetPolicy<i32>>::apply::<
                InsertSlot,
                Ptr<i32>,
                Ptr<InsertSlot>,
                _,
                PairRawHashSetIteratorBool_7,
                FlatHashSetPolicy<i32>,
                (),
            >(
                Ptr::to(&mut InsertSlot { s: self.p(), slot: src_slot }),
                common_policy_traits::<FlatHashSetPolicy<i32>>::element::<_, i32, FlatHashSetPolicy<i32>>(src_slot),
            )
            .second
        };
        if src.is_small() {
            if src.empty_when_small() {
                return;
            }
            if insert_slot(src.single_slot::<i32>()) {
                src.erase_meta_only_small::<i32>();
            }
            return;
        }
        let mut it = src.begin_mut::<i32>();
        let e = src.end_mut::<i32>();
        while ne_2(it.p(), e.p()) {
            let next = iterator::next(it, 1);
            if insert_slot(it.slot()) {
                src.erase_meta_only_large(raw_hash_set_const_iterator::new(it));
            }
            it = next;
        }
    }

    #[inline]
    pub unsafe fn merge(&self, src: Ptr<Self>) {
        // NOLINT
        self.merge_mut(src);
    }

    #[inline]
    pub unsafe fn char_alloc_ref(&self) -> Ptr<allocator<i8>> { self.common.p().cast() }

    #[inline]
    pub unsafe fn copy_slot_fn(set: Ptr<rt::c_void>, dst: Ptr<rt::c_void>, src: Ptr<rt::c_void>) {
        // TODO(b/413598253): type erase for trivially copyable types via
        // PolicyTraits.
        set.cast::<Self>().construct_ptr::<Ptr<i32>, _>(
            Self::to_slot::<i32>(dst),
            *common_policy_traits::<FlatHashSetPolicy<i32>>::element::<i32, i32, FlatHashSetPolicy<i32>>(src.cast()),
        );
    }

    pub unsafe fn copy_slot_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *const rt::c_void) {
        Self::copy_slot_fn(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_i32_flat_hash_set_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<i32, Hash<i32>, i32, ()>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetBlockIndex {
    #[inline]
    pub unsafe fn assign_move(&self, that: Ptr<Self>) -> Ptr<Self> {
        // TODO(sbenza): We should only use the operations from the noexcept clause
        // to make sure we actually adhere to that contract.
        // NOLINTNEXTLINE: not returning *this for performance.
        self.move_assign(that, rt::zeroed!(false_type))
    }

    /// This overload kicks in when the argument is an rvalue of insertable and
    /// decomposable type other than init_type.
    ///
    ///   flat_hash_map<std::string, int> m;
    ///   m.insert(std::make_pair("abc", 42));
    #[inline]
    pub unsafe fn insert(
        &self,
        value: Ptr<pair<OpIndex, BlockIndex>>,
    ) -> pair<RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex, bool> {
        self.emplace_2::<pair<OpIndex, BlockIndex>, _, map_slot_type<OpIndex, BlockIndex>>(value)
    }

    #[inline]
    pub unsafe fn reserve(&self, n: usize) {
        if n > Self::default_capacity::<map_slot_type<OpIndex, BlockIndex>>() {
            reserve_table_to_fit_new_size(self.common_mut(), Self::get_policy_functions(), n);
        }
    }

    /// Casting directly from e.g. char* to slot_type* can cause compilation errors
    /// on objective-C. This function converts to void* first, avoiding the issue.
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<OpIndex, BlockIndex>> { buf.cast() }

    /// Requires that lhs does not have a full SOO slot.
    #[inline]
    pub unsafe fn move_common(
        rhs_is_full_soo: bool,
        rhs_alloc: Ptr<ZoneAllocator<i8>>,
        lhs: Ptr<CommonFields>,
        rhs: Ptr<CommonFields>,
    ) {
        if common_policy_traits::<FlatHashMapPolicy<OpIndex, BlockIndex>>::transfer_uses_memcpy::<true>()
            || !rhs_is_full_soo
        {
            *lhs.m() = *rhs;
        } else {
            lhs.move_non_heap_or_soo_fields(rhs);
            common_policy_traits::<FlatHashMapPolicy<OpIndex, BlockIndex>>::transfer::<
                _,
                _,
                FlatHashMapPolicy<OpIndex, BlockIndex>,
                true,
            >(rhs_alloc, Self::to_slot(lhs.soo_data_mut()), Self::to_slot(rhs.soo_data_mut()));
        }
    }

    #[inline]
    pub unsafe fn assign_impl(&self, that: Ptr<Self>) -> Ptr<Self> {
        // We don't bother checking for this/that aliasing. We just need to avoid
        // breaking the invariants in that case.
        self.destructor_impl();
        Self::move_common(
            that.is_full_soo::<map_slot_type<OpIndex, BlockIndex>>(),
            that.char_alloc_ref_mut(),
            self.common_mut(),
            that.common_mut(),
        );
        self.hash_ref_mut().assign(*that.hash_ref_mut());
        self.eq_ref_mut().assign(*that.eq_ref_mut());
        *that.common_mut().m() = CommonFields::create_default_soo_enabled();
        self.p()
    }

    #[inline]
    pub unsafe fn move_elements_allocs_unequal(&self, that: Ptr<Self>) -> Ptr<Self> {
        let size = that.size();
        if size == 0 {
            return self.p();
        }
        self.reserve(size);
        let it = that.begin_mut::<map_slot_type<OpIndex, BlockIndex>>();
        while ne(it.p(), Ptr::to(&mut that.end_mut::<map_slot_type<OpIndex, BlockIndex>>())) {
            self.insert(common_policy_traits::<FlatHashMapPolicy<OpIndex, BlockIndex>>::element::<
                _,
                pair<OpIndex, BlockIndex>,
                FlatHashMapPolicy<OpIndex, BlockIndex>,
            >(it.slot()));
            it.inc();
        }
        if !that.is_soo::<map_slot_type<OpIndex, BlockIndex>>() {
            unregister_and_dealloc_backing_array(
                that.common_mut(),
                Self::get_dtor_policy(),
                Self::get_dealloc_backing_array_fn_2(),
                that.char_alloc_ref_mut().cast(),
            );
        }
        *that.common_mut().m() = CommonFields::create_default_soo_enabled();
        self.p()
    }

    #[inline]
    pub unsafe fn move_assign(&self, that: Ptr<Self>, p2: false_type) -> Ptr<Self> {
        if (*self.char_alloc_ref_mut()).eq(*that.char_alloc_ref_mut()) {
            return self.assign_impl(that);
        }
        // Aliasing can't happen here because allocs would compare equal above.
        self.destructor_impl();
        // destructor_impl() leaves common() pointing at the freed backing array
        // (or at the stale small-table state), so reset it to the default state
        // before re-inserting elements.
        *self.common_mut().m() = CommonFields::create_default_soo_enabled();
        // We can't take over that's memory so we need to move each element.
        // While moving elements, this should have that's hash/eq so copy hash/eq
        // before moving elements.
        self.hash_ref_mut().assign(*that.hash_ref_mut());
        self.eq_ref_mut().assign(*that.eq_ref_mut());
        self.move_elements_allocs_unequal(that)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo(
        &self,
        key: Ptr<OpIndex>,
    ) -> pair<Ptr<map_slot_type<OpIndex, BlockIndex>>, bool> {
        let mut slot = self.single_slot::<map_slot_type<OpIndex, BlockIndex>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<OpIndex, _, _, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyOpIndex = {
            let mut v = rt::room!(HashKeyOpIndex);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyOpIndex::get_hash_plain_op_index),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn destroy_slot_fn_impl_plain_block_index(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_block_index(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<OpIndex, BlockIndex>, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetObjectHasher {
    #[inline]
    pub unsafe fn end(&self) -> RawHashSetConstIteratorStringTagged {
        RawHashSetConstIteratorStringTagged::new(self.end_mut::<Tagged<String>>())
    }

    #[inline]
    pub unsafe fn find_string(&self, key: Ptr<Tagged<String>>) -> RawHashSetConstIteratorStringTagged {
        RawHashSetConstIteratorStringTagged::new(self.find::<_, Tagged<String>, Tagged<String>>(key))
    }

    #[inline]
    pub unsafe fn contains(&self, key: Ptr<Tagged<String>>) -> bool {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !self.find_string(key).unchecked_equals(self.end())
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_string(
        &self,
        key: Ptr<Tagged<String>>,
    ) -> pair<Ptr<Tagged<String>>, bool> {
        let mut slot = self.single_slot::<Tagged<String>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<_, _, Tagged<String>>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyStringTagged = {
            let mut v = rt::room!(HashKeyStringTagged);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<Tagged<String>>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyStringTagged::get_hash_plain_string_tagged),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            Tagged<String>,
            Tagged<String>,
            FlatHashSetPolicy<Tagged<String>>,
            Tagged<String>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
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
        &self,
        value: Ptr<Ptr<Phi>>,
    ) -> pair<RawHashSetIteratorValueNodeFlatHashSetPolicy, bool> {
        self.emplace_2::<Ptr<Ptr<Phi>>, _, Ptr<ValueNode>>(value)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo(&self, key: Ptr<Ptr<Phi>>) -> pair<Ptr<Ptr<ValueNode>>, bool> {
        let mut slot = self.single_slot::<Ptr<ValueNode>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<Ptr<Phi>, _, _, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyPhi_2 = {
            let mut v = rt::room!(HashKeyPhi_2);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyPhi_2::get_hash_plain_phi),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_value_node(
        &self,
        key: Ptr<Ptr<ValueNode>>,
    ) -> pair<Ptr<Ptr<ValueNode>>, bool> {
        let mut slot = self.single_slot::<Ptr<ValueNode>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<Ptr<ValueNode>, _, _, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyValueNode = {
            let mut v = rt::room!(HashKeyValueNode);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyValueNode::get_hash_plain_value_node),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn destroy_slot_fn_impl_plain_value_node(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashSetPolicy<Ptr<ValueNode>>>::destroy_is_trivial() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl_plain_value_node)
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_value_node(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<Ptr<ValueNode>, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>> {
    /// This overload kicks in when the argument is an rvalue of init_type. Its
    /// purpose is to handle brace-init-list arguments.
    ///
    ///   flat_hash_map<std::string, int> s;
    ///   s.insert({"abc", 42});
    #[inline]
    pub unsafe fn insert_heap_object_header(&self, mut value: Ptr<HeapObjectHeader>) -> PairRawHashSetIteratorBool_2 {
        self.emplace(value.p())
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
    pub unsafe fn emplace(&self, args: Ptr<Ptr<HeapObjectHeader>>) -> PairRawHashSetIteratorBool_2 {
        hash_policy_traits::<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>::apply_heap_object_header_move(
            Ptr::to(&mut EmplaceDecomposable::<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>> {
                s: self.p(),
            }),
            args,
        )
    }

    #[inline]
    pub unsafe fn assign_impl(&self, that: Ptr<Self>) -> Ptr<Self> {
        // We don't bother checking for this/that aliasing. We just need to avoid
        // breaking the invariants in that case.
        self.destructor_impl_2();
        Self::move_common::<true, Ptr<HeapObjectHeader>>(
            that.is_full_soo::<Ptr<HeapObjectHeader>>(),
            that.char_alloc_ref_mut(),
            self.common_mut(),
            that.common_mut(),
        );
        copy_alloc(self.char_alloc_ref_mut(), that.char_alloc_ref_mut(), rt::zeroed!(false_type));
        *that.common_mut().m() = CommonFields::create_default_soo_enabled();
        self.p()
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_heap_object_header(
        &self,
        key: Ptr<Ptr<HeapObjectHeader>>,
    ) -> pair<Ptr<Ptr<HeapObjectHeader>>, bool> {
        let mut slot = self.single_slot::<Ptr<HeapObjectHeader>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self
            .equal_to::<Ptr<HeapObjectHeader>, _, _, HashEqEq<Ptr<HeapObjectHeader>>, Ptr<HeapObjectHeader>, ()>(
                *key, slot,
            )
        {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyHeapObjectHeader = {
            let mut v = rt::room!(HashKeyHeapObjectHeader);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<HeapObjectHeader>>>();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<Ptr<HeapObjectHeader>>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyHeapObjectHeader::get_hash_plain_heap_object_header),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_heap_object_header_2(
        &self,
        key: Ptr<Ptr<HeapObjectHeader>>,
    ) -> pair<Ptr<Ptr<HeapObjectHeader>>, bool> {
        let mut slot = self.single_slot::<Ptr<HeapObjectHeader>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self
            .equal_to::<Ptr<HeapObjectHeader>, _, _, HashEqEq<Ptr<HeapObjectHeader>>, Ptr<HeapObjectHeader>, ()>(
                *key, slot,
            )
        {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyHeapObjectHeader = {
            let mut v = rt::room!(HashKeyHeapObjectHeader);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<HeapObjectHeader>>>();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<Ptr<HeapObjectHeader>>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyHeapObjectHeader::get_hash_plain_heap_object_header_2),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_heap_object_header_3(
        &self,
        key: Ptr<Ptr<HeapObjectHeader>>,
    ) -> pair<Ptr<Ptr<HeapObjectHeader>>, bool> {
        let mut slot = self.single_slot::<Ptr<HeapObjectHeader>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self
            .equal_to::<Ptr<HeapObjectHeader>, _, _, HashEqEq<Ptr<HeapObjectHeader>>, Ptr<HeapObjectHeader>, ()>(
                *key, slot,
            )
        {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyHeapObjectHeader = {
            let mut v = rt::room!(HashKeyHeapObjectHeader);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<HeapObjectHeader>>>();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<Ptr<HeapObjectHeader>>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions_heap_object_header(),
            hash_key.p().cast(),
            Some(HashKeyHeapObjectHeader::get_hash_plain_heap_object_header_3),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_heap_object_header_flat_hash_set_policy(
        &self,
        key: Ptr<Ptr<HeapObjectHeader>>,
    ) -> pair<Ptr<Ptr<HeapObjectHeader>>, bool> {
        self.find_or_prepare_insert_soo_heap_object_header_2(key)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_heap_object_header_flat_hash_set_policy_2(
        &self,
        key: Ptr<Ptr<HeapObjectHeader>>,
    ) -> pair<Ptr<Ptr<HeapObjectHeader>>, bool> {
        self.find_or_prepare_insert_soo_heap_object_header_3(key)
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_heap_object_header(
        &self,
        key: Ptr<HeapObjectHeader>,
    ) -> pair<Ptr<Ptr<HeapObjectHeader>>, bool> {
        self.prefetch_heap_block();
        let hash = self.hash_of::<Ptr<HeapObjectHeader>, _, HashEqHash<Ptr<HeapObjectHeader>>>(key);
        let cap = self.capacity();
        let seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = raw_hash_set::h2(hash);
        let ctrl = self.control();
        let slot_array = self.slot_array::<Ptr<HeapObjectHeader>>(cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(seq.offset()));
            prefetch_to_local_cache(slot_array.add(seq.offset()).cast());
            // Predict one iteration (common case for insert-hit).
            let match_ = g.match_(h2);
            if match_.to_bool() {
                loop {
                    let slot = slot_array.add(seq.offset_with_usize(match_.deref() as usize));
                    if self.equal_to::<Ptr<HeapObjectHeader>, _, _, HashEqEq<Ptr<HeapObjectHeader>>, Ptr<HeapObjectHeader>, ()>(key, slot) {
                        return pair::with_u1(slot, false);
                    }
                    if !match_.inc().to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.mask_empty();
            if mask_empty.to_bool() {
                let target_group_offset = seq.offset();
                let slot: Ptr<rt::c_void> = if swisstable_generations_enabled() {
                    prepare_insert_large_generations_enabled(
                        self.common_mut(),
                        Self::get_policy_functions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        FunctionRef::<unsafe fn(usize, usize) -> usize>::from_hash_eq_hash(Ptr::to(&mut {
                            let mut v = rt::room!(HashKeyHeapObjectHeader);
                            _ = *self.hash_ref_mut::<HashEqHash<Ptr<HeapObjectHeader>>>();
                            v.key = key;
                            v
                        })),
                    )
                } else {
                    prepare_insert_large(
                        self.common_mut(),
                        Self::get_policy_functions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::with_u1(Self::to_slot::<Ptr<HeapObjectHeader>>(slot), true);
            }
            seq.next();
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_heap_object_header_2(
        &self,
        key: Ptr<HeapObjectHeader>,
    ) -> pair<Ptr<Ptr<HeapObjectHeader>>, bool> {
        self.prefetch_heap_block();
        let hash = self.hash_of::<Ptr<HeapObjectHeader>, _, HashEqHash<Ptr<HeapObjectHeader>>>(key);
        let cap = self.capacity();
        let seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = raw_hash_set::h2(hash);
        let ctrl = self.control();
        let slot_array = self.slot_array::<Ptr<HeapObjectHeader>>(cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(seq.offset()));
            prefetch_to_local_cache(slot_array.add(seq.offset()).cast());
            // Predict one iteration (common case for insert-hit).
            let match_ = g.match_(h2);
            if match_.to_bool() {
                loop {
                    let slot = slot_array.add(seq.offset_with_usize(match_.deref() as usize));
                    if self.equal_to::<Ptr<HeapObjectHeader>, _, _, HashEqEq<Ptr<HeapObjectHeader>>, Ptr<HeapObjectHeader>, ()>(key, slot) {
                        return pair::with_u1(slot, false);
                    }
                    if !match_.inc().to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.mask_empty();
            if mask_empty.to_bool() {
                let target_group_offset = seq.offset();
                let slot: Ptr<rt::c_void> = if swisstable_generations_enabled() {
                    prepare_insert_large_generations_enabled(
                        self.common_mut(),
                        Self::get_policy_functions_heap_object_header(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        FunctionRef::<unsafe fn(usize, usize) -> usize>::from_hash_eq_hash_2(Ptr::to(&mut {
                            let mut v = rt::room!(HashKeyHeapObjectHeader);
                            _ = *self.hash_ref_mut::<HashEqHash<Ptr<HeapObjectHeader>>>();
                            v.key = key;
                            v
                        })),
                    )
                } else {
                    prepare_insert_large(
                        self.common_mut(),
                        Self::get_policy_functions_heap_object_header(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::with_u1(Self::to_slot::<Ptr<HeapObjectHeader>>(slot), true);
            }
            seq.next();
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_heap_object_header(
        &self,
        key: Ptr<Ptr<HeapObjectHeader>>,
    ) -> pair<Ptr<Ptr<HeapObjectHeader>>, bool> {
        if self.is_small() {
            self.find_or_prepare_insert_small_heap_object_header_flat_hash_set_policy(key)
        } else {
            self.find_or_prepare_insert_large_heap_object_header(*key)
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_heap_object_header_2(
        &self,
        key: Ptr<Ptr<HeapObjectHeader>>,
    ) -> pair<Ptr<Ptr<HeapObjectHeader>>, bool> {
        if self.is_small() {
            self.find_or_prepare_insert_small_heap_object_header_flat_hash_set_policy_2(key)
        } else {
            self.find_or_prepare_insert_large_heap_object_header_2(*key)
        }
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl_2(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>::destroy_is_trivial_allocator() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl_plain)
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_heap_object_header_flat_hash_set_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            Ptr<HeapObjectHeader>,
            HashEqHash<Ptr<HeapObjectHeader>>,
            Ptr<HeapObjectHeader>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_heap_object_header_flat_hash_set_policy_2(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            Ptr<HeapObjectHeader>,
            HashEqHash<Ptr<HeapObjectHeader>>,
            Ptr<HeapObjectHeader>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }

    #[inline]
    pub unsafe fn get_policy_functions_heap_object_header() -> Ptr<PolicyFunctions> {
        GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_FLAT_HASH_SET_POLICY.p()
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<Ptr<HeapObjectHeader>, WrapperInfo>> {
    #[inline]
    pub unsafe fn emplace_heap_object_header(
        &self,
        args: Ptr<Ptr<HeapObjectHeader>>,
        args_2: Ptr<WrapperInfo>,
    ) -> pair<RawHashSetIteratorHeapObjectHeaderWrapperInfo, bool> {
        hash_policy_traits::apply_ptr::<Ptr<WrapperInfo>>(
            Ptr::to(
                &mut EmplaceDecomposable::<raw_hash_set_2<FlatHashMapPolicy<Ptr<HeapObjectHeader>, WrapperInfo>>> {
                    s: self.p(),
                },
            ),
            args,
            args_2,
        )
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_heap_object_header_flat_hash_map_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<Ptr<HeapObjectHeader>, WrapperInfo>,
            HashEqHash<Ptr<HeapObjectHeader>>,
            pair<Ptr<HeapObjectHeader>, WrapperInfo>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetBlockPhis {
    #[inline]
    pub unsafe fn emplace_block(
        &self,
        args: Ptr<Ptr<Block>>,
        args_2: Ptr<BlockPhis>,
    ) -> pair<RawHashSetIteratorBlock, bool> {
        hash_policy_traits::<FlatHashMapPolicy<Ptr<Block>, BlockPhis>>::apply_block(
            Ptr::to(&mut EmplaceDecomposable::<Self> { s: self.p() }),
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<Block>, BlockPhis>> { buf.cast() }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_block(
        &self,
        key: Ptr<Ptr<Block>>,
    ) -> pair<Ptr<map_slot_type<Ptr<Block>, BlockPhis>>, bool> {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Block>, _, _, ()>(*key, self.single_slot::<map_slot_type<Ptr<Block>, BlockPhis>>()) {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<Block>, BlockPhis>>(), false);
            }
        }
        let mut hash_key: HashKeyBlock = {
            let mut v = rt::room!(HashKeyBlock);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBlock::get_hash_plain_block),
            )),
            true,
        )
    }

    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
    }

    pub unsafe fn destroy_slot_fn_impl_plain_block_phis(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_block_phis(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<Ptr<Block>, BlockPhis>, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetHeapObject {
    /// This overload is necessary because otherwise erase<K>(const K&) would be
    /// a better match if non-const iterator is passed as an argument.
    #[inline]
    pub unsafe fn erase(&self, it: RawHashSetIteratorHeapObject) {
        it.assert_is_full(c"erase()".p());
        self.destroy_with_slot(it.slot());
        self.erase_meta_only(RawHashSetConstIteratorHeapObject::new(it));
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        slot: Ptr<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<TaggedHeapObject>>>,
        args_3: Ptr<tuple_0>,
    ) {
        let mut alloc_ = AllocatorHeapObjectTagged::new(*self.char_alloc_ref());
        CommonPolicyTraitsHeapObject::construct_tuple(alloc_.p(), slot, args, args_2, args_3);
    }

    #[inline]
    pub unsafe fn destroy_with_slot(
        &self,
        slot: Ptr<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>,
    ) {
        let mut alloc_ = AllocatorHeapObjectTagged::new(*self.char_alloc_ref());
        CommonPolicyTraitsHeapObject::destroy(alloc_.p(), slot);
    }

    #[inline]
    pub unsafe fn destructor_impl(&self) {
        if swisstable_generations_enabled() && self.maybe_invalid_capacity().is_moved_from() {
            return;
        }
        if self.capacity() == 0 {
            return;
        }
        destruct::<false>(self.common_mut(), Self::get_dtor_policy());
    }

    /// Erases, but does not destroy, the value pointed to by `it`.
    ///
    /// This merely updates the pertinent control byte. This can be used in
    /// conjunction with Policy::transfer to move the object to another place.
    #[inline]
    pub unsafe fn erase_meta_only(&self, it: RawHashSetConstIteratorHeapObject) {
        if self.is_small() {
            self.erase_meta_only_small();
            return;
        }
        self.erase_meta_only_large(it);
    }

    #[inline]
    pub unsafe fn erase_meta_only_small(&self) {
        erase_meta_only_small(
            self.common_mut(),
            Self::soo_enabled::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(),
            size_of::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(),
        );
    }

    #[inline]
    pub unsafe fn erase_meta_only_large(&self, it: RawHashSetConstIteratorHeapObject) {
        // `it` can be non-iterable iterator, so we can't use
        // it.control().
        erase_meta_only_large(
            self.common_mut(),
            rt::ptr_diff(
                it.slot(),
                self.slot_array::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(self.capacity()),
            ) as usize,
            size_of::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(),
        );
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small(&self, key: Ptr<TaggedHeapObject>) -> PairHeapObject {
        if !self.empty_when_small() {
            let a = self.single_slot::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>();
            if self.equal_to::<_, _, pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(*key, a) {
                return PairHeapObject::with_u1(
                    self.single_slot::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(),
                    false,
                );
            }
        }
        let mut hash_key: HashKey<ObjectHasher, TaggedHeapObject, false, 8> = {
            let mut v = rt::room!(HashKey<ObjectHasher, TaggedHeapObject, false, 8>);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairHeapObject::with_u1(
            Self::to_slot::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(
                prepare_insert_small_non_soo(
                    self.common_mut(),
                    Self::get_policy_functions(),
                    hash_key.p().cast(),
                    Some(<HashKey<ObjectHasher, TaggedHeapObject, false, 8>>::get_hash_plain_heap_object),
                ),
            ),
            true,
        )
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
    pub unsafe fn emplace_at(
        &self,
        slot: Ptr<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<TaggedHeapObject>>>,
        args_3: Ptr<tuple_0>,
    ) {
        self.construct(slot, args, args_2, args_3);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: Ptr<rt::c_void>,
        dst: Ptr<rt::c_void>,
        src: Ptr<rt::c_void>,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(src);
        let mut dst_slot = Self::to_slot::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(dst);
        let h = set.cast::<Self>();
        while count > 0 {
            h.transfer::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>, pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: Ptr<rt::c_void>, slot: Ptr<rt::c_void>) {
        let h = set.cast::<Self>();
        h.destroy_with_slot(Self::to_slot::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(slot));
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if CommonPolicyTraitsHeapObject::destroy_is_trivial() { None } else { Some(Self::destroy_slot_fn_impl_plain) }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
            pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
            FlatHashMapPolicyBase,
            pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }

    #[inline]
    pub unsafe fn get_dtor_policy() -> Ptr<DtorPolicy> { DtorPolicy::get_ref::<Self>() }
}

impl raw_hash_set_2<FlatHashMapPolicy<u32, Ptr<HeapEntry>>> {
    #[inline]
    pub unsafe fn reserve(&self, n: usize) {
        if n > Self::default_capacity::<map_slot_type<u32, Ptr<HeapEntry>>>() {
            reserve_table_to_fit_new_size(self.common_mut(), Self::get_policy_functions(), n);
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_u32_flat_hash_map_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<u32, Ptr<HeapEntry>>,
            Hash<u32>,
            pair<u32, Ptr<HeapEntry>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetOpIndexSnapshotTableKey {
    /// The API of find() has one extension: the type of the key argument doesn't
    /// have to be key_type. This is so called heterogeneous key support.
    #[inline]
    pub unsafe fn find_mut_memory_address(&self, key: Ptr<MemoryAddress>) -> RawHashSetIteratorMemoryAddress {
        if self.is_small() {
            return self.find_small_memory_address(key);
        }
        self.find_large::<_, map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>, MemoryAddress, ()>(key)
    }

    /// TODO(b/289225379): consider having a helper class that has the impls for
    /// SOO functionality.
    #[inline(always)]
    pub unsafe fn find_small_memory_address(&self, key: Ptr<MemoryAddress>) -> RawHashSetIteratorMemoryAddress {
        if self.empty_when_small()
            || !self.equal_to::<MemoryAddress, _, _, ()>(
                key,
                self.single_slot::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>(),
            )
        {
            self.end_mut::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>()
        } else {
            self.single_iterator::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>()
        }
    }

    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>> {
        buf.cast()
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_memory_address(
        &self,
        key: Ptr<MemoryAddress>,
    ) -> pair<Ptr<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>, bool> {
        if !self.empty_when_small() {
            if self.equal_to::<MemoryAddress, _, _, ()>(
                key,
                self.single_slot::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>(),
            ) {
                return pair::with_u1(
                    self.single_slot::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>(),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyMemoryAddress = {
            let mut v = rt::room!(HashKeyMemoryAddress);
            _ = *self.hash_ref_mut();
            v.key = key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyMemoryAddress::get_hash_plain_memory_address),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_memory_address(
        &self,
        key: Ptr<MemoryAddress>,
    ) -> pair<Ptr<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>, bool> {
        if self.is_small() {
            self.find_or_prepare_insert_small_memory_address(key)
        } else {
            self.find_or_prepare_insert_large::<_, map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>, MemoryAddress, ()>(key)
        }
    }

    pub unsafe fn destroy_slot_fn_impl_plain_op_index_snapshot_table_key(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_op_index_snapshot_table_key(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>,
            (),
            false,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetHash<FlatHashMapPolicyTypedSlots, HashMutablePage> {
    #[inline]
    pub unsafe fn construct(
        &self,
        slot: Ptr<MapSlotTypeTypedSlots>,
        args: Ptr<Ptr<MutablePage>>,
        args_2: Ptr<unique_ptr<TypedSlots, default_delete<TypedSlots>>>,
    ) {
        let mut alloc_ = allocator::<PairMutablePage>::new(*self.char_alloc_ref());
        common_policy_traits::construct_allocator::<
            Ptr<Ptr<MutablePage>>,
            unique_ptr<TypedSlots, default_delete<TypedSlots>>,
            _,
            _,
        >(alloc_.p(), slot, args, args_2);
    }

    #[inline]
    pub unsafe fn destroy_with_slot(&self, slot: Ptr<MapSlotTypeTypedSlots>) {
        let mut alloc_ = allocator::<PairMutablePage>::new(*self.char_alloc_ref());
        common_policy_traits::<FlatHashMapPolicyTypedSlots>::destroy(alloc_.p(), slot);
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr(&self, slot: Ptr<MapSlotTypeTypedSlots>) -> usize {
        hash_policy_traits::<FlatHashMapPolicyTypedSlots>::apply::<
            HashElement<HashMutablePage, false, 8>,
            Ptr<PairMutablePage>,
            _,
            _,
            _,
            FlatHashMapPolicyBase,
            (),
        >(
            HashElement::<HashMutablePage, false, 8>::new(*self.hash_ref(), self.common().seed().seed()),
            common_policy_traits::<FlatHashMapPolicyTypedSlots>::element::<
                _,
                PairMutablePage,
                FlatHashMapPolicyTypedSlots,
            >(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small(
        &self,
        key: Ptr<Ptr<MutablePage>>,
    ) -> pair<Ptr<MapSlotTypeTypedSlots>, bool> {
        if !self.empty_when_small() {
            let a = self.single_slot::<MapSlotTypeTypedSlots>();
            if self.equal_to::<Ptr<MutablePage>, _, _, HashEqEq<Ptr<MutablePage>>, PairMutablePage, FlatHashMapPolicyTypedSlots, FlatHashMapPolicyBase>(*key, a) {
                return pair::with_u1(self.single_slot::<MapSlotTypeTypedSlots>(), false);
            }
        }
        let mut hash_key: HashKey<HashMutablePage, Ptr<MutablePage>, false, 8> = {
            let mut v = rt::room!(HashKey<HashMutablePage, Ptr<MutablePage>, false, 8>);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<MapSlotTypeTypedSlots>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(<HashKey<HashMutablePage, Ptr<MutablePage>, false, 8>>::get_hash_plain_mutable_page),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: Ptr<rt::c_void>,
        dst: Ptr<rt::c_void>,
        src: Ptr<rt::c_void>,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<MapSlotTypeTypedSlots>(src);
        let mut dst_slot = Self::to_slot::<MapSlotTypeTypedSlots>(dst);
        let h = set.cast::<Self>();
        while count > 0 {
            h.transfer(dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl::<MapSlotTypeTypedSlots>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashMapPolicyTypedSlots>::destroy_is_trivial() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl_plain)
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<(), (), ()>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetPhiPair {
    #[inline]
    pub unsafe fn construct_ptr_ptrrtcvoid(
        &self,
        slot: Ptr<MapSlotTypePhi>,
        args: Ptr<Ptr<BasicBlock>>,
        args_2: Ptr<Ptr<rt::c_void>>,
    ) {
        let mut alloc_ = ZoneAllocator::<PairBasicBlock>::from_other(*self.char_alloc_ref_mut());
        common_policy_traits::<FlatHashMapPolicyPhi>::construct_basic_block(alloc_.p(), slot, args, args_2);
    }

    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<MapSlotTypePhi> { buf.cast() }

    #[inline]
    pub unsafe fn emplace_at_hash_eq_eq(
        &self,
        slot: Ptr<MapSlotTypePhi>,
        args: Ptr<Ptr<BasicBlock>>,
        args_2: Ptr<Ptr<rt::c_void>>,
    ) {
        self.construct_ptr_ptrrtcvoid(slot, args, args_2);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    pub unsafe fn destroy_slot_fn_impl_plain_phi_pair(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_phi_pair(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<MapSlotTypePhi, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetVariable {
    #[inline]
    pub unsafe fn destroy_with_slot(&self, slot: Ptr<map_slot_type<BlockIndex, OptionalVariable>>) {
        let mut alloc_ = ZoneAllocator::<pair<BlockIndex, OptionalVariable>>::from_other(*self.char_alloc_ref_mut());
        common_policy_traits::<FlatHashMapPolicy<BlockIndex, OptionalVariable>>::destroy(alloc_.p(), slot);
    }

    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<BlockIndex, OptionalVariable>> { buf.cast() }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_block_index(
        &self,
        key: Ptr<BlockIndex>,
    ) -> pair<Ptr<map_slot_type<BlockIndex, OptionalVariable>>, bool> {
        if !self.empty_when_small() {
            if self.equal_to::<BlockIndex, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<BlockIndex, OptionalVariable>>(),
            ) {
                return pair::with_u1(self.single_slot::<map_slot_type<BlockIndex, OptionalVariable>>(), false);
            }
        }
        let mut hash_key: HashKeyBlockIndex = {
            let mut v = rt::room!(HashKeyBlockIndex);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBlockIndex::get_hash_plain_block_index),
            )),
            true,
        )
    }

    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl_block_index(set: Ptr<rt::c_void>, slot: Ptr<rt::c_void>) {
        let h = set.cast::<Self>();
        h.destroy_with_slot(Self::to_slot(slot));
    }

    pub unsafe fn destroy_slot_fn_impl_plain_variable(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl_block_index(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_variable(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<BlockIndex, OptionalVariable>, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetI32 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<AstRawString>, i32>> { buf.cast() }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_ast_raw_string(
        &self,
        key: Ptr<Ptr<AstRawString>>,
    ) -> pair<Ptr<map_slot_type<Ptr<AstRawString>, i32>>, bool> {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<AstRawString>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<AstRawString>, i32>>(),
            ) {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<AstRawString>, i32>>(), false);
            }
        }
        let mut hash_key: HashKeyAstRawString = {
            let mut v = rt::room!(HashKeyAstRawString);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyAstRawString::get_hash_plain_ast_raw_string),
            )),
            true,
        )
    }

    pub unsafe fn destroy_slot_fn_impl_plain_i32(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_i32(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<Ptr<AstRawString>, i32>, (), true>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetSourcePosition {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<Instruction>, SourcePosition>> { buf.cast() }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_instruction(
        &self,
        key: Ptr<Ptr<Instruction>>,
    ) -> pair<Ptr<map_slot_type<Ptr<Instruction>, SourcePosition>>, bool> {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Instruction>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<Instruction>, SourcePosition>>(),
            ) {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<Instruction>, SourcePosition>>(), false);
            }
        }
        let mut hash_key: HashKeyInstruction = {
            let mut v = rt::room!(HashKeyInstruction);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInstruction::get_hash_plain_instruction),
            )),
            true,
        )
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_source_position(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<Ptr<Instruction>, SourcePosition>, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetAllocateOp {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<AllocateOp>, Ptr<AllocateOp>>> { buf.cast() }

    pub unsafe fn destroy_slot_fn_impl_plain_allocate_op(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_allocate_op(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<Ptr<AllocateOp>, Ptr<AllocateOp>>, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetU32AllocateOp {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<AllocateOp>, u32>> { buf.cast() }

    pub unsafe fn destroy_slot_fn_impl_plain_u32(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_u32(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<Ptr<AllocateOp>, u32>, (), true>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetOpIndexDoublyThreadedList {
    #[inline(always)]
    pub unsafe fn to_slot(
        buf: Ptr<rt::c_void>,
    ) -> Ptr<map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>> {
        buf.cast()
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_i32(&self, key: Ptr<i32>) -> PairI32MapSlotType {
        if !self.empty_when_small() {
            if self.equal_to::<i32, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>>(),
            ) {
                return PairI32MapSlotType::with_u1(self.single_slot::<map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>>(), false);
            }
        }
        let mut hash_key: HashKeyI32I32 = {
            let mut v = rt::room!(HashKeyI32I32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairI32MapSlotType::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyI32I32::get_hash_plain_i32),
            )),
            true,
        )
    }

    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
    }

    pub unsafe fn destroy_slot_fn_impl_plain_op_index_doubly_threaded_list(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_op_index_doubly_threaded_list(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
            (),
            false,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetStoreObservability {
    #[inline(always)]
    pub unsafe fn to_slot(
        buf: Ptr<rt::c_void>,
    ) -> Ptr<map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>> {
        buf.cast()
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_op_index_pair(&self, key: Ptr<pair<OpIndex, i32>>) -> PairOpIndexPair {
        if !self.empty_when_small() {
            if self.equal_to::<pair<OpIndex, i32>, _, _, FlatHashMapPolicyBase>(
                *key,
                self.single_slot::<map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>>(),
            ) {
                return PairOpIndexPair::with_u1(
                    self.single_slot::<map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>>(),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyOpIndexPair = {
            let mut v = rt::room!(HashKeyOpIndexPair);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairOpIndexPair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyOpIndexPair::get_hash_plain_op_index_pair),
            )),
            true,
        )
    }

    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
    }

    pub unsafe fn destroy_slot_fn_impl_plain_store_observability(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_store_observability(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>,
            FlatHashMapPolicyBase,
            false,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetBasicBlockZoneVector {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<MapSlotTypeBasicBlock> { buf.cast() }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_value_node_pair(
        &self,
        key: Ptr<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
    ) -> pair<Ptr<MapSlotTypeBasicBlock>, bool> {
        if !self.empty_when_small() {
            if self.equal_to::<pair<Ptr<ValueNode>, Ptr<ValueNode>>, _, _, FlatHashMapPolicyBase>(
                *key,
                self.single_slot::<MapSlotTypeBasicBlock>(),
            ) {
                return pair::with_u1(self.single_slot::<MapSlotTypeBasicBlock>(), false);
            }
        }
        let mut hash_key: HashKeyValueNodePair = {
            let mut v = rt::room!(HashKeyValueNodePair);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyValueNodePair::get_hash_plain_value_node_pair),
            )),
            true,
        )
    }

    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
    }

    pub unsafe fn destroy_slot_fn_impl_plain_basic_block_zone_vector(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashMapPolicyBasicBlock>::destroy_is_trivial() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl_plain_basic_block_zone_vector)
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_basic_block_zone_vector(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<MapSlotTypeBasicBlock, FlatHashMapPolicyBase, false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetU32U32FlatHashMapPolicy {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<u32, u32>> { buf.cast() }

    pub unsafe fn destroy_slot_fn_impl_plain_u32(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_u32(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<u32, u32>, (), true>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetOpIndexZoneVector {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<OpIndex, ZoneVector<OpIndex>>> { buf.cast() }

    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
    }

    pub unsafe fn destroy_slot_fn_impl_plain_op_index_zone_vector(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_op_index_zone_vector(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<OpIndex, ZoneVector<OpIndex>>, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetInstructionSelectorSum {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<OpIndex, InstructionSelectorSum>> { buf.cast() }

    pub unsafe fn destroy_slot_fn_impl_plain_instruction_selector_sum(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_instruction_selector_sum(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<OpIndex, InstructionSelectorSum>, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetBaseData {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<OpIndex, BaseData>> { buf.cast() }

    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
    }

    pub unsafe fn destroy_slot_fn_impl_plain_base_data(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_base_data(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<OpIndex, BaseData>, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetBool {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>> {
        buf.cast()
    }

    pub unsafe fn destroy_slot_fn_impl_plain_bool(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_bool(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>,
            (),
            false,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetMapMaskAndOr {
    #[inline(always)]
    pub unsafe fn to_slot(
        buf: Ptr<rt::c_void>,
    ) -> Ptr<map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>> {
        buf.cast()
    }

    pub unsafe fn destroy_slot_fn_impl_plain_map_mask_and_or(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_map_mask_and_or(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
            (),
            false,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetValueType {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>> {
        buf.cast()
    }

    pub unsafe fn destroy_slot_fn_impl_plain_value_type(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_value_type(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
            (),
            false,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetStringEscapeAnalysisReducerDeduplicator {
    #[inline(always)]
    pub unsafe fn to_slot(
        buf: Ptr<rt::c_void>,
    ) -> Ptr<map_slot_type<OpIndex, Ptr<StringEscapeAnalysisReducerDeduplicator>>> {
        buf.cast()
    }

    pub unsafe fn destroy_slot_fn_impl_plain_string_escape_analysis_reducer_deduplicator(
        p0: *mut rt::c_void,
        p1: *mut rt::c_void,
    ) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_string_escape_analysis_reducer_deduplicator(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<OpIndex, Ptr<StringEscapeAnalysisReducerDeduplicator>>,
            (),
            false,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetElidedStringPart {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<MapSlotTypeElidedStringPart> { buf.cast() }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string(
        &self,
        key: Ptr<V<String>>,
    ) -> pair<Ptr<MapSlotTypeElidedStringPart>, bool> {
        if !self.empty_when_small() {
            if self.equal_to::<V<String>, _, _, ()>(*key, self.single_slot::<MapSlotTypeElidedStringPart>()) {
                return pair::with_u1(self.single_slot::<MapSlotTypeElidedStringPart>(), false);
            }
        }
        let mut hash_key: HashKeyStringV = {
            let mut v = rt::room!(HashKeyStringV);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStringV::get_hash_plain_string_v),
            )),
            true,
        )
    }

    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
    }

    pub unsafe fn destroy_slot_fn_impl_plain_elided_string_part(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_elided_string_part(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<MapSlotTypeElidedStringPart, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetMaybeSnapshot {
    #[inline(always)]
    pub unsafe fn to_slot(
        buf: Ptr<rt::c_void>,
    ) -> Ptr<map_slot_type<Ptr<BasicBlock>, MaybeSnapshot<Ptr<ValueNode>, ObjectField>>> {
        buf.cast()
    }

    pub unsafe fn destroy_slot_fn_impl_plain_maybe_snapshot(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_maybe_snapshot(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<Ptr<BasicBlock>, MaybeSnapshot<Ptr<ValueNode>, ObjectField>>,
            (),
            false,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetRegister {
    #[inline(always)]
    pub unsafe fn to_slot(
        buf: Ptr<rt::c_void>,
    ) -> Ptr<map_slot_type<Ptr<DeoptFrame>, pair<bytecode_register::Register, i32>>> {
        buf.cast()
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_deopt_frame(&self, key: Ptr<Ptr<DeoptFrame>>) -> PairDeoptFrame {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<DeoptFrame>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<DeoptFrame>, pair<bytecode_register::Register, i32>>>(),
            ) {
                return PairDeoptFrame::with_u1(
                    self.single_slot::<map_slot_type<Ptr<DeoptFrame>, pair<bytecode_register::Register, i32>>>(),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyDeoptFrame = {
            let mut v = rt::room!(HashKeyDeoptFrame);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairDeoptFrame::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyDeoptFrame::get_hash_plain_deopt_frame),
            )),
            true,
        )
    }

    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
    }

    pub unsafe fn destroy_slot_fn_impl_plain_register(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if CommonPolicyTraitsRegister::destroy_is_trivial() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl_plain_register)
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_register(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<Ptr<DeoptFrame>, pair<bytecode_register::Register, i32>>,
            (),
            false,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetBasicBlockInlinedAllocation {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<InlinedAllocation>, Ptr<BasicBlock>>> {
        buf.cast()
    }

    pub unsafe fn destroy_slot_fn_impl_plain_basic_block_inlined_allocation(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_basic_block_inlined_allocation(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<Ptr<InlinedAllocation>, Ptr<BasicBlock>>,
            (),
            false,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetCandidateStatus {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<InlinedAllocation>, CandidateStatus>> {
        buf.cast()
    }

    pub unsafe fn destroy_slot_fn_impl_plain_candidate_status(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_candidate_status(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<Ptr<InlinedAllocation>, CandidateStatus>,
            (),
            false,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetValueNodeLoadTaggedField {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<LoadTaggedField>, Ptr<ValueNode>>> {
        buf.cast()
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_tagged_field(
        &self,
        key: Ptr<Ptr<LoadTaggedField>>,
    ) -> pair<Ptr<map_slot_type<Ptr<LoadTaggedField>, Ptr<ValueNode>>>, bool> {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadTaggedField>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<LoadTaggedField>, Ptr<ValueNode>>>(),
            ) {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<LoadTaggedField>, Ptr<ValueNode>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadTaggedField = {
            let mut v = rt::room!(HashKeyLoadTaggedField);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadTaggedField::get_hash_plain_load_tagged_field),
            )),
            true,
        )
    }

    pub unsafe fn destroy_slot_fn_impl_plain_value_node(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_value_node(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<Ptr<LoadTaggedField>, Ptr<ValueNode>>,
            (),
            false,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetSnapshotTableSnapshot {
    #[inline(always)]
    pub unsafe fn to_slot(
        buf: Ptr<rt::c_void>,
    ) -> Ptr<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>> {
        buf.cast()
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_abort(&self, key: Ptr<Ptr<Abort>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Abort>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyAbort = {
            let mut v = rt::room!(HashKeyAbort);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyAbort::get_hash_plain_abort),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_allocate_elements_array(
        &self,
        key: Ptr<Ptr<AllocateElementsArray>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<AllocateElementsArray>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyAllocateElementsArray = {
            let mut v = rt::room!(HashKeyAllocateElementsArray);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyAllocateElementsArray::get_hash_plain_allocate_elements_array),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_allocation_block(&self, key: Ptr<Ptr<AllocationBlock>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<AllocationBlock>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyAllocationBlock = {
            let mut v = rt::room!(HashKeyAllocationBlock);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyAllocationBlock::get_hash_plain_allocation_block),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_arguments_elements(
        &self,
        key: Ptr<Ptr<ArgumentsElements>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ArgumentsElements>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyArgumentsElements = {
            let mut v = rt::room!(HashKeyArgumentsElements);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyArgumentsElements::get_hash_plain_arguments_elements),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_arguments_length(&self, key: Ptr<Ptr<ArgumentsLength>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ArgumentsLength>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyArgumentsLength = {
            let mut v = rt::room!(HashKeyArgumentsLength);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyArgumentsLength::get_hash_plain_arguments_length),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_assert_int32(&self, key: Ptr<Ptr<AssertInt32>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<AssertInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyAssertInt32 = {
            let mut v = rt::room!(HashKeyAssertInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyAssertInt32::get_hash_plain_assert_int32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_assert_peeled(&self, key: Ptr<Ptr<AssertPeeled>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<AssertPeeled>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyAssertPeeled = {
            let mut v = rt::room!(HashKeyAssertPeeled);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyAssertPeeled::get_hash_plain_assert_peeled),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_assert_range_float64(
        &self,
        key: Ptr<Ptr<AssertRangeFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<AssertRangeFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyAssertRangeFloat64 = {
            let mut v = rt::room!(HashKeyAssertRangeFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyAssertRangeFloat64::get_hash_plain_assert_range_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_assert_range_int32(
        &self,
        key: Ptr<Ptr<AssertRangeInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<AssertRangeInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyAssertRangeInt32 = {
            let mut v = rt::room!(HashKeyAssertRangeInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyAssertRangeInt32::get_hash_plain_assert_range_int32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_assume_map(&self, key: Ptr<Ptr<AssumeMap>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<AssumeMap>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyAssumeMap = {
            let mut v = rt::room!(HashKeyAssumeMap);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyAssumeMap::get_hash_plain_assume_map),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_assume_type(&self, key: Ptr<Ptr<AssumeType>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<AssumeType>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyAssumeType = {
            let mut v = rt::room!(HashKeyAssumeType);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyAssumeType::get_hash_plain_assume_type),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_bigint_binary_operation(
        &self,
        key: Ptr<Ptr<BigIntBinaryOperation>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BigIntBinaryOperation>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBigIntBinaryOperation = {
            let mut v = rt::room!(HashKeyBigIntBinaryOperation);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBigIntBinaryOperation::get_hash_plain_bigint_binary_operation),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_bigint_compare(&self, key: Ptr<Ptr<BigIntCompare>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BigIntCompare>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBigIntCompare = {
            let mut v = rt::room!(HashKeyBigIntCompare);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBigIntCompare::get_hash_plain_bigint_compare),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_bigint_negate(&self, key: Ptr<Ptr<BigIntNegate>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BigIntNegate>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBigIntNegate = {
            let mut v = rt::room!(HashKeyBigIntNegate);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBigIntNegate::get_hash_plain_bigint_negate),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_float64_compare(
        &self,
        key: Ptr<Ptr<BranchIfFloat64Compare>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BranchIfFloat64Compare>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBranchIfFloat64Compare = {
            let mut v = rt::room!(HashKeyBranchIfFloat64Compare);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBranchIfFloat64Compare::get_hash_plain_branch_if_float64_compare),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_float64_is_hole(
        &self,
        key: Ptr<Ptr<BranchIfFloat64IsHole>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BranchIfFloat64IsHole>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBranchIfFloat64IsHole = {
            let mut v = rt::room!(HashKeyBranchIfFloat64IsHole);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBranchIfFloat64IsHole::get_hash_plain_branch_if_float64_is_hole),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_float64_is_undefined_or_hole(
        &self,
        key: Ptr<Ptr<BranchIfFloat64IsUndefinedOrHole>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BranchIfFloat64IsUndefinedOrHole>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBranchIfFloat64IsUndefinedOrHole = {
            let mut v = rt::room!(HashKeyBranchIfFloat64IsUndefinedOrHole);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBranchIfFloat64IsUndefinedOrHole::get_hash_plain_branch_if_float64_is_undefined_or_hole),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_float64_to_boolean_true(
        &self,
        key: Ptr<Ptr<BranchIfFloat64ToBooleanTrue>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BranchIfFloat64ToBooleanTrue>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBranchIfFloat64ToBooleanTrue = {
            let mut v = rt::room!(HashKeyBranchIfFloat64ToBooleanTrue);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBranchIfFloat64ToBooleanTrue::get_hash_plain_branch_if_float64_to_boolean_true),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_holey_float64_to_boolean_true(
        &self,
        key: Ptr<Ptr<BranchIfHoleyFloat64ToBooleanTrue>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BranchIfHoleyFloat64ToBooleanTrue>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBranchIfHoleyFloat64ToBooleanTrue = {
            let mut v = rt::room!(HashKeyBranchIfHoleyFloat64ToBooleanTrue);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBranchIfHoleyFloat64ToBooleanTrue::get_hash_plain_branch_if_holey_float64_to_boolean_true),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_int32_bitwise_and_non_zero(
        &self,
        key: Ptr<Ptr<BranchIfInt32BitwiseAndNonZero>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BranchIfInt32BitwiseAndNonZero>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBranchIfInt32BitwiseAndNonZero = {
            let mut v = rt::room!(HashKeyBranchIfInt32BitwiseAndNonZero);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBranchIfInt32BitwiseAndNonZero::get_hash_plain_branch_if_int32_bitwise_and_non_zero),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_int32_compare(
        &self,
        key: Ptr<Ptr<BranchIfInt32Compare>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BranchIfInt32Compare>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBranchIfInt32Compare = {
            let mut v = rt::room!(HashKeyBranchIfInt32Compare);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBranchIfInt32Compare::get_hash_plain_branch_if_int32_compare),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_int32_to_boolean_true(
        &self,
        key: Ptr<Ptr<BranchIfInt32ToBooleanTrue>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BranchIfInt32ToBooleanTrue>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBranchIfInt32ToBooleanTrue = {
            let mut v = rt::room!(HashKeyBranchIfInt32ToBooleanTrue);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBranchIfInt32ToBooleanTrue::get_hash_plain_branch_if_int32_to_boolean_true),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_int_ptr_to_boolean_true(
        &self,
        key: Ptr<Ptr<BranchIfIntPtrToBooleanTrue>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BranchIfIntPtrToBooleanTrue>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBranchIfIntPtrToBooleanTrue = {
            let mut v = rt::room!(HashKeyBranchIfIntPtrToBooleanTrue);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBranchIfIntPtrToBooleanTrue::get_hash_plain_branch_if_int_ptr_to_boolean_true),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_js_receiver(
        &self,
        key: Ptr<Ptr<BranchIfJSReceiver>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BranchIfJSReceiver>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBranchIfJSReceiver = {
            let mut v = rt::room!(HashKeyBranchIfJSReceiver);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBranchIfJSReceiver::get_hash_plain_branch_if_js_receiver),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_reference_equal(
        &self,
        key: Ptr<Ptr<BranchIfReferenceEqual>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BranchIfReferenceEqual>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBranchIfReferenceEqual = {
            let mut v = rt::room!(HashKeyBranchIfReferenceEqual);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBranchIfReferenceEqual::get_hash_plain_branch_if_reference_equal),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_root_constant(
        &self,
        key: Ptr<Ptr<BranchIfRootConstant>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BranchIfRootConstant>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBranchIfRootConstant = {
            let mut v = rt::room!(HashKeyBranchIfRootConstant);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBranchIfRootConstant::get_hash_plain_branch_if_root_constant),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_smi(&self, key: Ptr<Ptr<BranchIfSmi>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BranchIfSmi>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBranchIfSmi = {
            let mut v = rt::room!(HashKeyBranchIfSmi);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBranchIfSmi::get_hash_plain_branch_if_smi),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_to_boolean_true(
        &self,
        key: Ptr<Ptr<BranchIfToBooleanTrue>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BranchIfToBooleanTrue>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBranchIfToBooleanTrue = {
            let mut v = rt::room!(HashKeyBranchIfToBooleanTrue);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBranchIfToBooleanTrue::get_hash_plain_branch_if_to_boolean_true),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_typed_array_bounds(
        &self,
        key: Ptr<Ptr<BranchIfTypedArrayBounds>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BranchIfTypedArrayBounds>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBranchIfTypedArrayBounds = {
            let mut v = rt::room!(HashKeyBranchIfTypedArrayBounds);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBranchIfTypedArrayBounds::get_hash_plain_branch_if_typed_array_bounds),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_uint32_compare(
        &self,
        key: Ptr<Ptr<BranchIfUint32Compare>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BranchIfUint32Compare>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBranchIfUint32Compare = {
            let mut v = rt::room!(HashKeyBranchIfUint32Compare);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBranchIfUint32Compare::get_hash_plain_branch_if_uint32_compare),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_undefined_or_null(
        &self,
        key: Ptr<Ptr<BranchIfUndefinedOrNull>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BranchIfUndefinedOrNull>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBranchIfUndefinedOrNull = {
            let mut v = rt::room!(HashKeyBranchIfUndefinedOrNull);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBranchIfUndefinedOrNull::get_hash_plain_branch_if_undefined_or_null),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_branch_if_undetectable(
        &self,
        key: Ptr<Ptr<BranchIfUndetectable>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BranchIfUndetectable>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBranchIfUndetectable = {
            let mut v = rt::room!(HashKeyBranchIfUndetectable);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBranchIfUndetectable::get_hash_plain_branch_if_undetectable),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_builtin_string_from_char_code(
        &self,
        key: Ptr<Ptr<BuiltinStringFromCharCode>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BuiltinStringFromCharCode>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBuiltinStringFromCharCode = {
            let mut v = rt::room!(HashKeyBuiltinStringFromCharCode);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBuiltinStringFromCharCode::get_hash_plain_builtin_string_from_char_code),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_builtin_string_prototype_char_code_or_code_point_at(
        &self,
        key: Ptr<Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt = {
            let mut v = rt::room!(HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(Self::to_slot(prepare_insert_small_non_soo(self.common_mut(), Self::get_policy_functions(), hash_key.p().cast(), Some(HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt::get_hash_plain_builtin_string_prototype_char_code_or_code_point_at))), true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call(&self, key: Ptr<Ptr<Call>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Call>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCall = {
            let mut v = rt::room!(HashKeyCall);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCall::get_hash_plain_call),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call_builtin(&self, key: Ptr<Ptr<CallBuiltin>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CallBuiltin>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCallBuiltin = {
            let mut v = rt::room!(HashKeyCallBuiltin);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCallBuiltin::get_hash_plain_call_builtin),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call_forward_varargs(
        &self,
        key: Ptr<Ptr<CallForwardVarargs>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CallForwardVarargs>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCallForwardVarargs = {
            let mut v = rt::room!(HashKeyCallForwardVarargs);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCallForwardVarargs::get_hash_plain_call_forward_varargs),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call_known_api_function(
        &self,
        key: Ptr<Ptr<CallKnownApiFunction>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CallKnownApiFunction>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCallKnownApiFunction = {
            let mut v = rt::room!(HashKeyCallKnownApiFunction);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCallKnownApiFunction::get_hash_plain_call_known_api_function),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call_known_builtin(
        &self,
        key: Ptr<Ptr<CallKnownBuiltin>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CallKnownBuiltin>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCallKnownBuiltin = {
            let mut v = rt::room!(HashKeyCallKnownBuiltin);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCallKnownBuiltin::get_hash_plain_call_known_builtin),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call_known_js_function(
        &self,
        key: Ptr<Ptr<CallKnownJSFunction>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CallKnownJSFunction>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCallKnownJSFunction = {
            let mut v = rt::room!(HashKeyCallKnownJSFunction);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCallKnownJSFunction::get_hash_plain_call_known_js_function),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call_runtime(&self, key: Ptr<Ptr<CallRuntime>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CallRuntime>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCallRuntime = {
            let mut v = rt::room!(HashKeyCallRuntime);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCallRuntime::get_hash_plain_call_runtime),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call_self(&self, key: Ptr<Ptr<CallSelf>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CallSelf>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCallSelf = {
            let mut v = rt::room!(HashKeyCallSelf);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCallSelf::get_hash_plain_call_self),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call_with_array_like(
        &self,
        key: Ptr<Ptr<CallWithArrayLike>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CallWithArrayLike>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCallWithArrayLike = {
            let mut v = rt::room!(HashKeyCallWithArrayLike);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCallWithArrayLike::get_hash_plain_call_with_array_like),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_call_with_spread(&self, key: Ptr<Ptr<CallWithSpread>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CallWithSpread>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCallWithSpread = {
            let mut v = rt::room!(HashKeyCallWithSpread);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCallWithSpread::get_hash_plain_call_with_spread),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_change_float64_to_holey_float64(
        &self,
        key: Ptr<Ptr<ChangeFloat64ToHoleyFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ChangeFloat64ToHoleyFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyChangeFloat64ToHoleyFloat64 = {
            let mut v = rt::room!(HashKeyChangeFloat64ToHoleyFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyChangeFloat64ToHoleyFloat64::get_hash_plain_change_float64_to_holey_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_change_int32_to_float64(
        &self,
        key: Ptr<Ptr<ChangeInt32ToFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ChangeInt32ToFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyChangeInt32ToFloat64 = {
            let mut v = rt::room!(HashKeyChangeInt32ToFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyChangeInt32ToFloat64::get_hash_plain_change_int32_to_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_change_int32_to_holey_float64(
        &self,
        key: Ptr<Ptr<ChangeInt32ToHoleyFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ChangeInt32ToHoleyFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyChangeInt32ToHoleyFloat64 = {
            let mut v = rt::room!(HashKeyChangeInt32ToHoleyFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyChangeInt32ToHoleyFloat64::get_hash_plain_change_int32_to_holey_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_change_int_ptr_to_float64(
        &self,
        key: Ptr<Ptr<ChangeIntPtrToFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ChangeIntPtrToFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyChangeIntPtrToFloat64 = {
            let mut v = rt::room!(HashKeyChangeIntPtrToFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyChangeIntPtrToFloat64::get_hash_plain_change_int_ptr_to_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_change_uint32_to_float64(
        &self,
        key: Ptr<Ptr<ChangeUint32ToFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ChangeUint32ToFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyChangeUint32ToFloat64 = {
            let mut v = rt::room!(HashKeyChangeUint32ToFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyChangeUint32ToFloat64::get_hash_plain_change_uint32_to_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_change_uint32_to_holey_float64(
        &self,
        key: Ptr<Ptr<ChangeUint32ToHoleyFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ChangeUint32ToHoleyFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyChangeUint32ToHoleyFloat64 = {
            let mut v = rt::room!(HashKeyChangeUint32ToHoleyFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyChangeUint32ToHoleyFloat64::get_hash_plain_change_uint32_to_holey_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_cache_indices_not_cleared(
        &self,
        key: Ptr<Ptr<CheckCacheIndicesNotCleared>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckCacheIndicesNotCleared>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckCacheIndicesNotCleared = {
            let mut v = rt::room!(HashKeyCheckCacheIndicesNotCleared);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckCacheIndicesNotCleared::get_hash_plain_check_cache_indices_not_cleared),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_construct_result(
        &self,
        key: Ptr<Ptr<CheckConstructResult>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckConstructResult>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckConstructResult = {
            let mut v = rt::room!(HashKeyCheckConstructResult);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckConstructResult::get_hash_plain_check_construct_result),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_derived_construct_result(
        &self,
        key: Ptr<Ptr<CheckDerivedConstructResult>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckDerivedConstructResult>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckDerivedConstructResult = {
            let mut v = rt::room!(HashKeyCheckDerivedConstructResult);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckDerivedConstructResult::get_hash_plain_check_derived_construct_result),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_detectable_callable(
        &self,
        key: Ptr<Ptr<CheckDetectableCallable>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckDetectableCallable>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckDetectableCallable = {
            let mut v = rt::room!(HashKeyCheckDetectableCallable);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckDetectableCallable::get_hash_plain_check_detectable_callable),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_dynamic_value(
        &self,
        key: Ptr<Ptr<CheckDynamicValue>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckDynamicValue>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckDynamicValue = {
            let mut v = rt::room!(HashKeyCheckDynamicValue);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckDynamicValue::get_hash_plain_check_dynamic_value),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_float64_is_smi(
        &self,
        key: Ptr<Ptr<CheckFloat64IsSmi>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckFloat64IsSmi>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckFloat64IsSmi = {
            let mut v = rt::room!(HashKeyCheckFloat64IsSmi);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckFloat64IsSmi::get_hash_plain_check_float64_is_smi),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_float64_same_value(
        &self,
        key: Ptr<Ptr<CheckFloat64SameValue>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckFloat64SameValue>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckFloat64SameValue = {
            let mut v = rt::room!(HashKeyCheckFloat64SameValue);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckFloat64SameValue::get_hash_plain_check_float64_same_value),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_heap_object(
        &self,
        key: Ptr<Ptr<CheckHeapObject>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckHeapObject>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckHeapObject = {
            let mut v = rt::room!(HashKeyCheckHeapObject);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckHeapObject::get_hash_plain_check_heap_object),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_holey_float64_is_smi(
        &self,
        key: Ptr<Ptr<CheckHoleyFloat64IsSmi>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckHoleyFloat64IsSmi>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckHoleyFloat64IsSmi = {
            let mut v = rt::room!(HashKeyCheckHoleyFloat64IsSmi);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckHoleyFloat64IsSmi::get_hash_plain_check_holey_float64_is_smi),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_holey_float64_not_hole_or_undefined(
        &self,
        key: Ptr<Ptr<CheckHoleyFloat64NotHoleOrUndefined>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckHoleyFloat64NotHoleOrUndefined>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckHoleyFloat64NotHoleOrUndefined = {
            let mut v = rt::room!(HashKeyCheckHoleyFloat64NotHoleOrUndefined);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(Self::to_slot(prepare_insert_small_non_soo(self.common_mut(), Self::get_policy_functions(), hash_key.p().cast(), Some(HashKeyCheckHoleyFloat64NotHoleOrUndefined::get_hash_plain_check_holey_float64_not_hole_or_undefined))), true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_homomorphic_map(
        &self,
        key: Ptr<Ptr<CheckHomomorphicMap>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckHomomorphicMap>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckHomomorphicMap = {
            let mut v = rt::room!(HashKeyCheckHomomorphicMap);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckHomomorphicMap::get_hash_plain_check_homomorphic_map),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_instance_type(
        &self,
        key: Ptr<Ptr<CheckInstanceType>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckInstanceType>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckInstanceType = {
            let mut v = rt::room!(HashKeyCheckInstanceType);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckInstanceType::get_hash_plain_check_instance_type),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_int32_condition(
        &self,
        key: Ptr<Ptr<CheckInt32Condition>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckInt32Condition>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckInt32Condition = {
            let mut v = rt::room!(HashKeyCheckInt32Condition);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckInt32Condition::get_hash_plain_check_int32_condition),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_int32_is_smi(
        &self,
        key: Ptr<Ptr<CheckInt32IsSmi>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckInt32IsSmi>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckInt32IsSmi = {
            let mut v = rt::room!(HashKeyCheckInt32IsSmi);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckInt32IsSmi::get_hash_plain_check_int32_is_smi),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_int_ptr_is_smi(
        &self,
        key: Ptr<Ptr<CheckIntPtrIsSmi>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckIntPtrIsSmi>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckIntPtrIsSmi = {
            let mut v = rt::room!(HashKeyCheckIntPtrIsSmi);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckIntPtrIsSmi::get_hash_plain_check_int_ptr_is_smi),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_js_data_view_bounds(
        &self,
        key: Ptr<Ptr<CheckJSDataViewBounds>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckJSDataViewBounds>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckJSDataViewBounds = {
            let mut v = rt::room!(HashKeyCheckJSDataViewBounds);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckJSDataViewBounds::get_hash_plain_check_js_data_view_bounds),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_js_receiver_or_null_or_undefined(
        &self,
        key: Ptr<Ptr<CheckJSReceiverOrNullOrUndefined>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckJSReceiverOrNullOrUndefined>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckJSReceiverOrNullOrUndefined = {
            let mut v = rt::room!(HashKeyCheckJSReceiverOrNullOrUndefined);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckJSReceiverOrNullOrUndefined::get_hash_plain_check_js_receiver_or_null_or_undefined),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_maglev_type(
        &self,
        key: Ptr<Ptr<CheckMaglevType>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckMaglevType>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckMaglevType = {
            let mut v = rt::room!(HashKeyCheckMaglevType);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckMaglevType::get_hash_plain_check_maglev_type),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_maps(&self, key: Ptr<Ptr<CheckMaps>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckMaps>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckMaps = {
            let mut v = rt::room!(HashKeyCheckMaps);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckMaps::get_hash_plain_check_maps),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_maps_with_already_loaded_map(
        &self,
        key: Ptr<Ptr<CheckMapsWithAlreadyLoadedMap>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckMapsWithAlreadyLoadedMap>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckMapsWithAlreadyLoadedMap = {
            let mut v = rt::room!(HashKeyCheckMapsWithAlreadyLoadedMap);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckMapsWithAlreadyLoadedMap::get_hash_plain_check_maps_with_already_loaded_map),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_maps_with_migration(
        &self,
        key: Ptr<Ptr<CheckMapsWithMigration>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckMapsWithMigration>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckMapsWithMigration = {
            let mut v = rt::room!(HashKeyCheckMapsWithMigration);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckMapsWithMigration::get_hash_plain_check_maps_with_migration),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_maps_with_migration_and_deopt(
        &self,
        key: Ptr<Ptr<CheckMapsWithMigrationAndDeopt>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckMapsWithMigrationAndDeopt>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckMapsWithMigrationAndDeopt = {
            let mut v = rt::room!(HashKeyCheckMapsWithMigrationAndDeopt);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckMapsWithMigrationAndDeopt::get_hash_plain_check_maps_with_migration_and_deopt),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_not_hole(&self, key: Ptr<Ptr<CheckNotHole>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckNotHole>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckNotHole = {
            let mut v = rt::room!(HashKeyCheckNotHole);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckNotHole::get_hash_plain_check_not_hole),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_not_undefined(
        &self,
        key: Ptr<Ptr<CheckNotUndefined>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckNotUndefined>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckNotUndefined = {
            let mut v = rt::room!(HashKeyCheckNotUndefined);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckNotUndefined::get_hash_plain_check_not_undefined),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_number(&self, key: Ptr<Ptr<CheckNumber>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckNumber>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckNumber = {
            let mut v = rt::room!(HashKeyCheckNumber);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckNumber::get_hash_plain_check_number),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_smi(&self, key: Ptr<Ptr<CheckSmi>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckSmi>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckSmi = {
            let mut v = rt::room!(HashKeyCheckSmi);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckSmi::get_hash_plain_check_smi),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_string(&self, key: Ptr<Ptr<CheckString>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckString>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckString = {
            let mut v = rt::room!(HashKeyCheckString);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckString::get_hash_plain_check_string),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_string_or_oddball(
        &self,
        key: Ptr<Ptr<CheckStringOrOddball>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckStringOrOddball>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckStringOrOddball = {
            let mut v = rt::room!(HashKeyCheckStringOrOddball);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckStringOrOddball::get_hash_plain_check_string_or_oddball),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_string_or_string_wrapper(
        &self,
        key: Ptr<Ptr<CheckStringOrStringWrapper>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckStringOrStringWrapper>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckStringOrStringWrapper = {
            let mut v = rt::room!(HashKeyCheckStringOrStringWrapper);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckStringOrStringWrapper::get_hash_plain_check_string_or_string_wrapper),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_symbol(&self, key: Ptr<Ptr<CheckSymbol>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckSymbol>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckSymbol = {
            let mut v = rt::room!(HashKeyCheckSymbol);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckSymbol::get_hash_plain_check_symbol),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_typed_array_bounds(
        &self,
        key: Ptr<Ptr<CheckTypedArrayBounds>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckTypedArrayBounds>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckTypedArrayBounds = {
            let mut v = rt::room!(HashKeyCheckTypedArrayBounds);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckTypedArrayBounds::get_hash_plain_check_typed_array_bounds),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_typed_array_valid(
        &self,
        key: Ptr<Ptr<CheckTypedArrayValid>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckTypedArrayValid>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckTypedArrayValid = {
            let mut v = rt::room!(HashKeyCheckTypedArrayValid);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckTypedArrayValid::get_hash_plain_check_typed_array_valid),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_uint32_is_smi(
        &self,
        key: Ptr<Ptr<CheckUint32IsSmi>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckUint32IsSmi>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckUint32IsSmi = {
            let mut v = rt::room!(HashKeyCheckUint32IsSmi);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckUint32IsSmi::get_hash_plain_check_uint32_is_smi),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_value(&self, key: Ptr<Ptr<CheckValue>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckValue>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckValue = {
            let mut v = rt::room!(HashKeyCheckValue);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckValue::get_hash_plain_check_value),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_value_equals_int32(
        &self,
        key: Ptr<Ptr<CheckValueEqualsInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckValueEqualsInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckValueEqualsInt32 = {
            let mut v = rt::room!(HashKeyCheckValueEqualsInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckValueEqualsInt32::get_hash_plain_check_value_equals_int32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_check_value_equals_string(
        &self,
        key: Ptr<Ptr<CheckValueEqualsString>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckValueEqualsString>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckValueEqualsString = {
            let mut v = rt::room!(HashKeyCheckValueEqualsString);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckValueEqualsString::get_hash_plain_check_value_equals_string),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_float64_to_int32(
        &self,
        key: Ptr<Ptr<CheckedFloat64ToInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedFloat64ToInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedFloat64ToInt32 = {
            let mut v = rt::room!(HashKeyCheckedFloat64ToInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedFloat64ToInt32::get_hash_plain_checked_float64_to_int32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_float64_to_smi_sized_int32(
        &self,
        key: Ptr<Ptr<CheckedFloat64ToSmiSizedInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedFloat64ToSmiSizedInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedFloat64ToSmiSizedInt32 = {
            let mut v = rt::room!(HashKeyCheckedFloat64ToSmiSizedInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedFloat64ToSmiSizedInt32::get_hash_plain_checked_float64_to_smi_sized_int32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_float64_to_uint32(
        &self,
        key: Ptr<Ptr<CheckedFloat64ToUint32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedFloat64ToUint32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedFloat64ToUint32 = {
            let mut v = rt::room!(HashKeyCheckedFloat64ToUint32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedFloat64ToUint32::get_hash_plain_checked_float64_to_uint32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_holey_float64_to_float64(
        &self,
        key: Ptr<Ptr<CheckedHoleyFloat64ToFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedHoleyFloat64ToFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedHoleyFloat64ToFloat64 = {
            let mut v = rt::room!(HashKeyCheckedHoleyFloat64ToFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedHoleyFloat64ToFloat64::get_hash_plain_checked_holey_float64_to_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_holey_float64_to_int32(
        &self,
        key: Ptr<Ptr<CheckedHoleyFloat64ToInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedHoleyFloat64ToInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedHoleyFloat64ToInt32 = {
            let mut v = rt::room!(HashKeyCheckedHoleyFloat64ToInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedHoleyFloat64ToInt32::get_hash_plain_checked_holey_float64_to_int32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_holey_float64_to_smi_sized_int32(
        &self,
        key: Ptr<Ptr<CheckedHoleyFloat64ToSmiSizedInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedHoleyFloat64ToSmiSizedInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedHoleyFloat64ToSmiSizedInt32 = {
            let mut v = rt::room!(HashKeyCheckedHoleyFloat64ToSmiSizedInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(
                    HashKeyCheckedHoleyFloat64ToSmiSizedInt32::get_hash_plain_checked_holey_float64_to_smi_sized_int32,
                ),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_holey_float64_to_uint32(
        &self,
        key: Ptr<Ptr<CheckedHoleyFloat64ToUint32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedHoleyFloat64ToUint32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedHoleyFloat64ToUint32 = {
            let mut v = rt::room!(HashKeyCheckedHoleyFloat64ToUint32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedHoleyFloat64ToUint32::get_hash_plain_checked_holey_float64_to_uint32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_int32_to_uint32(
        &self,
        key: Ptr<Ptr<CheckedInt32ToUint32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedInt32ToUint32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedInt32ToUint32 = {
            let mut v = rt::room!(HashKeyCheckedInt32ToUint32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedInt32ToUint32::get_hash_plain_checked_int32_to_uint32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_int_ptr_to_int32(
        &self,
        key: Ptr<Ptr<CheckedIntPtrToInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedIntPtrToInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedIntPtrToInt32 = {
            let mut v = rt::room!(HashKeyCheckedIntPtrToInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedIntPtrToInt32::get_hash_plain_checked_int_ptr_to_int32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_int_ptr_to_uint32(
        &self,
        key: Ptr<Ptr<CheckedIntPtrToUint32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedIntPtrToUint32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedIntPtrToUint32 = {
            let mut v = rt::room!(HashKeyCheckedIntPtrToUint32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedIntPtrToUint32::get_hash_plain_checked_int_ptr_to_uint32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_internalized_string(
        &self,
        key: Ptr<Ptr<CheckedInternalizedString>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedInternalizedString>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedInternalizedString = {
            let mut v = rt::room!(HashKeyCheckedInternalizedString);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedInternalizedString::get_hash_plain_checked_internalized_string),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_number_or_oddball_to_float64(
        &self,
        key: Ptr<Ptr<CheckedNumberOrOddballToFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedNumberOrOddballToFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedNumberOrOddballToFloat64 = {
            let mut v = rt::room!(HashKeyCheckedNumberOrOddballToFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedNumberOrOddballToFloat64::get_hash_plain_checked_number_or_oddball_to_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_number_or_oddball_to_holey_float64(
        &self,
        key: Ptr<Ptr<CheckedNumberOrOddballToHoleyFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedNumberOrOddballToHoleyFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedNumberOrOddballToHoleyFloat64 = {
            let mut v = rt::room!(HashKeyCheckedNumberOrOddballToHoleyFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(Self::to_slot(prepare_insert_small_non_soo(self.common_mut(), Self::get_policy_functions(), hash_key.p().cast(), Some(HashKeyCheckedNumberOrOddballToHoleyFloat64::get_hash_plain_checked_number_or_oddball_to_holey_float64))), true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_number_or_oddball_to_uint8_clamped(
        &self,
        key: Ptr<Ptr<CheckedNumberOrOddballToUint8Clamped>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedNumberOrOddballToUint8Clamped>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedNumberOrOddballToUint8Clamped = {
            let mut v = rt::room!(HashKeyCheckedNumberOrOddballToUint8Clamped);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(Self::to_slot(prepare_insert_small_non_soo(self.common_mut(), Self::get_policy_functions(), hash_key.p().cast(), Some(HashKeyCheckedNumberOrOddballToUint8Clamped::get_hash_plain_checked_number_or_oddball_to_uint8_clamped))), true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_number_to_float64(
        &self,
        key: Ptr<Ptr<CheckedNumberToFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedNumberToFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedNumberToFloat64 = {
            let mut v = rt::room!(HashKeyCheckedNumberToFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedNumberToFloat64::get_hash_plain_checked_number_to_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_number_to_int32(
        &self,
        key: Ptr<Ptr<CheckedNumberToInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedNumberToInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedNumberToInt32 = {
            let mut v = rt::room!(HashKeyCheckedNumberToInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedNumberToInt32::get_hash_plain_checked_number_to_int32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_object_to_index(
        &self,
        key: Ptr<Ptr<CheckedObjectToIndex>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedObjectToIndex>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedObjectToIndex = {
            let mut v = rt::room!(HashKeyCheckedObjectToIndex);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedObjectToIndex::get_hash_plain_checked_object_to_index),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_smi_decrement(
        &self,
        key: Ptr<Ptr<CheckedSmiDecrement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedSmiDecrement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedSmiDecrement = {
            let mut v = rt::room!(HashKeyCheckedSmiDecrement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedSmiDecrement::get_hash_plain_checked_smi_decrement),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_smi_increment(
        &self,
        key: Ptr<Ptr<CheckedSmiIncrement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedSmiIncrement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedSmiIncrement = {
            let mut v = rt::room!(HashKeyCheckedSmiIncrement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedSmiIncrement::get_hash_plain_checked_smi_increment),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_smi_sized_int32(
        &self,
        key: Ptr<Ptr<CheckedSmiSizedInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedSmiSizedInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedSmiSizedInt32 = {
            let mut v = rt::room!(HashKeyCheckedSmiSizedInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedSmiSizedInt32::get_hash_plain_checked_smi_sized_int32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_smi_tag_float64(
        &self,
        key: Ptr<Ptr<CheckedSmiTagFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedSmiTagFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedSmiTagFloat64 = {
            let mut v = rt::room!(HashKeyCheckedSmiTagFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedSmiTagFloat64::get_hash_plain_checked_smi_tag_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_smi_tag_holey_float64(
        &self,
        key: Ptr<Ptr<CheckedSmiTagHoleyFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedSmiTagHoleyFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedSmiTagHoleyFloat64 = {
            let mut v = rt::room!(HashKeyCheckedSmiTagHoleyFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedSmiTagHoleyFloat64::get_hash_plain_checked_smi_tag_holey_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_smi_tag_int32(
        &self,
        key: Ptr<Ptr<CheckedSmiTagInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedSmiTagInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedSmiTagInt32 = {
            let mut v = rt::room!(HashKeyCheckedSmiTagInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedSmiTagInt32::get_hash_plain_checked_smi_tag_int32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_smi_tag_int_ptr(
        &self,
        key: Ptr<Ptr<CheckedSmiTagIntPtr>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedSmiTagIntPtr>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedSmiTagIntPtr = {
            let mut v = rt::room!(HashKeyCheckedSmiTagIntPtr);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedSmiTagIntPtr::get_hash_plain_checked_smi_tag_int_ptr),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_smi_tag_uint32(
        &self,
        key: Ptr<Ptr<CheckedSmiTagUint32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedSmiTagUint32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedSmiTagUint32 = {
            let mut v = rt::room!(HashKeyCheckedSmiTagUint32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedSmiTagUint32::get_hash_plain_checked_smi_tag_uint32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_smi_untag(
        &self,
        key: Ptr<Ptr<CheckedSmiUntag>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedSmiUntag>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedSmiUntag = {
            let mut v = rt::room!(HashKeyCheckedSmiUntag);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedSmiUntag::get_hash_plain_checked_smi_untag),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checked_uint32_to_int32(
        &self,
        key: Ptr<Ptr<CheckedUint32ToInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckedUint32ToInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckedUint32ToInt32 = {
            let mut v = rt::room!(HashKeyCheckedUint32ToInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckedUint32ToInt32::get_hash_plain_checked_uint32_to_int32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_checkpointed_jump(
        &self,
        key: Ptr<Ptr<CheckpointedJump>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CheckpointedJump>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCheckpointedJump = {
            let mut v = rt::room!(HashKeyCheckpointedJump);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCheckpointedJump::get_hash_plain_checkpointed_jump),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_cons_string_map(&self, key: Ptr<Ptr<ConsStringMap>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ConsStringMap>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyConsStringMap = {
            let mut v = rt::room!(HashKeyConsStringMap);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyConsStringMap::get_hash_plain_cons_string_map),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_constant_gap_move(
        &self,
        key: Ptr<Ptr<ConstantGapMove>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ConstantGapMove>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyConstantGapMove = {
            let mut v = rt::room!(HashKeyConstantGapMove);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyConstantGapMove::get_hash_plain_constant_gap_move),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_construct(&self, key: Ptr<Ptr<Construct>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Construct>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyConstruct = {
            let mut v = rt::room!(HashKeyConstruct);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyConstruct::get_hash_plain_construct),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_construct_forward_varargs(
        &self,
        key: Ptr<Ptr<ConstructForwardVarargs>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ConstructForwardVarargs>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyConstructForwardVarargs = {
            let mut v = rt::room!(HashKeyConstructForwardVarargs);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyConstructForwardVarargs::get_hash_plain_construct_forward_varargs),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_construct_with_spread(
        &self,
        key: Ptr<Ptr<ConstructWithSpread>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ConstructWithSpread>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyConstructWithSpread = {
            let mut v = rt::room!(HashKeyConstructWithSpread);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyConstructWithSpread::get_hash_plain_construct_with_spread),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_convert_hole_to_undefined(
        &self,
        key: Ptr<Ptr<ConvertHoleToUndefined>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ConvertHoleToUndefined>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyConvertHoleToUndefined = {
            let mut v = rt::room!(HashKeyConvertHoleToUndefined);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyConvertHoleToUndefined::get_hash_plain_convert_hole_to_undefined),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_convert_receiver(&self, key: Ptr<Ptr<ConvertReceiver>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ConvertReceiver>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyConvertReceiver = {
            let mut v = rt::room!(HashKeyConvertReceiver);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyConvertReceiver::get_hash_plain_convert_receiver),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_create_array_literal(
        &self,
        key: Ptr<Ptr<CreateArrayLiteral>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CreateArrayLiteral>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCreateArrayLiteral = {
            let mut v = rt::room!(HashKeyCreateArrayLiteral);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCreateArrayLiteral::get_hash_plain_create_array_literal),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_create_closure(&self, key: Ptr<Ptr<CreateClosure>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CreateClosure>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCreateClosure = {
            let mut v = rt::room!(HashKeyCreateClosure);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCreateClosure::get_hash_plain_create_closure),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_create_fast_array_elements(
        &self,
        key: Ptr<Ptr<CreateFastArrayElements>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CreateFastArrayElements>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCreateFastArrayElements = {
            let mut v = rt::room!(HashKeyCreateFastArrayElements);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCreateFastArrayElements::get_hash_plain_create_fast_array_elements),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_create_function_context(
        &self,
        key: Ptr<Ptr<CreateFunctionContext>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CreateFunctionContext>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCreateFunctionContext = {
            let mut v = rt::room!(HashKeyCreateFunctionContext);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCreateFunctionContext::get_hash_plain_create_function_context),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_create_object_literal(
        &self,
        key: Ptr<Ptr<CreateObjectLiteral>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CreateObjectLiteral>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCreateObjectLiteral = {
            let mut v = rt::room!(HashKeyCreateObjectLiteral);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCreateObjectLiteral::get_hash_plain_create_object_literal),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_create_regexp_literal(
        &self,
        key: Ptr<Ptr<CreateRegExpLiteral>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CreateRegExpLiteral>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCreateRegExpLiteral = {
            let mut v = rt::room!(HashKeyCreateRegExpLiteral);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCreateRegExpLiteral::get_hash_plain_create_regexp_literal),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_create_shallow_array_literal(
        &self,
        key: Ptr<Ptr<CreateShallowArrayLiteral>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CreateShallowArrayLiteral>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCreateShallowArrayLiteral = {
            let mut v = rt::room!(HashKeyCreateShallowArrayLiteral);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCreateShallowArrayLiteral::get_hash_plain_create_shallow_array_literal),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_create_shallow_object_literal(
        &self,
        key: Ptr<Ptr<CreateShallowObjectLiteral>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<CreateShallowObjectLiteral>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyCreateShallowObjectLiteral = {
            let mut v = rt::room!(HashKeyCreateShallowObjectLiteral);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyCreateShallowObjectLiteral::get_hash_plain_create_shallow_object_literal),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_dead(&self, key: Ptr<Ptr<Dead>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Dead>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyDead = {
            let mut v = rt::room!(HashKeyDead);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyDead::get_hash_plain_dead),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_dead_value(&self, key: Ptr<Ptr<DeadValue>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<DeadValue>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyDeadValue = {
            let mut v = rt::room!(HashKeyDeadValue);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyDeadValue::get_hash_plain_dead_value),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_debug_break(&self, key: Ptr<Ptr<DebugBreak>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<DebugBreak>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyDebugBreak = {
            let mut v = rt::room!(HashKeyDebugBreak);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyDebugBreak::get_hash_plain_debug_break),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_define_keyed_own_generic(
        &self,
        key: Ptr<Ptr<DefineKeyedOwnGeneric>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<DefineKeyedOwnGeneric>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyDefineKeyedOwnGeneric = {
            let mut v = rt::room!(HashKeyDefineKeyedOwnGeneric);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyDefineKeyedOwnGeneric::get_hash_plain_define_keyed_own_generic),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_define_named_own_generic(
        &self,
        key: Ptr<Ptr<DefineNamedOwnGeneric>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<DefineNamedOwnGeneric>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyDefineNamedOwnGeneric = {
            let mut v = rt::room!(HashKeyDefineNamedOwnGeneric);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyDefineNamedOwnGeneric::get_hash_plain_define_named_own_generic),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_delete_property(&self, key: Ptr<Ptr<DeleteProperty>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<DeleteProperty>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyDeleteProperty = {
            let mut v = rt::room!(HashKeyDeleteProperty);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyDeleteProperty::get_hash_plain_delete_property),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_deopt(&self, key: Ptr<Ptr<Deopt>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Deopt>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyDeopt = {
            let mut v = rt::room!(HashKeyDeopt);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyDeopt::get_hash_plain_deopt),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_ensure_writable_fast_elements(
        &self,
        key: Ptr<Ptr<EnsureWritableFastElements>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<EnsureWritableFastElements>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyEnsureWritableFastElements = {
            let mut v = rt::room!(HashKeyEnsureWritableFastElements);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyEnsureWritableFastElements::get_hash_plain_ensure_writable_fast_elements),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_extend_properties_backing_store(
        &self,
        key: Ptr<Ptr<ExtendPropertiesBackingStore>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ExtendPropertiesBackingStore>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyExtendPropertiesBackingStore = {
            let mut v = rt::room!(HashKeyExtendPropertiesBackingStore);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyExtendPropertiesBackingStore::get_hash_plain_extend_properties_backing_store),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_fast_create_closure(
        &self,
        key: Ptr<Ptr<FastCreateClosure>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<FastCreateClosure>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFastCreateClosure = {
            let mut v = rt::room!(HashKeyFastCreateClosure);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFastCreateClosure::get_hash_plain_fast_create_closure),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_abs(&self, key: Ptr<Ptr<Float64Abs>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64Abs>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64Abs = {
            let mut v = rt::room!(HashKeyFloat64Abs);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64Abs::get_hash_plain_float64_abs),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_add(&self, key: Ptr<Ptr<Float64Add>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64Add>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64Add = {
            let mut v = rt::room!(HashKeyFloat64Add);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64Add::get_hash_plain_float64_add),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_compare(&self, key: Ptr<Ptr<Float64Compare>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64Compare>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64Compare = {
            let mut v = rt::room!(HashKeyFloat64Compare);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64Compare::get_hash_plain_float64_compare),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_constant(&self, key: Ptr<Ptr<Float64Constant>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64Constant>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64Constant = {
            let mut v = rt::room!(HashKeyFloat64Constant);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64Constant::get_hash_plain_float64_constant),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_count_leading_zeros(
        &self,
        key: Ptr<Ptr<Float64CountLeadingZeros>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64CountLeadingZeros>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64CountLeadingZeros = {
            let mut v = rt::room!(HashKeyFloat64CountLeadingZeros);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64CountLeadingZeros::get_hash_plain_float64_count_leading_zeros),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_divide(&self, key: Ptr<Ptr<Float64Divide>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64Divide>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64Divide = {
            let mut v = rt::room!(HashKeyFloat64Divide);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64Divide::get_hash_plain_float64_divide),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_exponentiate(
        &self,
        key: Ptr<Ptr<Float64Exponentiate>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64Exponentiate>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64Exponentiate = {
            let mut v = rt::room!(HashKeyFloat64Exponentiate);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64Exponentiate::get_hash_plain_float64_exponentiate),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_ieee754_binary(
        &self,
        key: Ptr<Ptr<Float64Ieee754Binary>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64Ieee754Binary>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64Ieee754Binary = {
            let mut v = rt::room!(HashKeyFloat64Ieee754Binary);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64Ieee754Binary::get_hash_plain_float64_ieee754_binary),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_ieee754_unary(
        &self,
        key: Ptr<Ptr<Float64Ieee754Unary>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64Ieee754Unary>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64Ieee754Unary = {
            let mut v = rt::room!(HashKeyFloat64Ieee754Unary);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64Ieee754Unary::get_hash_plain_float64_ieee754_unary),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_max(&self, key: Ptr<Ptr<Float64Max>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64Max>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64Max = {
            let mut v = rt::room!(HashKeyFloat64Max);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64Max::get_hash_plain_float64_max),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_min(&self, key: Ptr<Ptr<Float64Min>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64Min>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64Min = {
            let mut v = rt::room!(HashKeyFloat64Min);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64Min::get_hash_plain_float64_min),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_modulus(&self, key: Ptr<Ptr<Float64Modulus>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64Modulus>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64Modulus = {
            let mut v = rt::room!(HashKeyFloat64Modulus);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64Modulus::get_hash_plain_float64_modulus),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_multiply(&self, key: Ptr<Ptr<Float64Multiply>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64Multiply>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64Multiply = {
            let mut v = rt::room!(HashKeyFloat64Multiply);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64Multiply::get_hash_plain_float64_multiply),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_negate(&self, key: Ptr<Ptr<Float64Negate>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64Negate>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64Negate = {
            let mut v = rt::room!(HashKeyFloat64Negate);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64Negate::get_hash_plain_float64_negate),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_round(&self, key: Ptr<Ptr<Float64Round>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64Round>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64Round = {
            let mut v = rt::room!(HashKeyFloat64Round);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64Round::get_hash_plain_float64_round),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_round_to_float32(
        &self,
        key: Ptr<Ptr<Float64RoundToFloat32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64RoundToFloat32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64RoundToFloat32 = {
            let mut v = rt::room!(HashKeyFloat64RoundToFloat32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64RoundToFloat32::get_hash_plain_float64_round_to_float32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_same_value(
        &self,
        key: Ptr<Ptr<Float64SameValue>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64SameValue>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64SameValue = {
            let mut v = rt::room!(HashKeyFloat64SameValue);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64SameValue::get_hash_plain_float64_same_value),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_speculate_safe_add(
        &self,
        key: Ptr<Ptr<Float64SpeculateSafeAdd>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64SpeculateSafeAdd>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64SpeculateSafeAdd = {
            let mut v = rt::room!(HashKeyFloat64SpeculateSafeAdd);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64SpeculateSafeAdd::get_hash_plain_float64_speculate_safe_add),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_sqrt(&self, key: Ptr<Ptr<Float64Sqrt>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64Sqrt>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64Sqrt = {
            let mut v = rt::room!(HashKeyFloat64Sqrt);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64Sqrt::get_hash_plain_float64_sqrt),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_subtract(&self, key: Ptr<Ptr<Float64Subtract>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64Subtract>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64Subtract = {
            let mut v = rt::room!(HashKeyFloat64Subtract);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64Subtract::get_hash_plain_float64_subtract),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_to_boolean(
        &self,
        key: Ptr<Ptr<Float64ToBoolean>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64ToBoolean>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64ToBoolean = {
            let mut v = rt::room!(HashKeyFloat64ToBoolean);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64ToBoolean::get_hash_plain_float64_to_boolean),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_to_silenced_float64(
        &self,
        key: Ptr<Ptr<Float64ToSilencedFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64ToSilencedFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64ToSilencedFloat64 = {
            let mut v = rt::room!(HashKeyFloat64ToSilencedFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64ToSilencedFloat64::get_hash_plain_float64_to_silenced_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_to_string(
        &self,
        key: Ptr<Ptr<Float64ToString>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64ToString>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64ToString = {
            let mut v = rt::room!(HashKeyFloat64ToString);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64ToString::get_hash_plain_float64_to_string),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_to_tagged(
        &self,
        key: Ptr<Ptr<Float64ToTagged>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64ToTagged>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64ToTagged = {
            let mut v = rt::room!(HashKeyFloat64ToTagged);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64ToTagged::get_hash_plain_float64_to_tagged),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_float64_to_uint8_clamped(
        &self,
        key: Ptr<Ptr<Float64ToUint8Clamped>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Float64ToUint8Clamped>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFloat64ToUint8Clamped = {
            let mut v = rt::room!(HashKeyFloat64ToUint8Clamped);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFloat64ToUint8Clamped::get_hash_plain_float64_to_uint8_clamped),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_for_in_next(&self, key: Ptr<Ptr<ForInNext>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ForInNext>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyForInNext = {
            let mut v = rt::room!(HashKeyForInNext);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyForInNext::get_hash_plain_for_in_next),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_for_in_prepare(&self, key: Ptr<Ptr<ForInPrepare>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ForInPrepare>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyForInPrepare = {
            let mut v = rt::room!(HashKeyForInPrepare);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyForInPrepare::get_hash_plain_for_in_prepare),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_fulfill_promise(&self, key: Ptr<Ptr<FulfillPromise>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<FulfillPromise>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFulfillPromise = {
            let mut v = rt::room!(HashKeyFulfillPromise);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFulfillPromise::get_hash_plain_fulfill_promise),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_function_entry_stack_check(
        &self,
        key: Ptr<Ptr<FunctionEntryStackCheck>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<FunctionEntryStackCheck>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyFunctionEntryStackCheck = {
            let mut v = rt::room!(HashKeyFunctionEntryStackCheck);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFunctionEntryStackCheck::get_hash_plain_function_entry_stack_check),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_gap_move(&self, key: Ptr<Ptr<GapMove>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GapMove>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGapMove = {
            let mut v = rt::room!(HashKeyGapMove);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGapMove::get_hash_plain_gap_move),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generator_restore_register(
        &self,
        key: Ptr<Ptr<GeneratorRestoreRegister>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GeneratorRestoreRegister>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGeneratorRestoreRegister = {
            let mut v = rt::room!(HashKeyGeneratorRestoreRegister);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGeneratorRestoreRegister::get_hash_plain_generator_restore_register),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generator_store(&self, key: Ptr<Ptr<GeneratorStore>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GeneratorStore>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGeneratorStore = {
            let mut v = rt::room!(HashKeyGeneratorStore);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGeneratorStore::get_hash_plain_generator_store),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_add(&self, key: Ptr<Ptr<GenericAdd>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericAdd>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericAdd = {
            let mut v = rt::room!(HashKeyGenericAdd);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericAdd::get_hash_plain_generic_add),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_bitwise_and(
        &self,
        key: Ptr<Ptr<GenericBitwiseAnd>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericBitwiseAnd>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericBitwiseAnd = {
            let mut v = rt::room!(HashKeyGenericBitwiseAnd);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericBitwiseAnd::get_hash_plain_generic_bitwise_and),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_bitwise_not(
        &self,
        key: Ptr<Ptr<GenericBitwiseNot>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericBitwiseNot>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericBitwiseNot = {
            let mut v = rt::room!(HashKeyGenericBitwiseNot);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericBitwiseNot::get_hash_plain_generic_bitwise_not),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_bitwise_or(
        &self,
        key: Ptr<Ptr<GenericBitwiseOr>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericBitwiseOr>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericBitwiseOr = {
            let mut v = rt::room!(HashKeyGenericBitwiseOr);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericBitwiseOr::get_hash_plain_generic_bitwise_or),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_bitwise_xor(
        &self,
        key: Ptr<Ptr<GenericBitwiseXor>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericBitwiseXor>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericBitwiseXor = {
            let mut v = rt::room!(HashKeyGenericBitwiseXor);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericBitwiseXor::get_hash_plain_generic_bitwise_xor),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_decrement(
        &self,
        key: Ptr<Ptr<GenericDecrement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericDecrement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericDecrement = {
            let mut v = rt::room!(HashKeyGenericDecrement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericDecrement::get_hash_plain_generic_decrement),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_divide(&self, key: Ptr<Ptr<GenericDivide>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericDivide>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericDivide = {
            let mut v = rt::room!(HashKeyGenericDivide);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericDivide::get_hash_plain_generic_divide),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_equal(&self, key: Ptr<Ptr<GenericEqual>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericEqual>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericEqual = {
            let mut v = rt::room!(HashKeyGenericEqual);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericEqual::get_hash_plain_generic_equal),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_exponentiate(
        &self,
        key: Ptr<Ptr<GenericExponentiate>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericExponentiate>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericExponentiate = {
            let mut v = rt::room!(HashKeyGenericExponentiate);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericExponentiate::get_hash_plain_generic_exponentiate),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_greater_than(
        &self,
        key: Ptr<Ptr<GenericGreaterThan>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericGreaterThan>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericGreaterThan = {
            let mut v = rt::room!(HashKeyGenericGreaterThan);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericGreaterThan::get_hash_plain_generic_greater_than),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_greater_than_or_equal(
        &self,
        key: Ptr<Ptr<GenericGreaterThanOrEqual>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericGreaterThanOrEqual>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericGreaterThanOrEqual = {
            let mut v = rt::room!(HashKeyGenericGreaterThanOrEqual);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericGreaterThanOrEqual::get_hash_plain_generic_greater_than_or_equal),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_increment(
        &self,
        key: Ptr<Ptr<GenericIncrement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericIncrement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericIncrement = {
            let mut v = rt::room!(HashKeyGenericIncrement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericIncrement::get_hash_plain_generic_increment),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_less_than(
        &self,
        key: Ptr<Ptr<GenericLessThan>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericLessThan>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericLessThan = {
            let mut v = rt::room!(HashKeyGenericLessThan);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericLessThan::get_hash_plain_generic_less_than),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_less_than_or_equal(
        &self,
        key: Ptr<Ptr<GenericLessThanOrEqual>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericLessThanOrEqual>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericLessThanOrEqual = {
            let mut v = rt::room!(HashKeyGenericLessThanOrEqual);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericLessThanOrEqual::get_hash_plain_generic_less_than_or_equal),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_modulus(&self, key: Ptr<Ptr<GenericModulus>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericModulus>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericModulus = {
            let mut v = rt::room!(HashKeyGenericModulus);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericModulus::get_hash_plain_generic_modulus),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_multiply(&self, key: Ptr<Ptr<GenericMultiply>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericMultiply>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericMultiply = {
            let mut v = rt::room!(HashKeyGenericMultiply);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericMultiply::get_hash_plain_generic_multiply),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_negate(&self, key: Ptr<Ptr<GenericNegate>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericNegate>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericNegate = {
            let mut v = rt::room!(HashKeyGenericNegate);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericNegate::get_hash_plain_generic_negate),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_shift_left(
        &self,
        key: Ptr<Ptr<GenericShiftLeft>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericShiftLeft>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericShiftLeft = {
            let mut v = rt::room!(HashKeyGenericShiftLeft);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericShiftLeft::get_hash_plain_generic_shift_left),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_shift_right(
        &self,
        key: Ptr<Ptr<GenericShiftRight>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericShiftRight>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericShiftRight = {
            let mut v = rt::room!(HashKeyGenericShiftRight);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericShiftRight::get_hash_plain_generic_shift_right),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_shift_right_logical(
        &self,
        key: Ptr<Ptr<GenericShiftRightLogical>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericShiftRightLogical>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericShiftRightLogical = {
            let mut v = rt::room!(HashKeyGenericShiftRightLogical);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericShiftRightLogical::get_hash_plain_generic_shift_right_logical),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_strict_equal(
        &self,
        key: Ptr<Ptr<GenericStrictEqual>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericStrictEqual>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericStrictEqual = {
            let mut v = rt::room!(HashKeyGenericStrictEqual);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericStrictEqual::get_hash_plain_generic_strict_equal),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_generic_subtract(&self, key: Ptr<Ptr<GenericSubtract>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GenericSubtract>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGenericSubtract = {
            let mut v = rt::room!(HashKeyGenericSubtract);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGenericSubtract::get_hash_plain_generic_subtract),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_get_continuation_preserved_embedder_data(
        &self,
        key: Ptr<Ptr<GetContinuationPreservedEmbedderData>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GetContinuationPreservedEmbedderData>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGetContinuationPreservedEmbedderData = {
            let mut v = rt::room!(HashKeyGetContinuationPreservedEmbedderData);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(Self::to_slot(prepare_insert_small_non_soo(self.common_mut(), Self::get_policy_functions(), hash_key.p().cast(), Some(HashKeyGetContinuationPreservedEmbedderData::get_hash_plain_get_continuation_preserved_embedder_data))), true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_get_iterator(&self, key: Ptr<Ptr<GetIterator>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GetIterator>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGetIterator = {
            let mut v = rt::room!(HashKeyGetIterator);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGetIterator::get_hash_plain_get_iterator),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_get_keyed_generic(
        &self,
        key: Ptr<Ptr<GetKeyedGeneric>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GetKeyedGeneric>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGetKeyedGeneric = {
            let mut v = rt::room!(HashKeyGetKeyedGeneric);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGetKeyedGeneric::get_hash_plain_get_keyed_generic),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_get_second_returned_value(
        &self,
        key: Ptr<Ptr<GetSecondReturnedValue>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GetSecondReturnedValue>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGetSecondReturnedValue = {
            let mut v = rt::room!(HashKeyGetSecondReturnedValue);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGetSecondReturnedValue::get_hash_plain_get_second_returned_value),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_get_template_object(
        &self,
        key: Ptr<Ptr<GetTemplateObject>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<GetTemplateObject>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyGetTemplateObject = {
            let mut v = rt::room!(HashKeyGetTemplateObject);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyGetTemplateObject::get_hash_plain_get_template_object),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_handle_no_heap_writes_interrupt(
        &self,
        key: Ptr<Ptr<HandleNoHeapWritesInterrupt>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<HandleNoHeapWritesInterrupt>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyHandleNoHeapWritesInterrupt = {
            let mut v = rt::room!(HashKeyHandleNoHeapWritesInterrupt);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyHandleNoHeapWritesInterrupt::get_hash_plain_handle_no_heap_writes_interrupt),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_has_in_prototype_chain(
        &self,
        key: Ptr<Ptr<HasInPrototypeChain>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<HasInPrototypeChain>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyHasInPrototypeChain = {
            let mut v = rt::room!(HashKeyHasInPrototypeChain);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyHasInPrototypeChain::get_hash_plain_has_in_prototype_chain),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_heap_constant(&self, key: Ptr<Ptr<HeapConstant>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<HeapConstant>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyHeapConstant = {
            let mut v = rt::room!(HashKeyHeapConstant);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyHeapConstant::get_hash_plain_heap_constant),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_holey_float64_constant(
        &self,
        key: Ptr<Ptr<HoleyFloat64Constant>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<HoleyFloat64Constant>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyHoleyFloat64Constant = {
            let mut v = rt::room!(HashKeyHoleyFloat64Constant);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyHoleyFloat64Constant::get_hash_plain_holey_float64_constant),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_holey_float64_is_undefined_or_hole(
        &self,
        key: Ptr<Ptr<HoleyFloat64IsUndefinedOrHole>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<HoleyFloat64IsUndefinedOrHole>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyHoleyFloat64IsUndefinedOrHole = {
            let mut v = rt::room!(HashKeyHoleyFloat64IsUndefinedOrHole);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyHoleyFloat64IsUndefinedOrHole::get_hash_plain_holey_float64_is_undefined_or_hole),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_holey_float64_to_tagged(
        &self,
        key: Ptr<Ptr<HoleyFloat64ToTagged>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<HoleyFloat64ToTagged>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyHoleyFloat64ToTagged = {
            let mut v = rt::room!(HashKeyHoleyFloat64ToTagged);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyHoleyFloat64ToTagged::get_hash_plain_holey_float64_to_tagged),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_identity(&self, key: Ptr<Ptr<Identity>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Identity>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyIdentity = {
            let mut v = rt::room!(HashKeyIdentity);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyIdentity::get_hash_plain_identity),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_initial_value(&self, key: Ptr<Ptr<InitialValue>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<InitialValue>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInitialValue = {
            let mut v = rt::room!(HashKeyInitialValue);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInitialValue::get_hash_plain_initial_value),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_abs_with_overflow(
        &self,
        key: Ptr<Ptr<Int32AbsWithOverflow>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32AbsWithOverflow>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32AbsWithOverflow = {
            let mut v = rt::room!(HashKeyInt32AbsWithOverflow);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32AbsWithOverflow::get_hash_plain_int32_abs_with_overflow),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_add(&self, key: Ptr<Ptr<Int32Add>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32Add>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32Add = {
            let mut v = rt::room!(HashKeyInt32Add);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32Add::get_hash_plain_int32_add),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_add_with_overflow(
        &self,
        key: Ptr<Ptr<Int32AddWithOverflow>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32AddWithOverflow>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32AddWithOverflow = {
            let mut v = rt::room!(HashKeyInt32AddWithOverflow);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32AddWithOverflow::get_hash_plain_int32_add_with_overflow),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_bitwise_and(
        &self,
        key: Ptr<Ptr<Int32BitwiseAnd>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32BitwiseAnd>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32BitwiseAnd = {
            let mut v = rt::room!(HashKeyInt32BitwiseAnd);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32BitwiseAnd::get_hash_plain_int32_bitwise_and),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_bitwise_not(
        &self,
        key: Ptr<Ptr<Int32BitwiseNot>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32BitwiseNot>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32BitwiseNot = {
            let mut v = rt::room!(HashKeyInt32BitwiseNot);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32BitwiseNot::get_hash_plain_int32_bitwise_not),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_bitwise_or(&self, key: Ptr<Ptr<Int32BitwiseOr>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32BitwiseOr>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32BitwiseOr = {
            let mut v = rt::room!(HashKeyInt32BitwiseOr);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32BitwiseOr::get_hash_plain_int32_bitwise_or),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_bitwise_xor(
        &self,
        key: Ptr<Ptr<Int32BitwiseXor>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32BitwiseXor>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32BitwiseXor = {
            let mut v = rt::room!(HashKeyInt32BitwiseXor);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32BitwiseXor::get_hash_plain_int32_bitwise_xor),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_compare(&self, key: Ptr<Ptr<Int32Compare>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32Compare>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32Compare = {
            let mut v = rt::room!(HashKeyInt32Compare);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32Compare::get_hash_plain_int32_compare),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_constant(&self, key: Ptr<Ptr<Int32Constant>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32Constant>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32Constant = {
            let mut v = rt::room!(HashKeyInt32Constant);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32Constant::get_hash_plain_int32_constant),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_count_leading_zeros(
        &self,
        key: Ptr<Ptr<Int32CountLeadingZeros>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32CountLeadingZeros>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32CountLeadingZeros = {
            let mut v = rt::room!(HashKeyInt32CountLeadingZeros);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32CountLeadingZeros::get_hash_plain_int32_count_leading_zeros),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_decrement(&self, key: Ptr<Ptr<Int32Decrement>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32Decrement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32Decrement = {
            let mut v = rt::room!(HashKeyInt32Decrement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32Decrement::get_hash_plain_int32_decrement),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_decrement_with_overflow(
        &self,
        key: Ptr<Ptr<Int32DecrementWithOverflow>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32DecrementWithOverflow>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32DecrementWithOverflow = {
            let mut v = rt::room!(HashKeyInt32DecrementWithOverflow);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32DecrementWithOverflow::get_hash_plain_int32_decrement_with_overflow),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_divide(&self, key: Ptr<Ptr<Int32Divide>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32Divide>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32Divide = {
            let mut v = rt::room!(HashKeyInt32Divide);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32Divide::get_hash_plain_int32_divide),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_divide_with_overflow(
        &self,
        key: Ptr<Ptr<Int32DivideWithOverflow>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32DivideWithOverflow>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32DivideWithOverflow = {
            let mut v = rt::room!(HashKeyInt32DivideWithOverflow);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32DivideWithOverflow::get_hash_plain_int32_divide_with_overflow),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_increment(&self, key: Ptr<Ptr<Int32Increment>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32Increment>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32Increment = {
            let mut v = rt::room!(HashKeyInt32Increment);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32Increment::get_hash_plain_int32_increment),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_increment_with_overflow(
        &self,
        key: Ptr<Ptr<Int32IncrementWithOverflow>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32IncrementWithOverflow>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32IncrementWithOverflow = {
            let mut v = rt::room!(HashKeyInt32IncrementWithOverflow);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32IncrementWithOverflow::get_hash_plain_int32_increment_with_overflow),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_modulus_with_overflow(
        &self,
        key: Ptr<Ptr<Int32ModulusWithOverflow>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32ModulusWithOverflow>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32ModulusWithOverflow = {
            let mut v = rt::room!(HashKeyInt32ModulusWithOverflow);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32ModulusWithOverflow::get_hash_plain_int32_modulus_with_overflow),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_multiply(&self, key: Ptr<Ptr<Int32Multiply>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32Multiply>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32Multiply = {
            let mut v = rt::room!(HashKeyInt32Multiply);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32Multiply::get_hash_plain_int32_multiply),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_multiply_overflown_bits(
        &self,
        key: Ptr<Ptr<Int32MultiplyOverflownBits>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32MultiplyOverflownBits>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32MultiplyOverflownBits = {
            let mut v = rt::room!(HashKeyInt32MultiplyOverflownBits);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32MultiplyOverflownBits::get_hash_plain_int32_multiply_overflown_bits),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_multiply_with_overflow(
        &self,
        key: Ptr<Ptr<Int32MultiplyWithOverflow>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32MultiplyWithOverflow>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32MultiplyWithOverflow = {
            let mut v = rt::room!(HashKeyInt32MultiplyWithOverflow);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32MultiplyWithOverflow::get_hash_plain_int32_multiply_with_overflow),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_negate_with_overflow(
        &self,
        key: Ptr<Ptr<Int32NegateWithOverflow>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32NegateWithOverflow>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32NegateWithOverflow = {
            let mut v = rt::room!(HashKeyInt32NegateWithOverflow);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32NegateWithOverflow::get_hash_plain_int32_negate_with_overflow),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_shift_left(&self, key: Ptr<Ptr<Int32ShiftLeft>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32ShiftLeft>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32ShiftLeft = {
            let mut v = rt::room!(HashKeyInt32ShiftLeft);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32ShiftLeft::get_hash_plain_int32_shift_left),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_shift_right(
        &self,
        key: Ptr<Ptr<Int32ShiftRight>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32ShiftRight>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32ShiftRight = {
            let mut v = rt::room!(HashKeyInt32ShiftRight);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32ShiftRight::get_hash_plain_int32_shift_right),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_shift_right_logical(
        &self,
        key: Ptr<Ptr<Int32ShiftRightLogical>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32ShiftRightLogical>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32ShiftRightLogical = {
            let mut v = rt::room!(HashKeyInt32ShiftRightLogical);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32ShiftRightLogical::get_hash_plain_int32_shift_right_logical),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_subtract(&self, key: Ptr<Ptr<Int32Subtract>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32Subtract>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32Subtract = {
            let mut v = rt::room!(HashKeyInt32Subtract);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32Subtract::get_hash_plain_int32_subtract),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_subtract_with_overflow(
        &self,
        key: Ptr<Ptr<Int32SubtractWithOverflow>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32SubtractWithOverflow>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32SubtractWithOverflow = {
            let mut v = rt::room!(HashKeyInt32SubtractWithOverflow);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32SubtractWithOverflow::get_hash_plain_int32_subtract_with_overflow),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_to_boolean(&self, key: Ptr<Ptr<Int32ToBoolean>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32ToBoolean>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32ToBoolean = {
            let mut v = rt::room!(HashKeyInt32ToBoolean);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32ToBoolean::get_hash_plain_int32_to_boolean),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_to_number(&self, key: Ptr<Ptr<Int32ToNumber>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32ToNumber>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32ToNumber = {
            let mut v = rt::room!(HashKeyInt32ToNumber);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32ToNumber::get_hash_plain_int32_to_number),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_to_string(&self, key: Ptr<Ptr<Int32ToString>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32ToString>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32ToString = {
            let mut v = rt::room!(HashKeyInt32ToString);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32ToString::get_hash_plain_int32_to_string),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int32_to_uint8_clamped(
        &self,
        key: Ptr<Ptr<Int32ToUint8Clamped>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Int32ToUint8Clamped>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyInt32ToUint8Clamped = {
            let mut v = rt::room!(HashKeyInt32ToUint8Clamped);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInt32ToUint8Clamped::get_hash_plain_int32_to_uint8_clamped),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int_ptr_constant(&self, key: Ptr<Ptr<IntPtrConstant>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<IntPtrConstant>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyIntPtrConstant = {
            let mut v = rt::room!(HashKeyIntPtrConstant);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyIntPtrConstant::get_hash_plain_int_ptr_constant),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int_ptr_to_boolean(
        &self,
        key: Ptr<Ptr<IntPtrToBoolean>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<IntPtrToBoolean>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyIntPtrToBoolean = {
            let mut v = rt::room!(HashKeyIntPtrToBoolean);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyIntPtrToBoolean::get_hash_plain_int_ptr_to_boolean),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_int_ptr_to_number(&self, key: Ptr<Ptr<IntPtrToNumber>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<IntPtrToNumber>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyIntPtrToNumber = {
            let mut v = rt::room!(HashKeyIntPtrToNumber);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyIntPtrToNumber::get_hash_plain_int_ptr_to_number),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_jump(&self, key: Ptr<Ptr<Jump>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Jump>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyJump = {
            let mut v = rt::room!(HashKeyJump);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyJump::get_hash_plain_jump),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_jump_loop(&self, key: Ptr<Ptr<JumpLoop>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<JumpLoop>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyJumpLoop = {
            let mut v = rt::room!(HashKeyJumpLoop);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyJumpLoop::get_hash_plain_jump_loop),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_context_slot(
        &self,
        key: Ptr<Ptr<LoadContextSlot>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadContextSlot>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadContextSlot = {
            let mut v = rt::room!(HashKeyLoadContextSlot);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadContextSlot::get_hash_plain_load_context_slot),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_context_slot_no_cells(
        &self,
        key: Ptr<Ptr<LoadContextSlotNoCells>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadContextSlotNoCells>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadContextSlotNoCells = {
            let mut v = rt::room!(HashKeyLoadContextSlotNoCells);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadContextSlotNoCells::get_hash_plain_load_context_slot_no_cells),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_data_view_byte_length(
        &self,
        key: Ptr<Ptr<LoadDataViewByteLength>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadDataViewByteLength>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadDataViewByteLength = {
            let mut v = rt::room!(HashKeyLoadDataViewByteLength);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadDataViewByteLength::get_hash_plain_load_data_view_byte_length),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_data_view_data_pointer(
        &self,
        key: Ptr<Ptr<LoadDataViewDataPointer>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadDataViewDataPointer>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadDataViewDataPointer = {
            let mut v = rt::room!(HashKeyLoadDataViewDataPointer);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadDataViewDataPointer::get_hash_plain_load_data_view_data_pointer),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_dictionary_field(
        &self,
        key: Ptr<Ptr<LoadDictionaryField>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadDictionaryField>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadDictionaryField = {
            let mut v = rt::room!(HashKeyLoadDictionaryField);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadDictionaryField::get_hash_plain_load_dictionary_field),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_double_constant_typed_array_element(
        &self,
        key: Ptr<Ptr<LoadDoubleConstantTypedArrayElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadDoubleConstantTypedArrayElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadDoubleConstantTypedArrayElement = {
            let mut v = rt::room!(HashKeyLoadDoubleConstantTypedArrayElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(
                    HashKeyLoadDoubleConstantTypedArrayElement::get_hash_plain_load_double_constant_typed_array_element,
                ),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_double_data_view_element(
        &self,
        key: Ptr<Ptr<LoadDoubleDataViewElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadDoubleDataViewElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadDoubleDataViewElement = {
            let mut v = rt::room!(HashKeyLoadDoubleDataViewElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadDoubleDataViewElement::get_hash_plain_load_double_data_view_element),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_double_typed_array_element(
        &self,
        key: Ptr<Ptr<LoadDoubleTypedArrayElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadDoubleTypedArrayElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadDoubleTypedArrayElement = {
            let mut v = rt::room!(HashKeyLoadDoubleTypedArrayElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadDoubleTypedArrayElement::get_hash_plain_load_double_typed_array_element),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_enum_cache_length(
        &self,
        key: Ptr<Ptr<LoadEnumCacheLength>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadEnumCacheLength>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadEnumCacheLength = {
            let mut v = rt::room!(HashKeyLoadEnumCacheLength);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadEnumCacheLength::get_hash_plain_load_enum_cache_length),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_fixed_array_element(
        &self,
        key: Ptr<Ptr<LoadFixedArrayElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadFixedArrayElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadFixedArrayElement = {
            let mut v = rt::room!(HashKeyLoadFixedArrayElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadFixedArrayElement::get_hash_plain_load_fixed_array_element),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_fixed_double_array_element(
        &self,
        key: Ptr<Ptr<LoadFixedDoubleArrayElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadFixedDoubleArrayElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadFixedDoubleArrayElement = {
            let mut v = rt::room!(HashKeyLoadFixedDoubleArrayElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadFixedDoubleArrayElement::get_hash_plain_load_fixed_double_array_element),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_float64(&self, key: Ptr<Ptr<LoadFloat64>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadFloat64 = {
            let mut v = rt::room!(HashKeyLoadFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadFloat64::get_hash_plain_load_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_global(&self, key: Ptr<Ptr<LoadGlobal>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadGlobal>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadGlobal = {
            let mut v = rt::room!(HashKeyLoadGlobal);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadGlobal::get_hash_plain_load_global),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_holey_fixed_double_array_element(
        &self,
        key: Ptr<Ptr<LoadHoleyFixedDoubleArrayElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadHoleyFixedDoubleArrayElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadHoleyFixedDoubleArrayElement = {
            let mut v = rt::room!(HashKeyLoadHoleyFixedDoubleArrayElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadHoleyFixedDoubleArrayElement::get_hash_plain_load_holey_fixed_double_array_element),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_int32(&self, key: Ptr<Ptr<LoadInt32>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadInt32 = {
            let mut v = rt::room!(HashKeyLoadInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadInt32::get_hash_plain_load_int32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_int32_data_view_element(
        &self,
        key: Ptr<Ptr<LoadInt32DataViewElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadInt32DataViewElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadInt32DataViewElement = {
            let mut v = rt::room!(HashKeyLoadInt32DataViewElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadInt32DataViewElement::get_hash_plain_load_int32_data_view_element),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_named_from_super_generic(
        &self,
        key: Ptr<Ptr<LoadNamedFromSuperGeneric>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadNamedFromSuperGeneric>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadNamedFromSuperGeneric = {
            let mut v = rt::room!(HashKeyLoadNamedFromSuperGeneric);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadNamedFromSuperGeneric::get_hash_plain_load_named_from_super_generic),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_named_generic(
        &self,
        key: Ptr<Ptr<LoadNamedGeneric>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadNamedGeneric>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadNamedGeneric = {
            let mut v = rt::room!(HashKeyLoadNamedGeneric);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadNamedGeneric::get_hash_plain_load_named_generic),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_signed_int_constant_typed_array_element(
        &self,
        key: Ptr<Ptr<LoadSignedIntConstantTypedArrayElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadSignedIntConstantTypedArrayElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadSignedIntConstantTypedArrayElement = {
            let mut v = rt::room!(HashKeyLoadSignedIntConstantTypedArrayElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(Self::to_slot(prepare_insert_small_non_soo(self.common_mut(), Self::get_policy_functions(), hash_key.p().cast(), Some(HashKeyLoadSignedIntConstantTypedArrayElement::get_hash_plain_load_signed_int_constant_typed_array_element))), true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_signed_int_typed_array_element(
        &self,
        key: Ptr<Ptr<LoadSignedIntTypedArrayElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadSignedIntTypedArrayElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadSignedIntTypedArrayElement = {
            let mut v = rt::room!(HashKeyLoadSignedIntTypedArrayElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadSignedIntTypedArrayElement::get_hash_plain_load_signed_int_typed_array_element),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_tagged_field(
        &self,
        key: Ptr<Ptr<LoadTaggedField>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadTaggedField>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadTaggedField_2 = {
            let mut v = rt::room!(HashKeyLoadTaggedField_2);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadTaggedField_2::get_hash_plain_load_tagged_field),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_tagged_field_by_field_index(
        &self,
        key: Ptr<Ptr<LoadTaggedFieldByFieldIndex>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadTaggedFieldByFieldIndex>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadTaggedFieldByFieldIndex = {
            let mut v = rt::room!(HashKeyLoadTaggedFieldByFieldIndex);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadTaggedFieldByFieldIndex::get_hash_plain_load_tagged_field_by_field_index),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_typed_array_length(
        &self,
        key: Ptr<Ptr<LoadTypedArrayLength>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadTypedArrayLength>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadTypedArrayLength = {
            let mut v = rt::room!(HashKeyLoadTypedArrayLength);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadTypedArrayLength::get_hash_plain_load_typed_array_length),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_uint32_data_view_element(
        &self,
        key: Ptr<Ptr<LoadUint32DataViewElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadUint32DataViewElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadUint32DataViewElement = {
            let mut v = rt::room!(HashKeyLoadUint32DataViewElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadUint32DataViewElement::get_hash_plain_load_uint32_data_view_element),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_unsigned_int_constant_typed_array_element(
        &self,
        key: Ptr<Ptr<LoadUnsignedIntConstantTypedArrayElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadUnsignedIntConstantTypedArrayElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadUnsignedIntConstantTypedArrayElement = {
            let mut v = rt::room!(HashKeyLoadUnsignedIntConstantTypedArrayElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(Self::to_slot(prepare_insert_small_non_soo(self.common_mut(), Self::get_policy_functions(), hash_key.p().cast(), Some(HashKeyLoadUnsignedIntConstantTypedArrayElement::get_hash_plain_load_unsigned_int_constant_typed_array_element))), true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_load_unsigned_int_typed_array_element(
        &self,
        key: Ptr<Ptr<LoadUnsignedIntTypedArrayElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LoadUnsignedIntTypedArrayElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLoadUnsignedIntTypedArrayElement = {
            let mut v = rt::room!(HashKeyLoadUnsignedIntTypedArrayElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLoadUnsignedIntTypedArrayElement::get_hash_plain_load_unsigned_int_typed_array_element),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_logical_not(&self, key: Ptr<Ptr<LogicalNot>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<LogicalNot>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyLogicalNot = {
            let mut v = rt::room!(HashKeyLogicalNot);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyLogicalNot::get_hash_plain_logical_not),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_major_gc_for_compiler_testing(
        &self,
        key: Ptr<Ptr<MajorGCForCompilerTesting>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<MajorGCForCompilerTesting>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyMajorGCForCompilerTesting = {
            let mut v = rt::room!(HashKeyMajorGCForCompilerTesting);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyMajorGCForCompilerTesting::get_hash_plain_major_gc_for_compiler_testing),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_map_prototype_get(
        &self,
        key: Ptr<Ptr<MapPrototypeGet>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<MapPrototypeGet>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyMapPrototypeGet = {
            let mut v = rt::room!(HashKeyMapPrototypeGet);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyMapPrototypeGet::get_hash_plain_map_prototype_get),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_map_prototype_get_int32_key(
        &self,
        key: Ptr<Ptr<MapPrototypeGetInt32Key>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<MapPrototypeGetInt32Key>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyMapPrototypeGetInt32Key = {
            let mut v = rt::room!(HashKeyMapPrototypeGetInt32Key);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyMapPrototypeGetInt32Key::get_hash_plain_map_prototype_get_int32_key),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_maybe_grow_fast_elements(
        &self,
        key: Ptr<Ptr<MaybeGrowFastElements>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<MaybeGrowFastElements>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyMaybeGrowFastElements = {
            let mut v = rt::room!(HashKeyMaybeGrowFastElements);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyMaybeGrowFastElements::get_hash_plain_maybe_grow_fast_elements),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_migrate_map_if_needed(
        &self,
        key: Ptr<Ptr<MigrateMapIfNeeded>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<MigrateMapIfNeeded>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyMigrateMapIfNeeded = {
            let mut v = rt::room!(HashKeyMigrateMapIfNeeded);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyMigrateMapIfNeeded::get_hash_plain_migrate_map_if_needed),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_new_cons_string(&self, key: Ptr<Ptr<NewConsString>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<NewConsString>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyNewConsString = {
            let mut v = rt::room!(HashKeyNewConsString);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyNewConsString::get_hash_plain_new_cons_string),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_number_to_string(&self, key: Ptr<Ptr<NumberToString>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<NumberToString>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyNumberToString = {
            let mut v = rt::room!(HashKeyNumberToString);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyNumberToString::get_hash_plain_number_to_string),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_object_is_array(&self, key: Ptr<Ptr<ObjectIsArray>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ObjectIsArray>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyObjectIsArray = {
            let mut v = rt::room!(HashKeyObjectIsArray);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyObjectIsArray::get_hash_plain_object_is_array),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_process_wasm_argument(
        &self,
        key: Ptr<Ptr<ProcessWasmArgument>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ProcessWasmArgument>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyProcessWasmArgument = {
            let mut v = rt::room!(HashKeyProcessWasmArgument);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyProcessWasmArgument::get_hash_plain_process_wasm_argument),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_reduce_interrupt_budget_for_loop(
        &self,
        key: Ptr<Ptr<ReduceInterruptBudgetForLoop>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ReduceInterruptBudgetForLoop>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyReduceInterruptBudgetForLoop = {
            let mut v = rt::room!(HashKeyReduceInterruptBudgetForLoop);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyReduceInterruptBudgetForLoop::get_hash_plain_reduce_interrupt_budget_for_loop),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_reduce_interrupt_budget_for_return(
        &self,
        key: Ptr<Ptr<ReduceInterruptBudgetForReturn>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ReduceInterruptBudgetForReturn>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyReduceInterruptBudgetForReturn = {
            let mut v = rt::room!(HashKeyReduceInterruptBudgetForReturn);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyReduceInterruptBudgetForReturn::get_hash_plain_reduce_interrupt_budget_for_return),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_register_input(&self, key: Ptr<Ptr<RegisterInput>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<RegisterInput>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyRegisterInput = {
            let mut v = rt::room!(HashKeyRegisterInput);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyRegisterInput::get_hash_plain_register_input),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_rest_length(&self, key: Ptr<Ptr<RestLength>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<RestLength>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyRestLength = {
            let mut v = rt::room!(HashKeyRestLength);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyRestLength::get_hash_plain_rest_length),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_retain(&self, key: Ptr<Ptr<Retain>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Retain>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyRetain = {
            let mut v = rt::room!(HashKeyRetain);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyRetain::get_hash_plain_retain),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_return(&self, key: Ptr<Ptr<Return>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Return>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyReturn = {
            let mut v = rt::room!(HashKeyReturn);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyReturn::get_hash_plain_return),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_returned_value(&self, key: Ptr<Ptr<ReturnedValue>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ReturnedValue>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyReturnedValue = {
            let mut v = rt::room!(HashKeyReturnedValue);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyReturnedValue::get_hash_plain_returned_value),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_root_constant(&self, key: Ptr<Ptr<RootConstant>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<RootConstant>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyRootConstant = {
            let mut v = rt::room!(HashKeyRootConstant);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyRootConstant::get_hash_plain_root_constant),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_set_continuation_preserved_embedder_data(
        &self,
        key: Ptr<Ptr<SetContinuationPreservedEmbedderData>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<SetContinuationPreservedEmbedderData>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeySetContinuationPreservedEmbedderData = {
            let mut v = rt::room!(HashKeySetContinuationPreservedEmbedderData);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(Self::to_slot(prepare_insert_small_non_soo(self.common_mut(), Self::get_policy_functions(), hash_key.p().cast(), Some(HashKeySetContinuationPreservedEmbedderData::get_hash_plain_set_continuation_preserved_embedder_data))), true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_set_keyed_generic(
        &self,
        key: Ptr<Ptr<SetKeyedGeneric>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<SetKeyedGeneric>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeySetKeyedGeneric = {
            let mut v = rt::room!(HashKeySetKeyedGeneric);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeySetKeyedGeneric::get_hash_plain_set_keyed_generic),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_set_named_generic(
        &self,
        key: Ptr<Ptr<SetNamedGeneric>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<SetNamedGeneric>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeySetNamedGeneric = {
            let mut v = rt::room!(HashKeySetNamedGeneric);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeySetNamedGeneric::get_hash_plain_set_named_generic),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_set_pending_message(
        &self,
        key: Ptr<Ptr<SetPendingMessage>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<SetPendingMessage>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeySetPendingMessage = {
            let mut v = rt::room!(HashKeySetPendingMessage);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeySetPendingMessage::get_hash_plain_set_pending_message),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_set_prototype_has(
        &self,
        key: Ptr<Ptr<SetPrototypeHas>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<SetPrototypeHas>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeySetPrototypeHas = {
            let mut v = rt::room!(HashKeySetPrototypeHas);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeySetPrototypeHas::get_hash_plain_set_prototype_has),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_smi_constant(&self, key: Ptr<Ptr<SmiConstant>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<SmiConstant>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeySmiConstant = {
            let mut v = rt::room!(HashKeySmiConstant);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeySmiConstant::get_hash_plain_smi_constant),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_smi_to_string(&self, key: Ptr<Ptr<SmiToString>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<SmiToString>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeySmiToString = {
            let mut v = rt::room!(HashKeySmiToString);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeySmiToString::get_hash_plain_smi_to_string),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_context_slot_with_write_barrier(
        &self,
        key: Ptr<Ptr<StoreContextSlotWithWriteBarrier>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreContextSlotWithWriteBarrier>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreContextSlotWithWriteBarrier = {
            let mut v = rt::room!(HashKeyStoreContextSlotWithWriteBarrier);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStoreContextSlotWithWriteBarrier::get_hash_plain_store_context_slot_with_write_barrier),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_double_constant_typed_array_element(
        &self,
        key: Ptr<Ptr<StoreDoubleConstantTypedArrayElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreDoubleConstantTypedArrayElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreDoubleConstantTypedArrayElement = {
            let mut v = rt::room!(HashKeyStoreDoubleConstantTypedArrayElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(Self::to_slot(prepare_insert_small_non_soo(self.common_mut(), Self::get_policy_functions(), hash_key.p().cast(), Some(HashKeyStoreDoubleConstantTypedArrayElement::get_hash_plain_store_double_constant_typed_array_element))), true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_double_data_view_element(
        &self,
        key: Ptr<Ptr<StoreDoubleDataViewElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreDoubleDataViewElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreDoubleDataViewElement = {
            let mut v = rt::room!(HashKeyStoreDoubleDataViewElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStoreDoubleDataViewElement::get_hash_plain_store_double_data_view_element),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_double_typed_array_element(
        &self,
        key: Ptr<Ptr<StoreDoubleTypedArrayElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreDoubleTypedArrayElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreDoubleTypedArrayElement = {
            let mut v = rt::room!(HashKeyStoreDoubleTypedArrayElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStoreDoubleTypedArrayElement::get_hash_plain_store_double_typed_array_element),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_fixed_array_element_no_write_barrier(
        &self,
        key: Ptr<Ptr<StoreFixedArrayElementNoWriteBarrier>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreFixedArrayElementNoWriteBarrier>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreFixedArrayElementNoWriteBarrier = {
            let mut v = rt::room!(HashKeyStoreFixedArrayElementNoWriteBarrier);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(Self::to_slot(prepare_insert_small_non_soo(self.common_mut(), Self::get_policy_functions(), hash_key.p().cast(), Some(HashKeyStoreFixedArrayElementNoWriteBarrier::get_hash_plain_store_fixed_array_element_no_write_barrier))), true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_fixed_array_element_with_write_barrier(
        &self,
        key: Ptr<Ptr<StoreFixedArrayElementWithWriteBarrier>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreFixedArrayElementWithWriteBarrier>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreFixedArrayElementWithWriteBarrier = {
            let mut v = rt::room!(HashKeyStoreFixedArrayElementWithWriteBarrier);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(Self::to_slot(prepare_insert_small_non_soo(self.common_mut(), Self::get_policy_functions(), hash_key.p().cast(), Some(HashKeyStoreFixedArrayElementWithWriteBarrier::get_hash_plain_store_fixed_array_element_with_write_barrier))), true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_fixed_double_array_element(
        &self,
        key: Ptr<Ptr<StoreFixedDoubleArrayElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreFixedDoubleArrayElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreFixedDoubleArrayElement = {
            let mut v = rt::room!(HashKeyStoreFixedDoubleArrayElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStoreFixedDoubleArrayElement::get_hash_plain_store_fixed_double_array_element),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_fixed_double_array_hole(
        &self,
        key: Ptr<Ptr<StoreFixedDoubleArrayHole>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreFixedDoubleArrayHole>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreFixedDoubleArrayHole = {
            let mut v = rt::room!(HashKeyStoreFixedDoubleArrayHole);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStoreFixedDoubleArrayHole::get_hash_plain_store_fixed_double_array_hole),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_fixed_holey_double_array_element(
        &self,
        key: Ptr<Ptr<StoreFixedHoleyDoubleArrayElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreFixedHoleyDoubleArrayElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreFixedHoleyDoubleArrayElement = {
            let mut v = rt::room!(HashKeyStoreFixedHoleyDoubleArrayElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStoreFixedHoleyDoubleArrayElement::get_hash_plain_store_fixed_holey_double_array_element),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_float64(&self, key: Ptr<Ptr<StoreFloat64>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreFloat64 = {
            let mut v = rt::room!(HashKeyStoreFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStoreFloat64::get_hash_plain_store_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_float64_context_cell(
        &self,
        key: Ptr<Ptr<StoreFloat64ContextCell>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreFloat64ContextCell>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreFloat64ContextCell = {
            let mut v = rt::room!(HashKeyStoreFloat64ContextCell);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStoreFloat64ContextCell::get_hash_plain_store_float64_context_cell),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_global(&self, key: Ptr<Ptr<StoreGlobal>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreGlobal>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreGlobal = {
            let mut v = rt::room!(HashKeyStoreGlobal);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStoreGlobal::get_hash_plain_store_global),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_in_array_literal_generic(
        &self,
        key: Ptr<Ptr<StoreInArrayLiteralGeneric>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreInArrayLiteralGeneric>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreInArrayLiteralGeneric = {
            let mut v = rt::room!(HashKeyStoreInArrayLiteralGeneric);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStoreInArrayLiteralGeneric::get_hash_plain_store_in_array_literal_generic),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_int32(&self, key: Ptr<Ptr<StoreInt32>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreInt32 = {
            let mut v = rt::room!(HashKeyStoreInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStoreInt32::get_hash_plain_store_int32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_int32_context_cell(
        &self,
        key: Ptr<Ptr<StoreInt32ContextCell>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreInt32ContextCell>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreInt32ContextCell = {
            let mut v = rt::room!(HashKeyStoreInt32ContextCell);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStoreInt32ContextCell::get_hash_plain_store_int32_context_cell),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_int32_data_view_element(
        &self,
        key: Ptr<Ptr<StoreInt32DataViewElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreInt32DataViewElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreInt32DataViewElement = {
            let mut v = rt::room!(HashKeyStoreInt32DataViewElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStoreInt32DataViewElement::get_hash_plain_store_int32_data_view_element),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_int_constant_typed_array_element(
        &self,
        key: Ptr<Ptr<StoreIntConstantTypedArrayElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreIntConstantTypedArrayElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreIntConstantTypedArrayElement = {
            let mut v = rt::room!(HashKeyStoreIntConstantTypedArrayElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStoreIntConstantTypedArrayElement::get_hash_plain_store_int_constant_typed_array_element),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_int_typed_array_element(
        &self,
        key: Ptr<Ptr<StoreIntTypedArrayElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreIntTypedArrayElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreIntTypedArrayElement = {
            let mut v = rt::room!(HashKeyStoreIntTypedArrayElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStoreIntTypedArrayElement::get_hash_plain_store_int_typed_array_element),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_map(&self, key: Ptr<Ptr<StoreMap>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreMap>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreMap = {
            let mut v = rt::room!(HashKeyStoreMap);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStoreMap::get_hash_plain_store_map),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_smi_context_cell(
        &self,
        key: Ptr<Ptr<StoreSmiContextCell>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreSmiContextCell>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreSmiContextCell = {
            let mut v = rt::room!(HashKeyStoreSmiContextCell);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStoreSmiContextCell::get_hash_plain_store_smi_context_cell),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_tagged_field_no_write_barrier(
        &self,
        key: Ptr<Ptr<StoreTaggedFieldNoWriteBarrier>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreTaggedFieldNoWriteBarrier>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreTaggedFieldNoWriteBarrier = {
            let mut v = rt::room!(HashKeyStoreTaggedFieldNoWriteBarrier);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStoreTaggedFieldNoWriteBarrier::get_hash_plain_store_tagged_field_no_write_barrier),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_tagged_field_with_write_barrier(
        &self,
        key: Ptr<Ptr<StoreTaggedFieldWithWriteBarrier>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreTaggedFieldWithWriteBarrier>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreTaggedFieldWithWriteBarrier = {
            let mut v = rt::room!(HashKeyStoreTaggedFieldWithWriteBarrier);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStoreTaggedFieldWithWriteBarrier::get_hash_plain_store_tagged_field_with_write_barrier),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_store_trusted_pointer_field_with_write_barrier(
        &self,
        key: Ptr<Ptr<StoreTrustedPointerFieldWithWriteBarrier>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StoreTrustedPointerFieldWithWriteBarrier>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStoreTrustedPointerFieldWithWriteBarrier = {
            let mut v = rt::room!(HashKeyStoreTrustedPointerFieldWithWriteBarrier);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(Self::to_slot(prepare_insert_small_non_soo(self.common_mut(), Self::get_policy_functions(), hash_key.p().cast(), Some(HashKeyStoreTrustedPointerFieldWithWriteBarrier::get_hash_plain_store_trusted_pointer_field_with_write_barrier))), true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_at(&self, key: Ptr<Ptr<StringAt>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StringAt>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStringAt = {
            let mut v = rt::room!(HashKeyStringAt);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStringAt::get_hash_plain_string_at),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_concat(&self, key: Ptr<Ptr<StringConcat>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StringConcat>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStringConcat = {
            let mut v = rt::room!(HashKeyStringConcat);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStringConcat::get_hash_plain_string_concat),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_equal(&self, key: Ptr<Ptr<StringEqual>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StringEqual>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStringEqual = {
            let mut v = rt::room!(HashKeyStringEqual);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStringEqual::get_hash_plain_string_equal),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_index_of(&self, key: Ptr<Ptr<StringIndexOf>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StringIndexOf>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStringIndexOf = {
            let mut v = rt::room!(HashKeyStringIndexOf);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStringIndexOf::get_hash_plain_string_index_of),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_length(&self, key: Ptr<Ptr<StringLength>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StringLength>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStringLength = {
            let mut v = rt::room!(HashKeyStringLength);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStringLength::get_hash_plain_string_length),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_locale_compare_intl(
        &self,
        key: Ptr<Ptr<StringLocaleCompareIntl>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StringLocaleCompareIntl>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStringLocaleCompareIntl = {
            let mut v = rt::room!(HashKeyStringLocaleCompareIntl);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStringLocaleCompareIntl::get_hash_plain_string_locale_compare_intl),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_slice(&self, key: Ptr<Ptr<StringSlice>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StringSlice>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStringSlice = {
            let mut v = rt::room!(HashKeyStringSlice);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStringSlice::get_hash_plain_string_slice),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_substring(&self, key: Ptr<Ptr<StringSubstring>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<StringSubstring>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyStringSubstring = {
            let mut v = rt::room!(HashKeyStringSubstring);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStringSubstring::get_hash_plain_string_substring),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_switch(&self, key: Ptr<Ptr<Switch>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Switch>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeySwitch = {
            let mut v = rt::room!(HashKeySwitch);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeySwitch::get_hash_plain_switch),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_tagged_count_leading_zeros(
        &self,
        key: Ptr<Ptr<TaggedCountLeadingZeros>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TaggedCountLeadingZeros>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTaggedCountLeadingZeros = {
            let mut v = rt::room!(HashKeyTaggedCountLeadingZeros);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyTaggedCountLeadingZeros::get_hash_plain_tagged_count_leading_zeros),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_tagged_equal(&self, key: Ptr<Ptr<TaggedEqual>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TaggedEqual>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTaggedEqual = {
            let mut v = rt::room!(HashKeyTaggedEqual);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyTaggedEqual::get_hash_plain_tagged_equal),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_tagged_index_constant(
        &self,
        key: Ptr<Ptr<TaggedIndexConstant>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TaggedIndexConstant>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTaggedIndexConstant = {
            let mut v = rt::room!(HashKeyTaggedIndexConstant);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyTaggedIndexConstant::get_hash_plain_tagged_index_constant),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_tagged_not_equal(&self, key: Ptr<Ptr<TaggedNotEqual>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TaggedNotEqual>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTaggedNotEqual = {
            let mut v = rt::room!(HashKeyTaggedNotEqual);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyTaggedNotEqual::get_hash_plain_tagged_not_equal),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_test_instance_of(&self, key: Ptr<Ptr<TestInstanceOf>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TestInstanceOf>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTestInstanceOf = {
            let mut v = rt::room!(HashKeyTestInstanceOf);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyTestInstanceOf::get_hash_plain_test_instance_of),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_test_type_of(&self, key: Ptr<Ptr<TestTypeOf>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TestTypeOf>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTestTypeOf = {
            let mut v = rt::room!(HashKeyTestTypeOf);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyTestTypeOf::get_hash_plain_test_type_of),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_test_undetectable(
        &self,
        key: Ptr<Ptr<TestUndetectable>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TestUndetectable>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTestUndetectable = {
            let mut v = rt::room!(HashKeyTestUndetectable);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyTestUndetectable::get_hash_plain_test_undetectable),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_throw(&self, key: Ptr<Ptr<Throw>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Throw>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyThrow = {
            let mut v = rt::room!(HashKeyThrow);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyThrow::get_hash_plain_throw),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_throw_if_not_callable(
        &self,
        key: Ptr<Ptr<ThrowIfNotCallable>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ThrowIfNotCallable>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyThrowIfNotCallable = {
            let mut v = rt::room!(HashKeyThrowIfNotCallable);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyThrowIfNotCallable::get_hash_plain_throw_if_not_callable),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_throw_if_not_super_constructor(
        &self,
        key: Ptr<Ptr<ThrowIfNotSuperConstructor>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ThrowIfNotSuperConstructor>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyThrowIfNotSuperConstructor = {
            let mut v = rt::room!(HashKeyThrowIfNotSuperConstructor);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyThrowIfNotSuperConstructor::get_hash_plain_throw_if_not_super_constructor),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_throw_reference_error_if_tdz_hole(
        &self,
        key: Ptr<Ptr<ThrowReferenceErrorIfTdzHole>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ThrowReferenceErrorIfTdzHole>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyThrowReferenceErrorIfTdzHole = {
            let mut v = rt::room!(HashKeyThrowReferenceErrorIfTdzHole);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyThrowReferenceErrorIfTdzHole::get_hash_plain_throw_reference_error_if_tdz_hole),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_throw_super_already_called_if_not_tdz_hole(
        &self,
        key: Ptr<Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyThrowSuperAlreadyCalledIfNotTdzHole = {
            let mut v = rt::room!(HashKeyThrowSuperAlreadyCalledIfNotTdzHole);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(Self::to_slot(prepare_insert_small_non_soo(self.common_mut(), Self::get_policy_functions(), hash_key.p().cast(), Some(HashKeyThrowSuperAlreadyCalledIfNotTdzHole::get_hash_plain_throw_super_already_called_if_not_tdz_hole))), true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_throw_super_not_called_if_tdz_hole(
        &self,
        key: Ptr<Ptr<ThrowSuperNotCalledIfTdzHole>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ThrowSuperNotCalledIfTdzHole>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyThrowSuperNotCalledIfTdzHole = {
            let mut v = rt::room!(HashKeyThrowSuperNotCalledIfTdzHole);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyThrowSuperNotCalledIfTdzHole::get_hash_plain_throw_super_not_called_if_tdz_hole),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_to_boolean(&self, key: Ptr<Ptr<ToBoolean>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ToBoolean>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyToBoolean = {
            let mut v = rt::room!(HashKeyToBoolean);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyToBoolean::get_hash_plain_to_boolean),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_to_boolean_logical_not(
        &self,
        key: Ptr<Ptr<ToBooleanLogicalNot>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ToBooleanLogicalNot>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyToBooleanLogicalNot = {
            let mut v = rt::room!(HashKeyToBooleanLogicalNot);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyToBooleanLogicalNot::get_hash_plain_to_boolean_logical_not),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_to_name(&self, key: Ptr<Ptr<ToName>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ToName>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyToName = {
            let mut v = rt::room!(HashKeyToName);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyToName::get_hash_plain_to_name),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_to_number_or_numeric(
        &self,
        key: Ptr<Ptr<ToNumberOrNumeric>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ToNumberOrNumeric>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyToNumberOrNumeric = {
            let mut v = rt::room!(HashKeyToNumberOrNumeric);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyToNumberOrNumeric::get_hash_plain_to_number_or_numeric),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_to_object(&self, key: Ptr<Ptr<ToObject>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ToObject>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyToObject = {
            let mut v = rt::room!(HashKeyToObject);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyToObject::get_hash_plain_to_object),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_to_string(&self, key: Ptr<Ptr<ToString>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ToString>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyToString = {
            let mut v = rt::room!(HashKeyToString);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyToString::get_hash_plain_to_string),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_transition_and_store_array_element(
        &self,
        key: Ptr<Ptr<TransitionAndStoreArrayElement>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TransitionAndStoreArrayElement>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTransitionAndStoreArrayElement = {
            let mut v = rt::room!(HashKeyTransitionAndStoreArrayElement);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyTransitionAndStoreArrayElement::get_hash_plain_transition_and_store_array_element),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_transition_elements_kind(
        &self,
        key: Ptr<Ptr<TransitionElementsKind>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TransitionElementsKind>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTransitionElementsKind = {
            let mut v = rt::room!(HashKeyTransitionElementsKind);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyTransitionElementsKind::get_hash_plain_transition_elements_kind),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_transition_elements_kind_or_check_map(
        &self,
        key: Ptr<Ptr<TransitionElementsKindOrCheckMap>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TransitionElementsKindOrCheckMap>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTransitionElementsKindOrCheckMap = {
            let mut v = rt::room!(HashKeyTransitionElementsKindOrCheckMap);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyTransitionElementsKindOrCheckMap::get_hash_plain_transition_elements_kind_or_check_map),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_trap(&self, key: Ptr<Ptr<Trap>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Trap>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTrap = {
            let mut v = rt::room!(HashKeyTrap);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyTrap::get_hash_plain_trap),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_truncate_checked_number_as_safe_int_to_int32(
        &self,
        key: Ptr<Ptr<TruncateCheckedNumberAsSafeIntToInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TruncateCheckedNumberAsSafeIntToInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTruncateCheckedNumberAsSafeIntToInt32 = {
            let mut v = rt::room!(HashKeyTruncateCheckedNumberAsSafeIntToInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(Self::to_slot(prepare_insert_small_non_soo(self.common_mut(), Self::get_policy_functions(), hash_key.p().cast(), Some(HashKeyTruncateCheckedNumberAsSafeIntToInt32::get_hash_plain_truncate_checked_number_as_safe_int_to_int32))), true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_truncate_checked_number_or_oddball_to_int32(
        &self,
        key: Ptr<Ptr<TruncateCheckedNumberOrOddballToInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TruncateCheckedNumberOrOddballToInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTruncateCheckedNumberOrOddballToInt32 = {
            let mut v = rt::room!(HashKeyTruncateCheckedNumberOrOddballToInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(Self::to_slot(prepare_insert_small_non_soo(self.common_mut(), Self::get_policy_functions(), hash_key.p().cast(), Some(HashKeyTruncateCheckedNumberOrOddballToInt32::get_hash_plain_truncate_checked_number_or_oddball_to_int32))), true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_truncate_float64_as_safe_int_to_int32(
        &self,
        key: Ptr<Ptr<TruncateFloat64AsSafeIntToInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TruncateFloat64AsSafeIntToInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTruncateFloat64AsSafeIntToInt32 = {
            let mut v = rt::room!(HashKeyTruncateFloat64AsSafeIntToInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyTruncateFloat64AsSafeIntToInt32::get_hash_plain_truncate_float64_as_safe_int_to_int32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_truncate_float64_to_int32(
        &self,
        key: Ptr<Ptr<TruncateFloat64ToInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TruncateFloat64ToInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTruncateFloat64ToInt32 = {
            let mut v = rt::room!(HashKeyTruncateFloat64ToInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyTruncateFloat64ToInt32::get_hash_plain_truncate_float64_to_int32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_truncate_holey_float64_as_safe_int_to_int32(
        &self,
        key: Ptr<Ptr<TruncateHoleyFloat64AsSafeIntToInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TruncateHoleyFloat64AsSafeIntToInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTruncateHoleyFloat64AsSafeIntToInt32 = {
            let mut v = rt::room!(HashKeyTruncateHoleyFloat64AsSafeIntToInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(Self::to_slot(prepare_insert_small_non_soo(self.common_mut(), Self::get_policy_functions(), hash_key.p().cast(), Some(HashKeyTruncateHoleyFloat64AsSafeIntToInt32::get_hash_plain_truncate_holey_float64_as_safe_int_to_int32))), true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_truncate_holey_float64_to_int32(
        &self,
        key: Ptr<Ptr<TruncateHoleyFloat64ToInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TruncateHoleyFloat64ToInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTruncateHoleyFloat64ToInt32 = {
            let mut v = rt::room!(HashKeyTruncateHoleyFloat64ToInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyTruncateHoleyFloat64ToInt32::get_hash_plain_truncate_holey_float64_to_int32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_truncate_uint32_to_int32(
        &self,
        key: Ptr<Ptr<TruncateUint32ToInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TruncateUint32ToInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTruncateUint32ToInt32 = {
            let mut v = rt::room!(HashKeyTruncateUint32ToInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyTruncateUint32ToInt32::get_hash_plain_truncate_uint32_to_int32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_truncate_unsafe_number_as_safe_int_to_int32(
        &self,
        key: Ptr<Ptr<TruncateUnsafeNumberAsSafeIntToInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TruncateUnsafeNumberAsSafeIntToInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTruncateUnsafeNumberAsSafeIntToInt32 = {
            let mut v = rt::room!(HashKeyTruncateUnsafeNumberAsSafeIntToInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(Self::to_slot(prepare_insert_small_non_soo(self.common_mut(), Self::get_policy_functions(), hash_key.p().cast(), Some(HashKeyTruncateUnsafeNumberAsSafeIntToInt32::get_hash_plain_truncate_unsafe_number_as_safe_int_to_int32))), true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_truncate_unsafe_number_or_oddball_to_int32(
        &self,
        key: Ptr<Ptr<TruncateUnsafeNumberOrOddballToInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TruncateUnsafeNumberOrOddballToInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTruncateUnsafeNumberOrOddballToInt32 = {
            let mut v = rt::room!(HashKeyTruncateUnsafeNumberOrOddballToInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(Self::to_slot(prepare_insert_small_non_soo(self.common_mut(), Self::get_policy_functions(), hash_key.p().cast(), Some(HashKeyTruncateUnsafeNumberOrOddballToInt32::get_hash_plain_truncate_unsafe_number_or_oddball_to_int32))), true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_trusted_constant(&self, key: Ptr<Ptr<TrustedConstant>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TrustedConstant>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTrustedConstant = {
            let mut v = rt::room!(HashKeyTrustedConstant);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyTrustedConstant::get_hash_plain_trusted_constant),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_turbofan_static_assert(
        &self,
        key: Ptr<Ptr<TurbofanStaticAssert>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<TurbofanStaticAssert>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyTurbofanStaticAssert = {
            let mut v = rt::room!(HashKeyTurbofanStaticAssert);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyTurbofanStaticAssert::get_hash_plain_turbofan_static_assert),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_uint32_constant(&self, key: Ptr<Ptr<Uint32Constant>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Uint32Constant>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyUint32Constant = {
            let mut v = rt::room!(HashKeyUint32Constant);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyUint32Constant::get_hash_plain_uint32_constant),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_uint32_to_number(&self, key: Ptr<Ptr<Uint32ToNumber>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Uint32ToNumber>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyUint32ToNumber = {
            let mut v = rt::room!(HashKeyUint32ToNumber);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyUint32ToNumber::get_hash_plain_uint32_to_number),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_uint32_to_uint8_clamped(
        &self,
        key: Ptr<Ptr<Uint32ToUint8Clamped>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Uint32ToUint8Clamped>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyUint32ToUint8Clamped = {
            let mut v = rt::room!(HashKeyUint32ToUint8Clamped);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyUint32ToUint8Clamped::get_hash_plain_uint32_to_uint8_clamped),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_float64_to_holey_float64(
        &self,
        key: Ptr<Ptr<UnsafeFloat64ToHoleyFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<UnsafeFloat64ToHoleyFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyUnsafeFloat64ToHoleyFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeFloat64ToHoleyFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyUnsafeFloat64ToHoleyFloat64::get_hash_plain_unsafe_float64_to_holey_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_float64_to_int32(
        &self,
        key: Ptr<Ptr<UnsafeFloat64ToInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<UnsafeFloat64ToInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyUnsafeFloat64ToInt32 = {
            let mut v = rt::room!(HashKeyUnsafeFloat64ToInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyUnsafeFloat64ToInt32::get_hash_plain_unsafe_float64_to_int32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_holey_float64_to_float64(
        &self,
        key: Ptr<Ptr<UnsafeHoleyFloat64ToFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<UnsafeHoleyFloat64ToFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyUnsafeHoleyFloat64ToFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeHoleyFloat64ToFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyUnsafeHoleyFloat64ToFloat64::get_hash_plain_unsafe_holey_float64_to_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_holey_float64_to_int32(
        &self,
        key: Ptr<Ptr<UnsafeHoleyFloat64ToInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<UnsafeHoleyFloat64ToInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyUnsafeHoleyFloat64ToInt32 = {
            let mut v = rt::room!(HashKeyUnsafeHoleyFloat64ToInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyUnsafeHoleyFloat64ToInt32::get_hash_plain_unsafe_holey_float64_to_int32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_int32_to_uint32(
        &self,
        key: Ptr<Ptr<UnsafeInt32ToUint32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<UnsafeInt32ToUint32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyUnsafeInt32ToUint32 = {
            let mut v = rt::room!(HashKeyUnsafeInt32ToUint32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyUnsafeInt32ToUint32::get_hash_plain_unsafe_int32_to_uint32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_number_or_oddball_to_float64(
        &self,
        key: Ptr<Ptr<UnsafeNumberOrOddballToFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<UnsafeNumberOrOddballToFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyUnsafeNumberOrOddballToFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeNumberOrOddballToFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyUnsafeNumberOrOddballToFloat64::get_hash_plain_unsafe_number_or_oddball_to_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_number_or_oddball_to_holey_float64(
        &self,
        key: Ptr<Ptr<UnsafeNumberOrOddballToHoleyFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<UnsafeNumberOrOddballToHoleyFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyUnsafeNumberOrOddballToHoleyFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeNumberOrOddballToHoleyFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(Self::to_slot(prepare_insert_small_non_soo(self.common_mut(), Self::get_policy_functions(), hash_key.p().cast(), Some(HashKeyUnsafeNumberOrOddballToHoleyFloat64::get_hash_plain_unsafe_number_or_oddball_to_holey_float64))), true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_number_to_float64(
        &self,
        key: Ptr<Ptr<UnsafeNumberToFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<UnsafeNumberToFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyUnsafeNumberToFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeNumberToFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyUnsafeNumberToFloat64::get_hash_plain_unsafe_number_to_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_smi_tag_float64(
        &self,
        key: Ptr<Ptr<UnsafeSmiTagFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<UnsafeSmiTagFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyUnsafeSmiTagFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeSmiTagFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyUnsafeSmiTagFloat64::get_hash_plain_unsafe_smi_tag_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_smi_tag_holey_float64(
        &self,
        key: Ptr<Ptr<UnsafeSmiTagHoleyFloat64>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<UnsafeSmiTagHoleyFloat64>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyUnsafeSmiTagHoleyFloat64 = {
            let mut v = rt::room!(HashKeyUnsafeSmiTagHoleyFloat64);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyUnsafeSmiTagHoleyFloat64::get_hash_plain_unsafe_smi_tag_holey_float64),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_smi_tag_int32(
        &self,
        key: Ptr<Ptr<UnsafeSmiTagInt32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<UnsafeSmiTagInt32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyUnsafeSmiTagInt32 = {
            let mut v = rt::room!(HashKeyUnsafeSmiTagInt32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyUnsafeSmiTagInt32::get_hash_plain_unsafe_smi_tag_int32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_smi_tag_int_ptr(
        &self,
        key: Ptr<Ptr<UnsafeSmiTagIntPtr>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<UnsafeSmiTagIntPtr>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyUnsafeSmiTagIntPtr = {
            let mut v = rt::room!(HashKeyUnsafeSmiTagIntPtr);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyUnsafeSmiTagIntPtr::get_hash_plain_unsafe_smi_tag_int_ptr),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_smi_tag_uint32(
        &self,
        key: Ptr<Ptr<UnsafeSmiTagUint32>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<UnsafeSmiTagUint32>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyUnsafeSmiTagUint32 = {
            let mut v = rt::room!(HashKeyUnsafeSmiTagUint32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyUnsafeSmiTagUint32::get_hash_plain_unsafe_smi_tag_uint32),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unsafe_smi_untag(&self, key: Ptr<Ptr<UnsafeSmiUntag>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<UnsafeSmiUntag>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyUnsafeSmiUntag = {
            let mut v = rt::room!(HashKeyUnsafeSmiUntag);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyUnsafeSmiUntag::get_hash_plain_unsafe_smi_untag),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_unwrap_string_wrapper(
        &self,
        key: Ptr<Ptr<UnwrapStringWrapper>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<UnwrapStringWrapper>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyUnwrapStringWrapper = {
            let mut v = rt::room!(HashKeyUnwrapStringWrapper);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyUnwrapStringWrapper::get_hash_plain_unwrap_string_wrapper),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_update_js_array_length(
        &self,
        key: Ptr<Ptr<UpdateJSArrayLength>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<UpdateJSArrayLength>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyUpdateJSArrayLength = {
            let mut v = rt::room!(HashKeyUpdateJSArrayLength);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyUpdateJSArrayLength::get_hash_plain_update_js_array_length),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_virtual_object(&self, key: Ptr<Ptr<VirtualObject>>) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<VirtualObject>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyVirtualObject = {
            let mut v = rt::room!(HashKeyVirtualObject);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyVirtualObject::get_hash_plain_virtual_object),
            )),
            true,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_weak_map_prototype_get(
        &self,
        key: Ptr<Ptr<WeakMapPrototypeGet>>,
    ) -> PairNodeBase {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<WeakMapPrototypeGet>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(),
            ) {
                return PairNodeBase::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(), false);
            }
        }
        let mut hash_key: HashKeyWeakMapPrototypeGet = {
            let mut v = rt::room!(HashKeyWeakMapPrototypeGet);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        PairNodeBase::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyWeakMapPrototypeGet::get_hash_plain_weak_map_prototype_get),
            )),
            true,
        )
    }

    pub unsafe fn destroy_slot_fn_impl_plain_snapshot_table_snapshot(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_snapshot_table_snapshot(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
            (),
            false,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetKey {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<ObjectField, Key>> { buf.cast() }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_object_field(
        &self,
        key: Ptr<ObjectField>,
    ) -> pair<Ptr<map_slot_type<ObjectField, Key>>, bool> {
        if !self.empty_when_small() {
            if self.equal_to::<ObjectField, _, _, ()>(*key, self.single_slot::<map_slot_type<ObjectField, Key>>()) {
                return pair::with_u1(self.single_slot::<map_slot_type<ObjectField, Key>>(), false);
            }
        }
        let mut hash_key: HashKeyObjectField = {
            let mut v = rt::room!(HashKeyObjectField);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyObjectField::get_hash_plain_object_field),
            )),
            true,
        )
    }

    pub unsafe fn destroy_slot_fn_impl_plain_key(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_key(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<ObjectField, Key>, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetValueNodeSnapshotTableKey {
    #[inline(always)]
    pub unsafe fn to_slot(
        buf: Ptr<rt::c_void>,
    ) -> Ptr<map_slot_type<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>> {
        buf.cast()
    }

    #[inline]
    pub unsafe fn unchecked_deref_const_iterator(
        it: RawHashSetConstIteratorPhiFlatHashMapPolicyValueNode,
    ) -> Ptr<pair<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>> {
        it.unchecked_deref()
    }

    #[inline]
    pub unsafe fn unchecked_equals_const_iterator(
        a: RawHashSetConstIteratorPhiFlatHashMapPolicyValueNode,
        b: RawHashSetConstIteratorPhiFlatHashMapPolicyValueNode,
    ) -> bool {
        a.unchecked_equals(b)
    }

    pub unsafe fn destroy_slot_fn_impl_plain_value_node_snapshot_table_key(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_value_node_snapshot_table_key(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>,
            (),
            false,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetPhiFlatHashMapPolicy {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<Phi>, Ptr<Phi>>> { buf.cast() }

    pub unsafe fn destroy_slot_fn_impl_plain_phi(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_phi(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<Ptr<Phi>, Ptr<Phi>>, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetIsize {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<ValueNode>, isize>> { buf.cast() }

    pub unsafe fn destroy_slot_fn_impl_plain_isize(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_isize(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<Ptr<ValueNode>, isize>, (), true>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetBasicBlockValueNode {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<ValueNode>, Ptr<BasicBlock>>> { buf.cast() }

    pub unsafe fn destroy_slot_fn_impl_plain_basic_block_value_node(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_basic_block_value_node(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<Ptr<ValueNode>, Ptr<BasicBlock>>, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetValueNodeValueNodeFlatHashMapPolicy {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<ValueNode>, Ptr<ValueNode>>> { buf.cast() }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_phi(
        &self,
        key: Ptr<Ptr<Phi>>,
    ) -> pair<Ptr<map_slot_type<Ptr<ValueNode>, Ptr<ValueNode>>>, bool> {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Phi>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<ValueNode>, Ptr<ValueNode>>>(),
            ) {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<ValueNode>, Ptr<ValueNode>>>(), false);
            }
        }
        let mut hash_key: HashKeyPhi_2 = {
            let mut v = rt::room!(HashKeyPhi_2);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyPhi_2::get_hash_plain_phi),
            )),
            true,
        )
    }

    pub unsafe fn destroy_slot_fn_impl_plain_value_node(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_value_node(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<Ptr<ValueNode>, Ptr<ValueNode>>, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<WasmCodePointer, u32>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_wasm_code_pointer(
        &self,
        key: Ptr<WasmCodePointer>,
    ) -> pair<Ptr<map_slot_type<WasmCodePointer, u32>>, bool> {
        let mut slot = self.single_slot::<map_slot_type<WasmCodePointer, u32>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self
            .equal_to::<WasmCodePointer, _, _, equal_to<WasmCodePointer>, pair<WasmCodePointer, u32>, ()>(*key, slot)
        {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyWasmCodePointer = {
            let mut v = rt::room!(HashKeyWasmCodePointer);
            _ = *self.hash_ref_mut::<Hash<WasmCodePointer>>();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<map_slot_type<WasmCodePointer, u32>>(
            grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyWasmCodePointer::get_hash_plain_wasm_code_pointer),
                force_sampling,
            ),
        );
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn unchecked_deref_const_iterator(
        it: RawHashSetConstIteratorWasmCodePointer,
    ) -> Ptr<pair<WasmCodePointer, u32>> {
        it.unchecked_deref()
    }

    #[inline]
    pub unsafe fn unchecked_equals(
        a: RawHashSetConstIteratorWasmCodePointer,
        b: RawHashSetConstIteratorWasmCodePointer,
    ) -> bool {
        a.unchecked_equals(b)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_wasm_code_pointer(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<WasmCodePointer, u32>,
            Hash<WasmCodePointer>,
            pair<WasmCodePointer, u32>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<Ptr<AstRawString>>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_ast_raw_string(
        &self,
        key: Ptr<Ptr<AstRawString>>,
    ) -> pair<Ptr<Ptr<AstRawString>>, bool> {
        let mut slot = self.single_slot::<Ptr<AstRawString>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self
            .equal_to::<Ptr<AstRawString>, _, _, HashEqEq<Ptr<AstRawString>>, Ptr<AstRawString>, ()>(*key, slot)
        {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyAstRawString = {
            let mut v = rt::room!(HashKeyAstRawString);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<AstRawString>>>();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<Ptr<AstRawString>>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyAstRawString::get_hash_plain_ast_raw_string),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_ast_raw_string(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            Ptr<AstRawString>,
            HashEqHash<Ptr<AstRawString>>,
            Ptr<AstRawString>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<Ptr<PackNode>>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_pack_node(
        &self,
        key: Ptr<Ptr<PackNode>>,
    ) -> pair<Ptr<Ptr<PackNode>>, bool> {
        let mut slot = self.single_slot::<Ptr<PackNode>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<Ptr<PackNode>, _, _, HashEqEq<Ptr<PackNode>>, Ptr<PackNode>, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyPackNode = {
            let mut v = rt::room!(HashKeyPackNode);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<PackNode>>>();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<Ptr<PackNode>>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyPackNode::get_hash_plain_pack_node),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_pack_node(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            Ptr<PackNode>,
            HashEqHash<Ptr<PackNode>>,
            Ptr<PackNode>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<Ptr<Isolate>>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_isolate(&self, key: Ptr<Ptr<Isolate>>) -> pair<Ptr<Ptr<Isolate>>, bool> {
        let mut slot = self.single_slot::<Ptr<Isolate>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<Ptr<Isolate>, _, _, HashEqEq<Ptr<Isolate>>, Ptr<Isolate>, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyIsolate = {
            let mut v = rt::room!(HashKeyIsolate);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<Isolate>>>();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<Ptr<Isolate>>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyIsolate::get_hash_plain_isolate),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_isolate_flat_hash_set_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<Ptr<Isolate>, HashEqHash<Ptr<Isolate>>, Ptr<Isolate>, ()>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<Ptr<NormalPage>>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_normal_page(
        &self,
        key: Ptr<Ptr<NormalPage>>,
    ) -> pair<Ptr<Ptr<NormalPage>>, bool> {
        let mut slot = self.single_slot::<Ptr<NormalPage>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<Ptr<NormalPage>, _, _, HashEqEq<Ptr<NormalPage>>, Ptr<NormalPage>, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyNormalPage = {
            let mut v = rt::room!(HashKeyNormalPage);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<NormalPage>>>();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<Ptr<NormalPage>>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyNormalPage::get_hash_plain_normal_page),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl_2(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashSetPolicy<Ptr<NormalPage>>>::destroy_is_trivial_allocator() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl_plain)
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_normal_page(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            Ptr<NormalPage>,
            HashEqHash<Ptr<NormalPage>>,
            Ptr<NormalPage>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetNone {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo(&self, key: Ptr<V<None_>>) -> pair<Ptr<V<None_>>, bool> {
        let mut slot = self.single_slot::<V<None_>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<V<None_>, _, _, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyNone = {
            let mut v = rt::room!(HashKeyNone);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyNone::get_hash_plain_none),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn destroy_slot_fn_impl_plain_none(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_none(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<V<None_>, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetBasicBlockBasicBlockFlatHashSetPolicy {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo(&self, key: Ptr<Ptr<BasicBlock>>) -> pair<Ptr<Ptr<BasicBlock>>, bool> {
        let mut slot = self.single_slot::<Ptr<BasicBlock>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<Ptr<BasicBlock>, _, _, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyBasicBlock = {
            let mut v = rt::room!(HashKeyBasicBlock);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyBasicBlock::get_hash_plain_basic_block_2),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn destroy_slot_fn_impl_plain_basic_block_basic_block_flat_hash_set_policy(
        p0: *mut rt::c_void,
        p1: *mut rt::c_void,
    ) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_basic_block_basic_block_flat_hash_set_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<Ptr<BasicBlock>, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetDeoptFrame {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo(&self, key: Ptr<Ptr<DeoptFrame>>) -> pair<Ptr<Ptr<DeoptFrame>>, bool> {
        let mut slot = self.single_slot::<Ptr<DeoptFrame>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<Ptr<DeoptFrame>, _, _, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyDeoptFrame = {
            let mut v = rt::room!(HashKeyDeoptFrame);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyDeoptFrame::get_hash_plain_deopt_frame),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn destroy_slot_fn_impl_plain_deopt_frame(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashSetPolicy<Ptr<DeoptFrame>>>::destroy_is_trivial() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl_plain_deopt_frame)
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_deopt_frame(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<Ptr<DeoptFrame>, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<Ptr<InlinedAllocation>>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_inlined_allocation(
        &self,
        key: Ptr<Ptr<InlinedAllocation>>,
    ) -> pair<Ptr<Ptr<InlinedAllocation>>, bool> {
        let mut slot = self.single_slot::<Ptr<InlinedAllocation>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self
            .equal_to::<Ptr<InlinedAllocation>, _, _, HashEqEq<Ptr<InlinedAllocation>>, Ptr<InlinedAllocation>, ()>(
                *key, slot,
            )
        {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyInlinedAllocation = {
            let mut v = rt::room!(HashKeyInlinedAllocation);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<InlinedAllocation>>>();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<Ptr<InlinedAllocation>>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyInlinedAllocation::get_hash_plain_inlined_allocation),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_inlined_allocation(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            Ptr<InlinedAllocation>,
            HashEqHash<Ptr<InlinedAllocation>>,
            Ptr<InlinedAllocation>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetPhiFlatHashSetPolicy {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo(&self, key: Ptr<Ptr<Phi>>) -> pair<Ptr<Ptr<Phi>>, bool> {
        let mut slot = self.single_slot::<Ptr<Phi>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<Ptr<Phi>, _, _, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyPhi = {
            let mut v = rt::room!(HashKeyPhi);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyPhi::get_hash_plain_phi),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn destroy_slot_fn_impl_plain_phi(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_phi(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<Ptr<Phi>, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<Ptr<ValueNode>>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_phi(&self, key: Ptr<Ptr<Phi>>) -> pair<Ptr<Ptr<ValueNode>>, bool> {
        let mut slot = self.single_slot::<Ptr<ValueNode>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<Ptr<Phi>, _, _, HashEqEq<Ptr<ValueNode>>, Ptr<ValueNode>, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyPhi_2 = {
            let mut v = rt::room!(HashKeyPhi_2);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<ValueNode>>>();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<Ptr<ValueNode>>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyPhi_2::get_hash_plain_phi),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_value_node(
        &self,
        key: Ptr<Ptr<ValueNode>>,
    ) -> pair<Ptr<Ptr<ValueNode>>, bool> {
        let mut slot = self.single_slot::<Ptr<ValueNode>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<Ptr<ValueNode>, _, _, HashEqEq<Ptr<ValueNode>>, Ptr<ValueNode>, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyValueNode = {
            let mut v = rt::room!(HashKeyValueNode);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<ValueNode>>>();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<Ptr<ValueNode>>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyValueNode::get_hash_plain_value_node),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_value_node(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            Ptr<ValueNode>,
            HashEqHash<Ptr<ValueNode>>,
            Ptr<ValueNode>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetVirtualObject {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo(
        &self,
        key: Ptr<Ptr<VirtualObject>>,
    ) -> pair<Ptr<Ptr<VirtualObject>>, bool> {
        let mut slot = self.single_slot::<Ptr<VirtualObject>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<Ptr<VirtualObject>, _, _, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyVirtualObject_2 = {
            let mut v = rt::room!(HashKeyVirtualObject_2);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        slot = Self::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyVirtualObject_2::get_hash_plain_virtual_object),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn destroy_slot_fn_impl_plain_virtual_object(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_virtual_object(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<Ptr<VirtualObject>, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_node_base(
        &self,
        key: Ptr<Ptr<NodeBase>>,
    ) -> pair<Ptr<map_slot_type<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>, bool> {
        if !self.empty_when_small() {
            let a = self.single_slot::<map_slot_type<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>();
            if self.equal_to::<Ptr<NodeBase>, _, _, HashEqEq<Ptr<NodeBase>>, pair<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>, ()>(*key, a) {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>(), false);
            }
        }
        let mut hash_key: HashKeyNodeBase = {
            let mut v = rt::room!(HashKeyNodeBase);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<NodeBase>>>();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyNodeBase::get_hash_plain_node_base),
            )),
            true,
        )
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_node_base(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>,
            HashEqHash<Ptr<NodeBase>>,
            pair<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetPhi {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_phi_pair(
        &self,
        key: Ptr<pair<Ptr<Phi>, Ptr<BasicBlock>>>,
    ) -> PairPhiPair {
        if !self.empty_when_small() {
            let a = self.single_slot::<map_slot_type<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>>();
            if self.equal_to::<pair<Ptr<Phi>, Ptr<BasicBlock>>, _, _, equal_to<pair<Ptr<Phi>, Ptr<BasicBlock>>>, pair<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>, FlatHashMapPolicyBase>(*key, a) {
                return PairPhiPair::with_u1(self.single_slot::<map_slot_type<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>>(), false);
            }
        }
        let mut hash_key: HashKeyPhiPair = {
            let mut v = rt::room!(HashKeyPhiPair);
            _ = *self.hash_ref_mut::<Hash<pair<Ptr<Phi>, Ptr<BasicBlock>>>>();
            v.key = *key;
            v
        };
        PairPhiPair::with_u1(
            Self::to_slot::<map_slot_type<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyPhiPair::get_hash_plain_phi_pair),
            )),
            true,
        )
    }

    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn::<
            map_slot_type<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>,
            pair<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl_2(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if CommonPolicyTraitsPhi::destroy_is_trivial_allocator() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl_plain)
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_phi_pair(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>,
            Hash<pair<Ptr<Phi>, Ptr<BasicBlock>>>,
            pair<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>,
            FlatHashMapPolicyBase,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<string, Ptr<HeapEntry>>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_flat_hash_map_policy(
        &self,
        key: Ptr<Ptr<i8>>,
    ) -> pair<Ptr<map_slot_type<string, Ptr<HeapEntry>>>, bool> {
        if !self.empty_when_small() {
            let a = self.single_slot::<map_slot_type<string, Ptr<HeapEntry>>>();
            if self.equal_to_2::<_, _, StringEq, pair<string, Ptr<HeapEntry>>>(*key, a) {
                return pair::with_u1(self.single_slot::<map_slot_type<string, Ptr<HeapEntry>>>(), false);
            }
        }
        let mut hash_key: HashKey<StringHash, Ptr<i8>, true, 0> = {
            let mut v = rt::room!(HashKey<StringHash, Ptr<i8>, true, 0>);
            _ = *self.hash_ref_mut::<StringHash>();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<string, Ptr<HeapEntry>>>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(<HashKey<StringHash, Ptr<i8>, true, 0>>::get_hash_plain_str),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_str(
        &self,
        key: Ptr<Ptr<i8>>,
    ) -> pair<Ptr<map_slot_type<string, Ptr<HeapEntry>>>, bool> {
        if self.is_small() {
            self.find_or_prepare_insert_small_string_flat_hash_map_policy(key)
        } else {
            self.find_or_prepare_insert_large::<_, map_slot_type<string, Ptr<HeapEntry>>, StringHash, string_view>(
                string_view::from_value(*key),
            )
        }
    }

    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn::<map_slot_type<string, Ptr<HeapEntry>>, pair<string, Ptr<HeapEntry>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            p3,
        )
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl::<map_slot_type<string, Ptr<HeapEntry>>, pair<string, Ptr<HeapEntry>>>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_string_flat_hash_map_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<string, Ptr<HeapEntry>>,
            StringHash,
            pair<string, Ptr<HeapEntry>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargets<Register>>> {
    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn::<map_slot_type<i32, GapMoveTargets<Register>>, pair<i32, GapMoveTargets<Register>>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            p3,
        )
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl::<map_slot_type<i32, GapMoveTargets<Register>>, pair<i32, GapMoveTargets<Register>>>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_i32_flat_hash_map_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<i32, GapMoveTargets<Register>>,
            Hash<i32>,
            pair<i32, GapMoveTargets<Register>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargetsRegister>> {
    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn::<map_slot_type<i32, GapMoveTargetsRegister>, pair<i32, GapMoveTargetsRegister>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            p3,
        )
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl::<map_slot_type<i32, GapMoveTargetsRegister>, pair<i32, GapMoveTargetsRegister>>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_i32_flat_hash_map_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<i32, GapMoveTargetsRegister>,
            Hash<i32>,
            pair<i32, GapMoveTargetsRegister>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargets<XMMRegister>>> {
    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn::<
            map_slot_type<i32, GapMoveTargets<XMMRegister>>,
            pair<i32, GapMoveTargets<XMMRegister>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl::<
            map_slot_type<i32, GapMoveTargets<XMMRegister>>,
            pair<i32, GapMoveTargets<XMMRegister>>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_i32_flat_hash_map_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<i32, GapMoveTargets<XMMRegister>>,
            Hash<i32>,
            pair<i32, GapMoveTargets<XMMRegister>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<u32, RegallocLoopInfo>> {
    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn::<map_slot_type<u32, RegallocLoopInfo>, pair<u32, RegallocLoopInfo>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            p3,
        )
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_u32_flat_hash_map_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<u32, RegallocLoopInfo>,
            Hash<u32>,
            pair<u32, RegallocLoopInfo>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashMapPolicyPooledVirtualMemory> {
    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn::<MapSlotTypePooledVirtualMemory, PairIsolatePtrPooledVirtualMemory>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            p3,
        )
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl::<MapSlotTypePooledVirtualMemory, PairIsolatePtrPooledVirtualMemory>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashMapPolicyPooledVirtualMemory>::destroy_is_trivial() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl_plain)
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_isolate_flat_hash_map_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            MapSlotTypePooledVirtualMemory,
            HashEqHash<Ptr<Isolate>>,
            PairIsolatePtrPooledVirtualMemory,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashMapPolicyPooledPage> {
    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn::<MapSlotTypePooledPage, PairIsolatePtrPooledPage>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            p3,
        )
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl::<MapSlotTypePooledPage, PairIsolatePtrPooledPage>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashMapPolicyPooledPage>::destroy_is_trivial() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl_plain)
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_isolate_flat_hash_map_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            MapSlotTypePooledPage,
            HashEqHash<Ptr<Isolate>>,
            PairIsolatePtrPooledPage,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl RawHashSetU32U32FlatHashSetPolicy {
    pub unsafe fn destroy_slot_fn_impl_plain_u32(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashSetPolicy<u32>>::destroy_is_trivial() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl_plain_u32)
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_u32(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<u32, (), false>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<Ptr<HeapObjectHeader>, TraceDescriptor>> {
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_heap_object_header_flat_hash_map_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<Ptr<HeapObjectHeader>, TraceDescriptor>,
            HashEqHash<Ptr<HeapObjectHeader>>,
            pair<Ptr<HeapObjectHeader>, TraceDescriptor>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>> {
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_heap_object_header_flat_hash_map_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>,
            HashEqHash<Ptr<HeapObjectHeader>>,
            pair<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<i32, Ptr<HeapEntry>>> {
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_i32_flat_hash_map_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<i32, Ptr<HeapEntry>>,
            Hash<i32>,
            pair<i32, Ptr<HeapEntry>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<usize, Handle_2<HeapNumber>>> {
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_usize(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<usize, Handle_2<HeapNumber>>,
            Hash<usize>,
            pair<usize, Handle_2<HeapNumber>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<Ptr<Phi>, i32>> {
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_phi_flat_hash_map_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<Ptr<Phi>, i32>,
            HashEqHash<Ptr<Phi>>,
            pair<Ptr<Phi>, i32>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<Ptr<Phi>, Ptr<ValueNode>>> {
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_phi_flat_hash_map_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<Ptr<Phi>, Ptr<ValueNode>>,
            HashEqHash<Ptr<Phi>>,
            pair<Ptr<Phi>, Ptr<ValueNode>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

pub static GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_PAIR: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<MapSlotTypeBasicBlock>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_value_node_pair),
    transfer_n: Some(RawHashSetBasicBlockZoneVector::transfer_n_slots_fn_plain),
    alloc_policy: S_P_VALUE_NODE_PAIR.p().cast(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetBasicBlockZoneVector::transfer_unprobed_elements_to_next_capacity_fn_plain_basic_block_zone_vector,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<Ptr<HeapObjectHeader>, TraceDescriptor>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_heap_object_header), transfer_n: Some(transfer_n_relocatable_plain_24), alloc_policy: P_24_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<Ptr<HeapObjectHeader>, TraceDescriptor>>::transfer_unprobed_elements_to_next_capacity_fn_plain_heap_object_header_flat_hash_map_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_PHI_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<Ptr<Phi>, Ptr<ValueNode>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_phi), transfer_n: Some(transfer_n_relocatable_plain_16), alloc_policy: P_16_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<Ptr<Phi>, Ptr<ValueNode>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_phi_flat_hash_map_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_NONE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<V<None_>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_none),
    transfer_n: Some(transfer_n_relocatable_plain_4),
    alloc_policy: S_P_NONE.p().cast(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetNone::transfer_unprobed_elements_to_next_capacity_fn_plain_none,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_PHI_FLAT_HASH_MAP_POLICY_HASH_EQ_HASH_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_phi), transfer_n: Some(transfer_n_relocatable_plain_16), alloc_policy: S_P_PHI_FLAT_HASH_MAP_POLICY.p().cast(), transfer_unprobed_elements_to_next_capacity: Some(RawHashSetValueNodeSnapshotTableKey::transfer_unprobed_elements_to_next_capacity_fn_plain_value_node_snapshot_table_key) });

pub static GET_POLICY_FUNCTIONS_VALUE_MUTABLE_PAGE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<MapSlotTypeTypedSlots>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_mutable_page), transfer_n: Some(RawHashSetHash::<FlatHashMapPolicyTypedSlots, HashMutablePage>::transfer_n_slots_fn_plain), alloc_policy: P_16_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(RawHashSetHash::<FlatHashMapPolicyTypedSlots, HashMutablePage>::transfer_unprobed_elements_to_next_capacity_fn_plain) });

pub static GET_POLICY_FUNCTIONS_VALUE_NODE_BASE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_node_base), transfer_n: Some(transfer_n_relocatable_plain_48), alloc_policy: P_48_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>::transfer_unprobed_elements_to_next_capacity_fn_plain_node_base) });

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_4: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<OpIndex, InstructionSelectorSum>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_op_index), transfer_n: Some(transfer_n_relocatable_plain_12), alloc_policy: S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_2.p().cast(), transfer_unprobed_elements_to_next_capacity: Some(RawHashSetInstructionSelectorSum::transfer_unprobed_elements_to_next_capacity_fn_plain_instruction_selector_sum) });

pub static GET_POLICY_FUNCTIONS_VALUE_WASM_CODE_POINTER: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<WasmCodePointer, u32>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_wasm_code_pointer), transfer_n: Some(transfer_n_relocatable_plain), alloc_policy: S_P_FLAT_HASH_MAP_POLICY.p().cast(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<WasmCodePointer, u32>>::transfer_unprobed_elements_to_next_capacity_fn_plain_wasm_code_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_STRING: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<string, Ptr<HeapEntry>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_string), transfer_n: Some(raw_hash_set_2::<FlatHashMapPolicy<string, Ptr<HeapEntry>>>::transfer_n_slots_fn_plain), alloc_policy: P_32_24_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<string, Ptr<HeapEntry>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_string_flat_hash_map_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_PHI_PAIR: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_phi_pair),
    transfer_n: Some(RawHashSetPhi::transfer_n_slots_fn_plain),
    alloc_policy: P_24_16_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetPhi::transfer_unprobed_elements_to_next_capacity_fn_plain_phi_pair,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<OpIndex, BlockIndex>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_plain_op_index),
        transfer_n: Some(transfer_n_relocatable_plain),
        alloc_policy: S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_4.p().cast(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetBlockIndex::transfer_unprobed_elements_to_next_capacity_fn_plain_block_index,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<Ptr<ValueNode>, Ptr<ValueNode>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_value_node), transfer_n: Some(transfer_n_relocatable_plain_16), alloc_policy: S_P_VALUE_NODE_FLAT_HASH_MAP_POLICY_3.p().cast(), transfer_unprobed_elements_to_next_capacity: Some(RawHashSetValueNodeValueNodeFlatHashMapPolicy::transfer_unprobed_elements_to_next_capacity_fn_plain_value_node) });

pub static GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_heap_object),
    transfer_n: Some(RawHashSetHeapObject::transfer_n_slots_fn_plain),
    alloc_policy: P_40_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetHeapObject::transfer_unprobed_elements_to_next_capacity_fn_plain,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_FLAT_HASH_MAP_POLICY_3: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<Ptr<HeapObjectHeader>, WrapperInfo>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_heap_object_header), transfer_n: Some(transfer_n_relocatable_plain_32), alloc_policy: P_32_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<Ptr<HeapObjectHeader>, WrapperInfo>>::transfer_unprobed_elements_to_next_capacity_fn_plain_heap_object_header_flat_hash_map_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_4: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypePhi>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_plain_basic_block_2),
        transfer_n: Some(transfer_n_relocatable_plain_16),
        alloc_policy: S_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_2.p().cast(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetPhiPair::transfer_unprobed_elements_to_next_capacity_fn_plain_phi_pair,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_NODE_BASE_HASH_EQ_HASH: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_node_base_2), transfer_n: Some(transfer_n_relocatable_plain_16), alloc_policy: S_P_NODE_BASE.p().cast(), transfer_unprobed_elements_to_next_capacity: Some(RawHashSetSnapshotTableSnapshot::transfer_unprobed_elements_to_next_capacity_fn_plain_snapshot_table_snapshot) });

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_5: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_plain_op_index),
        transfer_n: Some(transfer_n_relocatable_plain_16),
        alloc_policy: S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_5.p().cast(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetBool::transfer_unprobed_elements_to_next_capacity_fn_plain_bool,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_JS_OBJECT: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<TaggedUnion<UnionCppGCManagedBase>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_js_object),
    transfer_n: Some(transfer_n_relocatable_plain),
    alloc_policy: P_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetJSObject::transfer_unprobed_elements_to_next_capacity_fn_plain,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_basic_block), transfer_n: Some(transfer_n_relocatable_plain_16), alloc_policy: S_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY.p().cast(), transfer_unprobed_elements_to_next_capacity: Some(RawHashSetBasicBlockBasicBlockFlatHashMapPolicy::transfer_unprobed_elements_to_next_capacity_fn_plain_basic_block_basic_block_flat_hash_map_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_ISOLATE_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<MapSlotTypePooledPage>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_isolate), transfer_n: Some(raw_hash_set_2::<FlatHashMapPolicyPooledPage>::transfer_n_slots_fn_plain), alloc_policy: P_32_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicyPooledPage>::transfer_unprobed_elements_to_next_capacity_fn_plain_isolate_flat_hash_map_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_4: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<i32, GapMoveTargets<XMMRegister>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_i32), transfer_n: Some(raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargets<XMMRegister>>>::transfer_n_slots_fn_plain), alloc_policy: P_48_4_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargets<XMMRegister>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_i32_flat_hash_map_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_DEOPT_FRAME_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<Ptr<DeoptFrame>, pair<bytecode_register::Register, i32>>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_plain_deopt_frame),
        transfer_n: Some(RawHashSetRegister::transfer_n_slots_fn_plain),
        alloc_policy: S_P_DEOPT_FRAME_FLAT_HASH_MAP_POLICY.p().cast(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetRegister::transfer_unprobed_elements_to_next_capacity_fn_plain_register,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_MEMORY_ADDRESS: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_memory_address), transfer_n: Some(transfer_n_relocatable_plain_24), alloc_policy: S_P_MEMORY_ADDRESS.p().cast(), transfer_unprobed_elements_to_next_capacity: Some(RawHashSetOpIndexSnapshotTableKey::transfer_unprobed_elements_to_next_capacity_fn_plain_op_index_snapshot_table_key) });

pub static GET_POLICY_FUNCTIONS_VALUE_INLINED_ALLOCATION_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<Ptr<InlinedAllocation>, CandidateStatus>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_plain_inlined_allocation),
        transfer_n: Some(transfer_n_relocatable_plain_16),
        alloc_policy: S_P_INLINED_ALLOCATION_2.p().cast(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetCandidateStatus::transfer_unprobed_elements_to_next_capacity_fn_plain_candidate_status,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_BASE_PAGE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<Ptr<BasePage>, isize>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_base_page),
    transfer_n: Some(transfer_n_relocatable_plain_16),
    alloc_policy: P_16_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetBasePage::transfer_unprobed_elements_to_next_capacity_fn_plain,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_3: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<OpIndex, ZoneVector<OpIndex>>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_plain_op_index),
        transfer_n: Some(RawHashSetOpIndexZoneVector::transfer_n_slots_fn_plain),
        alloc_policy: S_P_OP_INDEX_FLAT_HASH_MAP_POLICY.p().cast(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetOpIndexZoneVector::transfer_unprobed_elements_to_next_capacity_fn_plain_op_index_zone_vector,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_V: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<MapSlotTypeElidedStringPart>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_string_v),
    transfer_n: Some(RawHashSetElidedStringPart::transfer_n_slots_fn_plain),
    alloc_policy: S_P_STRING.p().cast(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetElidedStringPart::transfer_unprobed_elements_to_next_capacity_fn_plain_elided_string_part,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<i32, Ptr<HeapEntry>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_i32), transfer_n: Some(transfer_n_relocatable_plain_16), alloc_policy: P_16_4_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<i32, Ptr<HeapEntry>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_i32_flat_hash_map_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_USIZE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<usize, Handle_2<HeapNumber>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_usize), transfer_n: Some(transfer_n_relocatable_plain_16), alloc_policy: P_16_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<usize, Handle_2<HeapNumber>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_usize) });

pub static GET_POLICY_FUNCTIONS_VALUE_ISOLATE_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<MapSlotTypePooledVirtualMemory>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_isolate), transfer_n: Some(raw_hash_set_2::<FlatHashMapPolicyPooledVirtualMemory>::transfer_n_slots_fn_plain), alloc_policy: P_32_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicyPooledVirtualMemory>::transfer_unprobed_elements_to_next_capacity_fn_plain_isolate_flat_hash_map_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_8: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<OpIndex, Ptr<StringEscapeAnalysisReducerDeduplicator>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_op_index), transfer_n: Some(transfer_n_relocatable_plain_16), alloc_policy: S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_8.p().cast(), transfer_unprobed_elements_to_next_capacity: Some(RawHashSetStringEscapeAnalysisReducerDeduplicator::transfer_unprobed_elements_to_next_capacity_fn_plain_string_escape_analysis_reducer_deduplicator) });

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_I32: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_i32), transfer_n: Some(RawHashSetOpIndexDoublyThreadedList::transfer_n_slots_fn_plain), alloc_policy: S_P_I32.p().cast(), transfer_unprobed_elements_to_next_capacity: Some(RawHashSetOpIndexDoublyThreadedList::transfer_unprobed_elements_to_next_capacity_fn_plain_op_index_doubly_threaded_list) });

pub static GET_POLICY_FUNCTIONS_VALUE_PHI_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<Ptr<Phi>, i32>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_phi), transfer_n: Some(transfer_n_relocatable_plain_16), alloc_policy: P_16_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<Ptr<Phi>, i32>>::transfer_unprobed_elements_to_next_capacity_fn_plain_phi_flat_hash_map_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_ALLOCATE_OP: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<Ptr<AllocateOp>, u32>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_allocate_op),
    transfer_n: Some(transfer_n_relocatable_plain_16),
    alloc_policy: S_P_ALLOCATE_OP_2.p().cast(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetU32AllocateOp::transfer_unprobed_elements_to_next_capacity_fn_plain_u32,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_PAIR: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_op_index_pair),
    transfer_n: Some(RawHashSetStoreObservability::transfer_n_slots_fn_plain),
    alloc_policy: S_P_OP_INDEX_PAIR.p().cast(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetStoreObservability::transfer_unprobed_elements_to_next_capacity_fn_plain_store_observability,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_INSTRUCTION: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<Ptr<Instruction>, SourcePosition>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_instruction),
    transfer_n: Some(transfer_n_relocatable_plain_16),
    alloc_policy: S_P_INSTRUCTION.p().cast(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetSourcePosition::transfer_unprobed_elements_to_next_capacity_fn_plain_source_position,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<Ptr<ValueNode>, isize>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_plain_value_node),
        transfer_n: Some(transfer_n_relocatable_plain_16),
        alloc_policy: S_P_VALUE_NODE_FLAT_HASH_MAP_POLICY.p().cast(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetIsize::transfer_unprobed_elements_to_next_capacity_fn_plain_isize,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_3: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<i32, GapMoveTargetsRegister>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_i32), transfer_n: Some(raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargetsRegister>>::transfer_n_slots_fn_plain), alloc_policy: P_48_4_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargetsRegister>>::transfer_unprobed_elements_to_next_capacity_fn_plain_i32_flat_hash_map_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<OpIndex, BaseData>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_plain_op_index),
        transfer_n: Some(RawHashSetBaseData::transfer_n_slots_fn_plain),
        alloc_policy: S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_3.p().cast(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetBaseData::transfer_unprobed_elements_to_next_capacity_fn_plain_base_data,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_AST_RAW_STRING_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<Ptr<AstRawString>, i32>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_plain_ast_raw_string),
        transfer_n: Some(transfer_n_relocatable_plain_16),
        alloc_policy: S_P_AST_RAW_STRING.p().cast(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetI32::transfer_unprobed_elements_to_next_capacity_fn_plain_i32,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_FLAT_HASH_MAP_POLICY_3: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<Ptr<ValueNode>, Ptr<BasicBlock>>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_plain_value_node),
        transfer_n: Some(transfer_n_relocatable_plain_16),
        alloc_policy: S_P_VALUE_NODE_FLAT_HASH_MAP_POLICY_2.p().cast(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetBasicBlockValueNode::transfer_unprobed_elements_to_next_capacity_fn_plain_basic_block_value_node,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY_U32: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<u32, u32>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_plain_u32),
        transfer_n: Some(transfer_n_relocatable_plain),
        alloc_policy: S_P_U32_FLAT_HASH_MAP_POLICY.p().cast(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetU32U32FlatHashMapPolicy::transfer_unprobed_elements_to_next_capacity_fn_plain_u32,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<u32, RegallocLoopInfo>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_u32), transfer_n: Some(raw_hash_set_2::<FlatHashMapPolicy<u32, RegallocLoopInfo>>::transfer_n_slots_fn_plain), alloc_policy: P_40_4_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<u32, RegallocLoopInfo>>::transfer_unprobed_elements_to_next_capacity_fn_plain_u32_flat_hash_map_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_basic_block_2), transfer_n: Some(transfer_n_relocatable_plain_16), alloc_policy: S_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_4.p().cast(), transfer_unprobed_elements_to_next_capacity: Some(RawHashSetBasicBlockBasicBlockFlatHashMapPolicy::transfer_unprobed_elements_to_next_capacity_fn_plain_basic_block_basic_block_flat_hash_map_policy_2) });

pub static GET_POLICY_FUNCTIONS_VALUE_INLINED_ALLOCATION_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<Ptr<InlinedAllocation>, Ptr<BasicBlock>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_inlined_allocation), transfer_n: Some(transfer_n_relocatable_plain_16), alloc_policy: S_P_INLINED_ALLOCATION.p().cast(), transfer_unprobed_elements_to_next_capacity: Some(RawHashSetBasicBlockInlinedAllocation::transfer_unprobed_elements_to_next_capacity_fn_plain_basic_block_inlined_allocation) });

pub static GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_3: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<Ptr<BasicBlock>, MaybeSnapshot<Ptr<ValueNode>, ObjectField>>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_plain_basic_block_2),
        transfer_n: Some(transfer_n_relocatable_plain_16),
        alloc_policy: S_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_3.p().cast(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetMaybeSnapshot::transfer_unprobed_elements_to_next_capacity_fn_plain_maybe_snapshot,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_6: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_plain_op_index),
        transfer_n: Some(transfer_n_relocatable_plain_16),
        alloc_policy: S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_6.p().cast(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetMapMaskAndOr::transfer_unprobed_elements_to_next_capacity_fn_plain_map_mask_and_or,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<i32, GapMoveTargets<Register>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_i32), transfer_n: Some(raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargets<Register>>>::transfer_n_slots_fn_plain), alloc_policy: P_48_4_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargets<Register>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_i32_flat_hash_map_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_BLOCK: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<Ptr<Block>, BlockPhis>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_block),
    transfer_n: Some(RawHashSetBlockPhis::transfer_n_slots_fn_plain),
    alloc_policy: S_P_BLOCK.p().cast(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetBlockPhis::transfer_unprobed_elements_to_next_capacity_fn_plain_block_phis,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_ALLOCATE_OP_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<Ptr<AllocateOp>, Ptr<AllocateOp>>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_allocate_op),
    transfer_n: Some(transfer_n_relocatable_plain_16),
    alloc_policy: S_P_ALLOCATE_OP.p().cast(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetAllocateOp::transfer_unprobed_elements_to_next_capacity_fn_plain_allocate_op,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_PHI_FLAT_HASH_MAP_POLICY_HASH_EQ_HASH: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<Ptr<Phi>, Ptr<Phi>>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_plain_phi),
        transfer_n: Some(transfer_n_relocatable_plain_16),
        alloc_policy: S_P_PHI_FLAT_HASH_MAP_POLICY_2.p().cast(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetPhiFlatHashMapPolicy::transfer_unprobed_elements_to_next_capacity_fn_plain_phi,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_OBJECT_FIELD: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<ObjectField, Key>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_object_field),
    transfer_n: Some(transfer_n_relocatable_plain_24),
    alloc_policy: S_P_OBJECT_FIELD.p().cast(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetKey::transfer_unprobed_elements_to_next_capacity_fn_plain_key,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_BLOCK_INDEX: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<BlockIndex, OptionalVariable>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_block_index),
    transfer_n: Some(RawHashSetVariable::transfer_n_slots_fn_plain),
    alloc_policy: S_P_BLOCK_INDEX.p().cast(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetVariable::transfer_unprobed_elements_to_next_capacity_fn_plain_variable,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_7: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_plain_op_index),
        transfer_n: Some(transfer_n_relocatable_plain_16),
        alloc_policy: S_P_OP_INDEX_FLAT_HASH_MAP_POLICY_7.p().cast(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetValueType::transfer_unprobed_elements_to_next_capacity_fn_plain_value_type,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_LOAD_TAGGED_FIELD: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<Ptr<LoadTaggedField>, Ptr<ValueNode>>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_load_tagged_field),
    transfer_n: Some(transfer_n_relocatable_plain_16),
    alloc_policy: S_P_LOAD_TAGGED_FIELD.p().cast(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetValueNodeLoadTaggedField::transfer_unprobed_elements_to_next_capacity_fn_plain_value_node,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_TAGGED: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<Tagged<String>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_string_tagged),
    transfer_n: Some(transfer_n_relocatable_plain),
    alloc_policy: P_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetObjectHasher::transfer_unprobed_elements_to_next_capacity_fn_plain,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<u32, Ptr<HeapEntry>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_u32), transfer_n: Some(transfer_n_relocatable_plain_16), alloc_policy: P_16_4_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<u32, Ptr<HeapEntry>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_u32_flat_hash_map_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_heap_object_header), transfer_n: Some(transfer_n_relocatable_plain_16), alloc_policy: P_16_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_heap_object_header_flat_hash_map_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_PACK_NODE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<Ptr<PackNode>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_pack_node), transfer_n: Some(transfer_n_relocatable_plain), alloc_policy: P_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<Ptr<PackNode>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_pack_node) });

pub static GET_POLICY_FUNCTIONS_VALUE_AST_RAW_STRING_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<Ptr<AstRawString>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_ast_raw_string), transfer_n: Some(transfer_n_relocatable_plain), alloc_policy: P_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<Ptr<AstRawString>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_ast_raw_string) });

pub static GET_POLICY_FUNCTIONS_VALUE_PHI_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<Ptr<Phi>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_plain_phi),
        transfer_n: Some(transfer_n_relocatable_plain),
        alloc_policy: S_P_PHI_FLAT_HASH_SET_POLICY.p().cast(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetPhiFlatHashSetPolicy::transfer_unprobed_elements_to_next_capacity_fn_plain_phi,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<Ptr<BasicBlock>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_basic_block_2), transfer_n: Some(transfer_n_relocatable_plain), alloc_policy: S_P_BASIC_BLOCK_FLAT_HASH_SET_POLICY.p().cast(), transfer_unprobed_elements_to_next_capacity: Some(RawHashSetBasicBlockBasicBlockFlatHashSetPolicy::transfer_unprobed_elements_to_next_capacity_fn_plain_basic_block_basic_block_flat_hash_set_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<Ptr<ValueNode>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_value_node), transfer_n: Some(transfer_n_relocatable_plain), alloc_policy: P_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<Ptr<ValueNode>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_value_node) });

pub static GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_FLAT_HASH_SET_POLICY_HASH_EQ_HASH: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<Ptr<ValueNode>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_value_node), transfer_n: Some(transfer_n_relocatable_plain), alloc_policy: S_P_VALUE_NODE_FLAT_HASH_SET_POLICY.p().cast(), transfer_unprobed_elements_to_next_capacity: Some(RawHashSetValueNodeValueNodeFlatHashSetPolicy::transfer_unprobed_elements_to_next_capacity_fn_plain_value_node) });

pub static GET_POLICY_FUNCTIONS_VALUE_ISOLATE_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<Ptr<Isolate>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_isolate), transfer_n: Some(transfer_n_relocatable_plain), alloc_policy: P_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<Ptr<Isolate>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_isolate_flat_hash_set_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_NORMAL_PAGE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<Ptr<NormalPage>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_normal_page), transfer_n: Some(transfer_n_relocatable_plain), alloc_policy: P_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<Ptr<NormalPage>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_normal_page) });

pub static GET_POLICY_FUNCTIONS_VALUE_DEOPT_FRAME_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<Ptr<DeoptFrame>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_plain_deopt_frame),
        transfer_n: Some(transfer_n_relocatable_plain),
        alloc_policy: S_P_DEOPT_FRAME_FLAT_HASH_SET_POLICY.p().cast(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetDeoptFrame::transfer_unprobed_elements_to_next_capacity_fn_plain_deopt_frame,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_VIRTUAL_OBJECT: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<Ptr<VirtualObject>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_virtual_object),
    transfer_n: Some(transfer_n_relocatable_plain),
    alloc_policy: S_P_VIRTUAL_OBJECT.p().cast(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetVirtualObject::transfer_unprobed_elements_to_next_capacity_fn_plain_virtual_object,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_INLINED_ALLOCATION_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<Ptr<InlinedAllocation>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_inlined_allocation), transfer_n: Some(transfer_n_relocatable_plain), alloc_policy: P_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<Ptr<InlinedAllocation>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_inlined_allocation) });

pub static GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_FLAT_HASH_SET_POLICY_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<Ptr<HeapObjectHeader>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_heap_object_header), transfer_n: Some(transfer_n_relocatable_plain), alloc_policy: P_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_heap_object_header_flat_hash_set_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<Ptr<HeapObjectHeader>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_heap_object_header_2), transfer_n: Some(transfer_n_relocatable_plain), alloc_policy: P_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_heap_object_header_flat_hash_set_policy_2) });

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<i32>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_i32), transfer_n: Some(transfer_n_relocatable_plain_4), alloc_policy: S_P_FLAT_HASH_SET_POLICY.p().cast(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<i32>>::transfer_unprobed_elements_to_next_capacity_fn_plain_i32_flat_hash_set_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<u32>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_plain_u32),
        transfer_n: Some(transfer_n_relocatable_plain_4),
        alloc_policy: S_P_U32_FLAT_HASH_SET_POLICY.p().cast(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetU32U32FlatHashSetPolicy::transfer_unprobed_elements_to_next_capacity_fn_plain_u32,
        ),
    });

impl HashtableFreeFunctionsAccess {
    #[inline]
    pub unsafe fn erase_if(
        pred: Ptr<FilterSampledObjectsClosure>,
        mut c: Ptr<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>>,
    ) -> usize {
        if c.empty() {
            return 0;
        }
        if c.is_small() {
            let it = c.single_iterator::<Ptr<HeapObjectHeader>>();
            if !pred.call(*it.deref::<Ptr<HeapObjectHeader>>()) {
                return 0;
            }
            c.erase_meta_only_small::<Ptr<HeapObjectHeader>>();
            return 1;
        }
        c.size();
        let mut num_deleted: usize = 0;
        iterate_over_full_slots(
            c.common_mut(),
            size_of::<Ptr<HeapObjectHeader>>(),
            FunctionRef::new::<HashtableFreeFunctionsAccessEraseIfClosure, _>(Ptr::to(
                &mut HashtableFreeFunctionsAccessEraseIfClosure { pred, c: c.p(), num_deleted: num_deleted.p() },
            )),
        );
        // NOTE: iterate_over_full_slots allow removal of the current element, so we
        // verify the size additionally here.
        num_deleted
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashtableFreeFunctionsAccessEraseIfClosure {
    pub pred: Ptr<FilterSampledObjectsClosure>,
    pub c: Ptr<Ptr<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>>>,
    pub num_deleted: Ptr<usize>,
}

impl HashtableFreeFunctionsAccessEraseIfClosure {
    #[inline]
    pub unsafe fn call(&self, ctrl: Ptr<ctrl_t>, slot_void: Ptr<rt::c_void>) {
        let slot = slot_void.cast::<Ptr<HeapObjectHeader>>();
        if self.pred.call(*common_policy_traits::<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>::element::<
            _,
            Ptr<HeapObjectHeader>,
            FlatHashSetPolicy<Ptr<HeapObjectHeader>>,
        >(slot))
        {
            erase_meta_only_large(
                (*self.c).common_mut(),
                rt::ptr_diff(ctrl, (*self.c).control()) as usize,
                size_of::<Ptr<HeapObjectHeader>>(),
            );
            *self.num_deleted.m() = (*self.num_deleted).wrapping_add(1);
        }
    }
}

/// Erases all elements that satisfy the predicate `pred` from the container `c`.
pub unsafe fn erase_if(
    pred: Ptr<FilterSampledObjectsClosure>,
    c: Ptr<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>>,
) -> usize {
    HashtableFreeFunctionsAccess::erase_if(pred, c)
}
