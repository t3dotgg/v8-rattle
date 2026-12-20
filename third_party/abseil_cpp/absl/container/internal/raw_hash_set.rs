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
// From third_party/abseil-cpp/absl/container/internal/raw_hash_set.cc, third_party/abseil-cpp/absl/container/internal/raw_hash_set.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::redline::base::json_parser;
use crate::experimental::redline::fast::scope;
use crate::imports::{raw_log, raw_log_3};
use crate::lib::memory;
use crate::lib::absl::base::internal::endian::{load64, store64};
use crate::lib::absl::base::internal::unaligned_access::{unaligned_load64, unaligned_store64};
use crate::lib::absl::base::log_severity::log_severity;
use crate::lib::absl::base::macros::hardening_abort;
use crate::lib::absl::base::prefetch::prefetch_to_local_cache;
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::function_ref::{FunctionRef_14, FunctionRef_4};
use crate::lib::bit::countl_zero;
use crate::lib::functional::equal_to;
use crate::lib::iterator::{Sub, __wrap_iter, distance_4, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{AllocatorStringViewBasicStringView, ConstructAt, allocator, allocator_traits};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{tuple, tuple_5};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{
    PairFindInfo, PairI32MapSlotTypePtr, PairStringViewPtrBool, PairU32MapSlotTypePtr, PairWasmCodePointer, pair,
    piecewise_construct_t, swap_ref,
};
use crate::lib::vector::{VectorI32Allocator, VectorU16Allocator, VectorWasmType, vector};
use crate::src::base::hashing::hash;
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::turboshaft::wasm_wrappers;
use crate::src::handles::handles::Handle;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    Apply, Element, FlatHashMapPolicy, FlatHashMapPolicyBase, FlatHashMapPolicyFnPair,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, FlatHashSetPolicyStringView};
use crate::third_party::abseil_cpp::absl::container::internal::{container_memory, raw_hash_set_resize_impl};
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{TransferImpl, common_policy_traits};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    AlignedType, Call_4, Call_5, DecomposePair, DecomposePair_2, DecomposeValue, EqualElement, EqualElementI32I32,
    EqualElementU32, HashElement, HashElementU8Hash, HashKey, HashKeyI32I32, HashKeyU32, HashKeyUsize,
    HashtableTypeInfo, MapSlotTypeFnPair, allocate, deallocate, hashtable_soo_capacity, map_slot_policy, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::hash_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::{
    BitMask, BitMaskUsize, GroupPortableImpl, GroupSse2Impl, NonIterableBitMask, ctrl_t, ctrl_t_, is_deleted, is_empty,
    is_empty_or_deleted, is_full, ne_u32, ne_usize, trailing_zeros,
};
use crate::third_party::abseil_cpp::absl::container::internal::hashtablez_sampler::{
    HashtablezInfoHandle, forced_try_sample, should_sample_next_table,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set_resize_impl::{
    ProbedItemImpl122, ProbedItemImpl32, ProbedItemImpl64,
};
use crate::third_party::abseil_cpp::absl::hash::hash::hash_of;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    GET_POLICY_FUNCTIONS_VALUE_BINDING, GET_POLICY_FUNCTIONS_VALUE_BINDING_2,
    GET_POLICY_FUNCTIONS_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY, GET_POLICY_FUNCTIONS_VALUE_NODE_PTR_FLAT_HASH_SET_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_SCOPE, GET_POLICY_FUNCTIONS_VALUE_STRING_VIEW_FLAT_HASH_MAP_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_STRING_VIEW_FLAT_HASH_SET_POLICY, R_P,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{Identifier, Node};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{Binding, Scope};
#[cfg(feature = "redline")]
use crate::lib::utility::{PairNodePtrMapSlotTypePtr, PairScopePtrMapSlotTypePtr};
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyBinding;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetStringView;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeBinding;
#[cfg(feature = "torque_base")]
use crate::lib::utility::PairUsizePairConstItem;
#[cfg(feature = "torque_base")]
use crate::src::base::hashing::HashUsizeSymbol;
#[cfg(feature = "torque_base")]
use crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    GET_POLICY_FUNCTIONS_VALUE_ITEM, R_P_ITEM, R_P_USIZE,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::{Item, Symbol};
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::internal::node_slot_policy::node_slot_policy;
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::node_hash_map::{DeleteElement, NodeHashMapPolicy};
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::node_hash_set::NodeHashSetPolicy;
#[cfg(feature = "unittests")]
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::lib::functional::EqualToString;
#[cfg(feature = "unittests")]
use crate::lib::utility::{
    PairDFAState, PairFastTypeIdType, PairI32MapSlotTypePtr_2, PairI32VectorDictionaryEntryPtrBool,
    PairSnapshotScopeId, PairStringDictionaryEntryPtrBool, PairU16VectorDictionaryEntryPtrBool,
    PairU8VectorDictionaryEntryPtrBool,
};
#[cfg(feature = "unittests")]
use crate::lib::vector::VectorASTNodePtrAllocator;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    GET_POLICY_FUNCTIONS_VALUE_DFA_STATE_PTR_FLAT_HASH_MAP_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_DFA_STATE_PTR_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_FAST_TYPE_ID_TYPE,
    GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_2,
    GET_POLICY_FUNCTIONS_VALUE_I32_VECTOR_DICTIONARY_ENTRY_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_PREFILTER,
    GET_POLICY_FUNCTIONS_VALUE_REGEXP, GET_POLICY_FUNCTIONS_VALUE_SNAPSHOT_SCOPE_ID,
    GET_POLICY_FUNCTIONS_VALUE_STRING_DICTIONARY_ENTRY_FLAT_HASH_SET_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_MAP_POLICY, GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_MAP_POLICY_2,
    GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_U16_FLAT_HASH_SET_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_U16_VECTOR_DICTIONARY_ENTRY_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_U32,
    GET_POLICY_FUNCTIONS_VALUE_U8_FLAT_HASH_SET_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_U8_VECTOR_DICTIONARY_ENTRY_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_USIZE,
    R_P_I32_FLAT_HASH_MAP_POLICY_RAW_HASH_SET, R_P_I32_VECTOR_DICTIONARY_ENTRY_FLAT_HASH_SET_POLICY_RAW_HASH_SET,
    R_P_INSTRUCTION, R_P_STRING_DICTIONARY_ENTRY_FLAT_HASH_SET_POLICY_RAW_HASH_SET,
    R_P_STRING_FLAT_HASH_MAP_POLICY_RAW_HASH_SET, R_P_STRING_FLAT_HASH_SET_POLICY_RAW_HASH_SET, R_P_U16, R_P_U8,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicyFn, FlatHashMapPolicyMoveOnlyAny};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicyString;
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{HashKeyStringBasicString, MapSlotTypeFn};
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
use crate::include::cppgc::trace_trait::TraceDescriptor;
#[cfg(feature = "v8")]
use crate::lib::functional::EqualToOpIndex;
#[cfg(feature = "v8")]
use crate::lib::memory::UniquePtrTypedSlots;
#[cfg(feature = "v8")]
use crate::lib::utility::{
    PairAstRawStringPtrMapSlotTypePtr, PairBasePagePtrMapSlotTypePtr, PairBasicBlockPtr,
    PairBasicBlockPtrMapSlotTypePtr, PairBlockIndex, PairBlockPtrMapSlotTypePtr, PairDeoptFramePtr,
    PairI32ConstOpIndex, PairI32MapSlotTypePtr_3, PairI32MapSlotTypePtr_4, PairInstruction, PairJSObjectUnionTaggedPtr,
    PairLoadTaggedField, PairMutablePagePtrMapSlotTypePtr, PairNodeBasePtr, PairNodeBasePtrMapSlotTypePtr, PairNone,
    PairObjectField, PairOpIndexConstBool, PairOpIndexConstMapMaskAndOr, PairOpIndexConstOpIndex,
    PairOpIndexConstValueType, PairOpIndexMapSlotTypePtr, PairOpIndexMapSlotTypePtr_2, PairOpIndexMapSlotTypePtr_3,
    PairOpIndexPairConst, PairPhiPtr, PairRawHashSetIterator_8, PairRawHashSetIterator_9,
    PairStringBasicStringConstHeapEntry, PairStringTaggedPtr, PairStringVConst, PairValueNodePtrMapSlotTypePtr_3,
};
#[cfg(feature = "v8")]
use crate::lib::vector::{VectorPooledPage, VectorPooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
#[cfg(feature = "v8")]
use crate::src::base::threaded_list::Inc;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position::SourcePosition;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::Instruction;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{BaseData, MemoryAddress, OffsetListTraits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::AllocateOp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    NoKeyData, SnapshotTableKey, SnapshotTableKeyKeyDataOpIndex, SnapshotTableKeyObjectField, SnapshotTableSnapshot,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducerDeduplicator;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
#[cfg(feature = "v8")]
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    GET_POLICY_FUNCTIONS_VALUE_ALLOCATE_OP, GET_POLICY_FUNCTIONS_VALUE_ALLOCATE_OP_2,
    GET_POLICY_FUNCTIONS_VALUE_AST_RAW_STRING_PTR_FLAT_HASH_MAP_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_AST_RAW_STRING_PTR_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_BASE_PAGE,
    GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_2,
    GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_3,
    GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_4,
    GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_PTR_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_BLOCK,
    GET_POLICY_FUNCTIONS_VALUE_BLOCK_INDEX, GET_POLICY_FUNCTIONS_VALUE_DEOPT_FRAME_PTR_FLAT_HASH_MAP_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_DEOPT_FRAME_PTR_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT,
    GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_PTR_FLAT_HASH_MAP_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_PTR_FLAT_HASH_MAP_POLICY_2,
    GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_PTR_FLAT_HASH_MAP_POLICY_3,
    GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_PTR_FLAT_HASH_SET_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_PTR_FLAT_HASH_SET_POLICY_2,
    GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY, GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_3,
    GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_4, GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_I32,
    GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_INLINED_ALLOCATION,
    GET_POLICY_FUNCTIONS_VALUE_INLINED_ALLOCATION_2, GET_POLICY_FUNCTIONS_VALUE_INSTRUCTION,
    GET_POLICY_FUNCTIONS_VALUE_ISOLATE_PTR_FLAT_HASH_MAP_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_ISOLATE_PTR_FLAT_HASH_MAP_POLICY_2,
    GET_POLICY_FUNCTIONS_VALUE_ISOLATE_PTR_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_JS_OBJECT,
    GET_POLICY_FUNCTIONS_VALUE_LOAD_TAGGED_FIELD, GET_POLICY_FUNCTIONS_VALUE_MEMORY_ADDRESS,
    GET_POLICY_FUNCTIONS_VALUE_MUTABLE_PAGE, GET_POLICY_FUNCTIONS_VALUE_NODE_BASE,
    GET_POLICY_FUNCTIONS_VALUE_NODE_BASE_HASH_EQ_HASH, GET_POLICY_FUNCTIONS_VALUE_NONE,
    GET_POLICY_FUNCTIONS_VALUE_NORMAL_PAGE, GET_POLICY_FUNCTIONS_VALUE_OBJECT_FIELD,
    GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_2,
    GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_3,
    GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_4,
    GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_5,
    GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_6,
    GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_7,
    GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_PAIR_FLAT_HASH_MAP_POLICY, GET_POLICY_FUNCTIONS_VALUE_PACK_NODE,
    GET_POLICY_FUNCTIONS_VALUE_PHI_PTR_FLAT_HASH_MAP_POLICY, GET_POLICY_FUNCTIONS_VALUE_PHI_PTR_FLAT_HASH_MAP_POLICY_2,
    GET_POLICY_FUNCTIONS_VALUE_PHI_PTR_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_STRING,
    GET_POLICY_FUNCTIONS_VALUE_STRING_TAGGED_FLAT_HASH_SET_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_STRING_V_FLAT_HASH_MAP_POLICY, GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY_2, GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY_3,
    GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY_U32, GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_SET_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY_2,
    GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY_3,
    GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_PTR_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_VIRTUAL_OBJECT,
    GET_POLICY_FUNCTIONS_VALUE_WASM_CODE_POINTER, HashtableFreeFunctionsAccessEraseIfClosure, P_16_8_STATIC,
    P_32_8_STATIC, P_40_8_STATIC, P_8_STATIC, R_P_ALLOCATE_OP, R_P_ALLOCATE_OP_2, R_P_AST_RAW_STRING,
    R_P_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET, R_P_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_2,
    R_P_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_3, R_P_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_4,
    R_P_BASIC_BLOCK_PTR_FLAT_HASH_SET_POLICY_RAW_HASH_SET, R_P_BLOCK, R_P_BLOCK_INDEX, R_P_HEAP_OBJECT, R_P_I32,
    R_P_I32_2, R_P_I32_3, R_P_I32_4, R_P_INLINED_ALLOCATION, R_P_INLINED_ALLOCATION_2, R_P_ISOLATE, R_P_ISOLATE_2,
    R_P_LOAD_TAGGED_FIELD, R_P_MEMORY_ADDRESS, R_P_MUTABLE_PAGE, R_P_NODE_BASE, R_P_NONE, R_P_OBJECT_FIELD,
    R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET, R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_2,
    R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_3, R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_4,
    R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_5, R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_6,
    R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_7, R_P_OP_INDEX_PAIR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET,
    R_P_PHI_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET, R_P_PHI_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_2,
    R_P_PHI_PTR_FLAT_HASH_SET_POLICY_RAW_HASH_SET, R_P_STRING, R_P_STRING_2, R_P_U32,
    R_P_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET, R_P_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_2,
    R_P_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_3, R_P_VALUE_NODE_PTR_FLAT_HASH_SET_POLICY_RAW_HASH_SET,
    copy_alloc, deallocate_backing_array_4_i8_allocator, deallocate_backing_array_4_i8_zone_allocator,
    deallocate_backing_array_8,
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
use crate::src::maglev::maglev_ir;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::{GapMoveTargets, GapMoveTargetsRegister};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabellerNodeInfo;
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
use crate::src::maglev::maglev_regalloc::RegallocLoopInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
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
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedUnion};
#[cfg(feature = "v8")]
use crate::src::objects::union::UnionCppHeapExternalObject;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface::BlockPhis;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{
    ZoneAllocator, ZoneAllocatorAllocateOpAllocateOp, ZoneAllocatorAllocateOpU32, ZoneAllocatorAstRawStringPtrPairI32,
    ZoneAllocatorBasicBlockBasicBlock, ZoneAllocatorBasicBlockBasicBlock_2, ZoneAllocatorBasicBlockPhi,
    ZoneAllocatorBlockPtrPairBlockPhis, ZoneAllocatorInlinedAllocationPtrPairBasicBlock,
    ZoneAllocatorInlinedAllocationPtrPairCandidateStatus, ZoneAllocatorInstruction, ZoneAllocatorLoadTaggedField,
    ZoneAllocatorMemoryAddress, ZoneAllocatorObjectField, ZoneAllocatorOpIndexPairBaseData,
    ZoneAllocatorOpIndexPairBlockIndex, ZoneAllocatorOpIndexPairStringEscapeAnalysisReducerDeduplicator,
    ZoneAllocatorPhi, ZoneAllocatorU32PairU32, ZoneAllocatorValueNodePtrPairBasicBlock,
    ZoneAllocatorValueNodePtrPairIsize, ZoneAllocatorValueNodePtrPairValueNode,
};
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVectorPhi;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicyBool, FlatHashMapPolicyElidedStringPart, FlatHashMapPolicyGapMoveTargets,
    FlatHashMapPolicyGapMoveTargets_2, FlatHashMapPolicyHeapEntry, FlatHashMapPolicyHeapNumber,
    FlatHashMapPolicyHeapObject, FlatHashMapPolicyMapMaskAndOr, FlatHashMapPolicyMaybeSnapshot,
    FlatHashMapPolicyOpIndexSnapshotTableKeyDoublyThreadedList, FlatHashMapPolicyOpIndexZoneVector,
    FlatHashMapPolicyRegister, FlatHashMapPolicySnapshotTableSnapshotNodeBase,
    FlatHashMapPolicySnapshotTableSnapshotU32, FlatHashMapPolicyStoreObservability, FlatHashMapPolicyValueNode,
    FlatHashMapPolicyValueType, FlatHashMapPolicyVariable,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::common::{CommonAccess, node_handle};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::CommonPolicyTraitsJSObject;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElementHeapObjectHeader, EqualElementMutrtcvoid, EqualElementStringView, HashElementObjectHasher,
    HashElementStringHash, HashKeyAllocateOp, HashKeyBasicBlock_2, HashKeyHeapObjectHeader, HashKeyInlinedAllocation,
    HashKeyIsolate, HashKeyOpIndex, HashKeyPhi, HashKeyStringView, HashKeyValueNode, MapSlotTypeBool,
    MapSlotTypeElidedStringPart, MapSlotTypeHeapEntry, MapSlotTypeHeapObject, MapSlotTypeMapMaskAndOr,
    MapSlotTypeMaybeSnapshot, MapSlotTypeOpIndexSnapshotTableKeyDoublyThreadedList, MapSlotTypeOpIndexZoneVector,
    MapSlotTypeRegister, MapSlotTypeSnapshotTableSnapshotNodeBase, MapSlotTypeStoreObservability, MapSlotTypeValueNode,
    MapSlotTypeValueType, MapSlotTypeVariable,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::HashPolicyTraitsJSObject;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashOpIndex;

/// A sentinel value for empty generations. Using 0 makes it easy to constexpr
/// initialize an array of this value.
#[inline]
pub unsafe fn sentinel_empty_generation() -> u8 { 0 }

#[inline]
pub unsafe fn swisstable_debug_enabled() -> bool { true }

#[inline]
pub unsafe fn swisstable_generations_enabled() -> bool { false }

#[inline]
pub unsafe fn num_generation_bytes() -> usize { 0 }

/// Returns a pointer to a control byte that can be used by default-constructed
/// iterators. We don't expect this pointer to be dereferenced.
#[inline]
pub unsafe fn default_iter_slot() -> *mut rt::c_void { DEFAULT_ITER_SLOT.p() as *mut rt::c_void }

/// Returns a pointer to a full byte followed by a sentinel byte.
#[inline]
pub unsafe fn soo_control() -> *mut ctrl_t {
    // Const must be cast away here; no uses of this function will actually write
    // to it because it is only used for SOO iterators.
    SOO_CONTROL.p() as *mut ctrl_t
}

/// Whether ctrl is from the soo_control array.
#[inline]
pub unsafe fn is_soo_control(ctrl: *const ctrl_t) -> bool { ctrl == soo_control() as *const ctrl_t }

/// Returns a pointer to a full byte followed by a sentinel byte.
#[inline]
pub unsafe fn insert_iterator_control() -> *mut ctrl_t {
    // Const must be cast away here; no uses of this function will actually write
    // to it because it is only used for iterators returned by `insert` and
    // similar.
    INSERT_ITERATOR_CONTROL.p() as *mut ctrl_t
}

/// Whether ctrl is special value for iterators returned by `insert` and similar.
#[inline]
pub unsafe fn is_insert_iterator_control(ctrl: *const ctrl_t) -> bool {
    ctrl == insert_iterator_control() as *const ctrl_t
}

/// Returns whether `generation` is a generation for an empty hashtable that
/// could be returned by empty_generation().
#[inline]
pub unsafe fn is_empty_generation(generation: *const u8) -> bool { *generation == sentinel_empty_generation() }

#[inline]
pub unsafe fn soo_capacity() -> usize { hashtable_soo_capacity() }

/// Maximum capacity of a table where we don't need to hash any keys.
pub const MAX_SMALL_CAPACITY: usize = 1;

/// Sentinel type to indicate SOO CommonFields construction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct soo_tag_t {
    pub _empty: u8,
}

/// Sentinel type to indicate SOO CommonFields construction with full size.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct full_soo_tag_t {
    pub _empty: u8,
}

/// Sentinel type to indicate non-SOO CommonFields construction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct non_soo_tag_t {
    pub _empty: u8,
}

/// Sentinel value to indicate an uninitialized value explicitly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_tag_t {
    pub _empty: u8,
}

/// Sentinel value to indicate creation of an empty table without a seed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct no_seed_empty_tag_t {
    pub _empty: u8,
}

/// Whether a table is small enough that we don't need to hash any keys.
#[inline]
pub unsafe fn is_small_capacity(capacity: usize) -> bool { capacity <= MAX_SMALL_CAPACITY }

/// Whether a table fits entirely into a probing group.
/// Arbitrary order of elements in such tables is correct.
#[inline]
pub unsafe fn is_single_group(capacity: usize) -> bool { capacity <= GroupSse2Impl::WIDTH }

/// Whether `cap` is a valid capacity for a table that can store blocked
/// elements.
#[inline]
pub unsafe fn is_capacity_valid_for_blocked_elements(cap: usize) -> bool { !is_small_capacity(cap) }

/// Converts `n` into the next valid capacity, per `IsValidCapacity`.
#[inline]
pub unsafe fn normalize_capacity(n: usize) -> usize {
    if n != 0 { (!0usize).wrapping_shr(countl_zero::<usize>(n) as u32) } else { 1 }
}

/// Returns the next valid capacity after `n`.
#[inline]
pub unsafe fn next_capacity(n: usize) -> usize { n.wrapping_mul(2).wrapping_add(1) }

/// Returns the previous valid capacity before `n`.
#[inline]
pub unsafe fn previous_capacity(n: usize) -> usize { n / 2 }

/// General notes on capacity/growth methods below:
/// - We use 7/8th as maximum load factor. For 16-wide groups, that gives an
///   average of two empty slots per group.
/// - For (capacity+1) < Group::WIDTH, growth == capacity. In this case, we
///   never need to probe (the whole table fits in one group) so we don't need a
///   load factor less than 1.
/// - For tables with capacity <= MAX_CAPACITY_FOR_LOAD_FACTOR_ONE, we leave one
///   empty slot.
/// - For capacity > MAX_CAPACITY_FOR_LOAD_FACTOR_ONE, growth is 7/8*capacity.
pub const MAX_CAPACITY_FOR_LOAD_FACTOR_ONE: usize = GroupSse2Impl::WIDTH * 4 - 1;

/// Given `capacity`, applies the load factor; i.e., it returns the maximum
/// number of values we should put into the table before a resizing rehash.
#[inline]
pub unsafe fn capacity_to_growth(capacity: usize) -> usize {
    // `capacity*7/8`
    if capacity <= MAX_CAPACITY_FOR_LOAD_FACTOR_ONE {
        // For small capacities we leave at most one empty slot.
        return capacity.wrapping_sub((capacity >= GroupSse2Impl::WIDTH - 1) as usize);
    }
    capacity.wrapping_sub(capacity / 8)
}

/// Given `size`, "unapplies" the load factor to find how large the capacity
/// should be to stay within the load factor.
///
/// For size == 0, returns 0.
/// For other values, returns the same as `normalize_capacity(size*8/7)`.
#[inline]
pub unsafe fn size_to_capacity(size: usize) -> usize {
    if size == 0 {
        return 0;
    }
    // The minimum possible capacity is normalize_capacity(size).
    // Shifting right `~size_t{}` by `leading_zeros` yields
    // normalize_capacity(size).
    // Tables larger than half a group require at least one empty slot.
    let mut leading_zeros = countl_zero::<usize>(size.wrapping_add((size >= GroupSse2Impl::WIDTH / 2) as usize));
    if size < MAX_CAPACITY_FOR_LOAD_FACTOR_ONE {
        return (!0usize).wrapping_shr(leading_zeros as u32);
    }
    let last3_bits: usize = 7 << (size_of::<usize>() * 8 - 3);
    // max_size_for_next_capacity = max_load_factor * next_capacity
    //                            = (7/8) * (~size_t{} >> leading_zeros)
    //                            = (7/8*~size_t{}) >> leading_zeros
    //                            = kLast3Bits >> leading_zeros
    let max_size_for_next_capacity = last3_bits.wrapping_shr(leading_zeros as u32);
    // Decrease shift if size is too big for the minimum capacity.
    leading_zeros = leading_zeros.wrapping_sub((size > max_size_for_next_capacity) as i32);
    (!0usize).wrapping_shr(leading_zeros as u32)
}

/// The number of slots in the backing array. This is always 2^N-1 for an
/// integer N.
/// NOTE: this class exists to simplify experiments with different ways to store
/// capacity within size.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashtableCapacity {
    /// Capacity stored as uint8_t as log2, i.e. capacity = 2^capacity_data - 1.
    pub capacity_data: u8,
}

/// We use these sentinel capacity values in debug mode to indicate different
/// classes of bugs.
pub type InvalidCapacity = u8;
impl HashtableCapacity {
    pub const ABOVE_MAX_VALID_CAPACITY: InvalidCapacity = 64 - 10;
    pub const REENTRANCE: InvalidCapacity = 55;
    pub const DESTROYED: InvalidCapacity = 56;
    /// These two must be last because we use `>= MOVED_FROM` to mean moved-from.
    pub const MOVED_FROM: InvalidCapacity = 57;
    pub const SELF_MOVED_FROM: InvalidCapacity = 58;

    #[inline]
    pub unsafe fn create_moved_from() -> Self { Self::from_invalid_capacity(Self::MOVED_FROM) }

    #[inline]
    pub unsafe fn create_self_moved_from() -> Self { Self::from_invalid_capacity(Self::SELF_MOVED_FROM) }

    #[inline]
    pub unsafe fn new(p1: uninitialized_tag_t) -> Self { Self { capacity_data: 0 } }

    #[inline]
    pub unsafe fn from_usize(capacity: usize) -> Self {
        Self { capacity_data: trailing_zeros::<usize>(capacity.wrapping_add(1)) as u8 }
    }

    /// Creates capacity from the value that was returned by `to_raw_data()`.
    /// This is needed to use bitfield for capacity.
    /// At least on Windows combination uint8_t and uint64_t bitfield in one struct
    /// is not optimized by compiler.
    #[inline]
    pub unsafe fn from_raw_data(capacity: usize) -> Self {
        let mut cap: Self = Self::new(uninitialized_tag_t { _empty: 0 });
        cap.capacity_data = capacity as u8;
        cap
    }

    #[inline]
    pub unsafe fn to_raw_data(self) -> u8 { self.capacity_data }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.capacity_data as i32 <= Self::ABOVE_MAX_VALID_CAPACITY as i32 }

    #[inline]
    pub unsafe fn is_destroyed(self) -> bool { self.capacity_data == Self::DESTROYED }

    /// Returns true if the table is moved-from including self moved-from.
    #[inline]
    pub unsafe fn is_moved_from(self) -> bool { self.capacity_data as i32 >= Self::MOVED_FROM as i32 }

    #[inline]
    pub unsafe fn is_self_moved_from(self) -> bool { self.capacity_data == Self::SELF_MOVED_FROM }

    #[inline]
    pub unsafe fn capacity(self) -> usize { 1usize.wrapping_shl(self.capacity_data as u32).wrapping_sub(1) }

    #[inline]
    pub unsafe fn is_small(self) -> bool {
        // Small tables have capacity 0 or 1.
        // Comparing capacity_data directly leads to a better generated code.
        // One byte comparison is used before computing the capacity in order to
        // detect small tables faster for critical path.
        const { assert!(MAX_SMALL_CAPACITY == 1) };
        self.capacity_data <= 1
    }

    #[inline]
    pub unsafe fn from_invalid_capacity(capacity: InvalidCapacity) -> Self { Self { capacity_data: capacity } }
}

/// Per table hash salt. This gets mixed into H1 to randomize iteration order
/// per-table.
/// The seed is needed to ensure non-determinism of iteration order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerTableSeed {
    pub seed: u16,
}

impl PerTableSeed {
    /// Returns the seed for the table.
    #[inline]
    pub unsafe fn seed(self) -> usize { self.seed as usize }

    #[inline]
    pub unsafe fn new(seed: usize) -> Self { Self { seed: seed as u16 } }
}

// Stored the information regarding number of slots we can still fill
// without needing to rehash.
//
// We want to ensure sufficient number of empty slots in the table in order
// to keep probe sequences relatively short. Empty slot in the probe group
// is required to stop probing.
//
// Tombstones (DELETED slots) are not included in the growth capacity,
// because we'd like to rehash when the table is filled with tombstones and/or
// full slots.
//
// GrowthInfo also stores a bit that encodes whether table may have any
// deleted slots.
// Most of the tables (>95%) have no deleted slots, so some functions can
// be more efficient with this information.
//
// Callers can also force a rehash via the standard `rehash(0)`,
// which will recompute this value as a side-effect.
//
// See also `capacity_to_growth()`.
//
// GrowthInfoLowerBound is stored as 8 bits in HashtableInlineData.
// For capacity > MAX_GROWTH_LEFT_LOWER_BOUND we additionally store 8 bytes
// at the beginning of the backing array. Storing GrowthInfoLowerBound in
// HashtableInlineData helps to avoid any branching in the hottest code
// accessing GrowthInfo. GrowthInfoLowerBound has 7 bits to store the growth
// left and 1 bit to store whether the table has any deleted slots. GrowthInfo
// overflow for capacity > MAX_GROWTH_LEFT_LOWER_BOUND is stored as unaligned
// uint64_t.

/// One byte encoding of lower bound GrowthInfo.
/// It encodes number of growth left from 0 to MAX_GROWTH_LEFT_LOWER_BOUND and
/// whether the table has any deleted slots.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowthInfoLowerBound {
    pub growth_left: u8,
}
const _: () =
    assert!(GrowthInfoLowerBound::MAX_GROWTH_LEFT_LOWER_BOUND == GrowthInfoLowerBound::GROWTH_LEFT_MASK as usize);

impl GrowthInfoLowerBound {
    pub const GROWTH_LEFT_MASK: u8 = 0x7F;

    pub const DELETED_BIT: u8 = 0x80;

    pub const MAX_GROWTH_LEFT_LOWER_BOUND: usize = 127;

    #[inline]
    pub unsafe fn new(growth_left: u8) -> Self { Self { growth_left } }

    /// Returns the raw one byte encoded value of the GrowthInfoLowerBound.
    #[inline]
    pub unsafe fn to_raw_data(self) -> u8 { self.growth_left }

    /// Returns true if table satisfies two properties:
    /// 1. Guaranteed to have no kDeleted slots.
    /// 2. There is a place for at least one element to grow.
    #[inline]
    pub unsafe fn has_no_deleted_and_growth_left(self) -> bool { self.growth_left as i8 > 0 }

    /// Returns true if table satisfies two properties:
    /// 1. May have kDeleted slots (kDeletedBit == 1).
    /// 2. There is a place for at least one element to grow.
    #[inline]
    pub unsafe fn has_deleted_and_growth_left(self) -> bool { self.growth_left > Self::DELETED_BIT }

    /// Returns true if the table satisfies two properties:
    /// 1. Guaranteed to have no kDeleted slots.
    /// 2. There is no growth left.
    #[inline]
    pub unsafe fn has_no_growth_left_and_no_deleted(self) -> bool { self.growth_left == 0 }

    /// Returns true if get_growth_left() == 0 and HasNoDeleted() is false.
    /// It is slightly more efficient.
    #[inline]
    pub unsafe fn has_no_growth_left_and_have_deleted(self) -> bool { self.growth_left == Self::DELETED_BIT }

    /// Returns the minimum number of elements left to grow.
    /// Use GrowthInfoView::GetGrowthLeftTotal() to get the total number of
    /// elements left to grow. For tables with capacity <=
    /// MAX_GROWTH_LEFT_LOWER_BOUND, this is the same as GetGrowthLeftTotal().
    #[inline]
    pub unsafe fn get_growth_left(self) -> u8 { self.growth_left & Self::GROWTH_LEFT_MASK }
}

/// Capacity, size and also has additionally
/// 1) one bit that stores whether we have infoz.
/// 2) kBlockedElementsBitCount bits that stores number of blocked elements in
///    the table.
/// 3) SEED_BIT_COUNT bits for the seed. (For SOO tables, the lowest bit of the
///    seed is repurposed to track if sampling has been tried).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashtableInlineData {
    pub data: usize,
}
const _: () = assert!(
    HashtableInlineData::GROWTH_INFO_LOWER_BOUND_SHIFT + HashtableInlineData::GROWTH_INFO_LOWER_BOUND_BIT_COUNT
        == HashtableInlineData::SIZE_SHIFT
);
// Keep the seed within the second byte of `data` so that `gbswap_64` on
// `data & SEED_MASK` in `absl::Hash` simplifies to a single shift.
const _: () = assert!(HashtableInlineData::SEED_SHIFT == 8);
const _: () = assert!(HashtableInlineData::SEED_SHIFT + HashtableInlineData::SEED_BIT_COUNT <= 16);

impl HashtableInlineData {
    /// The number of bits in the seed. It is big enough to ensure
    /// non-determinism of iteration order. We store the seed inside a uint64_t
    /// together with size and other metadata.
    pub const SEED_BIT_COUNT: usize = 5;

    pub const GROWTH_INFO_LOWER_BOUND_BIT_COUNT: usize = 8;

    pub const BLOCKED_ELEMENT_BIT_COUNT: usize = 3;

    pub const MAX_BLOCKED_ELEMENT_COUNT: usize = (1 << Self::BLOCKED_ELEMENT_BIT_COUNT) - 1;

    pub const CAPACITY_BIT_COUNT: usize = 6;

    pub const HAS_INFOZ_SHIFT: usize = Self::CAPACITY_BIT_COUNT;

    /// We have one unused bit so that the seed is within a single byte of `data`.
    /// This allows `gbswap_64` in `absl::Hash` to simplify to a single shift.
    pub const SEED_SHIFT: usize = Self::HAS_INFOZ_SHIFT + 1 + 1;

    pub const SIZE_BIT_COUNT: usize = 64
        - (Self::BLOCKED_ELEMENT_BIT_COUNT
            + Self::SEED_BIT_COUNT
            + Self::GROWTH_INFO_LOWER_BOUND_BIT_COUNT
            + 1
            + 1
            + Self::CAPACITY_BIT_COUNT);

    #[inline]
    pub unsafe fn new(capacity: HashtableCapacity, p2: no_seed_empty_tag_t) -> Self {
        Self { data: Self::capacity_bits(capacity) }
    }

    #[inline]
    pub unsafe fn new_full_soo_tag_t(
        capacity: HashtableCapacity,
        p2: full_soo_tag_t,
        has_tried_sampling: bool,
    ) -> Self {
        Self {
            data: Self::capacity_bits(capacity)
                | Self::SIZE_ONE_NO_METADATA
                | if has_tried_sampling { Self::SOO_HAS_TRIED_SAMPLING_MASK } else { 0 },
        }
    }

    #[inline]
    pub unsafe fn capacity(self) -> HashtableCapacity {
        HashtableCapacity::from_raw_data((self.data & Self::CAPACITY_MASK) as u8 as usize)
    }

    #[inline]
    pub unsafe fn is_small(self) -> bool { self.capacity().is_small() }

    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, c: HashtableCapacity) {
        (*this).data = ((*this).data & !Self::CAPACITY_MASK) | Self::capacity_bits(c);
    }

    /// Returns actual size of the table.
    #[inline]
    pub unsafe fn size(self) -> usize { self.data >> Self::SIZE_SHIFT }

    #[inline]
    pub unsafe fn increment_size(this: *mut Self) {
        (*this).data = (*this).data.wrapping_add(Self::SIZE_ONE_NO_METADATA);
    }

    #[inline]
    pub unsafe fn increment_size_with_size(this: *mut Self, size: usize) {
        (*this).data = (*this).data.wrapping_add(size << Self::SIZE_SHIFT);
    }

    #[inline]
    pub unsafe fn decrement_size(this: *mut Self) {
        (*this).data = (*this).data.wrapping_sub(Self::SIZE_ONE_NO_METADATA);
    }

    /// Returns true if the table is empty.
    #[inline]
    pub unsafe fn empty(self) -> bool { self.data < Self::SIZE_ONE_NO_METADATA }

    /// Returns true if a small table (capacity <= 1) is empty.
    #[inline]
    pub unsafe fn empty_when_small(self) -> bool { (self.data & Self::SIZE_ONE_NO_METADATA) == 0 }

    /// Returns true if an empty SOO table has already queried should_sample_soo().
    #[inline]
    pub unsafe fn soo_has_tried_sampling(self) -> bool { (self.data & Self::SOO_HAS_TRIED_SAMPLING_MASK) != 0 }

    /// Sets the size, but keeps all the metadata bits.
    #[inline]
    pub unsafe fn set_size(this: *mut Self, size: usize) {
        (*this).data = ((*this).data & Self::METADATA_MASK) | (size << Self::SIZE_SHIFT);
    }

    #[inline]
    pub unsafe fn seed(self) -> PerTableSeed { PerTableSeed::new(self.data & Self::SEED_MASK) }

    #[inline]
    pub unsafe fn generate_new_seed(this: *mut Self) { Self::set_seed(this, next_hash_table_seed()); }

    /// We need to use a constant seed when the table is sampled so that sampled
    /// hashes use the same seed and can e.g. identify stuck bits accurately.
    #[inline]
    pub unsafe fn set_sampled_seed(this: *mut Self) { Self::set_seed(this, Self::SAMPLED_SEED); }

    /// Returns true if the table has infoz.
    #[inline]
    pub unsafe fn has_infoz(self) -> bool { (self.data & Self::HAS_INFOZ_MASK) != 0 }

    /// Sets the has_infoz bit.
    #[inline]
    pub unsafe fn set_has_infoz(this: *mut Self) { (*this).data |= Self::HAS_INFOZ_MASK; }

    /// Returns the number of blocked elements in the table.
    #[inline]
    pub unsafe fn blocked_element_count(self) -> usize {
        (self.data & Self::BLOCKED_ELEMENT_MASK) >> Self::BLOCKED_ELEMENTS_SHIFT
    }

    /// Initializes the number of blocked elements in the table.
    /// Requires:
    ///   1. `blocked_element_count() == 0`.
    ///   2. `count <= kMaxBlockedElementCount`.
    #[inline]
    pub unsafe fn init_blocked_element_count(this: *mut Self, count: usize) {
        (*this).data |= count << Self::BLOCKED_ELEMENTS_SHIFT;
    }

    #[inline]
    pub unsafe fn set_blocked_element_count_to_zero(this: *mut Self) { (*this).data &= !Self::BLOCKED_ELEMENT_MASK; }

    #[inline]
    pub unsafe fn growth_info_lower_bound(self) -> GrowthInfoLowerBound {
        GrowthInfoLowerBound::new(
            ((self.data & Self::GROWTH_INFO_LOWER_BOUND_MASK) >> Self::GROWTH_INFO_LOWER_BOUND_SHIFT) as u8,
        )
    }

    #[inline]
    pub unsafe fn set_growth_info_lower_bound(this: *mut Self, growth_info_lower_bound: GrowthInfoLowerBound) {
        (*this).data = ((*this).data & !Self::GROWTH_INFO_LOWER_BOUND_MASK)
            | ((growth_info_lower_bound.to_raw_data() as usize) << Self::GROWTH_INFO_LOWER_BOUND_SHIFT);
    }

    /// Overwrites single empty slot with a full slot.
    /// Must be called when growth left lower bound is positive.
    #[inline]
    pub unsafe fn overwrite_empty_as_full(this: *mut Self) {
        (*this).data = (*this).data.wrapping_sub(Self::GROWTH_INFO_LOWER_BOUND_ONE);
    }

    /// Overwrites single full slot with an empty slot.
    /// Must be called when growth left lower bound is less than
    /// MAX_GROWTH_LEFT_LOWER_BOUND.
    #[inline]
    pub unsafe fn overwrite_full_as_empty_in_lower_bound(this: *mut Self) {
        Self::increment_growth_info_lower_bound(this, 1);
    }

    /// Increments the growth left lower bound by the given increment.
    /// Must be called when the growth left lower bound + increment does not exceed
    /// MAX_GROWTH_LEFT_LOWER_BOUND.
    #[inline]
    pub unsafe fn increment_growth_info_lower_bound(this: *mut Self, increment: usize) {
        (*this).data = (*this).data.wrapping_add(increment << Self::GROWTH_INFO_LOWER_BOUND_SHIFT);
    }

    /// Overwrites specified control element with full slot.
    /// Must be called when growth left lower bound is >= IsEmpty(ctrl).
    #[inline]
    pub unsafe fn overwrite_control_as_full(this: *mut Self, ctrl: ctrl_t) {
        (*this).data = (*this).data.wrapping_sub((is_empty(ctrl) as usize) << Self::GROWTH_INFO_LOWER_BOUND_SHIFT);
    }

    /// Overwrites single full slot with a deleted slot.
    #[inline]
    pub unsafe fn overwrite_full_as_deleted(this: *mut Self) {
        (*this).data |= ((GrowthInfoLowerBound::DELETED_BIT as i32) << Self::GROWTH_INFO_LOWER_BOUND_SHIFT) as usize;
    }

    // Bit layout of `data` from MSB to LSB:
    // (40 bits)      : size
    // (8 bits)       : growth_info_lower_bound
    // (3 bits)       : blocked_element_count
    // (5 bits)       : seed
    // (1 bit)        : unused
    // (1 bit)        : has_infoz
    // (6 bits)       : capacity (the low 6 bits of the first byte)
    // Note: for size to overflow would require ~2^43 bytes of RAM, which is
    // impractical. We don't split these components of `data` into separate bit
    // field elements because we get worse generated code that way.
    // TODO(ezb): if we have 41 bits for size, then on ARM, we will be able to use
    // a single instruction for size increase/decrease.

    pub const SIZE_SHIFT: usize = 64 - Self::SIZE_BIT_COUNT;

    pub const SIZE_ONE_NO_METADATA: usize = 1 << Self::SIZE_SHIFT;

    pub const METADATA_MASK: usize = Self::SIZE_ONE_NO_METADATA - 1;

    pub const CAPACITY_MASK: usize = ((1i32 << Self::CAPACITY_BIT_COUNT) - 1) as usize;

    pub const HAS_INFOZ_MASK: usize = 1 << Self::HAS_INFOZ_SHIFT;

    pub const SEED_MASK: usize = ((1 << Self::SEED_BIT_COUNT) - 1) << Self::SEED_SHIFT;

    pub const BLOCKED_ELEMENTS_SHIFT: usize = Self::SEED_SHIFT + Self::SEED_BIT_COUNT;

    pub const BLOCKED_ELEMENT_MASK: usize = Self::MAX_BLOCKED_ELEMENT_COUNT << Self::BLOCKED_ELEMENTS_SHIFT;

    pub const GROWTH_INFO_LOWER_BOUND_SHIFT: usize = Self::BLOCKED_ELEMENTS_SHIFT + Self::BLOCKED_ELEMENT_BIT_COUNT;

    pub const GROWTH_INFO_LOWER_BOUND_ONE: usize = 1 << Self::GROWTH_INFO_LOWER_BOUND_SHIFT;

    pub const GROWTH_INFO_LOWER_BOUND_MASK: usize = 0xff << Self::GROWTH_INFO_LOWER_BOUND_SHIFT;

    /// For SOO tables, the seed is unused, and its lowest bit is repurposed to
    /// track whether the table has already queried should_sample_soo().
    pub const SOO_HAS_TRIED_SAMPLING_MASK: usize = 1 << Self::SEED_SHIFT;

    /// We need to use a constant seed when the table is sampled so that sampled
    /// hashes use the same seed and can e.g. identify stuck bits accurately.
    pub const SAMPLED_SEED: u8 = ((1i32 << Self::SEED_BIT_COUNT) - 1) as u8;

    /// Returns the bits of `data` that encode `capacity`.
    #[inline]
    pub unsafe fn capacity_bits(capacity: HashtableCapacity) -> usize { capacity.to_raw_data() as usize }

    #[inline]
    pub unsafe fn set_seed(this: *mut Self, seed: u8) {
        (*this).data = ((*this).data & !Self::SEED_MASK) | (((seed as usize) << Self::SEED_SHIFT) & Self::SEED_MASK);
    }
}

const _: () = assert!(size_of::<HashtableCapacity>() == 1);

const _: () = assert!(size_of::<HashtableInlineData>() == 8);

/// For large tables, we limit the number of blocked elements to maintain O(1)
/// average case lookup complexity.
pub const MAX_BLOCKED_ELEMENTS_FOR_LARGE_TABLES: usize = 5;

const _: () = assert!(MAX_BLOCKED_ELEMENTS_FOR_LARGE_TABLES <= HashtableInlineData::MAX_BLOCKED_ELEMENT_COUNT);

/// Extracts the H2 portion of a hash: the 7 most significant bits.
///
/// These are used as an occupied control byte.
#[inline]
pub unsafe fn h2(hash: usize) -> u8 { hash.wrapping_shr((size_of::<usize>() * 8 - 7) as u32) as u8 }

/// When there is an insertion with no reserved growth, we rehash with
/// probability `min(1, rehash_probability_constant() / capacity())`. Using a
/// constant divided by capacity ensures that inserting N elements is still O(N)
/// in the average case. Using the constant 16 means that we expect to rehash ~8
/// times more often than when generations are disabled. We are adding expected
/// rehash_probability * #insertions/capacity_growth = 16/capacity * ((7/8 -
/// 7/16) * capacity)/capacity_growth = ~7 extra rehashes per capacity growth.
#[inline]
pub unsafe fn rehash_probability_constant() -> usize { 16 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonFieldsGenerationInfoEnabled {
    /// The number of insertions remaining that are guaranteed to not rehash due to
    /// a prior call to reserve. Note: we store reserved growth in addition to
    /// reservation size because calls to erase() decrease size but don't decrease
    /// reserved growth.
    pub reserved_growth: usize,
    /// The maximum argument to reserve() since the container was cleared. We need
    /// to keep track of this, in addition to reserved growth, because we reset
    /// reserved growth to this when erase(begin(), end()) is called.
    pub reservation_size: usize,
    /// Pointer to the generation counter, which is used to validate iterators and
    /// is stored in the backing array between the control bytes and the slots.
    /// Note that we can't store the generation inside the container itself and
    /// keep a pointer to the container in the iterators because iterators must
    /// remain valid when the container is moved.
    /// Note: we could derive this pointer from the control pointer, but it makes
    /// the code more complicated, and there's a benefit in having the sizes of
    /// raw_hash_set in sanitizer mode and non-sanitizer mode a bit more different,
    /// which is that tests are less likely to rely on the size remaining the same.
    pub generation: *mut u8,
}

impl CommonFieldsGenerationInfoEnabled {
    /// A sentinel value for reserved_growth indicating that we just ran out of
    /// reserved growth on the last insertion. When reserve is called and then
    /// insertions take place, reserved_growth's state machine is N, ..., 1,
    /// RESERVED_GROWTH_JUST_RAN_OUT, 0.
    pub const RESERVED_GROWTH_JUST_RAN_OUT: usize = usize::MAX;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonFieldsGenerationInfoDisabled {
    pub _empty: u8,
}

impl CommonFieldsGenerationInfoDisabled {
    #[inline]
    pub unsafe fn should_rehash_for_bug_detection_on_move(self, p1: usize) -> bool { false }

    #[inline]
    pub unsafe fn generation_ptr(self) -> *mut u8 { std::ptr::null_mut::<u8>() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSetIteratorGenerationInfoDisabled {
    pub _empty: u8,
}

impl HashSetIteratorGenerationInfoDisabled {
    #[inline]
    pub unsafe fn new(p1: *const u8) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn generation(self) -> u8 { 0 }

    #[inline]
    pub unsafe fn generation_ptr(self) -> *const u8 { std::ptr::null::<u8>() }
}

/// Returns the number of "cloned control bytes".
///
/// This is the number of control bytes that are present both at the beginning
/// of the control byte array and at the end, such that we can create a
/// `Group::WIDTH`-width probe window starting from any control byte.
#[inline]
pub unsafe fn num_cloned_bytes() -> usize { GroupSse2Impl::WIDTH - 1 }

/// Returns the number of control bytes including cloned assuming large table.
#[inline]
pub unsafe fn num_control_bytes_for_large_table(capacity: usize) -> usize {
    capacity.wrapping_add(1).wrapping_add(num_cloned_bytes())
}

/// Returns the number of control bytes including cloned.
#[inline]
pub unsafe fn num_control_bytes(capacity: usize) -> usize {
    if is_small_capacity(capacity) { 0 } else { num_control_bytes_for_large_table(capacity) }
}

/// Returns the size in bytes table with given capacity use to store GrowthInfo.
/// Returns 0 for small tables that store GrowthInfo in the inline data.
#[inline]
pub unsafe fn growth_info_size_for_capacity(capacity: usize) -> usize {
    if capacity <= GrowthInfoLowerBound::MAX_GROWTH_LEFT_LOWER_BOUND { 0 } else { size_of::<usize>() }
}

/// Computes the size of the metadata before the control bytes. infoz,
/// growth_info and generation are stored at the beginning of the backing array.
#[inline]
pub unsafe fn metadata_before_control_size(has_infoz: bool, capacity: usize) -> usize {
    if has_infoz {
        // We always allocate 8 bytes of growth info for sampled tables to allow
        // branchless access to infoz pointer.
        return (size_of::<HashtablezInfoHandle>() + size_of::<usize>()).wrapping_add(num_generation_bytes());
    }
    growth_info_size_for_capacity(capacity).wrapping_add(num_generation_bytes())
}

/// Returns the offset of the next item after `offset` that is aligned to `align`
/// bytes. `align` must be a power of two.
#[inline]
pub unsafe fn align_up_to(offset: usize, align: usize) -> usize {
    offset.wrapping_add(align).wrapping_sub(1) & (!align).wrapping_add(1)
}

/// Same as `align_up_to(offset, align_mask + 1)`. `align_mask` must be one less
/// than a power of two. Taking the mask avoids negating the alignment (and with
/// BMI1 the computation is just `add` + `andn`).
#[inline]
pub unsafe fn align_up_to_mask(offset: usize, align_mask: usize) -> usize {
    offset.wrapping_add(align_mask) & !align_mask
}

/// Helper class for computing offsets and allocation size of hash set fields.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawHashSetLayout {
    pub control_offset: usize,
    pub generation_offset: usize,
    pub slot_offset: usize,
    pub alloc_size: usize,
}

impl RawHashSetLayout {
    /// `slot_align_mask` is `alignof(slot_type) - 1`.
    #[inline]
    pub unsafe fn with_capacity(
        capacity: usize,
        slot_size: usize,
        slot_align_mask: usize,
        has_infoz: bool,
        blocked_element_count: usize,
    ) -> Self {
        let metadata_size = metadata_before_control_size(has_infoz, capacity);
        let num_control_bytes = self::num_control_bytes(capacity);
        let mut this = Self {
            control_offset: 0,
            generation_offset: 0,
            slot_offset: align_up_to_mask(metadata_size.wrapping_add(num_control_bytes), slot_align_mask),
            alloc_size: 0,
        };
        this.control_offset = this.slot_offset.wrapping_sub(num_control_bytes);
        this.generation_offset = this.control_offset.wrapping_sub(num_generation_bytes());
        this.alloc_size =
            this.slot_offset.wrapping_add(capacity.wrapping_sub(blocked_element_count).wrapping_mul(slot_size));
        this
    }

    /// Returns precomputed offset from the start of the backing allocation of
    /// control.
    #[inline]
    pub unsafe fn control_offset(this: *const Self) -> usize { (*this).control_offset }

    /// Given the capacity of a table, computes the offset (from the start of the
    /// backing allocation) at which the slots begin.
    #[inline]
    pub unsafe fn slot_offset(this: *const Self) -> usize { (*this).slot_offset }

    /// Given the capacity of a table, computes the total size of the backing
    /// array.
    #[inline]
    pub unsafe fn alloc_size(this: *const Self) -> usize { (*this).alloc_size }

    #[inline]
    pub unsafe fn new(p1: uninitialized_tag_t) -> Self {
        Self { control_offset: 0, generation_offset: 0, slot_offset: 0, alloc_size: 0 }
    }
}

/// This allows us to work around an uninitialized memory warning when
/// constructing begin() iterators in empty hashtables.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeInitializedPtr {
    pub p: *mut ctrl_t,
}

impl MaybeInitializedPtr {
    #[inline]
    pub unsafe fn get(self) -> *mut ctrl_t { return self.p; }

    #[inline]
    pub unsafe fn set(this: *mut Self, ptr: *mut ctrl_t) { (*this).p = ptr; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapPtrs {
    /// The control bytes (and, also, a pointer near to the base of the backing
    /// array).
    ///
    /// This contains `capacity + 1 + num_cloned_bytes()` entries.
    ///
    /// Note that growth_info is stored immediately before this pointer.
    /// May be uninitialized for small tables.
    pub control: MaybeInitializedPtr,
}

/// Manages the backing array pointers or the SOO slot. When raw_hash_set::is_soo
/// is true, the SOO slot is stored in `soo_data`. Otherwise, we use `heap`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapOrSoo {
    pub heap: HeapPtrs,
}

impl HeapOrSoo {
    #[inline(always)]
    pub unsafe fn soo_data(&self) -> *mut [u8; 8] { &raw const self.heap as *mut [u8; 8] }
}

impl HeapOrSoo {
    #[inline]
    pub unsafe fn control(this: *mut Self) -> *mut MaybeInitializedPtr { return &raw mut (*this).heap.control; }

    #[inline]
    pub unsafe fn control_const(self) -> MaybeInitializedPtr { return self.heap.control; }

    #[inline]
    pub unsafe fn get_soo_data(this: *mut Self) -> *mut rt::c_void { return (*this).soo_data() as *mut rt::c_void; }

    #[inline]
    pub unsafe fn get_soo_data_const(this: *const Self) -> *const rt::c_void {
        return (*this).soo_data() as *const rt::c_void;
    }
}

/// Returns true if a slot with the given size and alignment can be stored inline
/// in `HeapOrSoo`, i.e. small object optimization (SOO) is used for it.
#[inline]
pub unsafe fn fits_in_soo_slot(slot_size: usize, slot_align: usize) -> bool {
    slot_size <= size_of::<HeapOrSoo>() && slot_align <= align_of::<HeapOrSoo>()
}

/// CommonFields hold the fields in raw_hash_set that do not depend
/// on template parameters. This allows us to conveniently pass all
/// of this state to helper functions as a single argument.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonFields {
    pub inline_data: HashtableInlineData,
    /// Either the heap pointer or the SOO slot.
    pub heap_or_soo: HeapOrSoo,
}

impl CommonFields {
    #[inline]
    pub unsafe fn new(p1: soo_tag_t) -> Self {
        Self {
            inline_data: HashtableInlineData::new(
                HashtableCapacity::from_usize(soo_capacity()),
                no_seed_empty_tag_t { _empty: 0 },
            ),
            heap_or_soo: rt::room!(HeapOrSoo),
        }
    }

    #[inline]
    pub unsafe fn new_full_soo_tag_t(p1: full_soo_tag_t, has_tried_sampling: bool) -> Self {
        Self {
            inline_data: HashtableInlineData::new_full_soo_tag_t(
                HashtableCapacity::from_usize(soo_capacity()),
                full_soo_tag_t { _empty: 0 },
                has_tried_sampling,
            ),
            heap_or_soo: rt::room!(HeapOrSoo),
        }
    }

    #[inline]
    pub unsafe fn from_non_soo_tag_t(p1: non_soo_tag_t) -> Self {
        Self {
            inline_data: HashtableInlineData::new(HashtableCapacity::from_usize(0), no_seed_empty_tag_t { _empty: 0 }),
            heap_or_soo: rt::room!(HeapOrSoo),
        }
    }

    #[inline]
    pub unsafe fn create_default_soo_enabled() -> Self { Self::new(soo_tag_t { _empty: 0 }) }

    /// The inline data for SOO is written on top of control_/slots_.
    #[inline]
    pub unsafe fn soo_data(this: *const Self) -> *const rt::c_void {
        HeapOrSoo::get_soo_data_const(&raw const (*this).heap_or_soo)
    }

    #[inline]
    pub unsafe fn soo_data_mut(this: *mut Self) -> *mut rt::c_void {
        HeapOrSoo::get_soo_data(&raw mut (*this).heap_or_soo)
    }

    #[inline]
    pub unsafe fn control(self) -> *mut ctrl_t { return self.heap_or_soo.control_const().get(); }

    #[inline]
    pub unsafe fn set_control(this: *mut Self, c: *mut ctrl_t) {
        MaybeInitializedPtr::set(HeapOrSoo::control(&raw mut (*this).heap_or_soo), c);
    }

    /// Returns pointer to the slots of a table with explicit capacity that must be
    /// equal to the actual capacity of the table.
    /// Table must be large.
    /// Note: we can't use `slots()` because Qt defines `slots` as a macro.
    /// Note: we take `ctrl` as a parameter so that raw_hash_set can benefit from
    /// the separate storage assumption.
    #[inline]
    pub unsafe fn slot_array_ctrl_t(self, ctrl: *mut ctrl_t, capacity: usize) -> *mut rt::c_void {
        ctrl.add(num_control_bytes_for_large_table(capacity)) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn slot_array(self, cap: usize) -> *mut rt::c_void { self.slot_array_ctrl_t(self.control(), cap) }

    /// Returns pointer to the single slot of a table with capacity 1.
    #[inline]
    pub unsafe fn single_non_soo_slot(self) -> *mut rt::c_void { self.control() as *mut rt::c_void }

    /// The number of filled slots.
    #[inline]
    pub unsafe fn size(self) -> usize { self.inline_data.size() }

    /// Sets the size to zero, but keeps hashinfoz bit and seed.
    #[inline]
    pub unsafe fn set_size_to_zero(this: *mut Self) { HashtableInlineData::set_size(&raw mut (*this).inline_data, 0); }

    #[inline]
    pub unsafe fn set_empty_soo(this: *mut Self) { HashtableInlineData::set_size(&raw mut (*this).inline_data, 0); }

    #[inline]
    pub unsafe fn set_full_soo(this: *mut Self) { HashtableInlineData::set_size(&raw mut (*this).inline_data, 1); }

    #[inline]
    pub unsafe fn increment_size(this: *mut Self) { HashtableInlineData::increment_size(&raw mut (*this).inline_data); }

    #[inline]
    pub unsafe fn increment_size_with_n(this: *mut Self, n: usize) {
        HashtableInlineData::increment_size_with_size(&raw mut (*this).inline_data, n);
    }

    #[inline]
    pub unsafe fn decrement_size(this: *mut Self) { HashtableInlineData::decrement_size(&raw mut (*this).inline_data); }

    #[inline]
    pub unsafe fn empty(self) -> bool { self.inline_data.empty() }

    #[inline]
    pub unsafe fn empty_when_small(self) -> bool { self.inline_data.empty_when_small() }

    #[inline]
    pub unsafe fn soo_has_tried_sampling(self) -> bool { self.inline_data.soo_has_tried_sampling() }

    /// The seed used for the hash function.
    #[inline]
    pub unsafe fn seed(self) -> PerTableSeed { self.inline_data.seed() }

    /// Generates a new seed the hash function.
    /// The table will be invalidated if `!empty()` because hash is being changed.
    /// In such cases, we will need to rehash the table.
    #[inline]
    pub unsafe fn generate_new_seed(this: *mut Self, has_infoz: bool) {
        // Note: we can't use has_infoz() here because we set has_infoz later than
        // we generate the seed.
        if has_infoz {
            HashtableInlineData::set_sampled_seed(&raw mut (*this).inline_data);
            return;
        }
        HashtableInlineData::generate_new_seed(&raw mut (*this).inline_data);
    }

    #[inline]
    pub unsafe fn capacity_impl(self) -> HashtableCapacity {
        let cap: HashtableCapacity = self.inline_data.capacity();
        cap
    }

    #[inline]
    pub unsafe fn capacity(self) -> usize { self.capacity_impl().capacity() }

    /// We have a separate alias for callsites in which the capacity may be
    /// invalid.
    #[inline]
    pub unsafe fn maybe_invalid_capacity(self) -> HashtableCapacity { self.inline_data.capacity() }

    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, c: HashtableCapacity) {
        HashtableInlineData::set_capacity(&raw mut (*this).inline_data, c);
    }

    #[inline]
    pub unsafe fn set_capacity_usize(this: *mut Self, c: usize) {
        Self::set_capacity(this, HashtableCapacity::from_usize(c));
    }

    #[inline]
    pub unsafe fn is_small(self) -> bool { self.inline_data.is_small() }

    /// Returns the GrowthInfoLowerBound of the table.
    /// This value is used to determine the minimum number of elements that can be
    /// inserted into the table before a rehash is required.
    #[inline]
    pub unsafe fn get_growth_info_lower_bound(self) -> GrowthInfoLowerBound {
        self.inline_data.growth_info_lower_bound()
    }

    /// Returns the number of growth left in the lower bound of the table.
    #[inline]
    pub unsafe fn get_growth_left_lower_bound(self) -> usize {
        self.inline_data.growth_info_lower_bound().get_growth_left() as usize
    }

    /// Modifies the GrowthInfo to mark full element as deleted.
    #[inline]
    pub unsafe fn overwrite_full_as_deleted(this: *mut Self) {
        HashtableInlineData::overwrite_full_as_deleted(&raw mut (*this).inline_data);
    }

    /// Modifies the GrowthInfo to mark empty element as full.
    /// Requires: get_growth_left_lower_bound() > 0.
    #[inline]
    pub unsafe fn overwrite_empty_as_full(this: *mut Self) {
        HashtableInlineData::overwrite_empty_as_full(&raw mut (*this).inline_data);
    }

    /// Modifies the control byte to mark the element as full.
    /// Requires: get_growth_left_lower_bound() > IsEmpty(ctrl).
    #[inline]
    pub unsafe fn overwrite_control_as_full(this: *mut Self, ctrl: ctrl_t) {
        HashtableInlineData::overwrite_control_as_full(&raw mut (*this).inline_data, ctrl);
    }

    #[inline]
    pub unsafe fn has_infoz(self) -> bool { self.inline_data.has_infoz() }

    #[inline]
    pub unsafe fn set_has_infoz(this: *mut Self) { HashtableInlineData::set_has_infoz(&raw mut (*this).inline_data); }

    #[inline]
    pub unsafe fn infoz(this: *mut Self) -> HashtablezInfoHandle {
        if (*this).has_infoz() { Self::infoz_ptr(this) } else { rt::zeroed!(HashtablezInfoHandle) }
    }

    #[inline]
    pub unsafe fn should_rehash_for_bug_detection_on_insert(self) -> bool { false }

    #[inline]
    pub unsafe fn should_rehash_for_bug_detection_on_move(self) -> bool {
        CommonFieldsGenerationInfoDisabled { _empty: 0 }.should_rehash_for_bug_detection_on_move(self.capacity())
    }

    /// Returns the number of blocked elements in the table.
    /// Blocked elements are located at the end of the table and do not have
    /// corresponding slots.
    /// Control bytes are set to kSentinel for blocked elements.
    #[inline]
    pub unsafe fn blocked_element_count(self) -> usize { self.inline_data.blocked_element_count() }

    /// Initializes the number of blocked elements in the table.
    /// Requires:
    ///   1. `blocked_element_count() == 0`.
    ///   2. `count <= kMaxBlockedElementCount`.
    #[inline]
    pub unsafe fn init_blocked_element_count(this: *mut Self, count: usize) {
        HashtableInlineData::init_blocked_element_count(&raw mut (*this).inline_data, count);
    }

    #[inline]
    pub unsafe fn set_blocked_element_count_to_zero(this: *mut Self) {
        HashtableInlineData::set_blocked_element_count_to_zero(&raw mut (*this).inline_data);
    }

    /// Move fields other than heap_or_soo.
    #[inline]
    pub unsafe fn move_non_heap_or_soo_fields(this: *mut Self, that: *mut Self) {
        (*this).inline_data = (*that).inline_data;
    }

    #[inline]
    pub unsafe fn growth_info_overflow_address(self) -> *mut rt::c_void {
        // growth_info_overflow_size=
        (self.control() as usize).wrapping_sub(size_of::<usize>()).wrapping_sub(num_generation_bytes())
            as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn get_overflow_growth_left(self) -> usize { unaligned_load64(self.growth_info_overflow_address()) }

    #[inline]
    pub unsafe fn set_growth_info_overflow(this: *mut Self, overflow: usize) {
        unaligned_store64((*this).growth_info_overflow_address(), overflow);
    }
}

pub trait CreateDefault<const SOO_ENABLED: bool>: Sized {
    unsafe fn create_default() -> CommonFields;
}

#[cfg(feature = "v8")]
impl CreateDefault<false> for CommonFields {
    #[inline(always)]
    unsafe fn create_default() -> Self { CommonFields::create_default_no_soo_enabled() }
}

impl CreateDefault<true> for CommonFields {
    #[inline(always)]
    unsafe fn create_default() -> Self { CommonFields::create_default_soo_enabled() }
}

pub unsafe fn select_reservation_size_for_iter_range<T: Copy>(
    first: __wrap_iter<T>,
    last: __wrap_iter<T>,
    reservation_size: usize,
) -> usize
where
    __wrap_iter<T>: Sub<T>,
{
    if reservation_size != 0 {
        return reservation_size;
    }
    if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
        return distance_4::<__wrap_iter<T>, T>(first, last) as usize;
    }
    0
}

/// Dereferences `ptr`. The function is named in order to provide a helpful error
/// message when users see crashing stack traces. Note that this function is not
/// guaranteed to crash when `ptr` is invalid if sanitizer mode is not enabled.
pub unsafe fn crash_if_iterator_is_invalid<T: Copy>(ptr: *const T) -> T {
    // If the following line(s) crash, then it's likely that `ptr` is from a
    // backing array that has been deallocated. If you see a crash here, it likely
    // means that you are comparing an invalid iterator from a table that has
    // rehashed, moved, or been destroyed. In such cases, it is often helpful to
    // reproduce the issue with --config=asan and (assuming there's a crash here)
    // examine the corresponding deallocation stack trace.
    let ret_ = *ptr;
    // Force a read with inline asm to make sure that a crash happens here, rather
    // than later when the value is used.

    ret_
}

// Note: we take control pointers by reference in a few Assert* functions below
// so that it's not UB if they're uninitialized as long as we don't read them
// (when slot is null).

#[inline]
pub unsafe fn assert_is_full(
    ctrl: *const *const ctrl_t,
    slot: *const rt::c_void,
    generation: u8,
    generation_ptr: *const u8,
    operation: *const i8,
) {
    if !swisstable_debug_enabled() {
        return;
    }
    // `swisstable_debug_enabled()` is also true for release builds with hardening
    // enabled. To minimize their impact in those builds:
    // - use `ABSL_PREDICT_FALSE()` to provide a compiler hint for code layout
    // - use `ABSL_RAW_LOG()` with a format string to reduce code size and improve
    //   the chances that the hot paths will be inlined.
    if slot.is_null() {
        let absl_raw_log_internal_basename: *const i8 =
            c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".as_ptr().add(53);
        raw_log_3(
            log_severity::FATAL,
            absl_raw_log_internal_basename,
            1720,
            c"%s called on end() iterator.".as_ptr(),
            operation,
        );
        rt::trap();
    }
    if slot == default_iter_slot() as *const rt::c_void {
        let absl_raw_log_internal_basename: *const i8 =
            c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".as_ptr().add(53);
        raw_log_3(
            log_severity::FATAL,
            absl_raw_log_internal_basename,
            1724,
            c"%s called on default-constructed iterator.".as_ptr(),
            operation,
        );
        rt::trap();
    }
    if swisstable_generations_enabled() {
        if generation != crash_if_iterator_is_invalid::<u8>(generation_ptr) {
            let absl_raw_log_internal_basename: *const i8 =
                c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".as_ptr().add(53);
            raw_log_3(log_severity::FATAL, absl_raw_log_internal_basename, 1732, c"%s called on invalid iterator. The table could have rehashed or moved since this iterator was initialized.".as_ptr(), operation);
            rt::trap();
        }
        if !is_full(crash_if_iterator_is_invalid::<ctrl_t>(*ctrl)) {
            let absl_raw_log_internal_basename: *const i8 =
                c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".as_ptr().add(53);
            raw_log_3(
                log_severity::FATAL,
                absl_raw_log_internal_basename,
                1738,
                c"%s called on invalid iterator. The element was likely erased.".as_ptr(),
                operation,
            );
            rt::trap();
        }
    } else if !is_full(crash_if_iterator_is_invalid::<ctrl_t>(*ctrl)) {
        let absl_raw_log_internal_basename: *const i8 =
            c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".as_ptr().add(53);
        raw_log_3(log_severity::FATAL, absl_raw_log_internal_basename, 1747, c"%s called on invalid iterator. The element might have been erased or the table might have rehashed. Consider running with --config=asan to diagnose rehashing issues.".as_ptr(), operation);
        rt::trap();
    }
}

/// Note that for comparisons, null/end iterators are valid.
#[inline]
pub unsafe fn assert_is_valid_for_comparison(
    ctrl: *const *const ctrl_t,
    slot: *const rt::c_void,
    generation: u8,
    generation_ptr: *const u8,
) {
    if !swisstable_debug_enabled() {
        return;
    }
    let ctrl_is_valid_for_comparison = slot.is_null()
        || slot == default_iter_slot() as *const rt::c_void
        || is_full(crash_if_iterator_is_invalid::<ctrl_t>(*ctrl));
    if swisstable_generations_enabled() {
        if generation != crash_if_iterator_is_invalid::<u8>(generation_ptr) {
            // Note: in the case of a rehash, we would expect to see a sanitizer crash
            // in crash_if_iterator_is_invalid so this assertion will only catch moved
            // table cases, unless we're using a custom allocator that does not
            // deallocate the old backing array (e.g. an arena allocator).
            let absl_raw_log_internal_basename: *const i8 = c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".as_ptr().add(53);
            raw_log(log_severity::FATAL, absl_raw_log_internal_basename, 1772, c"Invalid iterator comparison. The table was likely moved (or possibly rehashed) since this iterator was initialized.".as_ptr());
            rt::trap();
        }
        if !ctrl_is_valid_for_comparison {
            let absl_raw_log_internal_basename: *const i8 = c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".as_ptr().add(53);
            raw_log(log_severity::FATAL, absl_raw_log_internal_basename, 1776, c"Invalid iterator comparison. The element was likely erased.".as_ptr());
            rt::trap();
        }
    } else if !(ctrl_is_valid_for_comparison && !c"Invalid iterator comparison. The element might have been erased or the table might have rehashed. Consider running with --config=asan to diagnose rehashing issues.".as_ptr().is_null()) {
        hardening_abort();
    }
}

/// If the two iterators come from the same container, then their pointers will
/// interleave such that ctrl_a <= ctrl_b < slot_a <= slot_b or vice/versa.
#[inline]
pub unsafe fn are_iters_from_same_container(
    ctrl_a: *const *const ctrl_t,
    ctrl_b: *const *const ctrl_t,
    mut slot_a: *const rt::c_void,
    mut slot_b: *const rt::c_void,
) -> bool {
    // If either slot is null, then we can't tell.
    if slot_a.is_null() || slot_b.is_null() {
        return true;
    }
    // If either slot is iterator returned by insert, then we can't tell.
    if is_insert_iterator_control(*ctrl_a) || is_insert_iterator_control(*ctrl_b) {
        return true;
    }
    let a_is_soo: bool = is_soo_control(*ctrl_a);
    if a_is_soo != is_soo_control(*ctrl_b) {
        return false;
    }
    if a_is_soo {
        return slot_a == slot_b;
    }
    let mut low_ctrl = *ctrl_a as *const rt::c_void;
    let mut hi_ctrl = *ctrl_b as *const rt::c_void;
    if *ctrl_a > *ctrl_b {
        swap_ref::<*const rt::c_void>(&raw mut low_ctrl, &raw mut hi_ctrl);
        swap_ref::<*const rt::c_void>(&raw mut slot_a, &raw mut slot_b);
    }
    hi_ctrl < slot_a && slot_a <= slot_b
}

/// Asserts that two iterators come from the same container.
/// Note: we take slots by reference so that it's not UB if they're uninitialized
/// as long as we don't read them (when ctrl is null).
#[inline]
pub unsafe fn assert_same_container(
    ctrl_a: *const *const ctrl_t,
    ctrl_b: *const *const ctrl_t,
    slot_a: *const rt::c_void,
    slot_b: *const rt::c_void,
    generation_ptr_a: *const u8,
    generation_ptr_b: *const u8,
) {
    if !swisstable_debug_enabled() {
        return;
    }
    // `swisstable_debug_enabled()` is also true for release builds with hardening
    // enabled. To minimize their impact in those builds:
    // - use `ABSL_PREDICT_FALSE()` to provide a compiler hint for code layout
    // - use `ABSL_RAW_LOG()` with a format string to reduce code size and improve
    //   the chances that the hot paths will be inlined.

    // fail_if(is_invalid, message) crashes when is_invalid is true and provides
    // an error message based on `message`.
    let fail_if = AssertSameContainerClosure { _empty: 0 };
    let a_is_default = slot_a == default_iter_slot() as *const rt::c_void;
    let b_is_default = slot_b == default_iter_slot() as *const rt::c_void;
    if a_is_default && b_is_default {
        return;
    }
    AssertSameContainerClosure::call(
        &raw const fail_if,
        a_is_default != b_is_default,
        c"Comparing default-constructed hashtable iterator with a non-default-constructed hashtable iterator.".as_ptr(),
    );
    if swisstable_generations_enabled() {
        if generation_ptr_a == generation_ptr_b {
            return;
        }
        let a_is_empty: bool = is_empty_generation(generation_ptr_a);
        let b_is_empty: bool = is_empty_generation(generation_ptr_b);
        AssertSameContainerClosure::call(&raw const fail_if, a_is_empty != b_is_empty, c"Comparing an iterator from an empty hashtable with an iterator from a non-empty hashtable.".as_ptr());
        AssertSameContainerClosure::call(&raw const fail_if, a_is_empty && b_is_empty, c"Comparing iterators from different empty hashtables.".as_ptr());
        let a_is_end = slot_a.is_null();
        let b_is_end = slot_b.is_null();
        AssertSameContainerClosure::call(&raw const fail_if, a_is_end || b_is_end, c"Comparing iterator with an end() iterator from a different hashtable.".as_ptr());
        AssertSameContainerClosure::call(&raw const fail_if, true, c"Comparing non-end() iterators from different hashtables.".as_ptr());
    } else if !(are_iters_from_same_container(ctrl_a, ctrl_b, slot_a, slot_b) && !c"Invalid iterator comparison. The iterators may be from different containers or the container might have rehashed or moved. Consider running with --config=asan to diagnose issues.".as_ptr().is_null()) {
        hardening_abort();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertSameContainerClosure {
    pub _empty: u8,
}

impl AssertSameContainerClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, is_invalid: bool, message: *const i8) {
        if is_invalid {
            let absl_raw_log_internal_basename: *const i8 =
                c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".as_ptr().add(53);
            raw_log_3(
                log_severity::FATAL,
                absl_raw_log_internal_basename,
                1832,
                c"Invalid iterator comparison. %s".as_ptr(),
                message,
            );
            rt::trap();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindInfo {
    pub offset: usize,
    pub probe_length: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProbeCapacity {
    pub capacity: usize,
}

/// The state for a probe sequence.
///
/// Currently, the sequence is a triangular progression of the form
///
///   p(i) := Width * (i^2 + i)/2 + hash (mod mask + 1)
///
/// The use of `Width` ensures that each probe step does not overlap groups;
/// the sequence effectively outputs the addresses of *groups* (although not
/// necessarily aligned to any boundary). The `Group` machinery allows us
/// to check an entire group with minimal branching.
///
/// Wrapping around at `mask + 1` is important, but not for the obvious reason.
/// As described above, the first few entries of the control byte array
/// are mirrored at the end of the array, which `Group` will find and use
/// for selecting candidates. However, when those candidates' slots are
/// actually inspected, there are no corresponding slots for the cloned bytes,
/// so we need to make sure we've treated those offsets as "wrapping around".
///
/// It turns out that this probe sequence visits every group exactly once if the
/// number of groups is a power of two, since (i^2+i)/2 is a bijection in
/// Z/(2^m). See https://en.wikipedia.org/wiki/Quadratic_probing
#[repr(C)]
#[derive(Clone, Copy)]
pub struct probe_seq {
    pub capacity: usize,
    pub offset: usize,
    /// We keep track of the next index rather than the current index to get better
    /// generated code. See e.g. https://godbolt.org/z/6jvWd135G.
    pub next_index: usize,
}

impl probe_seq {
    /// Creates a new probe sequence using `hash` as the initial value of the
    /// sequence and `capacity` as the mask to apply to each value in the
    /// progression.
    #[inline]
    pub unsafe fn new(capacity: ProbeCapacity, hash: usize) -> Self {
        let mut this = Self { capacity: capacity.capacity, offset: 0, next_index: 16 };
        this.offset = hash & this.capacity;
        this
    }

    /// The offset within the table, i.e., the value `p(i)` above.
    #[inline]
    pub unsafe fn offset(this: *const Self) -> usize { (*this).offset }

    #[inline]
    pub unsafe fn offset_with_i(this: *const Self, i: usize) -> usize {
        (*this).offset.wrapping_add(i) & (*this).capacity
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) {
        (*this).offset = (*this).offset.wrapping_add((*this).next_index);
        (*this).offset &= (*this).capacity;
        (*this).next_index = (*this).next_index.wrapping_add(16);
    }

    /// 0-based probe index, a multiple of `Width`.
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize { (*this).next_index.wrapping_sub(16) }
}

/// Begins a probing operation on `common.control`, using `hash`.
#[inline]
pub unsafe fn probe_h1(capacity: ProbeCapacity, h1: usize) -> probe_seq { probe_seq::new(capacity, h1) }

#[inline]
pub unsafe fn probe(capacity: ProbeCapacity, hash: usize) -> probe_seq { probe_h1(capacity, hash) }

#[inline]
pub unsafe fn probe_common_fields(common: CommonFields, hash: usize) -> probe_seq {
    probe(ProbeCapacity { capacity: common.capacity() }, hash)
}

pub const PROBED_ELEMENT_INDEX_SENTINEL: usize = usize::MAX;

/// Implementation detail of transfer_unprobed_elements_to_next_capacity_fn.
/// Tries to find the new index for an element with `hash` for growth to the next
/// capacity.
/// Returns PROBED_ELEMENT_INDEX_SENTINEL if element was probed in the table before
/// growth.
///
/// If element is located in the first probing group in the table before growth,
/// returns one of two positions: `old_index` or `old_index + old_capacity + 1`.
#[inline]
pub unsafe fn try_find_new_index_without_probing(
    hash: usize,
    old_index: usize,
    old_capacity: usize,
    new_capacity: usize,
) -> usize {
    let h1 = hash;
    // The first probe group starts with h1 & capacity.
    // All following groups start at (h1 + Group::WIDTH * K) & capacity.
    // If old_index is in the first probe group, (old_index - h1) & old_capacity
    // is the index within the floating group (< Group::WIDTH).
    let index_diff = old_index.wrapping_sub(h1) & old_capacity;
    if index_diff < GroupSse2Impl::WIDTH {
        let new_index = h1.wrapping_add(index_diff) & new_capacity;
        return new_index;
    }
    PROBED_ELEMENT_INDEX_SENTINEL
}

/// Allocates `n` bytes for a backing array.
pub unsafe fn allocate_backing_array(alloc_: *mut rt::c_void, n: usize) -> *mut rt::c_void {
    allocate::<allocator<i8>, allocator<AlignedType<8>>, i8, AlignedType<8>>(alloc_ as *mut allocator<i8>, n)
}

pub unsafe fn deallocate_backing_array(alloc_: *mut rt::c_void, backing_array: *mut rt::c_void, n: usize) {
    deallocate::<i8, AlignedType<8>>(alloc_ as *mut allocator<i8>, backing_array, n);
}

pub static STANDARD_DEALLOC_BACKING_ARRAY_FN: rt::Const<Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>> =
    rt::Const::new(Some(deallocate_backing_array));

/// AllocPolicy bundles layout and allocation information for a
/// raw_hash_set<T, ...> instantiation. Numeric properties are inherited from
/// `HashtableTypeInfo` (defined in container_memory.h). In the common case
/// (standard allocator and standard backing array alignment), instances are
/// shared across all tables with the same
/// (slot_size, slot_align, key_size, value_size), and `is_custom_alloc` is
/// false. When `is_custom_alloc` is true, the object is an instance of
/// `CustomAllocPolicy`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocPolicy {
    pub base: HashtableTypeInfo,
}

impl AllocPolicy {
    /// TODO(b/382423690): Consider removing `value_size` from hashtablez
    /// sampling. It would shrink this struct by 4 bytes and reduce the number of
    /// shared instances (`kValueSize` would no longer be a template parameter).
    #[inline]
    pub unsafe fn get_normal_ref<const SLOT_SIZE: u32>() -> *const Self
    where
        AllocPolicyP<SLOT_SIZE, 8, SLOT_SIZE>: KP,
    {
        <AllocPolicyP<SLOT_SIZE, 8, SLOT_SIZE> as KP>::value().p()
    }
}

pub trait GetRef<SetType>: Sized {
    unsafe fn get_ref() -> *const AllocPolicy;
}

#[cfg(feature = "v8")]
impl GetRef<RawHashSetDeoptFramePtrPairZoneAllocator> for AllocPolicy {
    #[inline(always)]
    unsafe fn get_ref() -> *const Self { AllocPolicy::get_ref_deopt_frame_ptr_flat_hash_map_policy_raw_hash_set() }
}

#[cfg(feature = "v8")]
impl GetRef<RawHashSetU32ZoneAllocator> for AllocPolicy {
    #[inline(always)]
    unsafe fn get_ref() -> *const Self { AllocPolicy::get_ref_u32() }
}

#[cfg(feature = "v8")]
impl GetRef<RawHashSetDeoptFramePtrZoneAllocator> for AllocPolicy {
    #[inline(always)]
    unsafe fn get_ref() -> *const Self { AllocPolicy::get_ref_deopt_frame_ptr_flat_hash_set_policy_raw_hash_set() }
}

#[cfg(feature = "v8")]
impl GetRef<RawHashSetValueNodePtrZoneAllocator> for AllocPolicy {
    #[inline(always)]
    unsafe fn get_ref() -> *const Self { AllocPolicy::get_ref_value_node() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomAllocPolicy {
    pub base: AllocPolicy,
    pub alloc_offset: u32,
    /// Allocates n bytes for the backing store for common.
    pub alloc_: Option<unsafe fn(*mut rt::c_void, usize) -> *mut rt::c_void>,
    /// Deallocates the backing store from common.
    pub dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
}

impl CustomAllocPolicy {
    /// Returns the pointer to the CharAlloc stored in the set.
    #[inline]
    pub unsafe fn get_char_alloc(this: *const Self, common: *mut CommonFields) -> *mut rt::c_void {
        (common as *mut i8).offset((*this).alloc_offset as isize) as *mut rt::c_void
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocPolicyP<const SLOT_SIZE: u32, const KEY_SIZE: u32, const VALUE_SIZE: u32> {
    pub _empty: u8,
}

pub type AllocPolicyP16_16 = AllocPolicyP<16, 16, 16>;

pub type AllocPolicyP16_4 = AllocPolicyP<16, 4, 16>;

pub type AllocPolicyP16_8 = AllocPolicyP<16, 8, 16>;

pub type AllocPolicyP24_16 = AllocPolicyP<24, 16, 24>;

pub type AllocPolicyP24_24 = AllocPolicyP<24, 24, 24>;

pub type AllocPolicyP24_8 = AllocPolicyP<24, 8, 24>;

pub type AllocPolicyP32_24 = AllocPolicyP<32, 24, 32>;

pub type AllocPolicyP32_4 = AllocPolicyP<32, 4, 32>;

pub type AllocPolicyP32_8 = AllocPolicyP<32, 8, 32>;

pub type AllocPolicyP40_24 = AllocPolicyP<40, 24, 40>;

pub type AllocPolicyP40_4 = AllocPolicyP<40, 4, 40>;

pub type AllocPolicyP40_40 = AllocPolicyP<40, 40, 40>;

pub type AllocPolicyP40_8 = AllocPolicyP<40, 8, 40>;

pub type AllocPolicyP48_4 = AllocPolicyP<48, 4, 48>;

pub type AllocPolicyP48_8 = AllocPolicyP<48, 8, 48>;

pub type AllocPolicyP8_16 = AllocPolicyP<8, 16, 40>;

pub type AllocPolicyP8_48 = AllocPolicyP<8, 48, 48>;

pub type AllocPolicyP8_8 = AllocPolicyP<8, 8, 8>;

pub trait KP: Sized {
    unsafe fn value() -> &'static rt::Const<AllocPolicy>;
}

#[cfg(feature = "v8")]
impl KP for AllocPolicyP16_8 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AllocPolicy> { &P_16_8_STATIC }
}

#[cfg(feature = "v8")]
impl KP for AllocPolicyP32_8 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AllocPolicy> { &P_32_8_STATIC }
}

#[cfg(feature = "v8")]
impl KP for AllocPolicyP40_8 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AllocPolicy> { &P_40_8_STATIC }
}

#[cfg(feature = "v8")]
impl KP for AllocPolicyP8_8 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<AllocPolicy> { &P_8_STATIC }
}

/// PolicyFunctions bundles together some information for a particular
/// raw_hash_set<T, ...> instantiation. This information is passed to
/// type-erased functions that want to do small amounts of type-specific
/// work.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PolicyFunctions {
    /// Duplicated from `AllocPolicy` to avoid an extra pointer
    /// indirection in hot functions (such as `prepare_insert_large`).
    pub slot_size: u32,
    pub hasher_offset: u32,
    /// Returns the hash of the pointed-to slot.
    pub hash_slot: Option<unsafe fn(*const rt::c_void, *mut rt::c_void, usize) -> usize>,
    /// Transfers the contents of `count` slots from src_slot to dst_slot.
    /// We use ability to transfer several slots in single group table growth.
    pub transfer_n: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, usize)>,
    pub alloc_policy: *const AllocPolicy,
    /// Implementation detail of grow_to_next_capacity.
    /// Iterates over all full slots and transfers unprobed elements.
    /// Initializes the new control bytes except mirrored bytes and kSentinel.
    /// Caller must finish the initialization.
    /// All slots corresponding to the full control bytes are transferred.
    /// Probed elements are reported by `encode_probed_element` callback.
    /// encode_probed_element may overwrite old_ctrl buffer till source_offset.
    /// Different encoding is used depending on the capacity of the table.
    /// See ProbedItem*Bytes classes for details.
    pub transfer_unprobed_elements_to_next_capacity: Option<
        unsafe fn(
            *mut CommonFields,
            *const ctrl_t,
            *mut rt::c_void,
            *mut rt::c_void,
            usize,
            Option<unsafe fn(*mut rt::c_void, usize, usize)>,
        ),
    >,
}

impl PolicyFunctions {
    /// Returns the pointer to the hash function stored in the set.
    #[inline]
    pub unsafe fn hash_fn(this: *const Self, common: *const CommonFields) -> *const rt::c_void {
        (common as *const i8).offset((*this).hasher_offset as isize) as *const rt::c_void
    }
}

/// DtorPolicy bundles information for a particular
/// raw_hash_set<T, ...> instantiation that is needed to destroy the set.
/// This is a subset of the fields in PolicyFunctions to avoid bloat of linker
/// input size. Destructor is being instantiated way more often than other
/// functions, so we do not want to include non-destructor related fields.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DtorPolicy {
    pub slot_size: u32,
    /// `alignof(slot_type) - 1`. See `HashtableTypeInfo::slot_align_mask`.
    pub slot_align_mask: u16,
    pub destroy_slot: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)>,
}

impl DtorPolicy {
    #[inline]
    pub unsafe fn get_trivial_destruct_ref<const SLOT_SIZE: u32, const SLOT_ALIGN: u16>() -> *const Self
    where
        Self: R<SLOT_SIZE, SLOT_ALIGN>,
    {
        <Self as R<SLOT_SIZE, SLOT_ALIGN>>::r()
    }

    #[inline]
    pub unsafe fn get_ref<SetType: Copy>() -> *const Self
    where
        SetType: P,
    {
        Self::r_raw_hash_set::<SetType>()
    }

    #[inline]
    pub unsafe fn r_raw_hash_set<SetType: Copy>() -> *const Self
    where
        SetType: P,
    {
        <SetType as P>::value().p()
    }
}

pub trait R<const SLOT_SIZE: u32, const SLOT_ALIGN: u16>: Sized {
    unsafe fn r() -> *const DtorPolicy;
}

#[cfg(feature = "v8")]
impl R<16, 8> for DtorPolicy {
    #[inline(always)]
    unsafe fn r() -> *const Self { DtorPolicy::r_16() }
}

#[cfg(feature = "unittests")]
impl R<1, 1> for DtorPolicy {
    #[inline(always)]
    unsafe fn r() -> *const Self { DtorPolicy::r_1() }
}

#[cfg(feature = "v8")]
impl R<24, 8> for DtorPolicy {
    #[inline(always)]
    unsafe fn r() -> *const Self { DtorPolicy::r_24() }
}

#[cfg(feature = "unittests")]
impl R<2, 2> for DtorPolicy {
    #[inline(always)]
    unsafe fn r() -> *const Self { DtorPolicy::r_2() }
}

#[cfg(feature = "v8")]
impl R<32, 8> for DtorPolicy {
    #[inline(always)]
    unsafe fn r() -> *const Self { DtorPolicy::r_32() }
}

#[cfg(feature = "v8")]
impl R<40, 8> for DtorPolicy {
    #[inline(always)]
    unsafe fn r() -> *const Self { DtorPolicy::r_40() }
}

#[cfg(feature = "v8")]
impl R<48, 8> for DtorPolicy {
    #[inline(always)]
    unsafe fn r() -> *const Self { DtorPolicy::r_48() }
}

#[cfg(feature = "v8")]
impl R<4, 4> for DtorPolicy {
    #[inline(always)]
    unsafe fn r() -> *const Self { DtorPolicy::r_4() }
}

#[cfg(feature = "v8")]
impl R<8, 4> for DtorPolicy {
    #[inline(always)]
    unsafe fn r() -> *const Self { DtorPolicy::r_8_4() }
}

#[cfg(feature = "v8")]
impl R<8, 8> for DtorPolicy {
    #[inline(always)]
    unsafe fn r() -> *const Self { DtorPolicy::r_8_8() }
}

pub trait P: Sized {
    unsafe fn value() -> &'static rt::Const<DtorPolicy>;
}

#[cfg(feature = "v8")]
impl P for RawHashSetNone {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_NONE }
}

#[cfg(feature = "v8")]
impl P for RawHashSetPhiPtrPairZoneAllocatorValueNode {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_PHI_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_2 }
}

#[cfg(feature = "redline")]
impl P for RawHashSetStringView {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P }
}

#[cfg(feature = "v8")]
impl P for RawHashSetMutablePage {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_MUTABLE_PAGE }
}

#[cfg(feature = "v8")]
impl P for raw_hash_set<FlatHashMapPolicyHeapEntry> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_STRING_2 }
}

#[cfg(feature = "v8")]
impl P for RawHashSetOpIndexPairZoneAllocatorBlockIndex {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_2 }
}

#[cfg(feature = "v8")]
impl P for RawHashSetValueNodePtrPairZoneAllocatorValueNode {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_2 }
}

#[cfg(feature = "v8")]
impl P for RawHashSetHeapObject {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_HEAP_OBJECT }
}

#[cfg(feature = "v8")]
impl P for RawHashSetBasicBlockPtrPairZoneAllocatorPhi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_4 }
}

#[cfg(feature = "v8")]
impl P for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_NODE_BASE }
}

#[cfg(feature = "v8")]
impl P for RawHashSetOpIndexPairZoneAllocatorBool {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_4 }
}

#[cfg(feature = "v8")]
impl P for RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_2 }
}

#[cfg(feature = "v8")]
impl P for RawHashSetPooledPage {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_ISOLATE }
}

#[cfg(feature = "v8")]
impl P for raw_hash_set<FlatHashMapPolicyGapMoveTargets_2> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_I32_3 }
}

#[cfg(feature = "v8")]
impl P for RawHashSetMemoryAddress {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_MEMORY_ADDRESS }
}

#[cfg(feature = "v8")]
impl P for RawHashSetInlinedAllocationCandidateStatus {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_INLINED_ALLOCATION_2 }
}

#[cfg(feature = "v8")]
impl P for RawHashSetOpIndexPairZoneAllocatorOpIndex {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_3 }
}

#[cfg(feature = "v8")]
impl P for RawHashSetString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_STRING }
}

#[cfg(feature = "v8")]
impl P for RawHashSetPooledVirtualMemory {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_ISOLATE_2 }
}

#[cfg(feature = "v8")]
impl P for RawHashSetOpIndexPairZoneAllocatorStringEscapeAnalysisReducerDeduplicator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_7 }
}

#[cfg(feature = "v8")]
impl P for RawHashSetI32PairZoneAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_I32_4 }
}

#[cfg(feature = "unittests")]
impl P for RawHashSetU8 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_U8 }
}

#[cfg(feature = "v8")]
impl P for RawHashSetAllocateOpU32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_ALLOCATE_OP }
}

#[cfg(feature = "unittests")]
impl P for RawHashSetASTNode {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_I32_FLAT_HASH_MAP_POLICY_RAW_HASH_SET }
}

#[cfg(feature = "v8")]
impl P for RawHashSetOpIndexPairPairZoneAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_OP_INDEX_PAIR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET }
}

#[cfg(feature = "unittests")]
impl P for RawHashSetInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_INSTRUCTION }
}

#[cfg(feature = "v8")]
impl P for RawHashSetValueNodePtrPairZoneAllocatorIsize {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET }
}

#[cfg(feature = "v8")]
impl P for RawHashSetGapMoveTargets {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_I32_2 }
}

#[cfg(feature = "v8")]
impl P for RawHashSetOpIndexPairZoneAllocatorBaseData {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET }
}

#[cfg(feature = "v8")]
impl P for RawHashSetAstRawString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_AST_RAW_STRING }
}

#[cfg(feature = "v8")]
impl P for RawHashSetValueNodePtrPairZoneAllocatorBasicBlock {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_3 }
}

#[cfg(feature = "v8")]
impl P for RawHashSetU32PairZoneAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_U32 }
}

#[cfg(feature = "v8")]
impl P for RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock_2 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET }
}

#[cfg(feature = "unittests")]
impl P for RawHashSetI32Vector {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> {
        &R_P_I32_VECTOR_DICTIONARY_ENTRY_FLAT_HASH_SET_POLICY_RAW_HASH_SET
    }
}

#[cfg(feature = "unittests")]
impl P for RawHashSetI8 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_STRING_FLAT_HASH_SET_POLICY_RAW_HASH_SET }
}

#[cfg(feature = "v8")]
impl P for RawHashSetInlinedAllocationBasicBlock {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_INLINED_ALLOCATION }
}

#[cfg(feature = "v8")]
impl P for RawHashSetBasicBlockPtrPairZoneAllocatorMaybeSnapshot {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_3 }
}

#[cfg(feature = "v8")]
impl P for RawHashSetOpIndexPairZoneAllocatorMapMaskAndOr {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_5 }
}

#[cfg(feature = "v8")]
impl P for raw_hash_set<FlatHashMapPolicyGapMoveTargets> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_I32 }
}

#[cfg(feature = "v8")]
impl P for RawHashSetBlock {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_BLOCK }
}

#[cfg(feature = "v8")]
impl P for RawHashSetAllocateOpAllocateOp {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_ALLOCATE_OP_2 }
}

#[cfg(feature = "v8")]
impl P for RawHashSetPhiPtrPairZoneAllocatorPhi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_PHI_PTR_FLAT_HASH_MAP_POLICY_RAW_HASH_SET }
}

#[cfg(feature = "v8")]
impl P for RawHashSetObjectField {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_OBJECT_FIELD }
}

#[cfg(feature = "unittests")]
impl P for RawHashSetU16 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_U16 }
}

#[cfg(feature = "unittests")]
impl P for raw_hash_set<FlatHashSetPolicyString> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> {
        &R_P_STRING_DICTIONARY_ENTRY_FLAT_HASH_SET_POLICY_RAW_HASH_SET
    }
}

#[cfg(feature = "v8")]
impl P for RawHashSetBlockIndex {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_BLOCK_INDEX }
}

#[cfg(feature = "v8")]
impl P for RawHashSetOpIndexPairZoneAllocatorValueType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_6 }
}

#[cfg(feature = "v8")]
impl P for RawHashSetLoadTaggedField {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_LOAD_TAGGED_FIELD }
}

#[cfg(feature = "unittests")]
impl P for raw_hash_set<FlatHashMapPolicyMoveOnlyAny> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_STRING_FLAT_HASH_MAP_POLICY_RAW_HASH_SET }
}

#[cfg(feature = "torque_base")]
impl P for raw_hash_set_3<NodeHashMapPolicy, HashUsizeSymbol> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_USIZE }
}

#[cfg(feature = "v8")]
impl P for RawHashSetPhiPtrZoneAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_PHI_PTR_FLAT_HASH_SET_POLICY_RAW_HASH_SET }
}

#[cfg(feature = "v8")]
impl P for RawHashSetBasicBlockPtrZoneAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_BASIC_BLOCK_PTR_FLAT_HASH_SET_POLICY_RAW_HASH_SET }
}

#[cfg(feature = "v8")]
impl P for RawHashSetValueNodePtrZoneAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_VALUE_NODE_PTR_FLAT_HASH_SET_POLICY_RAW_HASH_SET }
}

#[cfg(feature = "torque_base")]
impl P for RawHashSetItem {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> { &R_P_ITEM }
}

#[cfg(feature = "unittests")]
impl P for RawHashSetU32ZoneAllocator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<DtorPolicy> {
        &crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::R_P_U32
    }
}

// The following functions are used for calculating the max valid size of the
// table. This is important for security to avoid overflowing size_t when
// calculating the allocation size of the backing array
// (https://nvd.nist.gov/vuln/detail/CVE-2025-0838). We also limit the max valid
// size based on the size of the key_type, and this is an optimization because
// we ABSL_ASSUME that the size is less than max_valid_size, which can enable
// other optimizations for tables with small keys.

#[inline]
pub unsafe fn max_size_at_max_valid_capacity(slot_size: usize) -> usize {
    // We shift right by 2 for a safe margin against overflow.
    let max_valid_capacity: usize = 0x3fffffffffffffff;
    rt::div(capacity_to_growth(max_valid_capacity), slot_size)
}

#[inline]
pub unsafe fn max_storable_size() -> usize { (1 << HashtableInlineData::SIZE_BIT_COUNT) - 1 }

/// There are no more than 2^sizeof(key_type) unique key_types (and hashtable
/// keys must be unique) so we can't have a hashtable with more than
/// 2^sizeof(key_type) elements.
#[inline]
pub unsafe fn max_valid_size_for_key_size(key_size: usize) -> usize {
    if key_size < 8 {
        return 1usize.wrapping_shl((8 * key_size) as u32);
    }
    usize::MAX
}

#[inline]
pub unsafe fn max_valid_size_for_slot_size(slot_size: usize) -> usize {
    // For small slot sizes we are limited by HashtableStackData::SIZE_BIT_COUNT.
    if slot_size < 1 << (64 - HashtableInlineData::SIZE_BIT_COUNT) {
        return max_storable_size();
    }
    max_size_at_max_valid_capacity(slot_size)
}

/// Returns the maximum valid size for a table, given the key size and slot size.
/// Template parameter is only used to enable testing.
#[inline]
pub unsafe fn max_valid_size(key_size: usize, slot_size: usize) -> usize {
    max_valid_size_for_key_size(key_size).min(max_valid_size_for_slot_size(slot_size))
}

/// Returns the index of the SOO slot when growing from SOO to non-SOO in a
/// single group. See also InitializeSmallControlBytesAfterSoo(). It's important
/// to use index 1 so that when resizing from capacity 1 to 3, we can still have
/// random iteration order between the first two inserted elements.
/// I.e. it allows inserting the second element at either index 0 or 2.
#[inline]
pub unsafe fn soo_slot_index() -> usize { 1 }

/// For trivially relocatable types we use memcpy directly. This allows us to
/// share the same function body for raw_hash_set instantiations that have the
/// same slot size as long as they are relocatable.
/// Separate function for relocating single slot cause significant binary bloat.
#[inline(never)]
pub unsafe fn transfer_n_relocatable(p1: *mut rt::c_void, dst: *mut rt::c_void, src: *mut rt::c_void, count: usize) {
    // TODO(b/382423690): Experiment with making specialization for power of 2 and
    // non power of 2. This would require passing the size of the slot.
    rt::memcpy(dst, src, 8usize.wrapping_mul(count));
}

/// A SwissTable.
///
/// Policy: a policy defines how to perform different operations on
/// the slots of the hashtable (see hash_policy_traits.h for the full interface
/// of policy).
///
/// Params...: a variadic list of parameters that allows us to omit default
///            types. This reduces the mangled name of the class and the size of
///            debug strings like __PRETTY_FUNCTION__. Default types do not give
///            any new information.
///
/// Hash: a (possibly polymorphic) functor that hashes keys of the hashtable. The
/// functor should accept a key and return size_t as hash. For best performance
/// it is important that the hash function provides high entropy across all bits
/// of the hash.
/// This is the first element in `Params...` if it exists, or Policy::DefaultHash
/// otherwise.
///
/// Eq: a (possibly polymorphic) functor that compares two keys for equality. It
/// should accept two (of possibly different type) keys and return a bool: true
/// if they are equal, false if they are not. If two keys compare equal, then
/// their hash values as defined by Hash MUST be equal.
/// This is the second element in `Params...` if it exists, or Policy::DefaultEq
/// otherwise.
///
/// Allocator: an Allocator
/// [https://en.cppreference.com/w/cpp/named_req/Allocator] with which
/// the storage of the hashtable will be allocated and the elements will be
/// constructed and destroyed.
/// This is the third element in `Params...` if it exists, or
/// Policy::DefaultAlloc otherwise.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set<Policy> {
    /// `common` must be the first member: type erased functions cast
    /// `CommonFields*` to `raw_hash_set*`.
    pub common: CommonFields,
    pub _of: std::marker::PhantomData<Policy>,
}

#[cfg(feature = "v8")]
pub type RawHashSetTraceDescriptor = raw_hash_set<FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>>;

#[cfg(feature = "v8")]
pub type RawHashSetWrapperInfo = raw_hash_set<FlatHashMapPolicy<*const HeapObjectHeader, WrapperInfo>>;

#[cfg(feature = "v8")]
pub type RawHashSetHeapEntryHeapObjectHeader = raw_hash_set<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>;

#[cfg(feature = "redline")]
pub type RawHashSetNode = raw_hash_set<FlatHashMapPolicy<*const Node, *mut Node>>;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawHashSetZoneAllocator<Policy, Params0, Params1, Params2> {
    /// `common` must be the first member: type erased functions cast
    /// `CommonFields*` to `raw_hash_set*`.
    pub common: CommonFields,
    pub alloc_: ZoneAllocator<i8>,
    pub _of: std::marker::PhantomData<(Policy, Params0, Params1, Params2)>,
}

#[cfg(feature = "v8")]
pub type RawHashSetAstRawString = RawHashSetZoneAllocator<
    FlatHashMapPolicy<*const AstRawString, i32>,
    HashEqHash<*const AstRawString>,
    HashEqEq<*const AstRawString>,
    ZoneAllocatorAstRawStringPtrPairI32,
>;

#[cfg(feature = "v8")]
pub type RawHashSetInstruction = RawHashSetZoneAllocator<
    FlatHashMapPolicy<*const Instruction, SourcePosition>,
    HashEqHash<*const Instruction>,
    HashEqEq<*const Instruction>,
    ZoneAllocatorInstruction,
>;

#[cfg(feature = "v8")]
pub type RawHashSetAllocateOpAllocateOp = RawHashSetZoneAllocator<
    FlatHashMapPolicy<*const AllocateOp, *const AllocateOp>,
    HashEqHash<*const AllocateOp>,
    HashEqEq<*const AllocateOp>,
    ZoneAllocatorAllocateOpAllocateOp,
>;

#[cfg(feature = "v8")]
pub type RawHashSetAllocateOpU32 = RawHashSetZoneAllocator<
    FlatHashMapPolicy<*const AllocateOp, u32>,
    HashEqHash<*const AllocateOp>,
    HashEqEq<*const AllocateOp>,
    ZoneAllocatorAllocateOpU32,
>;

#[cfg(feature = "v8")]
pub type RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock = RawHashSetZoneAllocator<
    FlatHashMapPolicy<*const BasicBlock, *const BasicBlock>,
    HashEqHash<*const BasicBlock>,
    HashEqEq<*const BasicBlock>,
    ZoneAllocatorBasicBlockBasicBlock,
>;

#[cfg(feature = "v8")]
pub type RawHashSetNodeInfo = raw_hash_set<FlatHashMapPolicy<*const NodeBase, MaglevGraphLabellerNodeInfo>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_3<Policy, Params0> {
    /// `common` must be the first member: type erased functions cast
    /// `CommonFields*` to `raw_hash_set*`.
    pub common: CommonFields,
    pub _of: std::marker::PhantomData<(Policy, Params0)>,
}

#[cfg(feature = "v8")]
pub type RawHashSetBasePage = raw_hash_set_3<FlatHashMapPolicy<*mut BasePage, isize>, hash<*mut BasePage>>;

pub type RawHashSetI32I32 = raw_hash_set<FlatHashMapPolicy<i32, i32>>;

#[cfg(feature = "unittests")]
pub type RawHashSetASTNode = raw_hash_set<FlatHashMapPolicy<i32, VectorASTNodePtrAllocator>>;

#[cfg(feature = "v8")]
pub type RawHashSetI32PairZoneAllocator = RawHashSetZoneAllocator<
    FlatHashMapPolicyOpIndexSnapshotTableKeyDoublyThreadedList,
    Hash<i32>,
    equal_to<i32>,
    ZoneAllocator<PairI32ConstOpIndex>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetHeapEntryI32 = raw_hash_set<FlatHashMapPolicy<i32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type RawHashSetGapMoveTargets = raw_hash_set<FlatHashMapPolicy<i32, GapMoveTargetsRegister>>;

#[cfg(feature = "unittests")]
pub type RawHashSetI32DFAState = raw_hash_set<FlatHashMapPolicy<*mut DFAState, i32>>;

#[cfg(feature = "unittests")]
pub type RawHashSetI32Regexp = raw_hash_set<FlatHashMapPolicy<*mut Regexp, i32>>;

#[cfg(feature = "redline")]
pub type RawHashSetStringView = raw_hash_set<FlatHashMapPolicy<*mut Scope, FlatHashSetStringView>>;

#[cfg(feature = "v8")]
pub type RawHashSetOpIndexPairPairZoneAllocator = RawHashSetZoneAllocator<
    FlatHashMapPolicyStoreObservability,
    HashOpIndex,
    EqualToOpIndex,
    ZoneAllocator<PairOpIndexPairConst>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetU32PairZoneAllocator =
    RawHashSetZoneAllocator<FlatHashMapPolicy<u32, u32>, Hash<u32>, equal_to<u32>, ZoneAllocatorU32PairU32>;

#[cfg(feature = "v8")]
pub type RawHashSetHeapEntryU32 = raw_hash_set<FlatHashMapPolicy<u32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type RawHashSetRegallocLoopInfo = raw_hash_set<FlatHashMapPolicy<u32, RegallocLoopInfo>>;

pub type RawHashSetI32Usize = raw_hash_set<FlatHashMapPolicy<usize, i32>>;

#[cfg(feature = "unittests")]
pub type RawHashSetSnapshotSourceScopeData =
    raw_hash_set<FlatHashMapPolicy<SnapshotScopeId, *mut SnapshotSourceScopeData>>;

#[cfg(feature = "v8")]
pub type RawHashSetPooledVirtualMemory = raw_hash_set<FlatHashMapPolicy<*mut Isolate, VectorPooledVirtualMemory>>;

#[cfg(feature = "v8")]
pub type RawHashSetPooledPage = raw_hash_set<FlatHashMapPolicy<*mut Isolate, VectorPooledPage>>;

#[cfg(feature = "v8")]
pub type RawHashSetMutablePage =
    raw_hash_set_3<FlatHashMapPolicy<*mut MutablePage, UniquePtrTypedSlots>, HashMutablePage>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_2<Policy, Params0, Params1> {
    /// `common` must be the first member: type erased functions cast
    /// `CommonFields*` to `raw_hash_set*`.
    pub common: CommonFields,
    pub _of: std::marker::PhantomData<(Policy, Params0, Params1)>,
}

#[cfg(feature = "v8")]
pub type RawHashSetHeapObject = raw_hash_set_2<FlatHashMapPolicyHeapObject, ObjectHasher, KeyEqualSafe>;

pub type RawHashSetU32 = raw_hash_set<FlatHashMapPolicy<WasmCodePointer, u32>>;

#[cfg(feature = "v8")]
pub type RawHashSetBlock = RawHashSetZoneAllocator<
    FlatHashMapPolicy<*mut Block, BlockPhis>,
    HashEqHash<*mut Block>,
    HashEqEq<*mut Block>,
    ZoneAllocatorBlockPtrPairBlockPhis,
>;

#[cfg(feature = "v8")]
pub type RawHashSetBlockIndex = RawHashSetZoneAllocator<
    FlatHashMapPolicyVariable,
    Hash<BlockIndex>,
    equal_to<BlockIndex>,
    ZoneAllocator<PairBlockIndex>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetMemoryAddress = RawHashSetZoneAllocator<
    FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>,
    Hash<MemoryAddress>,
    equal_to<MemoryAddress>,
    ZoneAllocatorMemoryAddress,
>;

#[cfg(feature = "v8")]
pub type RawHashSetOpIndexPairZoneAllocatorOpIndex = RawHashSetZoneAllocator<
    FlatHashMapPolicyOpIndexZoneVector,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstOpIndex>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetOpIndexPairZoneAllocatorBaseData = RawHashSetZoneAllocator<
    FlatHashMapPolicy<OpIndex, BaseData>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexPairBaseData,
>;

#[cfg(feature = "v8")]
pub type RawHashSetOpIndexPairZoneAllocatorBlockIndex = RawHashSetZoneAllocator<
    FlatHashMapPolicy<OpIndex, BlockIndex>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexPairBlockIndex,
>;

#[cfg(feature = "v8")]
pub type RawHashSetOpIndexPairZoneAllocatorBool = RawHashSetZoneAllocator<
    FlatHashMapPolicyBool,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstBool>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetOpIndexPairZoneAllocatorMapMaskAndOr = RawHashSetZoneAllocator<
    FlatHashMapPolicyMapMaskAndOr,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstMapMaskAndOr>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetOpIndexPairZoneAllocatorValueType = RawHashSetZoneAllocator<
    FlatHashMapPolicyValueType,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstValueType>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetOpIndexPairZoneAllocatorStringEscapeAnalysisReducerDeduplicator = RawHashSetZoneAllocator<
    FlatHashMapPolicy<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexPairStringEscapeAnalysisReducerDeduplicator,
>;

#[cfg(feature = "v8")]
pub type RawHashSetString = RawHashSetZoneAllocator<
    FlatHashMapPolicyElidedStringPart,
    Hash<V<String>>,
    equal_to<V<String>>,
    ZoneAllocator<PairStringVConst>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetBasicBlockPtrPairZoneAllocatorPhi = RawHashSetZoneAllocator<
    FlatHashMapPolicy<*mut BasicBlock, *mut ZoneVectorPhi>,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocatorBasicBlockPhi,
>;

#[cfg(feature = "v8")]
pub type RawHashSetBasicBlockPtrPairZoneAllocatorMaybeSnapshot = RawHashSetZoneAllocator<
    FlatHashMapPolicyMaybeSnapshot,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocator<PairBasicBlockPtr>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock_2 = RawHashSetZoneAllocator<
    FlatHashMapPolicy<*mut BasicBlock, *mut BasicBlock>,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocatorBasicBlockBasicBlock_2,
>;

#[cfg(feature = "v8")]
pub type RawHashSetDeoptFramePtrPairZoneAllocator = RawHashSetZoneAllocator<
    FlatHashMapPolicyRegister,
    HashEqHash<*mut DeoptFrame>,
    HashEqEq<*mut DeoptFrame>,
    ZoneAllocator<PairDeoptFramePtr>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetInlinedAllocationBasicBlock = RawHashSetZoneAllocator<
    FlatHashMapPolicy<*mut InlinedAllocation, *mut BasicBlock>,
    HashEqHash<*mut InlinedAllocation>,
    HashEqEq<*mut InlinedAllocation>,
    ZoneAllocatorInlinedAllocationPtrPairBasicBlock,
>;

#[cfg(feature = "v8")]
pub type RawHashSetInlinedAllocationCandidateStatus = RawHashSetZoneAllocator<
    FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus>,
    HashEqHash<*mut InlinedAllocation>,
    HashEqEq<*mut InlinedAllocation>,
    ZoneAllocatorInlinedAllocationPtrPairCandidateStatus,
>;

#[cfg(feature = "v8")]
pub type RawHashSetLoadTaggedField = RawHashSetZoneAllocator<
    FlatHashMapPolicy<*mut LoadTaggedField, *mut ValueNode>,
    HashEqHash<*mut LoadTaggedField>,
    HashEqEq<*mut LoadTaggedField>,
    ZoneAllocatorLoadTaggedField,
>;

#[cfg(feature = "v8")]
pub type RawHashSetNodeBase = RawHashSetZoneAllocator<
    FlatHashMapPolicySnapshotTableSnapshotNodeBase,
    HashEqHash<*mut NodeBase>,
    HashEqEq<*mut NodeBase>,
    ZoneAllocator<PairNodeBasePtr>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetObjectField = RawHashSetZoneAllocator<
    FlatHashMapPolicy<ObjectField, SnapshotTableKeyObjectField>,
    Hash<ObjectField>,
    equal_to<ObjectField>,
    ZoneAllocatorObjectField,
>;

#[cfg(feature = "v8")]
pub type RawHashSetPhiPtrPairZoneAllocatorValueNode = RawHashSetZoneAllocator<
    FlatHashMapPolicyValueNode,
    HashEqHash<*mut Phi>,
    HashEqEq<*mut Phi>,
    ZoneAllocator<PairPhiPtr>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetPhiPtrPairZoneAllocatorPhi = RawHashSetZoneAllocator<
    FlatHashMapPolicy<*mut Phi, *mut Phi>,
    HashEqHash<*mut Phi>,
    HashEqEq<*mut Phi>,
    ZoneAllocatorPhi,
>;

#[cfg(feature = "v8")]
pub type RawHashSetValueNodePtrPairZoneAllocatorIsize = RawHashSetZoneAllocator<
    FlatHashMapPolicy<*mut ValueNode, isize>,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocatorValueNodePtrPairIsize,
>;

#[cfg(feature = "v8")]
pub type RawHashSetValueNodePtrPairZoneAllocatorBasicBlock = RawHashSetZoneAllocator<
    FlatHashMapPolicy<*mut ValueNode, *mut BasicBlock>,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocatorValueNodePtrPairBasicBlock,
>;

#[cfg(feature = "v8")]
pub type RawHashSetValueNodePtrPairZoneAllocatorValueNode = RawHashSetZoneAllocator<
    FlatHashMapPolicy<*mut ValueNode, *mut ValueNode>,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocatorValueNodePtrPairValueNode,
>;

#[cfg(feature = "unittests")]
pub type RawHashSetI32Vector = raw_hash_set<FlatHashSetPolicy<DictionaryEntry<VectorI32Allocator>>>;

#[cfg(feature = "unittests")]
pub type RawHashSetU8 = raw_hash_set<FlatHashSetPolicy<DictionaryEntry<VectorWasmType>>>;

#[cfg(feature = "unittests")]
pub type RawHashSetU16 = raw_hash_set<FlatHashSetPolicy<DictionaryEntry<VectorU16Allocator>>>;

#[cfg(feature = "unittests")]
pub type RawHashSetDFAState = raw_hash_set_2<FlatHashSetPolicy<*mut DFAState>, StateHash, StateEqual>;

#[cfg(feature = "unittests")]
pub type RawHashSetPrefilter = raw_hash_set_2<FlatHashSetPolicy<*mut Prefilter>, PrefilterHash, PrefilterEqual>;

pub type RawHashSetI8 = raw_hash_set<FlatHashSetPolicy<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type RawHashSetU32ZoneAllocator =
    RawHashSetZoneAllocator<FlatHashSetPolicy<u32>, Hash<u32>, equal_to<u32>, ZoneAllocator<u32>>;

#[cfg(feature = "v8")]
pub type RawHashSetString_2 = raw_hash_set_2<FlatHashSetPolicy<Tagged<String>>, ObjectHasher, KeyEqualSafe>;

#[cfg(feature = "v8")]
pub type RawHashSetJSObject =
    raw_hash_set_2<FlatHashSetPolicy<TaggedUnion<UnionCppHeapExternalObject>>, ObjectHasher, KeyEqualSafe>;

#[cfg(feature = "v8")]
pub type RawHashSetNone =
    RawHashSetZoneAllocator<FlatHashSetPolicy<V<None_>>, Hash<V<None_>>, equal_to<V<None_>>, ZoneAllocator<V<None_>>>;

#[cfg(feature = "v8")]
pub type RawHashSetBasicBlockPtrZoneAllocator = RawHashSetZoneAllocator<
    FlatHashSetPolicy<*mut BasicBlock>,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocator<*mut BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetDeoptFramePtrZoneAllocator = RawHashSetZoneAllocator<
    FlatHashSetPolicy<*mut DeoptFrame>,
    HashEqHash<*mut DeoptFrame>,
    HashEqEq<*mut DeoptFrame>,
    ZoneAllocator<*mut DeoptFrame>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetPhiPtrZoneAllocator = RawHashSetZoneAllocator<
    FlatHashSetPolicy<*mut Phi>,
    HashEqHash<*mut Phi>,
    HashEqEq<*mut Phi>,
    ZoneAllocator<*mut Phi>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetValueNodePtrZoneAllocator = RawHashSetZoneAllocator<
    FlatHashSetPolicy<*mut ValueNode>,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocator<*mut ValueNode>,
>;

#[cfg(feature = "torque_base")]
pub type RawHashSetItem = raw_hash_set_3<NodeHashSetPolicy, hash<Item>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_iterator<Policy, T> {
    pub ctrl: *mut ctrl_t,
    pub slot: *mut T,
    pub _of: std::marker::PhantomData<Policy>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, Params2, T> {
    pub ctrl: *mut ctrl_t,
    pub slot: *mut T,
    pub _of: std::marker::PhantomData<(Policy, Params0, Params1, Params2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawHashSetIteratorHash<Policy, Params0, T> {
    pub ctrl: *mut ctrl_t,
    pub slot: *mut T,
    pub _of: std::marker::PhantomData<(Policy, Params0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_iterator_2<Policy, Params0, Params1, T> {
    pub ctrl: *mut ctrl_t,
    pub slot: *mut T,
    pub _of: std::marker::PhantomData<(Policy, Params0, Params1)>,
}

impl<T: Copy, U: Copy> raw_hash_set_iterator<FlatHashMapPolicy<T, U>, map_slot_type<T, U>> {
    /// PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn deref_2(this: *const Self) -> *mut pair<T, U> {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }

    /// PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *mut pair<T, U> {
        Self::assert_is_full(this, c"operator->".as_ptr());
        Self::deref_2(this)
    }

    /// Dereferences the iterator without ABSL Hardening iterator invalidation
    /// checks.
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *mut pair<T, U> {
        common_policy_traits::<FlatHashMapPolicy<T, U>>::element::<
            map_slot_type<T, U>,
            pair<T, U>,
            FlatHashMapPolicy<T, U>,
        >(self.slot)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Params0: Copy, Params1: Copy>
    RawHashSetIteratorZoneAllocator<
        FlatHashMapPolicy<T, U>,
        Params0,
        Params1,
        ZoneAllocator<pair<T, U>>,
        map_slot_type<T, U>,
    >
{
    #[inline]
    pub unsafe fn deref(this: *const Self) -> *mut pair<T, U> {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }

    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *mut pair<T, U> {
        Self::assert_is_full(this, c"operator->".as_ptr());
        Self::deref(this)
    }

    #[inline]
    pub unsafe fn unchecked_deref(self) -> *mut pair<T, U> {
        common_policy_traits::<FlatHashMapPolicy<T, U>>::element::<
            map_slot_type<T, U>,
            pair<T, U>,
            FlatHashMapPolicy<T, U>,
        >(self.slot)
    }
}

impl<T: Copy, U: Copy, Params0: Copy>
    RawHashSetIteratorHash<FlatHashMapPolicy<*mut T, U>, Params0, map_slot_type<*mut T, U>>
{
    #[inline]
    pub unsafe fn deref(this: *const Self) -> *mut pair<*mut T, U> {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref::<*mut T, U, FlatHashMapPolicy<*mut T, U>>()
    }

    /// PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl = (*this).ctrl.add(1);
        (*this).slot = (*this).slot.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl == ctrl_t_::SENTINEL {
            (*this).slot = std::ptr::null_mut::<map_slot_type<*mut T, U>>();
        }
        this
    }

    /// Fixes up `ctrl` to point to a full or sentinel by advancing `ctrl` and
    /// `slot` until they reach one.
    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while is_empty_or_deleted(*(*this).ctrl) {
            (*this).ctrl = (*this).ctrl.add(1);
            (*this).slot = (*this).slot.add(1);
        }
    }
}

impl<T: Copy> raw_hash_set_iterator<FlatHashSetPolicy<T>, T> {
    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const T {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref_2()
    }

    #[inline]
    pub unsafe fn unchecked_deref_2(self) -> *const T {
        common_policy_traits::<FlatHashSetPolicy<T>>::element::<T, T, FlatHashSetPolicy<T>>(self.slot)
    }
}

impl<T: Copy, Params0: Copy, Params1: Copy> raw_hash_set_iterator_2<FlatHashSetPolicy<T>, Params0, Params1, T> {
    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const T {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl = (*this).ctrl.add(1);
        (*this).slot = (*this).slot.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl == ctrl_t_::SENTINEL {
            (*this).slot = std::ptr::null_mut::<T>();
        }
        this
    }

    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while is_empty_or_deleted(*(*this).ctrl) {
            (*this).ctrl = (*this).ctrl.add(1);
            (*this).slot = (*this).slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn unchecked_deref(self) -> *const T {
        common_policy_traits::<FlatHashSetPolicy<T>>::element::<T, T, FlatHashSetPolicy<T>>(self.slot)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    RawHashSetIteratorZoneAllocator<
        FlatHashSetPolicy<*mut T>,
        HashEqHash<*mut T>,
        HashEqEq<*mut T>,
        ZoneAllocator<*mut T>,
        *mut T,
    >
{
    #[inline]
    pub unsafe fn deref_2(this: *const Self) -> *const *mut T {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref_2()
    }

    #[inline]
    pub unsafe fn unchecked_deref_2(self) -> *const *mut T {
        common_policy_traits::<FlatHashSetPolicy<*mut T>>::element::<*mut T, *mut T, FlatHashSetPolicy<*mut T>>(
            self.slot,
        )
    }
}

impl<Policy: Copy, Params0: Copy, T: Copy> RawHashSetIteratorHash<Policy, Params0, T> {
    #[inline]
    pub unsafe fn arrow<U: Copy>(this: *const Self) -> U
    where
        Self: Deref<U>,
    {
        Self::assert_is_full(this, c"operator->".as_ptr());
        <Self as Deref<U>>::deref(this)
    }

    #[inline]
    pub unsafe fn with_ctrl(ctrl: *mut ctrl_t, slot: *mut T, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        let this = Self { ctrl, slot, _of: std::marker::PhantomData };
        // This assumption helps the compiler know that any non-end iterator is
        // not equal to any end iterator.
        this
    }

    /// For end() iterators.
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl: std::ptr::null_mut::<ctrl_t>(), slot: std::ptr::null_mut::<T>(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        assert_is_full(
            &raw const (*this).ctrl as *const *const ctrl_t,
            (*this).slot as *const rt::c_void,
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
            operation,
        );
    }

    /// An equality check which skips ABSL Hardening iterator invalidation
    /// checks.
    /// Should be used when the lifetimes of the iterators are well-enough
    /// understood to prove that they cannot be invalid.
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot == b.slot() }

    #[inline]
    pub unsafe fn unchecked_deref<U: Copy, V: Copy, W: Copy>(self) -> *mut pair<U, V>
    where
        W: Element<T, pair<U, V>>,
    {
        common_policy_traits::<Policy>::element::<T, pair<U, V>, W>(self.slot)
    }

    #[inline]
    pub unsafe fn slot(self) -> *mut T { self.slot }
}

impl<Policy: Copy, T: Copy> raw_hash_set_iterator<Policy, T> {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl = (*this).ctrl.add(1);
        (*this).slot = (*this).slot.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl == ctrl_t_::SENTINEL {
            (*this).slot = std::ptr::null_mut::<T>();
        }
        this
    }

    #[inline]
    pub unsafe fn with_ctrl(ctrl: *mut ctrl_t, slot: *mut T, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        let this = Self { ctrl, slot, _of: std::marker::PhantomData };
        // This assumption helps the compiler know that any non-end iterator is
        // not equal to any end iterator.
        this
    }

    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl: std::ptr::null_mut::<ctrl_t>(), slot: std::ptr::null_mut::<T>(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        assert_is_full(
            &raw const (*this).ctrl as *const *const ctrl_t,
            (*this).slot as *const rt::c_void,
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
            operation,
        );
    }

    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while is_empty_or_deleted(*(*this).ctrl) {
            (*this).ctrl = (*this).ctrl.add(1);
            (*this).slot = (*this).slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot == b.slot() }

    #[inline]
    pub unsafe fn slot(self) -> *mut T { self.slot }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy, U: Copy>
    RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
{
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl = (*this).ctrl.add(1);
        (*this).slot = (*this).slot.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl == ctrl_t_::SENTINEL {
            (*this).slot = std::ptr::null_mut::<U>();
        }
        this
    }

    #[inline]
    pub unsafe fn with_ctrl(ctrl: *mut ctrl_t, slot: *mut U, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        let this = Self { ctrl, slot, _of: std::marker::PhantomData };
        // This assumption helps the compiler know that any non-end iterator is
        // not equal to any end iterator.
        this
    }

    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl: std::ptr::null_mut::<ctrl_t>(), slot: std::ptr::null_mut::<U>(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        assert_is_full(
            &raw const (*this).ctrl as *const *const ctrl_t,
            (*this).slot as *const rt::c_void,
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
            operation,
        );
    }

    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while is_empty_or_deleted(*(*this).ctrl) {
            (*this).ctrl = (*this).ctrl.add(1);
            (*this).slot = (*this).slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot == b.slot() }

    #[inline]
    pub unsafe fn slot(self) -> *mut U { self.slot }
}

#[inline]
pub unsafe fn eq_2<Policy: Copy, Params0: Copy, T: Copy>(
    a: *const RawHashSetIteratorHash<Policy, Params0, T>,
    b: *const RawHashSetIteratorHash<Policy, Params0, T>,
) -> bool {
    assert_is_valid_for_comparison(
        &raw const (*a).ctrl as *const *const ctrl_t,
        (*a).slot as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    assert_is_valid_for_comparison(
        &raw const (*b).ctrl as *const *const ctrl_t,
        (*b).slot as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    assert_same_container(
        &raw const (*a).ctrl as *const *const ctrl_t,
        &raw const (*b).ctrl as *const *const ctrl_t,
        (*a).slot as *const rt::c_void,
        (*b).slot as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn eq<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy, U: Copy>(
    a: *const RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>,
    b: *const RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>,
) -> bool {
    assert_is_valid_for_comparison(
        &raw const (*a).ctrl as *const *const ctrl_t,
        (*a).slot as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    assert_is_valid_for_comparison(
        &raw const (*b).ctrl as *const *const ctrl_t,
        (*b).slot as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    assert_same_container(
        &raw const (*a).ctrl as *const *const ctrl_t,
        &raw const (*b).ctrl as *const *const ctrl_t,
        (*a).slot as *const rt::c_void,
        (*b).slot as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn eq_4<Policy: Copy, T: Copy>(
    a: *const raw_hash_set_iterator<Policy, T>,
    b: *const raw_hash_set_iterator<Policy, T>,
) -> bool {
    assert_is_valid_for_comparison(
        &raw const (*a).ctrl as *const *const ctrl_t,
        (*a).slot as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    assert_is_valid_for_comparison(
        &raw const (*b).ctrl as *const *const ctrl_t,
        (*b).slot as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    assert_same_container(
        &raw const (*a).ctrl as *const *const ctrl_t,
        &raw const (*b).ctrl as *const *const ctrl_t,
        (*a).slot as *const rt::c_void,
        (*b).slot as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn eq_3<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy>(
    a: *const raw_hash_set_iterator_2<Policy, Params0, Params1, T>,
    b: *const raw_hash_set_iterator_2<Policy, Params0, Params1, T>,
) -> bool {
    assert_is_valid_for_comparison(
        &raw const (*a).ctrl as *const *const ctrl_t,
        (*a).slot as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    assert_is_valid_for_comparison(
        &raw const (*b).ctrl as *const *const ctrl_t,
        (*b).slot as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    assert_same_container(
        &raw const (*a).ctrl as *const *const ctrl_t,
        &raw const (*b).ctrl as *const *const ctrl_t,
        (*a).slot as *const rt::c_void,
        (*b).slot as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn ne_2<Policy: Copy, Params0: Copy, T: Copy>(
    a: *const RawHashSetIteratorHash<Policy, Params0, T>,
    b: *const RawHashSetIteratorHash<Policy, Params0, T>,
) -> bool {
    !eq_2::<Policy, Params0, T>(a, b)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn ne_4<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy, U: Copy>(
    a: *const RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>,
    b: *const RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>,
) -> bool {
    !eq::<Policy, Params0, Params1, T, U>(a, b)
}

#[inline]
pub unsafe fn ne<Policy: Copy, T: Copy>(
    a: *const raw_hash_set_iterator<Policy, T>,
    b: *const raw_hash_set_iterator<Policy, T>,
) -> bool {
    !eq_4::<Policy, T>(a, b)
}

#[inline]
pub unsafe fn ne_3<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy>(
    a: *const raw_hash_set_iterator_2<Policy, Params0, Params1, T>,
    b: *const raw_hash_set_iterator_2<Policy, Params0, Params1, T>,
) -> bool {
    !eq_3::<Policy, Params0, Params1, T>(a, b)
}

impl<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy> raw_hash_set_iterator_2<Policy, Params0, Params1, T> {
    #[inline]
    pub unsafe fn with_ctrl(ctrl: *mut ctrl_t, slot: *mut T, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        let this = Self { ctrl, slot, _of: std::marker::PhantomData };
        // This assumption helps the compiler know that any non-end iterator is
        // not equal to any end iterator.
        this
    }

    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl: std::ptr::null_mut::<ctrl_t>(), slot: std::ptr::null_mut::<T>(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        assert_is_full(
            &raw const (*this).ctrl as *const *const ctrl_t,
            (*this).slot as *const rt::c_void,
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
            operation,
        );
    }

    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot == b.slot() }

    #[inline]
    pub unsafe fn slot(self) -> *mut T { self.slot }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_const_iterator<Policy, T> {
    pub inner: raw_hash_set_iterator<Policy, T>,
    pub _of: std::marker::PhantomData<Policy>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawHashSetConstIteratorZoneAllocator<Policy, Params0, Params1, Params2, T> {
    pub inner: RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, Params2, T>,
    pub _of: std::marker::PhantomData<(Policy, Params0, Params1, Params2)>,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_const_iterator_2<Policy, Params0, Params1, T = Tagged<String, TaggedHeapObject>> {
    pub inner: raw_hash_set_iterator_2<Policy, Params0, Params1, T>,
    pub _of: std::marker::PhantomData<(Policy, Params0, Params1)>,
}

impl<Policy: Copy, T: Copy> raw_hash_set_const_iterator<Policy, T> {
    /// Implicit construction from iterator.
    /// NOLINT
    #[inline]
    pub unsafe fn new(i: raw_hash_set_iterator<Policy, T>) -> Self { Self { inner: i, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        raw_hash_set_iterator::<Policy, T>::inc(&raw mut (*this).inner);
        this
    }

    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.inner.unchecked_equals(b.inner) }

    #[inline]
    pub unsafe fn slot(self) -> *mut T { self.inner.slot() }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy, U: Copy>
    RawHashSetConstIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
{
    #[inline]
    pub unsafe fn new(i: RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>) -> Self {
        Self { inner: i, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.inner.unchecked_equals(b.inner) }

    #[inline]
    pub unsafe fn slot(self) -> *mut U { self.inner.slot() }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy> raw_hash_set_const_iterator_2<Policy, Params0, Params1, T> {
    #[inline]
    pub unsafe fn new(i: raw_hash_set_iterator_2<Policy, Params0, Params1, T>) -> Self {
        Self { inner: i, _of: std::marker::PhantomData }
    }
}

impl<T: Copy, U: Copy> raw_hash_set_const_iterator<FlatHashMapPolicy<T, U>, map_slot_type<T, U>> {
    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const pair<T, U> {
        raw_hash_set_iterator::<FlatHashMapPolicy<T, U>, map_slot_type<T, U>>::deref_2(&raw const (*this).inner)
    }

    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *const pair<T, U> {
        raw_hash_set_iterator::<FlatHashMapPolicy<T, U>, map_slot_type<T, U>>::arrow(&raw const (*this).inner)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    RawHashSetConstIteratorZoneAllocator<
        FlatHashMapPolicy<*mut T, U>,
        HashEqHash<*mut T>,
        HashEqEq<*mut T>,
        ZoneAllocator<pair<*mut T, U>>,
        map_slot_type<*mut T, U>,
    >
{
    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const pair<*mut T, U> {
        RawHashSetIteratorZoneAllocator::<
            FlatHashMapPolicy<*mut T, U>,
            HashEqHash<*mut T>,
            HashEqEq<*mut T>,
            ZoneAllocator<pair<*mut T, U>>,
            map_slot_type<*mut T, U>,
        >::deref(&raw const (*this).inner)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    RawHashSetConstIteratorZoneAllocator<
        FlatHashSetPolicy<*mut T>,
        HashEqHash<*mut T>,
        HashEqEq<*mut T>,
        ZoneAllocator<*mut T>,
        *mut T,
    >
{
    #[inline]
    pub unsafe fn deref_2(this: *const Self) -> *const *mut T {
        RawHashSetIteratorZoneAllocator::<
            FlatHashSetPolicy<*mut T>,
            HashEqHash<*mut T>,
            HashEqEq<*mut T>,
            ZoneAllocator<*mut T>,
            *mut T,
        >::deref_2(&raw const (*this).inner)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Params0: Copy, Params1: Copy>
    RawHashSetConstIteratorZoneAllocator<
        FlatHashMapPolicy<T, U>,
        Params0,
        Params1,
        ZoneAllocator<pair<T, U>>,
        map_slot_type<T, U>,
    >
{
    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *const pair<T, U> {
        RawHashSetIteratorZoneAllocator::<
            FlatHashMapPolicy<T, U>,
            Params0,
            Params1,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >::arrow(&raw const (*this).inner)
    }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, T: Copy, U: Copy, V: Copy>
    RawHashSetConstIteratorZoneAllocator<Policy, HashEqHash<*mut T>, HashEqEq<*mut T>, ZoneAllocator<U>, V>
{
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        RawHashSetIteratorZoneAllocator::<Policy, HashEqHash<*mut T>, HashEqEq<*mut T>, ZoneAllocator<U>, V>::inc(
            &raw mut (*this).inner,
        );
        this
    }
}

#[inline]
pub unsafe fn eq_const_iterator_2<Policy: Copy, T: Copy>(
    a: *const raw_hash_set_const_iterator<Policy, T>,
    b: *const raw_hash_set_const_iterator<Policy, T>,
) -> bool {
    eq_4::<Policy, T>(&raw const (*a).inner, &raw const (*b).inner)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn eq_const_iterator<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy, U: Copy>(
    a: *const RawHashSetConstIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>,
    b: *const RawHashSetConstIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>,
) -> bool {
    eq::<Policy, Params0, Params1, T, U>(&raw const (*a).inner, &raw const (*b).inner)
}

#[inline]
pub unsafe fn ne_const_iterator_2<Policy: Copy, T: Copy>(
    a: *const raw_hash_set_const_iterator<Policy, T>,
    b: *const raw_hash_set_const_iterator<Policy, T>,
) -> bool {
    !eq_const_iterator_2::<Policy, T>(a, b)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn ne_const_iterator<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy, U: Copy>(
    a: *const RawHashSetConstIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>,
    b: *const RawHashSetConstIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>,
) -> bool {
    !eq_const_iterator::<Policy, Params0, Params1, T, U>(a, b)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawHashSetEmplaceDecomposable<Policy> {
    pub s: *mut raw_hash_set<Policy>,
    pub _of: std::marker::PhantomData<Policy>,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawHashSetEmplaceDecomposableZoneAllocator<Policy, Params0, Params1, Params2> {
    pub s: *mut RawHashSetZoneAllocator<Policy, Params0, Params1, Params2>,
    pub _of: std::marker::PhantomData<(Policy, Params0, Params1, Params2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawHashSetEmplaceDecomposable_2<Policy, Params0> {
    pub s: *mut raw_hash_set_3<Policy, Params0>,
    pub _of: std::marker::PhantomData<(Policy, Params0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawHashSetEmplaceDecomposableFlatHashSetPolicy<Policy, Params0, Params1> {
    pub s: *mut raw_hash_set_2<Policy, Params0, Params1>,
    pub _of: std::marker::PhantomData<(Policy, Params0, Params1)>,
}

impl<K: Copy, T: Copy> RawHashSetEmplaceDecomposable<FlatHashMapPolicy<K, T>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call<U: Copy, Args0: Copy, Args1: Copy>(
        this: *const Self,
        key: *const K,
        args: *mut K,
        args_3: *mut U,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<K, T>, map_slot_type<K, T>>, bool>
    where
        raw_hash_set<FlatHashMapPolicy<K, T>>: FindOrPrepareInsert<K, map_slot_type<K, T>, (), ()>,
        *mut pair<K, T>: ConstructAt<K, U, Args0, Args1> + ConstructAt<K, U, Args0, Args1>,
    {
        let res = <raw_hash_set<FlatHashMapPolicy<K, T>> as FindOrPrepareInsert<K, map_slot_type<K, T>, (), ()>>::find_or_prepare_insert((*this).s, key);
        if res.second {
            raw_hash_set::<FlatHashMapPolicy<K, T>>::emplace_at::<*mut K, U, Args0, Args1>(
                (*this).s,
                res.first,
                args,
                args_3,
            );
        }
        pair::with_u1(
            raw_hash_set::<FlatHashMapPolicy<K, T>>::non_iterable_iterator_at_slot::<map_slot_type<K, T>>(
                (*this).s,
                res.first,
            ),
            res.second,
        )
    }
}

impl<T: Copy, U: Copy> RawHashSetEmplaceDecomposable<FlatHashMapPolicy<*const T, U>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_ptr<Args1: Copy>(
        this: *const Self,
        key: *const *const T,
        args: *mut *const T,
        args_3: *mut U,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<*const T, U>, map_slot_type<*const T, U>>, bool>
    where
        raw_hash_set<FlatHashMapPolicy<*const T, U>>: FindOrPrepareInsert<*const T, map_slot_type<*const T, U>, (), ()>,
        *mut pair<*const T, U>:
            ConstructAt<*const T, *mut U, *mut *const T, Args1> + ConstructAt<*const T, *mut U, *mut *const T, Args1>,
    {
        let res = <raw_hash_set<FlatHashMapPolicy<*const T, U>> as FindOrPrepareInsert<
            *const T,
            map_slot_type<*const T, U>,
            (),
            (),
        >>::find_or_prepare_insert((*this).s, key);
        if res.second {
            raw_hash_set::<FlatHashMapPolicy<*const T, U>>::emplace_at_ptr_map_slot_type_ptr::<Args1>(
                (*this).s,
                res.first,
                args,
                args_3,
            );
        }
        pair::with_u1(
            raw_hash_set::<FlatHashMapPolicy<*const T, U>>::non_iterable_iterator_at_slot::<map_slot_type<*const T, U>>(
                (*this).s,
                res.first,
            ),
            res.second,
        )
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, T: Copy, Params0: Copy, Params1: Copy>
    RawHashSetEmplaceDecomposableZoneAllocator<FlatHashMapPolicy<K, T>, Params0, Params1, ZoneAllocator<pair<K, T>>>
{
    #[inline]
    pub unsafe fn call<U: Copy, Args0: Copy, Args1: Copy>(
        this: *const Self,
        key: *const K,
        args: U,
        args_3: *mut T,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<K, T>,
            Params0,
            Params1,
            ZoneAllocator<pair<K, T>>,
            map_slot_type<K, T>,
        >,
        bool,
    >
    where
        RawHashSetZoneAllocator<FlatHashMapPolicy<K, T>, Params0, Params1, ZoneAllocator<pair<K, T>>>:
            FindOrPrepareInsertSmall<K, map_slot_type<K, T>, ()> + ToSlot<map_slot_type<K, T>>,
        HashElement<Params0, true, 0>: container_memory::Call<K, K>,
        FlatHashMapPolicy<K, T>: Value_2<Params0, Params1, ZoneAllocator<pair<K, T>>>,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, K, true, 0>, HashKey<Params0, K, true, 0>>,
        map_slot_policy<K, T>: container_memory::Construct<ZoneAllocator<pair<K, T>>, K, T, U, T, Args0, Args1>,
        EqualElement<K, Params1>: container_memory::Call_2<K, *const K, T, bool, K, *const K, *mut T>,
    {
        let res = RawHashSetZoneAllocator::<FlatHashMapPolicy<K, T>, Params0, Params1, ZoneAllocator<pair<K, T>>>::find_or_prepare_insert::<K, map_slot_type<K, T>, (), FlatHashMapPolicyBase>((*this).s, key);
        if res.second {
            RawHashSetZoneAllocator::<FlatHashMapPolicy<K, T>, Params0, Params1, ZoneAllocator<pair<K, T>>>::emplace_at::<
                U,
                T,
                Args0,
                Args1,
            >((*this).s, res.first, args, args_3);
        }
        pair::with_u1(RawHashSetZoneAllocator::<FlatHashMapPolicy<K, T>, Params0, Params1, ZoneAllocator<pair<K, T>>>::non_iterable_iterator_at_slot::<map_slot_type<K, T>>((*this).s, res.first), res.second)
    }
}

impl<T: Copy, Args1: Copy, Params0: Copy> RawHashSetEmplaceDecomposable_2<FlatHashMapPolicy<*mut T, Args1>, Params0> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: *const *mut T,
        args: *const *mut T,
        args_3: *mut Args1,
    ) -> pair<RawHashSetIteratorHash<FlatHashMapPolicy<*mut T, Args1>, Params0, map_slot_type<*mut T, Args1>>, bool>
    where
        raw_hash_set_3<FlatHashMapPolicy<*mut T, Args1>, Params0>: FindOrPrepareInsertSmall_3<*mut T, map_slot_type<*mut T, Args1>>
            + HashOf_2<*mut T, *mut T>
            + Construct_3<T, Args1, *const *mut T>,
        EqualElement<*mut T, HashEqEq<*mut T>>:
            container_memory::Call_2<*mut T, *const *mut T, Args1, bool, *mut T, *const *mut T, *mut Args1>,
        FlatHashMapPolicy<*mut T, Args1>: Value_4<Params0>,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, *mut T, false, 8>, HashKey<Params0, *mut T, false, 8>>,
    {
        let res = raw_hash_set_3::<FlatHashMapPolicy<*mut T, Args1>, Params0>::find_or_prepare_insert::<
            *mut T,
            map_slot_type<*mut T, Args1>,
        >((*this).s, key);
        if res.second {
            raw_hash_set_3::<FlatHashMapPolicy<*mut T, Args1>, Params0>::emplace_at((*this).s, res.first, args, args_3);
        }
        pair::with_u1(
            raw_hash_set_3::<FlatHashMapPolicy<*mut T, Args1>, Params0>::non_iterable_iterator_at_slot::<
                map_slot_type<*mut T, Args1>,
            >((*this).s, res.first),
            res.second,
        )
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, Args1: Copy, Params0: Copy, Params1: Copy>
    RawHashSetEmplaceDecomposableZoneAllocator<
        FlatHashMapPolicy<K, Args1>,
        Params0,
        Params1,
        ZoneAllocator<pair<K, Args1>>,
    >
{
    #[inline]
    pub unsafe fn call_move_2<Args0: Copy>(
        this: *const Self,
        key: *const K,
        args: *mut K,
        args_3: *mut Args1,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<K, Args1>,
            Params0,
            Params1,
            ZoneAllocator<pair<K, Args1>>,
            map_slot_type<K, Args1>,
        >,
        bool,
    >
    where
        RawHashSetZoneAllocator<FlatHashMapPolicy<K, Args1>, Params0, Params1, ZoneAllocator<pair<K, Args1>>>:
            FindOrPrepareInsertSmall<K, map_slot_type<K, Args1>, ()> + ToSlot<map_slot_type<K, Args1>>,
        HashElement<Params0, true, 0>: container_memory::Call<K, K>,
        FlatHashMapPolicy<K, Args1>: Value_2<Params0, Params1, ZoneAllocator<pair<K, Args1>>>,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, K, true, 0>, HashKey<Params0, K, true, 0>>,
        allocator_traits<ZoneAllocator<pair<K, Args1>>>: memory::Construct<*mut ZoneAllocator<pair<K, Args1>>, pair<K, Args1>, K, *mut Args1, Args0, Args1>
            + memory::Construct<*mut ZoneAllocator<pair<K, Args1>>, pair<K, Args1>, K, *mut Args1, Args0, Args1>,
        EqualElement<K, Params1>: container_memory::Call_2<K, *const K, Args1, bool, K, *const K, *mut Args1>,
    {
        let res = RawHashSetZoneAllocator::<FlatHashMapPolicy<K, Args1>, Params0, Params1, ZoneAllocator<pair<K, Args1>>>::find_or_prepare_insert::<K, map_slot_type<K, Args1>, (), FlatHashMapPolicyBase>((*this).s, key);
        if res.second {
            RawHashSetZoneAllocator::<FlatHashMapPolicy<K, Args1>, Params0, Params1, ZoneAllocator<pair<K, Args1>>>::emplace_at_move::<Args1, Args0>((*this).s, res.first, args, args_3);
        }
        pair::with_u1(RawHashSetZoneAllocator::<FlatHashMapPolicy<K, Args1>, Params0, Params1, ZoneAllocator<pair<K, Args1>>>::non_iterable_iterator_at_slot::<map_slot_type<K, Args1>>((*this).s, res.first), res.second)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> RawHashSetEmplaceDecomposable<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn call_isolate(
        this: *const Self,
        key: *const *mut Isolate,
        args: *const *mut Isolate,
        args_3: *mut vector<T, allocator<T>>,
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
        let res =
            raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>::find_or_prepare_insert_isolate(
                (*this).s,
                key,
            );
        if res.second {
            raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>::emplace_at_map_slot_type_ptr::<
                *mut Isolate,
            >((*this).s, res.first, args, args_3);
        }
        pair::with_u1(
            raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>::non_iterable_iterator_at_slot::<
                map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
            >((*this).s, res.first),
            res.second,
        )
    }
}

impl<K: Copy> RawHashSetEmplaceDecomposable<FlatHashSetPolicy<K>> {
    #[inline]
    pub unsafe fn call_move<T: Copy, U: Copy>(
        this: *const Self,
        key: *const K,
        args: *mut K,
    ) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<K>, K>, bool>
    where
        raw_hash_set<FlatHashSetPolicy<K>>: FindOrPrepareInsert<K, K, T, U> + Construct<K, K, K>,
    {
        let res = <raw_hash_set<FlatHashSetPolicy<K>> as FindOrPrepareInsert<K, K, T, U>>::find_or_prepare_insert(
            (*this).s,
            key,
        );
        if res.second {
            raw_hash_set::<FlatHashSetPolicy<K>>::emplace_at_3::<K, K>((*this).s, res.first, *args);
        }
        pair::with_u1(
            raw_hash_set::<FlatHashSetPolicy<K>>::non_iterable_iterator_at_slot::<K>((*this).s, res.first),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn call_3<Args0: Copy, T: Copy, U: Copy>(
        this: *const Self,
        key: *const K,
        args: Args0,
    ) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<K>, K>, bool>
    where
        raw_hash_set<FlatHashSetPolicy<K>>: FindOrPrepareInsert_2<K, K, T, U> + Construct<K, Args0, Args0>,
    {
        let res = <raw_hash_set<FlatHashSetPolicy<K>> as FindOrPrepareInsert_2<K, K, T, U>>::find_or_prepare_insert(
            (*this).s,
            key,
        );
        if res.second {
            raw_hash_set::<FlatHashSetPolicy<K>>::emplace_at_3::<Args0, Args0>((*this).s, res.first, args);
        }
        pair::with_u1(
            raw_hash_set::<FlatHashSetPolicy<K>>::non_iterable_iterator_at_slot::<K>((*this).s, res.first),
            res.second,
        )
    }
}

impl<T: Copy> RawHashSetEmplaceDecomposable<FlatHashSetPolicy<T>> {
    #[inline]
    pub unsafe fn call_2<K: Copy>(
        this: *const Self,
        key: *const K,
        args: *const K,
    ) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<T>, T>, bool>
    where
        raw_hash_set<FlatHashSetPolicy<T>>: FindOrPrepareInsert<K, T, (), ()> + Construct<T, K, *const K>,
    {
        let res = <raw_hash_set<FlatHashSetPolicy<T>> as FindOrPrepareInsert<K, T, (), ()>>::find_or_prepare_insert(
            (*this).s,
            key,
        );
        if res.second {
            raw_hash_set::<FlatHashSetPolicy<T>>::emplace_at_3::<K, *const K>((*this).s, res.first, *args);
        }
        pair::with_u1(
            raw_hash_set::<FlatHashSetPolicy<T>>::non_iterable_iterator_at_slot::<T>((*this).s, res.first),
            res.second,
        )
    }
}

impl<K: Copy, Params0: Copy, Params1: Copy>
    RawHashSetEmplaceDecomposableFlatHashSetPolicy<FlatHashSetPolicy<K>, Params0, Params1>
{
    #[inline]
    pub unsafe fn call<Args0: Copy>(
        this: *const Self,
        key: *const K,
        args: *mut K,
    ) -> pair<raw_hash_set_iterator_2<FlatHashSetPolicy<K>, Params0, Params1, K>, bool>
    where
        raw_hash_set_2<FlatHashSetPolicy<K>, Params0, Params1>:
            FindOrPrepareInsertSoo_3<K, K> + HashOf<K> + Construct_2<K, K, Args0>,
        FlatHashSetPolicy<K>: Value_3<Params0, Params1>,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, K, false, 8>, HashKey<Params0, K, false, 8>>,
        EqualElement<K, Params1>: DecomposeValue<*mut K, bool, EqualElement<K, Params1>, *mut K>,
    {
        let res = raw_hash_set_2::<FlatHashSetPolicy<K>, Params0, Params1>::find_or_prepare_insert::<
            K,
            K,
            K,
            FlatHashSetPolicy<K>,
        >((*this).s, key);
        if res.second {
            raw_hash_set_2::<FlatHashSetPolicy<K>, Params0, Params1>::emplace_at::<K, Args0>(
                (*this).s,
                res.first,
                *args,
            );
        }
        pair::with_u1(
            raw_hash_set_2::<FlatHashSetPolicy<K>, Params0, Params1>::non_iterable_iterator_at_slot::<K>(
                (*this).s,
                res.first,
            ),
            res.second,
        )
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, Params0: Copy, Params1: Copy>
    RawHashSetEmplaceDecomposableZoneAllocator<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>>
{
    #[inline]
    pub unsafe fn call_move<T: Copy>(
        this: *const Self,
        key: *const K,
        args: *mut K,
    ) -> pair<RawHashSetIteratorZoneAllocator<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>, K>, bool>
    where
        RawHashSetZoneAllocator<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>>:
            FindOrPrepareInsertSoo_2<K, K, T>,
        HashElement<Params0, true, 0>: container_memory::Call<K, K>,
        FlatHashSetPolicy<K>: Value_2<Params0, Params1, ZoneAllocator<K>>,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, K, true, 0>, HashKey<Params0, K, true, 0>>,
        EqualElement<K, Params1>: container_memory::Call_3<K, K, bool, *mut K, (), ()>,
    {
        let res =
            RawHashSetZoneAllocator::<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>>::find_or_prepare_insert::<
                K,
                K,
                T,
                FlatHashSetPolicy<K>,
            >((*this).s, key);
        if res.second {
            RawHashSetZoneAllocator::<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>>::emplace_at_2::<K>(
                (*this).s,
                res.first,
                *args,
            );
        }
        pair::with_u1(RawHashSetZoneAllocator::<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>>::non_iterable_iterator_at_slot::<K>((*this).s, res.first), res.second)
    }

    #[inline]
    pub unsafe fn call_2(
        this: *const Self,
        key: *const K,
        args: *const K,
    ) -> pair<RawHashSetIteratorZoneAllocator<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>, K>, bool>
    where
        RawHashSetZoneAllocator<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>>:
            FindOrPrepareInsertSoo_2<K, K, ()>,
        HashElement<Params0, true, 0>: container_memory::Call<K, K>,
        FlatHashSetPolicy<K>: Value_2<Params0, Params1, ZoneAllocator<K>>,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, K, true, 0>, HashKey<Params0, K, true, 0>>,
        EqualElement<K, Params1>: container_memory::Call_3<K, K, bool, *mut K, (), ()>,
    {
        let res =
            RawHashSetZoneAllocator::<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>>::find_or_prepare_insert::<
                K,
                K,
                (),
                FlatHashSetPolicy<K>,
            >((*this).s, key);
        if res.second {
            RawHashSetZoneAllocator::<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>>::emplace_at_2::<*const K>(
                (*this).s,
                res.first,
                *args,
            );
        }
        pair::with_u1(RawHashSetZoneAllocator::<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>>::non_iterable_iterator_at_slot::<K>((*this).s, res.first), res.second)
    }
}

#[cfg(feature = "v8")]
impl RawHashSetEmplaceDecomposableJSObject {
    #[inline]
    pub unsafe fn call_tagged<T: Copy>(
        this: *const Self,
        key: *const Tagged<T>,
        args: *const Tagged<T>,
    ) -> pair<RawHashSetIteratorJSObject, bool>
    where
        RawHashSetJSObject: FindOrPrepareInsertSoo_3<Tagged<T>, TaggedUnion<UnionCppHeapExternalObject>>,
        FunctionRef_4: function_ref::New<
                *mut HashKey<ObjectHasher, Tagged<T>, false, 8>,
                HashKey<ObjectHasher, Tagged<T>, false, 8>,
            >,
    {
        let res = RawHashSetJSObject::find_or_prepare_insert::<
            Tagged<T>,
            TaggedUnion<UnionCppHeapExternalObject>,
            TaggedUnion<UnionCppHeapExternalObject>,
            FlatHashSetPolicy<TaggedUnion<UnionCppHeapExternalObject>>,
        >((*this).s, key);
        if res.second {
            RawHashSetJSObject::emplace_at::<Tagged<T>, *const Tagged<T>>((*this).s, res.first, *args);
        }
        pair::with_u1(
            RawHashSetJSObject::non_iterable_iterator_at_slot::<TaggedUnion<UnionCppHeapExternalObject>>(
                (*this).s,
                res.first,
            ),
            res.second,
        )
    }
}

impl<Policy: Copy> raw_hash_set<Policy> {
    #[inline]
    pub unsafe fn soo_enabled<T: Copy>() -> bool { fits_in_soo_slot(size_of::<T>(), align_of::<T>()) }

    #[inline]
    pub unsafe fn default_capacity<T: Copy>() -> usize { if Self::soo_enabled::<T>() { soo_capacity() } else { 0 } }

    /// Whether this table is in SOO mode or non-SOO mode.
    #[inline]
    pub unsafe fn is_soo<T: Copy>(this: *const Self) -> bool {
        Self::soo_enabled::<T>() && Self::maybe_invalid_capacity(this).is_small()
    }

    #[inline]
    pub unsafe fn is_full_soo<T: Copy>(this: *const Self) -> bool {
        Self::is_soo::<T>(this) && !Self::empty_when_small(this)
    }

    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }

    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }

    /// Note: can't use `= default` due to non-default noexcept (causes
    /// problems for some compilers). NOLINTNEXTLINE
    #[inline]
    pub unsafe fn new<const N: bool>() -> Self
    where
        CommonFields: CreateDefault<N>,
    {
        Self { common: <CommonFields as CreateDefault<N>>::create_default(), _of: std::marker::PhantomData }
    }

    #[inline(never)]
    pub unsafe fn new_move<const N: bool, T: Copy, U: Copy, V: Copy, const M: bool>(that: *mut Self) -> Self
    where
        CommonFields: CreateDefault<M>,
    {
        let this = Self {
            common: if common_policy_traits::<Policy>::transfer_uses_memcpy::<N>() || !Self::is_full_soo::<T>(that) {
                *Self::common(that)
            } else {
                CommonFields::new_full_soo_tag_t(
                    full_soo_tag_t { _empty: 0 },
                    (*Self::common(that)).soo_has_tried_sampling(),
                )
            },
            _of: std::marker::PhantomData,
        };
        _ = *Self::hash_ref::<U>(that);
        _ = *Self::eq_ref::<V>(that);
        _ = *Self::char_alloc_ref(that);
        *Self::common(that) = <CommonFields as CreateDefault<M>>::create_default();
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, that: *mut Self) -> *mut Self
    where
        Self: AssignImpl,
    {
        // TODO(sbenza): We should only use the operations from the noexcept clause
        // to make sure we actually adhere to that contract.
        // NOLINTNEXTLINE: not returning *this for performance.
        Self::move_assign(this, that, rt::zeroed!(integral_constant<bool>))
    }

    #[inline]
    pub unsafe fn destroy<const N: u32>(this: *mut Self)
    where
        DtorPolicy: R<N, 8>,
    {
        Self::destructor_impl_2::<N>(this);
    }

    #[inline]
    pub unsafe fn destroy_2<const N: u32, const M: u16>(this: *mut Self)
    where
        DtorPolicy: R<N, M>,
        Self: GetDeallocBackingArrayFn,
    {
        Self::destructor_impl_3::<N, M>(this);
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        Self: P,
    {
        Self::destructor_impl(this);
    }

    #[inline]
    pub unsafe fn begin<T: Copy>(this: *mut Self) -> raw_hash_set_iterator<Policy, T> {
        if Self::empty(this) {
            return Self::end::<T>(this);
        }
        if Self::is_small(this) {
            return Self::single_iterator::<T>(this);
        }
        let mut it = raw_hash_set_iterator::<Policy, T>::with_ctrl(
            Self::control(this),
            Self::slot_array::<T>(this, Self::capacity(this)),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        );
        raw_hash_set_iterator::<Policy, T>::skip_empty_or_deleted(&raw mut it);
        it
    }

    #[inline]
    pub unsafe fn end<T: Copy>(this: *mut Self) -> raw_hash_set_iterator<Policy, T> {
        raw_hash_set_iterator::<Policy, T>::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn begin_const<T: Copy>(this: *const Self) -> raw_hash_set_const_iterator<Policy, T> {
        raw_hash_set_const_iterator::<Policy, T>::new(Self::begin::<T>(this as *mut Self))
    }

    #[inline]
    pub unsafe fn end_const<T: Copy>(this: *const Self) -> raw_hash_set_const_iterator<Policy, T> {
        raw_hash_set_const_iterator::<Policy, T>::new(Self::end::<T>(this as *mut Self))
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let size = (*Self::common_const(this)).size();
        size
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        cap
    }

    #[inline]
    pub unsafe fn clear<const N: bool, const M: u32>(this: *mut Self)
    where
        *mut CommonFields: SingleSlotAddress<N> + DecrementSmallSize<N>,
        AllocPolicyP<M, 8, M>: KP,
        Self: GetDestroySlotFn,
    {
        clear::<N>(
            Self::common(this),
            Self::get_alloc_policy::<M>(),
            <Self as GetDestroySlotFn>::get_destroy_slot_fn(),
        );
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
    pub unsafe fn emplace_2<T: Copy, U: Copy, V: Copy, Args0: Copy>(
        this: *mut Self,
        args: T,
    ) -> pair<raw_hash_set_iterator<Policy, U>, bool>
    where
        V: Apply<
                *mut RawHashSetEmplaceDecomposable<Policy>,
                T,
                pair<raw_hash_set_iterator<Policy, U>, bool>,
                RawHashSetEmplaceDecomposable<Policy>,
                Args0,
            >,
    {
        hash_policy_traits::<Policy>::apply::<
            *mut RawHashSetEmplaceDecomposable<Policy>,
            T,
            pair<raw_hash_set_iterator<Policy, U>, bool>,
            V,
            RawHashSetEmplaceDecomposable<Policy>,
            Args0,
        >(&mut RawHashSetEmplaceDecomposable::<Policy> { s: this, _of: std::marker::PhantomData }, args)
    }

    /// Extension API: support for heterogeneous keys.
    ///
    ///   std::unordered_set<std::string> s;
    ///   // Turns "abc" into std::string.
    ///   s.erase("abc");
    ///
    ///   flat_hash_set<std::string> s;
    ///   // Uses "abc" directly without copying it into std::string.
    ///   s.erase("abc");
    #[inline]
    pub unsafe fn erase<K: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(this: *mut Self, key: *const K) -> usize
    where
        Self: EqualTo<K, T, K, U, V> + Erase<Policy, T>,
        HashElement<W, true, 0>: container_memory::Call<K, K>,
    {
        let it = Self::find::<K, T, U, V, W>(this, key);
        if it.unchecked_equals(Self::end::<T>(this)) {
            return 0;
        }
        <Self as Erase<Policy, T>>::erase(this, it);
        1
    }

    /// This overload is necessary because otherwise erase<K>(const K&) would be
    /// a better match if non-const iterator is passed as an argument.
    #[inline]
    pub unsafe fn erase_raw_hash_set_iterator<T: Copy>(this: *mut Self, it: raw_hash_set_iterator<Policy, T>) {
        raw_hash_set_iterator::<Policy, T>::assert_is_full(&raw const it, c"erase()".as_ptr());
        Self::erase_meta_only::<T>(this, raw_hash_set_const_iterator::<Policy, T>::new(it));
    }

    /// The API of find() has one extension: the type of the key argument doesn't
    /// have to be key_type. This is so called heterogeneous key support.
    #[inline]
    pub unsafe fn find<K: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        key: *const K,
    ) -> raw_hash_set_iterator<Policy, T>
    where
        Self: EqualTo<K, T, K, U, V>,
        HashElement<W, true, 0>: container_memory::Call<K, K>,
    {
        if Self::is_small(this) {
            return Self::find_small_2::<K, T, U, V>(this, key);
        }
        Self::find_large::<K, T, W, U, V>(this, *key)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find_string<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        key: *const basic_string<i8>,
    ) -> raw_hash_set_iterator<Policy, T>
    where
        Self: EqualTo<*const basic_string<i8>, T, basic_string<i8>, (), ()>,
        Policy: Element<T, U>,
        V: Apply<EqualElementStringView, *mut U, bool, EqualElementStringView, *mut U>,
    {
        if Self::is_small(this) {
            return Self::find_small::<basic_string<i8>, T>(this, key);
        }
        Self::find_large::<basic_string_view<i8, CharTraitsI8>, T, StringHash, U, V>(
            this,
            <basic_string<i8>>::to_string_view(key),
        )
    }

    #[inline]
    pub unsafe fn find_const<K: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *const Self,
        key: *const K,
    ) -> raw_hash_set_const_iterator<Policy, T>
    where
        Self: EqualTo<K, T, K, U, V>,
        HashElement<W, true, 0>: container_memory::Call<K, K>,
    {
        raw_hash_set_const_iterator::<Policy, T>::new(Self::find::<K, T, U, V, W>(this as *mut Self, key))
    }

    #[inline]
    pub unsafe fn contains<K: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(this: *const Self, key: *const K) -> bool
    where
        Self: EqualTo<K, T, K, U, V>,
        HashElement<W, true, 0>: container_memory::Call<K, K>,
    {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::find_const::<K, T, U, V, W>(this, key).unchecked_equals(Self::end_const::<T>(this))
    }

    #[inline]
    pub unsafe fn destroy_with_slot<T: Copy, U: Copy>(this: *mut Self, slot: *mut T)
    where
        Policy: flat_hash_map::Destroy<allocator<U>, T>,
    {
        let mut alloc_ = allocator::<U>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<Policy>::destroy::<allocator<U>, T>(&raw mut alloc_, slot);
    }

    /// TODO(b/289225379): consider having a helper class that has the impls for
    /// SOO functionality.
    #[inline(always)]
    pub unsafe fn find_small_2<K: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        key: *const K,
    ) -> raw_hash_set_iterator<Policy, T>
    where
        Self: EqualTo<K, T, K, U, V>,
    {
        if Self::empty_when_small(this)
            || !{
                let a = Self::single_slot::<T>(this);
                <Self as EqualTo<K, T, K, U, V>>::equal_to(this, *key, a)
            }
        {
            Self::end::<T>(this)
        } else {
            Self::single_iterator::<T>(this)
        }
    }

    #[inline(always)]
    pub unsafe fn find_small<K: Copy, T: Copy>(this: *mut Self, key: *const K) -> raw_hash_set_iterator<Policy, T>
    where
        Self: EqualTo<*const K, T, K, (), ()>,
    {
        if Self::empty_when_small(this)
            || !<Self as EqualTo<*const K, T, K, (), ()>>::equal_to(this, key, Self::single_slot::<T>(this))
        {
            Self::end::<T>(this)
        } else {
            Self::single_iterator::<T>(this)
        }
    }

    #[inline]
    pub unsafe fn find_large<K: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        key: K,
    ) -> raw_hash_set_iterator<Policy, T>
    where
        HashElement<U, true, 0>: container_memory::Call<K, K>,
        Self: EqualTo<K, T, K, V, W>,
    {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of::<K, U, K>(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<T>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq::offset(&raw const seq)));
            prefetch_to_local_cache(slot_array.add(probe_seq::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_ = g.match_(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq::offset_with_i(&raw const seq, match_.deref() as usize);
                    if <Self as EqualTo<K, T, K, V, W>>::equal_to(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<T>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*<BitMask<u32, 16>>::inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.mask_empty().to_bool() {
                return Self::end::<T>(this);
            }
            probe_seq::next(&raw mut seq);
        }
    }

    /// Returns true if the table needs to be sampled. This keeps track of whether
    /// sampling has already been evaluated and ensures that it can only return
    /// true on its first evaluation. All subsequent calls will return false.
    ///
    /// This should be called on insertion into an empty SOO table and in copy
    /// construction when the size can fit in SOO capacity.
    #[inline]
    pub unsafe fn should_sample_soo(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn destructor_impl_2<const N: u32>(this: *mut Self)
    where
        DtorPolicy: R<N, 8>,
    {
        if swisstable_generations_enabled() && Self::maybe_invalid_capacity(this).is_moved_from() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        destruct::<false>(Self::common(this), Self::get_dtor_policy::<N, 8>());
    }

    #[inline]
    pub unsafe fn destructor_impl_3<const N: u32, const M: u16>(this: *mut Self)
    where
        DtorPolicy: R<N, M>,
        Self: GetDeallocBackingArrayFn,
    {
        if swisstable_generations_enabled() && Self::maybe_invalid_capacity(this).is_moved_from() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits::<Policy>::destroy_is_trivial_allocator() || Self::empty_when_small(this))
        {
            return;
        }
        destruct_with_dealloc::<true>(
            Self::common(this),
            Self::get_dtor_policy::<N, M>(),
            <Self as GetDeallocBackingArrayFn>::get_dealloc_backing_array_fn(),
        );
    }

    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self)
    where
        Self: P,
    {
        if swisstable_generations_enabled() && Self::maybe_invalid_capacity(this).is_moved_from() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        destruct::<false>(Self::common(this), Self::get_dtor_policy_2());
    }

    /// Erases, but does not destroy, the value pointed to by `it`.
    ///
    /// This merely updates the pertinent control byte. This can be used in
    /// conjunction with Policy::transfer to move the object to another place.
    #[inline]
    pub unsafe fn erase_meta_only<T: Copy>(this: *mut Self, it: raw_hash_set_const_iterator<Policy, T>) {
        if Self::is_small(this) {
            Self::erase_meta_only_small::<T>(this);
            return;
        }
        Self::erase_meta_only_large::<T>(this, it);
    }

    #[inline]
    pub unsafe fn erase_meta_only_small<T: Copy>(this: *mut Self) {
        erase_meta_only_small(Self::common(this), Self::soo_enabled::<T>(), size_of::<T>());
    }

    #[inline]
    pub unsafe fn erase_meta_only_large<T: Copy>(this: *mut Self, it: raw_hash_set_const_iterator<Policy, T>) {
        // `it` can be non-iterable iterator, so we can't use
        // it.control().
        erase_meta_only_large(
            Self::common(this),
            rt::ptr_diff(it.slot(), Self::slot_array::<T>(this, Self::capacity(this))) as usize,
            size_of::<T>(),
        );
    }

    #[inline(always)]
    pub unsafe fn equal_to<T: Copy, U: Copy, K: Copy, V: Copy, W: Copy, X: Copy>(
        this: *const Self,
        key: T,
        slot: *mut U,
    ) -> bool
    where
        Policy: Element<U, W>,
        X: Apply<*mut EqualElement<K, V, T>, *mut W, bool, EqualElement<K, V, T>, *mut W>,
    {
        hash_policy_traits::<Policy>::apply::<*mut EqualElement<K, V, T>, *mut W, bool, X, EqualElement<K, V, T>, *mut W>(
            &mut {
                let mut v = rt::room::<EqualElement<K, V, T>>();
                v.rhs = key;
                _ = *Self::eq_ref_const::<V>(this);
                v
            },
            common_policy_traits::<Policy>::element::<U, W, Policy>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn equal_to_2<K: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *const Self,
        key: K,
        slot: *mut T,
    ) -> bool
    where
        Policy: Element<T, V>,
        W: Apply<EqualElement<K, U>, *mut V, bool, EqualElement<K, U>, *mut V>,
    {
        hash_policy_traits::<Policy>::apply::<EqualElement<K, U>, *mut V, bool, W, EqualElement<K, U>, *mut V>(
            {
                let mut v = rt::room::<EqualElement<K, U>>();
                v.rhs = key;
                _ = *Self::eq_ref_const::<U>(this);
                v
            },
            common_policy_traits::<Policy>::element::<T, V, Policy>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of<T: Copy, U: Copy, K: Copy>(this: *const Self, key: T) -> usize
    where
        HashElement<U, true, 0>: container_memory::Call<T, K>,
    {
        <HashElement<U, true, 0> as container_memory::Call<T, K>>::call(
            &HashElement::<U, true, 0>::new(
                *Self::hash_ref_const::<U>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr<T: Copy, U: Copy, V: Copy, W: Copy>(this: *const Self, slot: *mut T) -> usize
    where
        W: Apply<*mut HashElement<U, true, 0>, *mut V, usize, HashElement<U, true, 0>, *mut V>,
        Policy: Element<T, V>,
    {
        hash_policy_traits::<Policy>::apply::<
            *mut HashElement<U, true, 0>,
            *mut V,
            usize,
            W,
            HashElement<U, true, 0>,
            *mut V,
        >(
            &mut HashElement::<U, true, 0>::new(
                *Self::hash_ref_const::<U>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<Policy>::element::<T, V, Policy>(slot),
        )
    }

    /// Casting directly from e.g. char* to slot_type* can cause compilation errors
    /// on objective-C. This function converts to void* first, avoiding the issue.
    #[inline(always)]
    pub unsafe fn to_slot<T: Copy>(buf: *mut rt::c_void) -> *mut T { buf as *mut T }

    #[inline]
    pub unsafe fn move_assign(this: *mut Self, that: *mut Self, p2: integral_constant<bool>) -> *mut Self
    where
        Self: AssignImpl,
    {
        <Self as AssignImpl>::assign_impl(this, that)
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        key: *const i32,
    ) -> pair<*mut T, bool>
    where
        Policy: Element<T, U> + Value,
        V: Apply<*mut EqualElementI32I32, *mut U, bool, EqualElementI32I32, *mut U>,
    {
        let mut slot = Self::single_slot::<T>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<i32, T, i32, equal_to<i32>, U, V>(this, *key, slot) {
            return pair::<*mut T, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyI32I32 = {
            let mut v = rt::room!(HashKeyI32I32);
            _ = *Self::hash_ref::<Hash<i32>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<T>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyI32I32::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small<K: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        key: *const K,
    ) -> pair<*mut T, bool>
    where
        Self: FindOrPrepareInsertSoo<K, T, U, V>,
    {
        <Self as FindOrPrepareInsertSoo<K, T, U, V>>::find_or_prepare_insert_soo(this, key)
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string<T: Copy>(
        this: *mut Self,
        key: *const basic_string<i8>,
    ) -> pair<*mut T, bool>
    where
        Self: EqualTo<*const basic_string<i8>, T, basic_string<i8>, (), ()>,
        Policy: Value,
    {
        if !Self::empty_when_small(this) {
            if <Self as EqualTo<*const basic_string<i8>, T, basic_string<i8>, (), ()>>::equal_to(
                this,
                key,
                Self::single_slot::<T>(this),
            ) {
                return pair::with_u1(Self::single_slot::<T>(this), false);
            }
        }
        let mut hash_key: HashKeyStringBasicString = {
            let mut v = rt::room!(HashKeyStringBasicString);
            _ = *Self::hash_ref::<StringHash>(this);
            v.key = key;
            v
        };
        pair::with_u1(
            Self::to_slot::<T>(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStringBasicString::get_hash),
            )),
            true,
        )
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_view<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        key: *const basic_string_view<i8, CharTraitsI8>,
    ) -> pair<*mut T, bool>
    where
        Policy: Element<T, U> + Value,
        V: Apply<EqualElementStringView, *mut U, bool, EqualElementStringView, *mut U>,
    {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<T>(this);
            if Self::equal_to_2::<basic_string_view<i8, CharTraitsI8>, T, StringEq, U, V>(this, *key, a) {
                return pair::with_u1(Self::single_slot::<T>(this), false);
            }
        }
        let mut hash_key: HashKeyStringView = {
            let mut v = rt::room!(HashKeyStringView);
            _ = *Self::hash_ref::<StringHash>(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<T>(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStringView::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large<K: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        key: K,
    ) -> pair<*mut T, bool>
    where
        HashElement<U, true, 0>: container_memory::Call<K, V>,
        Self: EqualTo<K, T, V, W, X>,
        Policy: Value,
        FunctionRef_4: function_ref::New<*mut HashKey<U, V, true, 0, K>, HashKey<U, V, true, 0, K>>,
    {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of::<K, U, V>(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<T>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq::offset(&raw const seq)));
            prefetch_to_local_cache(slot_array.add(probe_seq::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.match_(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq::offset_with_i(&raw const seq, match_.deref() as usize));
                    if <Self as EqualTo<K, T, V, W, X>>::equal_to(this, key, slot) {
                        return pair::with_u1(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.mask_empty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq::offset(&raw const seq);
                let slot: *mut rt::c_void = if swisstable_generations_enabled() {
                    prepare_insert_large_generations_enabled(
                        Self::common(this),
                        Self::get_policy_functions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        FunctionRef_4::new::<*mut HashKey<U, V, true, 0, K>, HashKey<U, V, true, 0, K>>(&mut {
                            let mut v = rt::room::<HashKey<U, V, true, 0, K>>();
                            _ = *Self::hash_ref::<U>(this);
                            v.key = key;
                            v
                        }),
                    )
                } else {
                    prepare_insert_large(
                        Self::common(this),
                        Self::get_policy_functions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::with_u1(Self::to_slot::<T>(slot), true);
            }
            probe_seq::next(&raw mut seq);
        }
    }

    /// Attempts to find `key` in the table; if it isn't found, returns an iterator
    /// where the value can be inserted into, with the control byte already set to
    /// `key`'s H2. Returns a bool indicating whether an insertion can take place.
    #[inline]
    pub unsafe fn find_or_prepare_insert<K: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        key: *const K,
    ) -> pair<*mut T, bool>
    where
        Self: FindOrPrepareInsertSoo<K, T, U, X> + EqualTo<K, T, K, W, Y>,
        HashElement<V, true, 0>: container_memory::Call<K, K>,
        Policy: Value,
        FunctionRef_4: function_ref::New<*mut HashKey<V, K, true, 0>, HashKey<V, K, true, 0>>,
    {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small::<K, T, U, X>(this, key)
        } else {
            Self::find_or_prepare_insert_large::<K, T, V, K, W, Y>(this, *key)
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn find_or_prepare_insert_string<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        key: *const basic_string<i8>,
    ) -> pair<*mut T, bool>
    where
        Self: EqualTo<*const basic_string<i8>, T, basic_string<i8>, (), ()>,
        Policy: Value + Element<T, U>,
        V: Apply<EqualElementStringView, *mut U, bool, EqualElementStringView, *mut U>,
    {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_string::<T>(this, key)
        } else {
            Self::find_or_prepare_insert_large::<
                basic_string_view<i8, CharTraitsI8>,
                T,
                StringHash,
                basic_string_view<i8, CharTraitsI8>,
                U,
                V,
            >(this, <basic_string<i8>>::to_string_view(key))
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find_or_prepare_insert_string_view<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        key: *const basic_string_view<i8, CharTraitsI8>,
    ) -> pair<*mut T, bool>
    where
        Policy: Element<T, U> + Value,
        V: Apply<EqualElementStringView, *mut U, bool, EqualElementStringView, *mut U>,
    {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_string_view::<T, U, V>(this, key)
        } else {
            Self::find_or_prepare_insert_large::<
                basic_string_view<i8, CharTraitsI8>,
                T,
                StringHash,
                basic_string_view<i8, CharTraitsI8>,
                U,
                V,
            >(this, *key)
        }
    }

    /// Special iterator that can be returned by insert/emplace functions.
    /// It is non-iterable, meaning that std::next(it) always points to end().
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot<T: Copy>(
        this: *mut Self,
        slot: *mut T,
    ) -> raw_hash_set_iterator<Policy, T> {
        // Assume that `slot` doesn't alias `this`. Example benefit: when a caller
        // mutates an element via an iterator/reference returned by insert() or
        // operator[], the compiler can prove that the store to the slot does not
        // clobber CommonFields metadata (size, capacity, etc.) for subsequent
        // operations on the same container.
        // Example of benefitting user code:
        //   m[k1] = v;
        //   m[k2] = v;
        // With this assumption, when the first lookup hits, the second lookup
        // avoids reloading capacity after storing to `m[k1]`.
        raw_hash_set_iterator::with_ctrl(
            insert_iterator_control(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn iterator_at_ptr<T: Copy>(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> raw_hash_set_iterator<Policy, T> {
        raw_hash_set_iterator::<Policy, T>::with_ctrl(
            ctrl,
            Self::to_slot::<T>(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    /// Prefetch the heap-allocated memory region to resolve potential TLB and
    /// cache misses. This is intended to overlap with execution of calculating the
    /// hash for a key.
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this); }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common }

    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common }

    /// For use when the capacity is potentially invalid we return
    /// HashtableCapacity directly.
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }

    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl = (*Self::common_const(this)).control();
        // Assume that the control bytes don't alias `this`. Example benefit: when
        // a caller mutates an element via an iterator returned by find(), the
        // compiler can now prove that the store to the slot does not clobber
        // CommonFields metadata (size, capacity, etc.).
        // Example of benefitting user code:
        //   if (auto it = m.find(k1); it != m.end()) it->second = v;
        //   if (auto it = m.find(k2); it != m.end()) it->second = v;
        // With this assumption, the second lookup avoids reloading capacity.
        // Note: for custom allocators, `this` may be part of the same allocation
        // as the control bytes so we cannot make this assumption.
        // Note: we could move this assumption into CommonFields::control()
        // if we template the type-erased functions on whether the allocator is
        // default or not, but it adds a lot of complexity, and we can avoid
        // reloads in raw_hash_set.cc functions in other ways.
        ctrl
    }

    #[inline]
    pub unsafe fn slot_array<T: Copy>(this: *const Self, capacity: usize) -> *mut T {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let object = Self::common_const(this);
        let a = Self::control(this);
        (*object).slot_array_ctrl_t(a, capacity) as *mut T
    }

    #[inline]
    pub unsafe fn soo_slot<T: Copy>(this: *mut Self) -> *mut T {
        return CommonFields::soo_data_mut(Self::common(this)) as *mut T;
    }

    #[inline]
    pub unsafe fn single_slot<T: Copy>(this: *mut Self) -> *mut T {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::soo_enabled::<T>() {
            Self::soo_slot::<T>(this)
        } else {
            Self::to_slot::<T>(Self::control(this) as *mut rt::c_void)
        }
    }

    #[inline]
    pub unsafe fn single_iterator<T: Copy>(this: *mut Self) -> raw_hash_set_iterator<Policy, T> {
        raw_hash_set_iterator::<Policy, T>::with_ctrl(
            soo_control(),
            Self::single_slot::<T>(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn hash_ref<T: Copy>(this: *mut Self) -> *mut T { &raw mut (*this).common as *mut T }

    #[inline]
    pub unsafe fn hash_ref_const<T: Copy>(this: *const Self) -> *const T { &raw const (*this).common as *const T }

    #[inline]
    pub unsafe fn eq_ref<T: Copy>(this: *mut Self) -> *mut T { &raw mut (*this).common as *mut T }

    #[inline]
    pub unsafe fn eq_ref_const<T: Copy>(this: *const Self) -> *const T { &raw const (*this).common as *const T }

    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator<i8> {
        &raw mut (*this).common as *mut allocator<i8>
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(deallocate_backing_array_4_i8_allocator)
    }

    #[inline]
    pub unsafe fn get_dtor_policy<const N: u32, const M: u16>() -> *const DtorPolicy
    where
        DtorPolicy: R<N, M>,
    {
        DtorPolicy::get_trivial_destruct_ref::<N, M>()
    }

    #[inline]
    pub unsafe fn get_dtor_policy_2() -> *const DtorPolicy
    where
        Self: P,
    {
        DtorPolicy::get_ref::<raw_hash_set<Policy>>()
    }

    #[inline]
    pub unsafe fn get_alloc_policy<const N: u32>() -> *const AllocPolicy
    where
        AllocPolicyP<N, 8, N>: KP,
    {
        AllocPolicy::get_normal_ref::<N>()
    }

    #[inline]
    pub unsafe fn get_policy_functions() -> *const PolicyFunctions
    where
        Policy: Value,
    {
        <Policy as Value>::value().p()
    }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy>
    RawHashSetZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>>
{
    #[inline]
    pub unsafe fn soo_enabled<U: Copy>() -> bool { fits_in_soo_slot(size_of::<U>(), align_of::<U>()) }

    #[inline]
    pub unsafe fn default_capacity<U: Copy>() -> usize { if Self::soo_enabled::<U>() { soo_capacity() } else { 0 } }

    #[inline]
    pub unsafe fn is_soo<U: Copy>(this: *const Self) -> bool {
        Self::soo_enabled::<U>() && Self::maybe_invalid_capacity(this).is_small()
    }

    #[inline]
    pub unsafe fn is_full_soo<U: Copy>(this: *const Self) -> bool {
        Self::is_soo::<U>(this) && !Self::empty_when_small(this)
    }

    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }

    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }

    #[inline]
    pub unsafe fn construct_with_reservation_size<const N: bool, U: Copy>(
        this: *mut Self,
        reservation_size: usize,
        hash: Params0,
        eq: Params1,
        alloc_: ZoneAllocator<T>,
    ) where
        CommonFields: CreateDefault<N>,
        Policy: Value_2<Params0, Params1, ZoneAllocator<T>>,
    {
        (*this).common = <CommonFields as CreateDefault<N>>::create_default();
        (*this).alloc_ = ZoneAllocator::<i8>::from_other::<T>(alloc_);
        if reservation_size > Self::default_capacity::<U>() {
            reserve_table_to_fit_new_size(Self::common(this), Self::get_policy_functions(), reservation_size);
        }
    }

    #[inline(never)]
    pub unsafe fn new_move<U: Copy>(that: *mut Self) -> Self {
        let mut this = Self {
            common: if common_policy_traits::<Policy>::transfer_uses_memcpy::<true>() || !Self::is_full_soo::<U>(that) {
                *Self::common(that)
            } else {
                CommonFields::new_full_soo_tag_t(
                    full_soo_tag_t { _empty: 0 },
                    (*Self::common(that)).soo_has_tried_sampling(),
                )
            },
            alloc_: rt::room!(ZoneAllocator<i8>),
            _of: std::marker::PhantomData,
        };
        _ = *Self::hash_ref(that);
        _ = *Self::eq_ref(that);
        this.alloc_ = *Self::char_alloc_ref(that);
        *Self::common(that) = CommonFields::create_default_soo_enabled();
        this
    }

    #[inline]
    pub unsafe fn begin<U: Copy>(
        this: *mut Self,
    ) -> RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
    where
        Self: ToSlot<U>,
    {
        if Self::empty(this) {
            return Self::end::<U>(this);
        }
        if Self::is_small(this) {
            return Self::single_iterator::<U>(this);
        }
        let mut it = RawHashSetIteratorZoneAllocator::<Policy, Params0, Params1, ZoneAllocator<T>, U>::with_ctrl(
            Self::control(this),
            Self::slot_array::<U>(this, Self::capacity(this)),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        );
        RawHashSetIteratorZoneAllocator::<Policy, Params0, Params1, ZoneAllocator<T>, U>::skip_empty_or_deleted(
            &raw mut it,
        );
        it
    }

    #[inline]
    pub unsafe fn end<U: Copy>(
        this: *mut Self,
    ) -> RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U> {
        RawHashSetIteratorZoneAllocator::<Policy, Params0, Params1, ZoneAllocator<T>, U>::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn end_const<U: Copy>(
        this: *const Self,
    ) -> RawHashSetConstIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U> {
        RawHashSetConstIteratorZoneAllocator::<Policy, Params0, Params1, ZoneAllocator<T>, U>::new(Self::end::<U>(
            this as *mut Self,
        ))
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let size = (*Self::common_const(this)).size();
        size
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        cap
    }

    #[inline]
    pub unsafe fn clear<const N: bool>(this: *mut Self)
    where
        *mut CommonFields: SingleSlotAddress<N> + DecrementSmallSize<N>,
        AllocPolicy: GetRef<Self>,
        Self: GetDestroySlotFn_2,
    {
        clear::<N>(Self::common(this), Self::get_alloc_policy(), <Self as GetDestroySlotFn_2>::get_destroy_slot_fn());
    }

    #[inline]
    pub unsafe fn emplace_2<U: Copy, V: Copy, W: Copy, Args0: Copy>(
        this: *mut Self,
        args: U,
    ) -> pair<RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, V>, bool>
    where
        W: Apply<
                *mut RawHashSetEmplaceDecomposableZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>>,
                U,
                pair<RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, V>, bool>,
                RawHashSetEmplaceDecomposableZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>>,
                Args0,
            >,
    {
        hash_policy_traits::<Policy>::apply::<
            *mut RawHashSetEmplaceDecomposableZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>>,
            U,
            pair<RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, V>, bool>,
            W,
            RawHashSetEmplaceDecomposableZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>>,
            Args0,
        >(
            &mut RawHashSetEmplaceDecomposableZoneAllocator::<Policy, Params0, Params1, ZoneAllocator<T>> {
                s: this,
                _of: std::marker::PhantomData,
            },
            args,
        )
    }

    #[inline]
    pub unsafe fn erase<K: Copy, U: Copy, V: Copy>(this: *mut Self, key: *const K) -> usize
    where
        V: Apply<*mut EqualElement<K, Params1>, *mut T, bool, EqualElement<K, Params1>, *mut T>,
        Policy: Element<U, T>,
        Self: ToSlot<U>,
        HashElement<Params0, true, 0>: container_memory::Call<K, K>,
    {
        let it = Self::find::<K, U, V>(this, key);
        if it.unchecked_equals(Self::end::<U>(this)) {
            return 0;
        }
        Self::erase_raw_hash_set_iterator::<U>(this, it);
        1
    }

    #[inline]
    pub unsafe fn erase_raw_hash_set_iterator<U: Copy>(
        this: *mut Self,
        it: RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>,
    ) {
        RawHashSetIteratorZoneAllocator::<Policy, Params0, Params1, ZoneAllocator<T>, U>::assert_is_full(
            &raw const it,
            c"erase()".as_ptr(),
        );
        Self::erase_meta_only::<U>(
            this,
            RawHashSetConstIteratorZoneAllocator::<Policy, Params0, Params1, ZoneAllocator<T>, U>::new(it),
        );
    }

    /// Extension API: support for heterogeneous keys.
    ///
    ///   std::unordered_set<std::string> s;
    ///   // Turns "abc" into std::string.
    ///   s.count("abc");
    ///
    ///   ch_set<std::string> s;
    ///   // Uses "abc" directly without copying it into std::string.
    ///   s.count("abc");
    #[inline]
    pub unsafe fn count<K: Copy, U: Copy, V: Copy>(this: *const Self, key: *const K) -> usize
    where
        V: Apply<*mut EqualElement<K, Params1>, *mut T, bool, EqualElement<K, Params1>, *mut T>,
        Policy: Element<U, T>,
        Self: ToSlot<U>,
        HashElement<Params0, true, 0>: container_memory::Call<K, K>,
    {
        (if Self::contains::<K, U, V>(this, key) { 1i32 } else { 0i32 }) as usize
    }

    #[inline]
    pub unsafe fn find<K: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        key: *const K,
    ) -> RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
    where
        V: Apply<*mut EqualElement<K, Params1>, *mut T, bool, EqualElement<K, Params1>, *mut T>,
        Policy: Element<U, T>,
        Self: ToSlot<U>,
        HashElement<Params0, true, 0>: container_memory::Call<K, K>,
    {
        if Self::is_small(this) {
            return Self::find_small::<K, U, V>(this, key);
        }
        Self::find_large::<K, U, K, V>(this, *key)
    }

    #[inline]
    pub unsafe fn find_const<K: Copy, U: Copy, V: Copy>(
        this: *const Self,
        key: *const K,
    ) -> RawHashSetConstIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
    where
        V: Apply<*mut EqualElement<K, Params1>, *mut T, bool, EqualElement<K, Params1>, *mut T>,
        Policy: Element<U, T>,
        Self: ToSlot<U>,
        HashElement<Params0, true, 0>: container_memory::Call<K, K>,
    {
        RawHashSetConstIteratorZoneAllocator::<Policy, Params0, Params1, ZoneAllocator<T>, U>::new(
            Self::find::<K, U, V>(this as *mut Self, key),
        )
    }

    #[inline]
    pub unsafe fn contains<K: Copy, U: Copy, V: Copy>(this: *const Self, key: *const K) -> bool
    where
        V: Apply<*mut EqualElement<K, Params1>, *mut T, bool, EqualElement<K, Params1>, *mut T>,
        Policy: Element<U, T>,
        Self: ToSlot<U>,
        HashElement<Params0, true, 0>: container_memory::Call<K, K>,
    {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::find_const::<K, U, V>(this, key).unchecked_equals(Self::end_const::<U>(this))
    }

    #[inline(always)]
    pub unsafe fn find_small<K: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        key: *const K,
    ) -> RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
    where
        V: Apply<*mut EqualElement<K, Params1>, *mut T, bool, EqualElement<K, Params1>, *mut T>,
        Policy: Element<U, T>,
        Self: ToSlot<U>,
    {
        if Self::empty_when_small(this) || !Self::equal_to::<K, U, K, V>(this, *key, Self::single_slot::<U>(this)) {
            Self::end::<U>(this)
        } else {
            Self::single_iterator::<U>(this)
        }
    }

    #[inline]
    pub unsafe fn find_large<K: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        key: K,
    ) -> RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
    where
        HashElement<Params0, true, 0>: container_memory::Call<K, V>,
        W: Apply<*mut EqualElement<V, Params1, K>, *mut T, bool, EqualElement<V, Params1, K>, *mut T>,
        Policy: Element<U, T>,
        Self: ToSlot<U>,
    {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of::<K, V>(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<U>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq::offset(&raw const seq)));
            prefetch_to_local_cache(slot_array.add(probe_seq::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_ = g.match_(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq::offset_with_i(&raw const seq, match_.deref() as usize);
                    if Self::equal_to::<K, U, V, W>(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<U>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*<BitMask<u32, 16>>::inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.mask_empty().to_bool() {
                return Self::end::<U>(this);
            }
            probe_seq::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn should_sample_soo(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn erase_meta_only<U: Copy>(
        this: *mut Self,
        it: RawHashSetConstIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>,
    ) {
        if Self::is_small(this) {
            Self::erase_meta_only_small::<U>(this);
            return;
        }
        Self::erase_meta_only_large::<U>(this, it);
    }

    #[inline]
    pub unsafe fn erase_meta_only_small<U: Copy>(this: *mut Self) {
        erase_meta_only_small(Self::common(this), Self::soo_enabled::<U>(), size_of::<U>());
    }

    #[inline]
    pub unsafe fn erase_meta_only_large<U: Copy>(
        this: *mut Self,
        it: RawHashSetConstIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>,
    ) {
        // `it` can be non-iterable iterator, so we can't use
        // it.control().
        erase_meta_only_large(
            Self::common(this),
            rt::ptr_diff(it.slot(), Self::slot_array::<U>(this, Self::capacity(this))) as usize,
            size_of::<U>(),
        );
    }

    #[inline(always)]
    pub unsafe fn equal_to<U: Copy, V: Copy, K: Copy, W: Copy>(this: *const Self, key: U, slot: *mut V) -> bool
    where
        W: Apply<*mut EqualElement<K, Params1, U>, *mut T, bool, EqualElement<K, Params1, U>, *mut T>,
        Policy: Element<V, T>,
    {
        hash_policy_traits::<Policy>::apply::<
            *mut EqualElement<K, Params1, U>,
            *mut T,
            bool,
            W,
            EqualElement<K, Params1, U>,
            *mut T,
        >(
            &mut {
                let mut v = rt::room::<EqualElement<K, Params1, U>>();
                v.rhs = key;
                _ = *Self::eq_ref_const(this);
                v
            },
            common_policy_traits::<Policy>::element::<V, T, Policy>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of<U: Copy, K: Copy>(this: *const Self, key: U) -> usize
    where
        HashElement<Params0, true, 0>: container_memory::Call<U, K>,
    {
        <HashElement<Params0, true, 0> as container_memory::Call<U, K>>::call(
            &HashElement::<Params0, true, 0>::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr<U: Copy, V: Copy>(this: *const Self, slot: *mut U) -> usize
    where
        V: Apply<*mut HashElement<Params0, true, 0>, *mut T, usize, HashElement<Params0, true, 0>, *mut T>,
        Policy: Element<U, T>,
    {
        hash_policy_traits::<Policy>::apply::<
            *mut HashElement<Params0, true, 0>,
            *mut T,
            usize,
            V,
            HashElement<Params0, true, 0>,
            *mut T,
        >(
            &mut HashElement::<Params0, true, 0>::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<Policy>::element::<U, T, Policy>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small<K: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        key: *const K,
    ) -> pair<*mut U, bool>
    where
        Self: FindOrPrepareInsertSoo_2<K, U, V>,
    {
        <Self as FindOrPrepareInsertSoo_2<K, U, V>>::find_or_prepare_insert_soo(this, key)
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large<K: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        key: K,
    ) -> pair<*mut U, bool>
    where
        HashElement<Params0, true, 0>: container_memory::Call<K, V>,
        Policy: Value_2<Params0, Params1, ZoneAllocator<T>> + Element<U, T>,
        Self: ToSlot<U>,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, V, true, 0, K>, HashKey<Params0, V, true, 0, K>>,
        W: Apply<*mut EqualElement<V, Params1, K>, *mut T, bool, EqualElement<V, Params1, K>, *mut T>,
    {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of::<K, V>(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<U>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq::offset(&raw const seq)));
            prefetch_to_local_cache(slot_array.add(probe_seq::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.match_(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq::offset_with_i(&raw const seq, match_.deref() as usize));
                    if Self::equal_to::<K, U, V, W>(this, key, slot) {
                        return pair::with_u1(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.mask_empty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq::offset(&raw const seq);
                let slot: *mut rt::c_void = if swisstable_generations_enabled() {
                    prepare_insert_large_generations_enabled(
                        Self::common(this),
                        Self::get_policy_functions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        FunctionRef_4::new::<*mut HashKey<Params0, V, true, 0, K>, HashKey<Params0, V, true, 0, K>>(
                            &mut {
                                let mut v = rt::room::<HashKey<Params0, V, true, 0, K>>();
                                _ = *Self::hash_ref(this);
                                v.key = key;
                                v
                            },
                        ),
                    )
                } else {
                    prepare_insert_large(
                        Self::common(this),
                        Self::get_policy_functions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::with_u1(<Self as ToSlot<U>>::to_slot(slot), true);
            }
            probe_seq::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert<K: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        key: *const K,
    ) -> pair<*mut U, bool>
    where
        Self: FindOrPrepareInsertSmall<K, U, V> + ToSlot<U>,
        HashElement<Params0, true, 0>: container_memory::Call<K, K>,
        Policy: Value_2<Params0, Params1, ZoneAllocator<T>> + Element<U, T>,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, K, true, 0>, HashKey<Params0, K, true, 0>>,
        W: Apply<*mut EqualElement<K, Params1>, *mut T, bool, EqualElement<K, Params1>, *mut T>,
    {
        if Self::is_small(this) {
            <Self as FindOrPrepareInsertSmall<K, U, V>>::find_or_prepare_insert_small(this, key)
        } else {
            Self::find_or_prepare_insert_large::<K, U, K, W>(this, *key)
        }
    }

    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot<U: Copy>(
        this: *mut Self,
        slot: *mut U,
    ) -> RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U> {
        RawHashSetIteratorZoneAllocator::<Policy, Params0, Params1, ZoneAllocator<T>, U>::with_ctrl(
            insert_iterator_control(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn iterator_at_ptr<U: Copy>(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
    where
        Self: ToSlot<U>,
    {
        RawHashSetIteratorZoneAllocator::<Policy, Params0, Params1, ZoneAllocator<T>, U>::with_ctrl(
            ctrl,
            <Self as ToSlot<U>>::to_slot(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) {}

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common }

    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common }

    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }

    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl = (*Self::common_const(this)).control();
        ctrl
    }

    #[inline]
    pub unsafe fn slot_array<U: Copy>(this: *const Self, capacity: usize) -> *mut U {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        (*Self::common_const(this)).slot_array_ctrl_t(Self::control(this), capacity) as *mut U
    }

    #[inline]
    pub unsafe fn soo_slot<U: Copy>(this: *mut Self) -> *mut U {
        return CommonFields::soo_data_mut(Self::common(this)) as *mut U;
    }

    #[inline]
    pub unsafe fn single_slot<U: Copy>(this: *mut Self) -> *mut U
    where
        Self: ToSlot<U>,
    {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::soo_enabled::<U>() {
            Self::soo_slot::<U>(this)
        } else {
            <Self as ToSlot<U>>::to_slot(Self::control(this) as *mut rt::c_void)
        }
    }

    #[inline]
    pub unsafe fn single_iterator<U: Copy>(
        this: *mut Self,
    ) -> RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
    where
        Self: ToSlot<U>,
    {
        RawHashSetIteratorZoneAllocator::<Policy, Params0, Params1, ZoneAllocator<T>, U>::with_ctrl(
            soo_control(),
            Self::single_slot::<U>(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut Params0 { &raw mut (*this).common as *mut Params0 }

    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const Params0 { &raw const (*this).common as *const Params0 }

    #[inline]
    pub unsafe fn eq_ref(this: *mut Self) -> *mut Params1 { &raw mut (*this).common as *mut Params1 }

    #[inline]
    pub unsafe fn eq_ref_const(this: *const Self) -> *const Params1 { &raw const (*this).common as *const Params1 }

    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut ZoneAllocator<i8> { &raw mut (*this).alloc_ }

    #[inline]
    pub unsafe fn get_dealloc_backing_array_fn_2() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(deallocate_backing_array_8)
    }

    #[inline]
    pub unsafe fn get_dtor_policy() -> *const DtorPolicy
    where
        Self: P,
    {
        DtorPolicy::get_ref::<RawHashSetZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>>>()
    }

    #[inline]
    pub unsafe fn get_alloc_policy() -> *const AllocPolicy
    where
        AllocPolicy: GetRef<Self>,
    {
        <AllocPolicy as GetRef<Self>>::get_ref()
    }

    #[inline]
    pub unsafe fn get_policy_functions() -> *const PolicyFunctions
    where
        Policy: Value_2<Params0, Params1, ZoneAllocator<T>>,
    {
        <Policy as Value_2<Params0, Params1, ZoneAllocator<T>>>::value().p()
    }
}

impl<Policy: Copy, Params0: Copy> raw_hash_set_3<Policy, Params0> {
    #[inline]
    pub unsafe fn soo_enabled<T: Copy>() -> bool { fits_in_soo_slot(size_of::<T>(), align_of::<T>()) }

    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }

    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }

    #[inline]
    pub unsafe fn new<const N: bool>() -> Self
    where
        CommonFields: CreateDefault<N>,
    {
        Self { common: <CommonFields as CreateDefault<N>>::create_default(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn end<T: Copy>(this: *mut Self) -> RawHashSetIteratorHash<Policy, Params0, T> {
        RawHashSetIteratorHash::<Policy, Params0, T>::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline(always)]
    pub unsafe fn equal_to<T: Copy, U: Copy, K: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *const Self,
        key: T,
        slot: *mut U,
    ) -> bool
    where
        X: Element<U, W>,
        Y: Apply<*mut EqualElement<K, V, T>, *mut W, bool, EqualElement<K, V, T>, *mut W>,
    {
        hash_policy_traits::<Policy>::apply::<*mut EqualElement<K, V, T>, *mut W, bool, Y, EqualElement<K, V, T>, *mut W>(
            &mut {
                let mut v = rt::room::<EqualElement<K, V, T>>();
                v.rhs = key;
                _ = *Self::eq_ref_const::<V>(this);
                v
            },
            common_policy_traits::<Policy>::element::<U, W, X>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn to_slot<T: Copy>(buf: *mut rt::c_void) -> *mut T { buf as *mut T }

    #[inline]
    pub unsafe fn find_or_prepare_insert<K: Copy, T: Copy>(this: *mut Self, key: *const K) -> pair<*mut T, bool>
    where
        Self: FindOrPrepareInsertSmall_3<K, T> + FindOrPrepareInsertLarge<K, T>,
    {
        if Self::is_small(this) {
            <Self as FindOrPrepareInsertSmall_3<K, T>>::find_or_prepare_insert_small(this, key)
        } else {
            <Self as FindOrPrepareInsertLarge<K, T>>::find_or_prepare_insert_large(this, *key)
        }
    }

    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot<T: Copy>(
        this: *mut Self,
        slot: *mut T,
    ) -> RawHashSetIteratorHash<Policy, Params0, T> {
        // Assume that `slot` doesn't alias `this`. Example benefit: when a caller
        // mutates an element via an iterator/reference returned by insert() or
        // operator[], the compiler can prove that the store to the slot does not
        // clobber CommonFields metadata (size, capacity, etc.) for subsequent
        // operations on the same container.
        // Example of benefitting user code:
        //   m[k1] = v;
        //   m[k2] = v;
        // With this assumption, when the first lookup hits, the second lookup
        // avoids reloading capacity after storing to `m[k1]`.
        RawHashSetIteratorHash::with_ctrl(
            insert_iterator_control(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn iterator_at_ptr<T: Copy>(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> RawHashSetIteratorHash<Policy, Params0, T> {
        RawHashSetIteratorHash::<Policy, Params0, T>::with_ctrl(
            ctrl,
            Self::to_slot::<T>(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self)
    where
        Self: Control,
    {
        <Self as Control>::control(this);
    }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common }

    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common }

    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }

    #[inline]
    pub unsafe fn slot_array<T: Copy>(this: *const Self, capacity: usize) -> *mut T
    where
        Self: Control,
    {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let object = Self::common_const(this);
        let a = <Self as Control>::control(this);
        (*object).slot_array_ctrl_t(a, capacity) as *mut T
    }

    #[inline]
    pub unsafe fn soo_slot<T: Copy>(this: *mut Self) -> *mut T {
        return CommonFields::soo_data_mut(Self::common(this)) as *mut T;
    }

    #[inline]
    pub unsafe fn single_slot<T: Copy>(this: *mut Self) -> *mut T
    where
        Self: Control,
    {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::soo_enabled::<T>() {
            Self::soo_slot::<T>(this)
        } else {
            Self::to_slot::<T>(<Self as Control>::control(this) as *mut rt::c_void)
        }
    }

    #[inline]
    pub unsafe fn single_iterator<T: Copy>(this: *mut Self) -> RawHashSetIteratorHash<Policy, Params0, T>
    where
        Self: Control,
    {
        RawHashSetIteratorHash::<Policy, Params0, T>::with_ctrl(
            soo_control(),
            Self::single_slot::<T>(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut Params0 { &raw mut (*this).common as *mut Params0 }

    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const Params0 { &raw const (*this).common as *const Params0 }

    #[inline]
    pub unsafe fn eq_ref_const<T: Copy>(this: *const Self) -> *const T { &raw const (*this).common as *const T }

    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator<i8> {
        &raw mut (*this).common as *mut allocator<i8>
    }

    #[inline]
    pub unsafe fn get_dtor_policy() -> *const DtorPolicy
    where
        Self: P,
    {
        DtorPolicy::get_ref::<raw_hash_set_3<Policy, Params0>>()
    }

    #[inline]
    pub unsafe fn get_policy_functions() -> *const PolicyFunctions
    where
        Policy: Value_4<Params0>,
    {
        <Policy as Value_4<Params0>>::value().p()
    }
}

impl<Policy: Copy, Params0: Copy, Params1: Copy> raw_hash_set_2<Policy, Params0, Params1> {
    #[inline]
    pub unsafe fn soo_enabled<T: Copy>() -> bool { fits_in_soo_slot(size_of::<T>(), align_of::<T>()) }

    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }

    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }

    #[inline]
    pub unsafe fn new<const N: bool>() -> Self
    where
        CommonFields: CreateDefault<N>,
    {
        Self { common: <CommonFields as CreateDefault<N>>::create_default(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Self: DestructorImpl,
    {
        <Self as DestructorImpl>::destructor_impl(this);
    }

    #[inline]
    pub unsafe fn end<T: Copy>(this: *mut Self) -> raw_hash_set_iterator_2<Policy, Params0, Params1, T> {
        raw_hash_set_iterator_2::<Policy, Params0, Params1, T>::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        cap
    }

    #[inline]
    pub unsafe fn clear<const N: bool, const M: u32>(this: *mut Self)
    where
        *mut CommonFields: SingleSlotAddress<N> + DecrementSmallSize<N>,
        AllocPolicyP<M, 8, M>: KP,
        Self: GetDestroySlotFn_4,
    {
        clear::<N>(
            Self::common(this),
            Self::get_alloc_policy::<M>(),
            <Self as GetDestroySlotFn_4>::get_destroy_slot_fn(),
        );
    }

    #[inline]
    pub unsafe fn find<K: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        key: *const K,
    ) -> raw_hash_set_iterator_2<Policy, Params0, Params1, T>
    where
        Policy: Element<T, U>,
        V: Apply<EqualElement<K, Params1>, *mut U, bool, EqualElement<K, Params1>, *mut U>,
        Self: HashOf<K>,
    {
        if Self::is_small(this) {
            return Self::find_small::<K, T, U, V>(this, key);
        }
        Self::find_large::<K, T, U, V>(this, *key)
    }

    #[inline(always)]
    pub unsafe fn find_small<K: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        key: *const K,
    ) -> raw_hash_set_iterator_2<Policy, Params0, Params1, T>
    where
        Policy: Element<T, U>,
        V: Apply<EqualElement<K, Params1>, *mut U, bool, EqualElement<K, Params1>, *mut U>,
    {
        if Self::empty_when_small(this)
            || !{
                let a = Self::single_slot::<T>(this);
                Self::equal_to::<K, T, U, V>(this, *key, a)
            }
        {
            Self::end::<T>(this)
        } else {
            Self::single_iterator::<T>(this)
        }
    }

    #[inline]
    pub unsafe fn find_large<K: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        key: K,
    ) -> raw_hash_set_iterator_2<Policy, Params0, Params1, T>
    where
        Self: HashOf<K>,
        Policy: Element<T, U>,
        V: Apply<EqualElement<K, Params1>, *mut U, bool, EqualElement<K, Params1>, *mut U>,
    {
        Self::prefetch_heap_block(this);
        let hash = <Self as HashOf<K>>::hash_of(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<T>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq::offset(&raw const seq)));
            prefetch_to_local_cache(slot_array.add(probe_seq::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_ = g.match_(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq::offset_with_i(&raw const seq, match_.deref() as usize);
                    if Self::equal_to::<K, T, U, V>(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<T>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*<BitMask<u32, 16>>::inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.mask_empty().to_bool() {
                return Self::end::<T>(this);
            }
            probe_seq::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn equal_to<K: Copy, T: Copy, U: Copy, V: Copy>(this: *const Self, key: K, slot: *mut T) -> bool
    where
        Policy: Element<T, U>,
        V: Apply<EqualElement<K, Params1>, *mut U, bool, EqualElement<K, Params1>, *mut U>,
    {
        hash_policy_traits::<Policy>::apply::<EqualElement<K, Params1>, *mut U, bool, V, EqualElement<K, Params1>, *mut U>(
            {
                let mut v = rt::room::<EqualElement<K, Params1>>();
                v.rhs = key;
                _ = *Self::eq_ref_const(this);
                v
            },
            common_policy_traits::<Policy>::element::<T, U, Policy>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn to_slot<T: Copy>(buf: *mut rt::c_void) -> *mut T { buf as *mut T }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large<K: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        key: K,
    ) -> pair<*mut T, bool>
    where
        Self: HashOf<K>,
        Policy: Element<T, U> + Value_3<Params0, Params1>,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, K, false, 8>, HashKey<Params0, K, false, 8>>,
        V: Apply<EqualElement<K, Params1>, *mut U, bool, EqualElement<K, Params1>, *mut U>,
    {
        Self::prefetch_heap_block(this);
        let hash = <Self as HashOf<K>>::hash_of(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<T>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq::offset(&raw const seq)));
            prefetch_to_local_cache(slot_array.add(probe_seq::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.match_(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq::offset_with_i(&raw const seq, match_.deref() as usize));
                    if Self::equal_to::<K, T, U, V>(this, key, slot) {
                        return pair::with_u1(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.mask_empty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq::offset(&raw const seq);
                let slot: *mut rt::c_void = if swisstable_generations_enabled() {
                    prepare_insert_large_generations_enabled(
                        Self::common(this),
                        Self::get_policy_functions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        FunctionRef_4::new::<*mut HashKey<Params0, K, false, 8>, HashKey<Params0, K, false, 8>>(&mut {
                            let mut v = rt::room::<HashKey<Params0, K, false, 8>>();
                            _ = *Self::hash_ref(this);
                            v.key = key;
                            v
                        }),
                    )
                } else {
                    prepare_insert_large(
                        Self::common(this),
                        Self::get_policy_functions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::with_u1(Self::to_slot::<T>(slot), true);
            }
            probe_seq::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert<K: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        key: *const K,
    ) -> pair<*mut T, bool>
    where
        Self: FindOrPrepareInsertSmall_4<K, T> + HashOf<K>,
        Policy: Element<T, U> + Value_3<Params0, Params1>,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, K, false, 8>, HashKey<Params0, K, false, 8>>,
        V: Apply<EqualElement<K, Params1>, *mut U, bool, EqualElement<K, Params1>, *mut U>,
    {
        if Self::is_small(this) {
            <Self as FindOrPrepareInsertSmall_4<K, T>>::find_or_prepare_insert_small(this, key)
        } else {
            Self::find_or_prepare_insert_large::<K, T, U, V>(this, *key)
        }
    }

    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot<T: Copy>(
        this: *mut Self,
        slot: *mut T,
    ) -> raw_hash_set_iterator_2<Policy, Params0, Params1, T> {
        // Assume that `slot` doesn't alias `this`. Example benefit: when a caller
        // mutates an element via an iterator/reference returned by insert() or
        // operator[], the compiler can prove that the store to the slot does not
        // clobber CommonFields metadata (size, capacity, etc.) for subsequent
        // operations on the same container.
        // Example of benefitting user code:
        //   m[k1] = v;
        //   m[k2] = v;
        // With this assumption, when the first lookup hits, the second lookup
        // avoids reloading capacity after storing to `m[k1]`.
        raw_hash_set_iterator_2::with_ctrl(
            insert_iterator_control(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn iterator_at_ptr<T: Copy>(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> raw_hash_set_iterator_2<Policy, Params0, Params1, T> {
        raw_hash_set_iterator_2::<Policy, Params0, Params1, T>::with_ctrl(
            ctrl,
            Self::to_slot::<T>(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this); }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common }

    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common }

    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }

    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl = (*Self::common_const(this)).control();
        // Assume that the control bytes don't alias `this`. Example benefit: when
        // a caller mutates an element via an iterator returned by find(), the
        // compiler can now prove that the store to the slot does not clobber
        // CommonFields metadata (size, capacity, etc.).
        // Example of benefitting user code:
        //   if (auto it = m.find(k1); it != m.end()) it->second = v;
        //   if (auto it = m.find(k2); it != m.end()) it->second = v;
        // With this assumption, the second lookup avoids reloading capacity.
        // Note: for custom allocators, `this` may be part of the same allocation
        // as the control bytes so we cannot make this assumption.
        // Note: we could move this assumption into CommonFields::control()
        // if we template the type-erased functions on whether the allocator is
        // default or not, but it adds a lot of complexity, and we can avoid
        // reloads in raw_hash_set.cc functions in other ways.
        ctrl
    }

    #[inline]
    pub unsafe fn slot_array<T: Copy>(this: *const Self, capacity: usize) -> *mut T {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let object = Self::common_const(this);
        let a = Self::control(this);
        (*object).slot_array_ctrl_t(a, capacity) as *mut T
    }

    #[inline]
    pub unsafe fn soo_slot<T: Copy>(this: *mut Self) -> *mut T {
        return CommonFields::soo_data_mut(Self::common(this)) as *mut T;
    }

    #[inline]
    pub unsafe fn single_slot<T: Copy>(this: *mut Self) -> *mut T {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::soo_enabled::<T>() {
            Self::soo_slot::<T>(this)
        } else {
            Self::to_slot::<T>(Self::control(this) as *mut rt::c_void)
        }
    }

    #[inline]
    pub unsafe fn single_iterator<T: Copy>(this: *mut Self) -> raw_hash_set_iterator_2<Policy, Params0, Params1, T> {
        raw_hash_set_iterator_2::<Policy, Params0, Params1, T>::with_ctrl(
            soo_control(),
            Self::single_slot::<T>(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut Params0 { &raw mut (*this).common as *mut Params0 }

    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const Params0 { &raw const (*this).common as *const Params0 }

    #[inline]
    pub unsafe fn eq_ref_const(this: *const Self) -> *const Params1 { &raw const (*this).common as *const Params1 }

    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator<i8> {
        &raw mut (*this).common as *mut allocator<i8>
    }

    #[inline]
    pub unsafe fn get_alloc_policy<const N: u32>() -> *const AllocPolicy
    where
        AllocPolicyP<N, 8, N>: KP,
    {
        AllocPolicy::get_normal_ref::<N>()
    }

    #[inline]
    pub unsafe fn get_policy_functions() -> *const PolicyFunctions
    where
        Policy: Value_3<Params0, Params1>,
    {
        <Policy as Value_3<Params0, Params1>>::value().p()
    }
}

impl<T: Copy> raw_hash_set<FlatHashSetPolicy<T>> {
    #[inline]
    pub unsafe fn construct_with_reservation_size<U: Copy, V: Copy, const N: bool>(
        this: *mut Self,
        reservation_size: usize,
        hash: U,
        eq: V,
        alloc_: allocator<T>,
    ) where
        CommonFields: CreateDefault<N>,
        FlatHashSetPolicy<T>: Value,
    {
        (*this).common = <CommonFields as CreateDefault<N>>::create_default();
        _ = allocator::<i8>::new::<T>(alloc_);
        if reservation_size > Self::default_capacity::<T>() {
            reserve_table_to_fit_new_size(Self::common(this), Self::get_policy_functions(), reservation_size);
        }
    }

    #[inline]
    pub unsafe fn construct_with_first<U: Copy, V: Copy, W: Copy, const N: bool>(
        this: *mut Self,
        first: __wrap_iter<U>,
        last: __wrap_iter<U>,
        reservation_size: usize,
        hash: V,
        eq: W,
        alloc_: allocator<T>,
    ) where
        CommonFields: CreateDefault<N>,
        FlatHashSetPolicy<T>: Value,
        __wrap_iter<U>: Sub<U>,
        Self: InsertRange<__wrap_iter<U>>,
    {
        Self::construct_with_reservation_size::<V, W, N>(
            this,
            select_reservation_size_for_iter_range::<U>(first, last, reservation_size),
            hash,
            eq,
            alloc_,
        );
        Self::insert_with_last::<__wrap_iter<U>>(this, first, last);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) { Self::destructor_impl_4(this); }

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
    pub unsafe fn insert<T_2: Copy>(
        this: *mut Self,
        value: *const T_2,
    ) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<T>, T>, bool>
    where
        Self: FindOrPrepareInsert<T_2, T, (), ()> + Construct<T, T_2, *const T_2>,
    {
        Self::emplace_2::<*const T_2, T, FlatHashSetPolicy<T>, *const T_2>(this, value)
    }

    /// This overload kicks in when the argument is an rvalue of init_type. Its
    /// purpose is to handle brace-init-list arguments.
    ///
    ///   flat_hash_map<std::string, int> s;
    ///   s.insert({"abc", 42});
    #[inline]
    pub unsafe fn insert_2(this: *mut Self, mut value: T) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<T>, T>, bool>
    where
        Self: FindOrPrepareInsert<T, T, (), ()> + Construct<T, T, T>,
    {
        Self::emplace_move::<(), ()>(this, &raw mut value)
    }

    #[inline]
    pub unsafe fn insert_with_last<InputIt: Copy>(this: *mut Self, first: InputIt, last: InputIt)
    where
        Self: InsertRange<InputIt>,
    {
        <Self as InsertRange<InputIt>>::insert_range(this, first, last);
    }

    #[inline]
    pub unsafe fn count<K: Copy, U: Copy, V: Copy, W: Copy>(this: *const Self, key: *const K) -> usize
    where
        Self: EqualTo<K, T, K, U, V>,
        HashElement<W, true, 0>: container_memory::Call<K, K>,
    {
        (if Self::contains::<K, T, U, V, W>(this, key) { 1i32 } else { 0i32 }) as usize
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find_const_string(
        this: *const Self,
        key: *const basic_string<i8>,
    ) -> raw_hash_set_const_iterator<FlatHashSetPolicy<T>, T>
    where
        Self: EqualTo<*const basic_string<i8>, T, basic_string<i8>, (), ()>,
        EqualElementStringView: DecomposeValue<*mut T, bool, EqualElementStringView, *mut T>,
    {
        raw_hash_set_const_iterator::<FlatHashSetPolicy<T>, T>::new(Self::find_string::<T, T, FlatHashSetPolicy<T>>(
            this as *mut Self,
            key,
        ))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn contains_string(this: *const Self, key: *const basic_string<i8>) -> bool
    where
        Self: EqualTo<*const basic_string<i8>, T, basic_string<i8>, (), ()>,
        EqualElementStringView: DecomposeValue<*mut T, bool, EqualElementStringView, *mut T>,
    {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::find_const_string(this, key).unchecked_equals(Self::end_const::<T>(this))
    }

    #[inline]
    pub unsafe fn construct_ptr<Args0: Copy>(this: *mut Self, slot: *mut T, args: T) {
        let mut alloc_ = allocator::<T>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<T>>::construct::<allocator<T>, T, T, FlatHashSetPolicy<T>, Args0>(
            &raw mut alloc_,
            slot,
            args,
        );
    }

    #[inline]
    pub unsafe fn transfer(this: *mut Self, to: *mut T, from: *mut T) {
        let mut alloc_ = allocator::<T>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<T>>::transfer_ptr::<allocator<T>>(&raw mut alloc_, to, from);
    }

    #[inline]
    pub unsafe fn transfer_ptr(this: *mut Self, to: *mut T, from: *mut T)
    where
        common_policy_traits<FlatHashSetPolicy<T>>: TransferImpl<T, allocator<T>>,
    {
        let mut alloc_ = allocator::<T>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<T>>::transfer_allocator_ptr(&raw mut alloc_, to, from);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destructor_impl_4(this: *mut Self) {
        if swisstable_generations_enabled() && Self::maybe_invalid_capacity(this).is_moved_from() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits::<FlatHashSetPolicy<T>>::destroy_is_trivial_allocator()
                || Self::empty_when_small(this))
        {
            return;
        }
        destruct::<true>(Self::common(this), Self::get_dtor_policy::<8, 8>());
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr_ptr<U: Copy>(this: *const Self, slot: *mut T) -> usize
    where
        HashElement<U, true, 0>: container_memory::Call_3<*const T, T, usize, *mut T, (), ()>,
    {
        hash_policy_traits::<FlatHashSetPolicy<T>>::apply_flat_hash_set_policy::<
            HashElement<U, true, 0>,
            usize,
            *mut T,
            (),
            (),
            (),
        >(
            &mut HashElement::<U, true, 0>::new(
                *Self::hash_ref_const::<U>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicy<T>>::element::<T, T, FlatHashSetPolicy<T>>(slot),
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
    pub unsafe fn emplace_at_3<U: Copy, Args0: Copy>(this: *mut Self, slot: *mut T, args: U)
    where
        Self: Construct<T, U, Args0>,
    {
        <Self as Construct<T, U, Args0>>::construct(this, slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Params0: Copy, Params1: Copy>
    RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        Self: P,
    {
        Self::destructor_impl_2(this);
    }

    #[inline]
    pub unsafe fn insert_move(
        this: *mut Self,
        value: *mut pair<T, U>,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            Params0,
            Params1,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
        bool,
    >
    where
        RawHashSetEmplaceDecomposableZoneAllocator<
            FlatHashMapPolicy<T, U>,
            Params0,
            Params1,
            ZoneAllocator<pair<T, U>>,
        >: container_memory::Call_2<
                *const T,
                *mut T,
                U,
                pair<
                    RawHashSetIteratorZoneAllocator<
                        FlatHashMapPolicy<T, U>,
                        Params0,
                        Params1,
                        ZoneAllocator<pair<T, U>>,
                        map_slot_type<T, U>,
                    >,
                    bool,
                >,
                T,
                T,
                U,
            >,
    {
        Self::emplace_2::<*mut pair<T, U>, map_slot_type<T, U>, FlatHashMapPolicyBase, pair<T, U>>(this, value)
    }

    #[inline]
    pub unsafe fn emplace<Args1: Copy>(
        this: *mut Self,
        args: *mut T,
        args_2: *mut U,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            Params0,
            Params1,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
        bool,
    >
    where
        RawHashSetEmplaceDecomposableZoneAllocator<
            FlatHashMapPolicy<T, U>,
            Params0,
            Params1,
            ZoneAllocator<pair<T, U>>,
        >: container_memory::Call_2<
                *const T,
                *mut T,
                U,
                pair<
                    RawHashSetIteratorZoneAllocator<
                        FlatHashMapPolicy<T, U>,
                        Params0,
                        Params1,
                        ZoneAllocator<pair<T, U>>,
                        map_slot_type<T, U>,
                    >,
                    bool,
                >,
                T,
                *mut T,
                Args1,
            >,
    {
        hash_policy_traits::<FlatHashMapPolicy<T, U>>::apply_emplace_decomposable::<
            RawHashSetEmplaceDecomposableZoneAllocator<
                FlatHashMapPolicy<T, U>,
                Params0,
                Params1,
                ZoneAllocator<pair<T, U>>,
            >,
            *mut T,
            U,
            RawHashSetIteratorZoneAllocator<
                FlatHashMapPolicy<T, U>,
                Params0,
                Params1,
                ZoneAllocator<pair<T, U>>,
                map_slot_type<T, U>,
            >,
            *mut T,
            Args1,
        >(
            &mut RawHashSetEmplaceDecomposableZoneAllocator::<
                FlatHashMapPolicy<T, U>,
                Params0,
                Params1,
                ZoneAllocator<pair<T, U>>,
            > {
                s: this,
                _of: std::marker::PhantomData,
            },
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn construct_ptr_2<V: Copy, W: Copy, Args0: Copy, Args1: Copy>(
        this: *mut Self,
        slot: *mut map_slot_type<T, U>,
        args: V,
        args_3: *mut W,
    ) where
        map_slot_policy<T, U>: container_memory::Construct<ZoneAllocator<pair<T, U>>, T, U, V, W, Args0, Args1>,
    {
        let mut alloc_ = ZoneAllocator::<pair<T, U>>::from_other::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, U>>::construct_2::<ZoneAllocator<pair<T, U>>, V, W, Args0, Args1>(
            &raw mut alloc_,
            slot,
            args,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn construct_ptr_piecewise_construct_t<V: Copy>(
        this: *mut Self,
        slot: *mut map_slot_type<T, U>,
        args: *const piecewise_construct_t,
        args_3: *mut tuple<V>,
        args_4: *mut tuple_5,
    ) where
        allocator_traits<ZoneAllocator<pair<T, U>>>: memory::Construct_2<
                *mut ZoneAllocator<pair<T, U>>,
                pair<T, U>,
                piecewise_construct_t,
                tuple<V>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<V>,
                tuple_5,
            > + memory::Construct_2<
                *mut ZoneAllocator<pair<T, U>>,
                pair<T, U>,
                piecewise_construct_t,
                tuple<V>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<V>,
                tuple_5,
            >,
    {
        let mut alloc_ = ZoneAllocator::<pair<T, U>>::from_other::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, U>>::construct_tuple::<
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
            *const piecewise_construct_t,
            *mut tuple<V>,
            *mut tuple_5,
            FlatHashMapPolicy<T, U>,
            V,
            tuple_5,
        >(&raw mut alloc_, slot, args, args_3, args_4);
    }

    #[inline]
    pub unsafe fn construct_ptr_move<Args1: Copy, Args0: Copy>(
        this: *mut Self,
        slot: *mut map_slot_type<T, U>,
        args: *mut T,
        args_3: *mut Args1,
    ) where
        allocator_traits<ZoneAllocator<pair<T, U>>>: memory::Construct<*mut ZoneAllocator<pair<T, U>>, pair<T, U>, T, *mut Args1, Args0, Args1>
            + memory::Construct<*mut ZoneAllocator<pair<T, U>>, pair<T, U>, T, *mut Args1, Args0, Args1>,
    {
        let mut alloc_ = ZoneAllocator::<pair<T, U>>::from_other::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, U>>::construct_pair_zone_allocator::<Args1, Args0>(
            &raw mut alloc_,
            slot,
            args,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn transfer(this: *mut Self, to: *mut map_slot_type<T, U>, from: *mut map_slot_type<T, U>) {
        let mut alloc_ = ZoneAllocator::<pair<T, U>>::from_other::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, U>>::transfer::<
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
            FlatHashMapPolicy<T, U>,
            true,
        >(&raw mut alloc_, to, from);
    }

    #[inline]
    pub unsafe fn transfer_map_slot_type_ptr(
        this: *mut Self,
        to: *mut map_slot_type<T, U>,
        from: *mut map_slot_type<T, U>,
    ) where
        pair<T, U>: json_parser::ConstructCopy<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + json_parser::ConstructCopy<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        let mut alloc_ = ZoneAllocator::<pair<T, U>>::from_other::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, U>>::transfer_pair_zone_allocator_ptr(&raw mut alloc_, to, from);
    }

    #[inline]
    pub unsafe fn transfer_map_slot_type_ptr_2(
        this: *mut Self,
        to: *mut map_slot_type<T, U>,
        from: *mut map_slot_type<T, U>,
    ) {
        let mut alloc_ = ZoneAllocator::<pair<T, U>>::from_other::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, U>>::transfer::<
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
            FlatHashMapPolicy<T, U>,
            false,
        >(&raw mut alloc_, to, from);
    }

    #[inline]
    pub unsafe fn destructor_impl_2(this: *mut Self)
    where
        Self: P,
    {
        if swisstable_generations_enabled() && Self::maybe_invalid_capacity(this).is_moved_from() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        destruct_with_dealloc_and_alloc_no_soo_enabled(
            Self::common(this),
            Self::get_dtor_policy(),
            Self::get_dealloc_backing_array_fn_2(),
            Self::char_alloc_ref(this) as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn emplace_at<V: Copy, W: Copy, Args0: Copy, Args1: Copy>(
        this: *mut Self,
        slot: *mut map_slot_type<T, U>,
        args: V,
        args_3: *mut W,
    ) where
        map_slot_policy<T, U>: container_memory::Construct<ZoneAllocator<pair<T, U>>, T, U, V, W, Args0, Args1>,
    {
        Self::construct_ptr_2::<V, W, Args0, Args1>(this, slot, args, args_3);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn emplace_at_piecewise_construct_t<V: Copy>(
        this: *mut Self,
        slot: *mut map_slot_type<T, U>,
        args: *const piecewise_construct_t,
        args_3: *mut tuple<V>,
        args_4: *mut tuple_5,
    ) where
        allocator_traits<ZoneAllocator<pair<T, U>>>: memory::Construct_2<
                *mut ZoneAllocator<pair<T, U>>,
                pair<T, U>,
                piecewise_construct_t,
                tuple<V>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<V>,
                tuple_5,
            > + memory::Construct_2<
                *mut ZoneAllocator<pair<T, U>>,
                pair<T, U>,
                piecewise_construct_t,
                tuple<V>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<V>,
                tuple_5,
            >,
    {
        Self::construct_ptr_piecewise_construct_t::<V>(this, slot, args, args_3, args_4);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn emplace_at_move<Args1: Copy, Args0: Copy>(
        this: *mut Self,
        slot: *mut map_slot_type<T, U>,
        args: *mut T,
        args_3: *mut Args1,
    ) where
        allocator_traits<ZoneAllocator<pair<T, U>>>: memory::Construct<*mut ZoneAllocator<pair<T, U>>, pair<T, U>, T, *mut Args1, Args0, Args1>
            + memory::Construct<*mut ZoneAllocator<pair<T, U>>, pair<T, U>, T, *mut Args1, Args0, Args1>,
    {
        Self::construct_ptr_move::<Args1, Args0>(this, slot, args, args_3);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    /// For use in raw_hash_map and friend functions.
    #[inline]
    pub unsafe fn unchecked_deref(
        it: RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            Params0,
            Params1,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
    ) -> *mut pair<T, U> {
        it.unchecked_deref()
    }

    #[inline]
    pub unsafe fn unchecked_equals(
        a: RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            Params0,
            Params1,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
        b: RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            Params0,
            Params1,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
    ) -> bool {
        a.unchecked_equals(b)
    }
}

impl<T: Copy, U: Copy, Params0: Copy> raw_hash_set_3<FlatHashMapPolicy<*mut T, U>, Params0> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        Self: GetDtorPolicy,
    {
        Self::destructor_impl(this);
    }

    #[inline]
    pub unsafe fn begin(
        this: *mut Self,
    ) -> RawHashSetIteratorHash<FlatHashMapPolicy<*mut T, U>, Params0, map_slot_type<*mut T, U>> {
        if Self::empty(this) {
            return Self::end::<map_slot_type<*mut T, U>>(this);
        }
        if Self::is_small(this) {
            return Self::single_iterator::<map_slot_type<*mut T, U>>(this);
        }
        let mut it =
            RawHashSetIteratorHash::<FlatHashMapPolicy<*mut T, U>, Params0, map_slot_type<*mut T, U>>::with_ctrl(
                Self::control_2(this),
                Self::slot_array::<map_slot_type<*mut T, U>>(this, Self::capacity(this)),
                (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
            );
        RawHashSetIteratorHash::<FlatHashMapPolicy<*mut T, U>, Params0, map_slot_type<*mut T, U>>::skip_empty_or_deleted(&raw mut it);
        it
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let size = (*Self::common_const(this)).size();
        size
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        cap
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn clear(this: *mut Self)
    where
        Self: GetDestroySlotFn_3,
    {
        clear::<false>(
            Self::common(this),
            Self::get_alloc_policy(),
            <Self as GetDestroySlotFn_3>::get_destroy_slot_fn(),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find(
        this: *mut Self,
        key: *const *mut T,
    ) -> RawHashSetIteratorHash<FlatHashMapPolicy<*mut T, U>, Params0, map_slot_type<*mut T, U>>
    where
        EqualElement<*mut T, HashEqEq<*mut T>>:
            container_memory::Call_2<*mut T, *const *mut T, U, bool, *mut T, *const *mut T, *mut U>,
        Self: HashOf_2<*mut T, *mut T>,
    {
        if Self::is_small(this) {
            return Self::find_small(this, key);
        }
        Self::find_large(this, *key)
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn find_small(
        this: *mut Self,
        key: *const *mut T,
    ) -> RawHashSetIteratorHash<FlatHashMapPolicy<*mut T, U>, Params0, map_slot_type<*mut T, U>>
    where
        EqualElement<*mut T, HashEqEq<*mut T>>:
            container_memory::Call_2<*mut T, *const *mut T, U, bool, *mut T, *const *mut T, *mut U>,
    {
        if Self::empty_when_small(this)
            || !{
                let a = Self::single_slot::<map_slot_type<*mut T, U>>(this);
                Self::equal_to::<
                    *mut T,
                    map_slot_type<*mut T, U>,
                    *mut T,
                    HashEqEq<*mut T>,
                    pair<*mut T, U>,
                    FlatHashMapPolicy<*mut T, U>,
                    FlatHashMapPolicyBase,
                >(this, *key, a)
            }
        {
            Self::end::<map_slot_type<*mut T, U>>(this)
        } else {
            Self::single_iterator::<map_slot_type<*mut T, U>>(this)
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find_large(
        this: *mut Self,
        key: *mut T,
    ) -> RawHashSetIteratorHash<FlatHashMapPolicy<*mut T, U>, Params0, map_slot_type<*mut T, U>>
    where
        Self: HashOf_2<*mut T, *mut T>,
        EqualElement<*mut T, HashEqEq<*mut T>>:
            container_memory::Call_2<*mut T, *const *mut T, U, bool, *mut T, *const *mut T, *mut U>,
    {
        Self::prefetch_heap_block(this);
        let hash = <Self as HashOf_2<*mut T, *mut T>>::hash_of(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = Self::control_2(this);
        let slot_array = Self::slot_array::<map_slot_type<*mut T, U>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq::offset(&raw const seq)));
            prefetch_to_local_cache(slot_array.add(probe_seq::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_ = g.match_(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq::offset_with_i(&raw const seq, match_.deref() as usize);
                    if Self::equal_to::<
                        *mut T,
                        map_slot_type<*mut T, U>,
                        *mut T,
                        HashEqEq<*mut T>,
                        pair<*mut T, U>,
                        FlatHashMapPolicy<*mut T, U>,
                        FlatHashMapPolicyBase,
                    >(this, key, slot_array.add(offset))
                    {
                        return Self::iterator_at_ptr::<map_slot_type<*mut T, U>>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*<BitMask<u32, 16>>::inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.mask_empty().to_bool() {
                return Self::end::<map_slot_type<*mut T, U>>(this);
            }
            probe_seq::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self)
    where
        Self: GetDtorPolicy,
    {
        if swisstable_generations_enabled() && Self::maybe_invalid_capacity(this).is_moved_from() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        destruct::<false>(Self::common(this), <Self as GetDtorPolicy>::get_dtor_policy());
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find_or_prepare_insert_large(
        this: *mut Self,
        key: *mut T,
    ) -> pair<*mut map_slot_type<*mut T, U>, bool>
    where
        Self: HashOf_2<*mut T, *mut T>,
        EqualElement<*mut T, HashEqEq<*mut T>>:
            container_memory::Call_2<*mut T, *const *mut T, U, bool, *mut T, *const *mut T, *mut U>,
        FlatHashMapPolicy<*mut T, U>: Value_4<Params0>,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, *mut T, false, 8>, HashKey<Params0, *mut T, false, 8>>,
    {
        Self::prefetch_heap_block(this);
        let hash = <Self as HashOf_2<*mut T, *mut T>>::hash_of(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = Self::control_2(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<map_slot_type<*mut T, U>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq::offset(&raw const seq)));
            prefetch_to_local_cache(slot_array.add(probe_seq::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.match_(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq::offset_with_i(&raw const seq, match_.deref() as usize));
                    if Self::equal_to::<
                        *mut T,
                        map_slot_type<*mut T, U>,
                        *mut T,
                        HashEqEq<*mut T>,
                        pair<*mut T, U>,
                        FlatHashMapPolicy<*mut T, U>,
                        FlatHashMapPolicyBase,
                    >(this, key, slot)
                    {
                        return pair::with_u1(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.mask_empty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq::offset(&raw const seq);
                let slot: *mut rt::c_void = if swisstable_generations_enabled() {
                    prepare_insert_large_generations_enabled(
                        Self::common(this),
                        Self::get_policy_functions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        FunctionRef_4::new::<*mut HashKey<Params0, *mut T, false, 8>, HashKey<Params0, *mut T, false, 8>>(
                            &mut {
                                let mut v = rt::room::<HashKey<Params0, *mut T, false, 8>>();
                                _ = *Self::hash_ref(this);
                                v.key = key;
                                v
                            },
                        ),
                    )
                } else {
                    prepare_insert_large(
                        Self::common(this),
                        Self::get_policy_functions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::with_u1(Self::to_slot::<map_slot_type<*mut T, U>>(slot), true);
            }
            probe_seq::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn control_2(this: *const Self) -> *mut ctrl_t {
        let ctrl = (*Self::common_const(this)).control();
        // Assume that the control bytes don't alias `this`. Example benefit: when
        // a caller mutates an element via an iterator returned by find(), the
        // compiler can now prove that the store to the slot does not clobber
        // CommonFields metadata (size, capacity, etc.).
        // Example of benefitting user code:
        //   if (auto it = m.find(k1); it != m.end()) it->second = v;
        //   if (auto it = m.find(k2); it != m.end()) it->second = v;
        // With this assumption, the second lookup avoids reloading capacity.
        // Note: for custom allocators, `this` may be part of the same allocation
        // as the control bytes so we cannot make this assumption.
        // Note: we could move this assumption into CommonFields::control()
        // if we template the type-erased functions on whether the allocator is
        // default or not, but it adds a lot of complexity, and we can avoid
        // reloads in raw_hash_set.cc functions in other ways.
        ctrl
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn get_alloc_policy() -> *const AllocPolicy { AllocPolicy::get_normal_ref::<16>() }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, T: Copy, U: Copy> RawHashSetZoneAllocator<Policy, Hash<T>, equal_to<T>, ZoneAllocator<U>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Self: P,
    {
        Self::destructor_impl(this);
    }

    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self)
    where
        Self: P,
    {
        if swisstable_generations_enabled() && Self::maybe_invalid_capacity(this).is_moved_from() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits::<Policy>::destroy_is_trivial() || Self::empty_when_small(this))
        {
            return;
        }
        destruct_with_dealloc_and_alloc_soo_enabled(
            Self::common(this),
            Self::get_dtor_policy(),
            Self::get_dealloc_backing_array_fn(),
            Self::char_alloc_ref(this) as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(deallocate_backing_array_4_i8_zone_allocator)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    RawHashSetZoneAllocator<FlatHashSetPolicy<*mut T>, HashEqHash<*mut T>, HashEqEq<*mut T>, ZoneAllocator<*mut T>>
{
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        Self: P,
    {
        Self::destructor_impl_3(this);
    }

    #[inline]
    pub unsafe fn destructor_impl_3(this: *mut Self)
    where
        Self: P,
    {
        if swisstable_generations_enabled() && Self::maybe_invalid_capacity(this).is_moved_from() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits::<FlatHashSetPolicy<*mut T>>::destroy_is_trivial() || Self::empty_when_small(this))
        {
            return;
        }
        destruct_with_dealloc_and_alloc_soo_enabled(
            Self::common(this),
            Self::get_dtor_policy(),
            Self::get_dealloc_backing_array_fn_2(),
            Self::char_alloc_ref(this) as *mut rt::c_void,
        );
    }
}

impl<Policy: Copy, T: Copy> raw_hash_set_3<Policy, hash<T>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Self: P,
    {
        Self::destructor_impl_2(this);
    }

    #[inline]
    pub unsafe fn capacity_2(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        cap
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn destroy_with_slot<U: Copy>(this: *mut Self, slot: *mut *mut U)
    where
        Policy: DeleteElement<U, allocator<U>>,
    {
        let mut alloc_: allocator<U> = allocator::<U>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<Policy>::destroy_allocator::<U>(&raw mut alloc_, slot);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn transfer<U: Copy>(this: *mut Self, to: *mut *mut U, from: *mut *mut U) {
        let mut alloc_: allocator<U> = allocator::<U>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<Policy>::transfer::<allocator<U>, *mut U, node_slot_policy<*mut U, Policy>, false>(
            &raw mut alloc_,
            to,
            from,
        );
    }

    #[inline]
    pub unsafe fn should_sample_soo(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn destructor_impl_2(this: *mut Self)
    where
        Self: P,
    {
        if swisstable_generations_enabled() && Self::maybe_invalid_capacity(this).is_moved_from() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits::<Policy>::destroy_is_trivial() || Self::empty_when_small(this))
        {
            return;
        }
        destruct::<true>(Self::common(this), Self::get_dtor_policy());
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr<U: Copy, V: Copy, W: Copy, X: Copy>(this: *const Self, slot: *mut U) -> usize
    where
        W: Apply<*mut HashElement<hash<T>, false, 8>, *mut V, usize, HashElement<hash<T>, false, 8>, *mut V>,
        X: Element<U, V>,
    {
        hash_policy_traits::<Policy>::apply::<
            *mut HashElement<hash<T>, false, 8>,
            *mut V,
            usize,
            W,
            HashElement<hash<T>, false, 8>,
            *mut V,
        >(
            &mut HashElement::<hash<T>, false, 8>::new_2(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<Policy>::element::<U, V, X>(slot),
        )
    }

    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        // Assume that the control bytes don't alias `this`. Example benefit: when
        // a caller mutates an element via an iterator returned by find(), the
        // compiler can now prove that the store to the slot does not clobber
        // CommonFields metadata (size, capacity, etc.).
        // Example of benefitting user code:
        //   if (auto it = m.find(k1); it != m.end()) it->second = v;
        //   if (auto it = m.find(k2); it != m.end()) it->second = v;
        // With this assumption, the second lookup avoids reloading capacity.
        // Note: for custom allocators, `this` may be part of the same allocation
        // as the control bytes so we cannot make this assumption.
        // Note: we could move this assumption into CommonFields::control()
        // if we template the type-erased functions on whether the allocator is
        // default or not, but it adds a lot of complexity, and we can avoid
        // reloads in raw_hash_set.cc functions in other ways.
        ctrl
    }
}

impl<T: Copy, Params0: Copy, Params1: Copy> raw_hash_set_2<FlatHashSetPolicy<T>, Params0, Params1> {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> raw_hash_set_iterator_2<FlatHashSetPolicy<T>, Params0, Params1, T> {
        if Self::empty(this) {
            return Self::end::<T>(this);
        }
        if Self::is_small(this) {
            return Self::single_iterator::<T>(this);
        }
        let mut it = raw_hash_set_iterator_2::<FlatHashSetPolicy<T>, Params0, Params1, T>::with_ctrl(
            Self::control(this),
            Self::slot_array::<T>(this, Self::capacity(this)),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        );
        raw_hash_set_iterator_2::<FlatHashSetPolicy<T>, Params0, Params1, T>::skip_empty_or_deleted(&raw mut it);
        it
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let size = (*Self::common_const(this)).size();
        size
    }

    #[inline]
    pub unsafe fn insert_value(
        this: *mut Self,
        mut value: T,
    ) -> pair<raw_hash_set_iterator_2<FlatHashSetPolicy<T>, Params0, Params1, T>, bool>
    where
        Self: FindOrPrepareInsertSoo_3<T, T> + HashOf<T> + Construct_2<T, T, T>,
        FlatHashSetPolicy<T>: Value_3<Params0, Params1>,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, T, false, 8>, HashKey<Params0, T, false, 8>>,
        EqualElement<T, Params1>: DecomposeValue<*mut T, bool, EqualElement<T, Params1>, *mut T>,
    {
        Self::emplace::<T>(this, &raw mut value)
    }

    #[inline]
    pub unsafe fn emplace<Args0: Copy>(
        this: *mut Self,
        args: *mut T,
    ) -> pair<raw_hash_set_iterator_2<FlatHashSetPolicy<T>, Params0, Params1, T>, bool>
    where
        Self: FindOrPrepareInsertSoo_3<T, T> + HashOf<T> + Construct_2<T, T, Args0>,
        FlatHashSetPolicy<T>: Value_3<Params0, Params1>,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, T, false, 8>, HashKey<Params0, T, false, 8>>,
        EqualElement<T, Params1>: DecomposeValue<*mut T, bool, EqualElement<T, Params1>, *mut T>,
    {
        hash_policy_traits::<FlatHashSetPolicy<T>>::apply_flat_hash_set_policy::<
            RawHashSetEmplaceDecomposableFlatHashSetPolicy<FlatHashSetPolicy<T>, Params0, Params1>,
            pair<raw_hash_set_iterator_2<FlatHashSetPolicy<T>, Params0, Params1, T>, bool>,
            Args0,
            (),
            (),
            (),
        >(
            &mut RawHashSetEmplaceDecomposableFlatHashSetPolicy::<FlatHashSetPolicy<T>, Params0, Params1> {
                s: this,
                _of: std::marker::PhantomData,
            },
            args,
        )
    }

    #[inline]
    pub unsafe fn construct<Args0: Copy>(this: *mut Self, slot: *mut T, args: T) {
        let mut alloc_ = allocator::<T>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<T>>::construct::<allocator<T>, T, T, FlatHashSetPolicy<T>, Args0>(
            &raw mut alloc_,
            slot,
            args,
        );
    }

    #[inline]
    pub unsafe fn should_sample_soo(this: *mut Self) -> bool { false }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if swisstable_generations_enabled() && Self::maybe_invalid_capacity(this).is_moved_from() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits::<FlatHashSetPolicy<T>>::destroy_is_trivial_allocator()
                || Self::empty_when_small(this))
        {
            return;
        }
        destruct::<true>(Self::common(this), Self::get_dtor_policy());
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small<K: Copy>(this: *mut Self, key: *const K) -> pair<*mut T, bool>
    where
        Self: FindOrPrepareInsertSoo_3<K, T>,
    {
        <Self as FindOrPrepareInsertSoo_3<K, T>>::find_or_prepare_insert_soo(this, key)
    }

    #[inline]
    pub unsafe fn emplace_at<U: Copy, Args0: Copy>(this: *mut Self, slot: *mut T, args: U)
    where
        Self: Construct_2<T, U, Args0>,
    {
        <Self as Construct_2<T, U, Args0>>::construct(this, slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn get_dtor_policy() -> *const DtorPolicy { DtorPolicy::get_trivial_destruct_ref::<8, 8>() }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, T: Copy, U: Copy>
    RawHashSetZoneAllocator<Policy, HashEqHash<*mut T>, HashEqEq<*mut T>, ZoneAllocator<U>>
{
    #[inline]
    pub unsafe fn begin_const<V: Copy>(
        this: *const Self,
    ) -> RawHashSetConstIteratorZoneAllocator<Policy, HashEqHash<*mut T>, HashEqEq<*mut T>, ZoneAllocator<U>, V>
    where
        Self: ToSlot<V>,
    {
        RawHashSetConstIteratorZoneAllocator::<Policy, HashEqHash<*mut T>, HashEqEq<*mut T>, ZoneAllocator<U>, V>::new(
            Self::begin::<V>(this as *mut Self),
        )
    }
}

#[cfg(feature = "v8")]
impl RawHashSetJSObject {
    #[inline]
    pub unsafe fn insert<T: Copy>(this: *mut Self, value: *const Tagged<T>) -> pair<RawHashSetIteratorJSObject, bool>
    where
        Self: FindOrPrepareInsertSoo_3<Tagged<T>, TaggedUnion<UnionCppHeapExternalObject>>,
        FunctionRef_4: function_ref::New<
                *mut HashKey<ObjectHasher, Tagged<T>, false, 8>,
                HashKey<ObjectHasher, Tagged<T>, false, 8>,
            >,
    {
        Self::emplace_tagged::<T>(this, value)
    }

    #[inline]
    pub unsafe fn emplace_tagged<T: Copy>(
        this: *mut Self,
        args: *const Tagged<T>,
    ) -> pair<RawHashSetIteratorJSObject, bool>
    where
        Self: FindOrPrepareInsertSoo_3<Tagged<T>, TaggedUnion<UnionCppHeapExternalObject>>,
        FunctionRef_4: function_ref::New<
                *mut HashKey<ObjectHasher, Tagged<T>, false, 8>,
                HashKey<ObjectHasher, Tagged<T>, false, 8>,
            >,
    {
        HashPolicyTraitsJSObject::apply::<
            *mut RawHashSetEmplaceDecomposableJSObject,
            *const Tagged<T>,
            pair<RawHashSetIteratorJSObject, bool>,
            FlatHashSetPolicy<TaggedUnion<UnionCppHeapExternalObject>>,
            RawHashSetEmplaceDecomposableJSObject,
            *const Tagged<T>,
        >(&mut RawHashSetEmplaceDecomposableJSObject { s: this, _of: std::marker::PhantomData }, args)
    }

    #[inline]
    pub unsafe fn construct_tagged<T: Copy>(
        this: *mut Self,
        slot: *mut TaggedUnion<UnionCppHeapExternalObject>,
        args: Tagged<T>,
    ) {
        let mut alloc_ = allocator::<TaggedUnion<UnionCppHeapExternalObject>>::new::<i8>(*Self::char_alloc_ref(this));
        CommonPolicyTraitsJSObject::construct_js_object::<T>(&raw mut alloc_, slot, args);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, Params0: Copy, Params1: Copy>
    RawHashSetZoneAllocator<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>>
{
    #[inline]
    pub unsafe fn insert_value(
        this: *mut Self,
        value: *const T,
    ) -> pair<RawHashSetIteratorZoneAllocator<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>, T>, bool>
    where
        Self: FindOrPrepareInsertSoo_2<T, T, ()>,
        HashElement<Params0, true, 0>: container_memory::Call<T, T>,
        FlatHashSetPolicy<T>: Value_2<Params0, Params1, ZoneAllocator<T>>,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, T, true, 0>, HashKey<Params0, T, true, 0>>,
        EqualElement<T, Params1>: container_memory::Call_3<T, T, bool, *mut T, (), ()>,
    {
        Self::emplace_2::<*const T, T, FlatHashSetPolicy<T>, *const T>(this, value)
    }

    #[inline]
    pub unsafe fn insert_move_move<U: Copy>(
        this: *mut Self,
        value: *mut T,
    ) -> pair<RawHashSetIteratorZoneAllocator<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>, T>, bool>
    where
        Self: FindOrPrepareInsertSoo_2<T, T, U>,
        HashElement<Params0, true, 0>: container_memory::Call<T, T>,
        FlatHashSetPolicy<T>: Value_2<Params0, Params1, ZoneAllocator<T>>,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, T, true, 0>, HashKey<Params0, T, true, 0>>,
        EqualElement<T, Params1>: container_memory::Call_3<T, T, bool, *mut T, (), ()>,
    {
        Self::emplace_move::<U>(this, value)
    }

    #[inline]
    pub unsafe fn construct_ptr<Args0: Copy>(this: *mut Self, slot: *mut T, args: T) {
        let mut alloc_ = ZoneAllocator::<T>::from_other::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<T>>::construct::<ZoneAllocator<T>, T, T, FlatHashSetPolicy<T>, Args0>(
            &raw mut alloc_,
            slot,
            args,
        );
    }

    #[inline]
    pub unsafe fn transfer_ptr(this: *mut Self, to: *mut T, from: *mut T) {
        let mut alloc_ = ZoneAllocator::<T>::from_other::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<T>>::transfer_ptr::<ZoneAllocator<T>>(&raw mut alloc_, to, from);
    }

    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut T { buf as *mut T }

    #[inline]
    pub unsafe fn emplace_at_2<Args0: Copy>(this: *mut Self, slot: *mut T, args: T) {
        Self::construct_ptr::<Args0>(this, slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

impl<T: Copy, U: Copy> raw_hash_set<FlatHashMapPolicy<T, U>> {
    #[inline]
    pub unsafe fn emplace<V: Copy, W: Copy, Args0: Copy, Args1: Copy>(
        this: *mut Self,
        args: V,
        args_2: *mut W,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<T, U>, map_slot_type<T, U>>, bool>
    where
        *mut RawHashSetEmplaceDecomposable<FlatHashMapPolicy<T, U>>:
            DecomposePair_2<V, W, raw_hash_set_iterator<FlatHashMapPolicy<T, U>, map_slot_type<T, U>>, Args0, Args1>,
    {
        hash_policy_traits::<FlatHashMapPolicy<T, U>>::apply_emplace_decomposable::<
            RawHashSetEmplaceDecomposable<FlatHashMapPolicy<T, U>>,
            V,
            W,
            raw_hash_set_iterator<FlatHashMapPolicy<T, U>, map_slot_type<T, U>>,
            Args0,
            Args1,
        >(
            &mut RawHashSetEmplaceDecomposable::<FlatHashMapPolicy<T, U>> { s: this, _of: std::marker::PhantomData },
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn construct_ptr_2<V: Copy, W: Copy, Args0: Copy, Args1: Copy>(
        this: *mut Self,
        slot: *mut map_slot_type<T, U>,
        args: V,
        args_3: *mut W,
    ) where
        map_slot_policy<T, U>: container_memory::Construct<allocator<pair<T, U>>, T, U, V, W, Args0, Args1>,
    {
        let mut alloc_ = allocator::<pair<T, U>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, U>>::construct_2::<allocator<pair<T, U>>, V, W, Args0, Args1>(
            &raw mut alloc_,
            slot,
            args,
            args_3,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_piecewise_construct_t_tuple(
        this: *mut Self,
        slot: *mut map_slot_type<T, U>,
        args: *const piecewise_construct_t,
        args_3: *mut tuple<*const T>,
        args_4: *mut tuple_5,
    ) where
        U: scope::New,
    {
        let mut alloc_ = allocator::<pair<T, U>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, U>>::construct_pair_allocator_piecewise_construct_t(
            &raw mut alloc_,
            slot,
            args,
            args_3,
            args_4,
        );
    }

    #[inline]
    pub unsafe fn construct_ptr_piecewise_construct_t<V: Copy, Args2: Copy>(
        this: *mut Self,
        slot: *mut map_slot_type<T, U>,
        args: *const piecewise_construct_t,
        args_3: *mut tuple<V>,
        args_4: *mut Args2,
    ) where
        map_slot_policy<T, U>: container_memory::Construct_2<allocator<pair<T, U>>, T, U, V, Args2, tuple<V>>,
    {
        let mut alloc_ = allocator::<pair<T, U>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, U>>::construct_tuple::<
            allocator<pair<T, U>>,
            map_slot_type<T, U>,
            *const piecewise_construct_t,
            *mut tuple<V>,
            *mut Args2,
            FlatHashMapPolicy<T, U>,
            V,
            Args2,
        >(&raw mut alloc_, slot, args, args_3, args_4);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_map_slot_type_ptr(
        this: *mut Self,
        to: *mut map_slot_type<T, U>,
        from: *mut map_slot_type<T, U>,
    ) {
        let mut alloc_ = allocator::<pair<T, U>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, U>>::transfer_pair_allocator_ptr(&raw mut alloc_, to, from);
    }

    #[inline]
    pub unsafe fn emplace_at<V: Copy, W: Copy, Args0: Copy, Args1: Copy>(
        this: *mut Self,
        slot: *mut map_slot_type<T, U>,
        args: V,
        args_3: *mut W,
    ) where
        map_slot_policy<T, U>: container_memory::Construct<allocator<pair<T, U>>, T, U, V, W, Args0, Args1>,
    {
        Self::construct_ptr_2::<V, W, Args0, Args1>(this, slot, args, args_3);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_at_tuple(
        this: *mut Self,
        slot: *mut map_slot_type<T, U>,
        args: *const piecewise_construct_t,
        args_3: *mut tuple<*const T>,
        args_4: *mut tuple_5,
    ) where
        U: scope::New,
    {
        Self::construct_ptr_piecewise_construct_t_tuple(this, slot, args, args_3, args_4);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn emplace_at_2<V: Copy, Args2: Copy>(
        this: *mut Self,
        slot: *mut map_slot_type<T, U>,
        args: *const piecewise_construct_t,
        args_3: *mut tuple<V>,
        args_4: *mut Args2,
    ) where
        map_slot_policy<T, U>: container_memory::Construct_2<allocator<pair<T, U>>, T, U, V, Args2, tuple<V>>,
    {
        Self::construct_ptr_piecewise_construct_t::<V, Args2>(this, slot, args, args_3, args_4);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn unchecked_deref(
        it: raw_hash_set_iterator<FlatHashMapPolicy<T, U>, map_slot_type<T, U>>,
    ) -> *mut pair<T, U> {
        it.unchecked_deref()
    }
}

impl<T: Copy, Args1: Copy, Params0: Copy> raw_hash_set_3<FlatHashMapPolicy<*mut T, Args1>, Params0> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace(
        this: *mut Self,
        args: *const *mut T,
        args_2: *mut Args1,
    ) -> pair<RawHashSetIteratorHash<FlatHashMapPolicy<*mut T, Args1>, Params0, map_slot_type<*mut T, Args1>>, bool>
    where
        Self: FindOrPrepareInsertSmall_3<*mut T, map_slot_type<*mut T, Args1>>
            + HashOf_2<*mut T, *mut T>
            + Construct_3<T, Args1, *const *mut T>,
        EqualElement<*mut T, HashEqEq<*mut T>>:
            container_memory::Call_2<*mut T, *const *mut T, Args1, bool, *mut T, *const *mut T, *mut Args1>,
        FlatHashMapPolicy<*mut T, Args1>: Value_4<Params0>,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, *mut T, false, 8>, HashKey<Params0, *mut T, false, 8>>,
    {
        hash_policy_traits::<FlatHashMapPolicy<*mut T, Args1>>::apply_emplace_decomposable::<
            RawHashSetEmplaceDecomposable_2<FlatHashMapPolicy<*mut T, Args1>, Params0>,
            *const *mut T,
            Args1,
            RawHashSetIteratorHash<FlatHashMapPolicy<*mut T, Args1>, Params0, map_slot_type<*mut T, Args1>>,
            *const *mut T,
            Args1,
        >(
            &mut RawHashSetEmplaceDecomposable_2::<FlatHashMapPolicy<*mut T, Args1>, Params0> {
                s: this,
                _of: std::marker::PhantomData,
            },
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn emplace_at(
        this: *mut Self,
        slot: *mut map_slot_type<*mut T, Args1>,
        args: *const *mut T,
        args_3: *mut Args1,
    ) where
        Self: Construct_3<T, Args1, *const *mut T>,
    {
        <Self as Construct_3<T, Args1, *const *mut T>>::construct(this, slot, args, args_3);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

impl<Args0: Copy> raw_hash_set<FlatHashSetPolicy<Args0>> {
    #[inline]
    pub unsafe fn emplace_move<T: Copy, U: Copy>(
        this: *mut Self,
        args: *mut Args0,
    ) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<Args0>, Args0>, bool>
    where
        Self: FindOrPrepareInsert<Args0, Args0, T, U> + Construct<Args0, Args0, Args0>,
    {
        hash_policy_traits::<FlatHashSetPolicy<Args0>>::apply_flat_hash_set_policy::<
            RawHashSetEmplaceDecomposable<FlatHashSetPolicy<Args0>>,
            pair<raw_hash_set_iterator<FlatHashSetPolicy<Args0>, Args0>, bool>,
            Args0,
            T,
            U,
            T,
        >(
            &mut RawHashSetEmplaceDecomposable::<FlatHashSetPolicy<Args0>> { s: this, _of: std::marker::PhantomData },
            args,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> raw_hash_set<FlatHashSetPolicy<DictionaryEntry<T>>> {
    #[inline]
    pub unsafe fn emplace_dictionary_entry(
        this: *mut Self,
        args: *const DictionaryEntry<T>,
    ) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<T>>, DictionaryEntry<T>>, bool>
    where
        Self: FindOrPrepareInsertSmall_2<T>
            + EqualTo<*const DictionaryEntry<T>, DictionaryEntry<T>, DictionaryEntry<T>, (), ()>,
        HashElement<Hash<DictionaryEntry<T>>, true, 0>:
            container_memory::Call<*const DictionaryEntry<T>, DictionaryEntry<T>>,
        FlatHashSetPolicy<DictionaryEntry<T>>: Value,
        FunctionRef_4: function_ref::New<
                *mut HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
                HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
            >,
        T: json_parser::ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        hash_policy_traits::<FlatHashSetPolicy<DictionaryEntry<T>>>::apply_dictionary_entry_flat_hash_set_policy(
            &mut RawHashSetEmplaceDecomposable::<FlatHashSetPolicy<DictionaryEntry<T>>> {
                s: this,
                _of: std::marker::PhantomData,
            },
            args,
        )
    }

    #[inline]
    pub unsafe fn construct_ptr_dictionary_entry(
        this: *mut Self,
        slot: *mut DictionaryEntry<T>,
        args: *const DictionaryEntry<T>,
    ) where
        T: json_parser::ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        let mut alloc_ = allocator::<DictionaryEntry<T>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<DictionaryEntry<T>>>::construct_dictionary_entry_allocator::<
            *const DictionaryEntry<T>,
        >(&raw mut alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn insert_range(
        this: *mut Self,
        mut first: __wrap_iter<*const DictionaryEntry<T>>,
        last: __wrap_iter<*const DictionaryEntry<T>>,
    ) where
        Self: FindOrPrepareInsertSmall_2<T>
            + EqualTo<*const DictionaryEntry<T>, DictionaryEntry<T>, DictionaryEntry<T>, (), ()>,
        HashElement<Hash<DictionaryEntry<T>>, true, 0>:
            container_memory::Call<*const DictionaryEntry<T>, DictionaryEntry<T>>,
        FlatHashSetPolicy<DictionaryEntry<T>>: Value,
        FunctionRef_4: function_ref::New<
                *mut HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
                HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
            >,
        T: json_parser::ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        while !eq_wrap_iter_wrap_iter::<DictionaryEntry<T>>(first, last) {
            Self::emplace_dictionary_entry(this, first.deref());
            __wrap_iter::<*const DictionaryEntry<T>>::inc(&raw mut first);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_dictionary_entry(
        this: *mut Self,
        key: *const DictionaryEntry<T>,
    ) -> pair<*mut DictionaryEntry<T>, bool>
    where
        Self: FindOrPrepareInsertSmall_2<T>
            + EqualTo<*const DictionaryEntry<T>, DictionaryEntry<T>, DictionaryEntry<T>, (), ()>,
        HashElement<Hash<DictionaryEntry<T>>, true, 0>:
            container_memory::Call<*const DictionaryEntry<T>, DictionaryEntry<T>>,
        FlatHashSetPolicy<DictionaryEntry<T>>: Value,
        FunctionRef_4: function_ref::New<
                *mut HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
                HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
            >,
    {
        if Self::is_small(this) {
            <Self as FindOrPrepareInsertSmall_2<T>>::find_or_prepare_insert_small(this, key)
        } else {
            Self::find_or_prepare_insert_large::<
                *const DictionaryEntry<T>,
                DictionaryEntry<T>,
                Hash<DictionaryEntry<T>>,
                DictionaryEntry<T>,
                (),
                (),
            >(this, key)
        }
    }
}

#[cfg(feature = "v8")]
impl<Args0: Copy, Params0: Copy, Params1: Copy>
    RawHashSetZoneAllocator<FlatHashSetPolicy<Args0>, Params0, Params1, ZoneAllocator<Args0>>
{
    #[inline]
    pub unsafe fn emplace_move<T: Copy>(
        this: *mut Self,
        args: *mut Args0,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<FlatHashSetPolicy<Args0>, Params0, Params1, ZoneAllocator<Args0>, Args0>,
        bool,
    >
    where
        Self: FindOrPrepareInsertSoo_2<Args0, Args0, T>,
        HashElement<Params0, true, 0>: container_memory::Call<Args0, Args0>,
        FlatHashSetPolicy<Args0>: Value_2<Params0, Params1, ZoneAllocator<Args0>>,
        FunctionRef_4: function_ref::New<*mut HashKey<Params0, Args0, true, 0>, HashKey<Params0, Args0, true, 0>>,
        EqualElement<Args0, Params1>: container_memory::Call_3<Args0, Args0, bool, *mut Args0, (), ()>,
    {
        hash_policy_traits::<FlatHashSetPolicy<Args0>>::apply_flat_hash_set_policy::<
            RawHashSetEmplaceDecomposableZoneAllocator<
                FlatHashSetPolicy<Args0>,
                Params0,
                Params1,
                ZoneAllocator<Args0>,
            >,
            pair<
                RawHashSetIteratorZoneAllocator<
                    FlatHashSetPolicy<Args0>,
                    Params0,
                    Params1,
                    ZoneAllocator<Args0>,
                    Args0,
                >,
                bool,
            >,
            Args0,
            (),
            (),
            T,
        >(
            &mut RawHashSetEmplaceDecomposableZoneAllocator::<
                FlatHashSetPolicy<Args0>,
                Params0,
                Params1,
                ZoneAllocator<Args0>,
            > {
                s: this,
                _of: std::marker::PhantomData,
            },
            args,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> raw_hash_set<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn erase_mutrtcvoid(this: *mut Self, key: *const *mut rt::c_void) -> usize
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        let it = Self::find_mutrtcvoid(this, key);
        if it.unchecked_equals(Self::end::<map_slot_type<*mut Isolate, vector<T, allocator<T>>>>(this)) {
            return 0;
        }
        Self::erase_raw_hash_set_iterator_2(this, it);
        1
    }

    #[inline]
    pub unsafe fn erase_raw_hash_set_iterator_2(
        this: *mut Self,
        it: raw_hash_set_iterator<
            FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>,
            map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
        >,
    ) where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        raw_hash_set_iterator::<
            FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>,
            map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
        >::assert_is_full(&raw const it, c"erase()".as_ptr());
        Self::destroy_with_slot::<
            map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
            pair<*mut Isolate, vector<T, allocator<T>>>,
        >(this, it.slot());
        Self::erase_meta_only::<map_slot_type<*mut Isolate, vector<T, allocator<T>>>>(
            this,
            raw_hash_set_const_iterator::<
                FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>,
                map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
            >::new(it),
        );
    }

    #[inline]
    pub unsafe fn find_mutrtcvoid(
        this: *mut Self,
        key: *const *mut rt::c_void,
    ) -> raw_hash_set_iterator<
        FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>,
        map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
    > {
        if Self::is_small(this) {
            return Self::find_small::<*mut rt::c_void, map_slot_type<*mut Isolate, vector<T, allocator<T>>>>(
                this, key,
            );
        }
        Self::find_large_mutrtcvoid(this, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn find_large_mutrtcvoid(
        this: *mut Self,
        key: *mut rt::c_void,
    ) -> raw_hash_set_iterator<
        FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>,
        map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
    > {
        Self::prefetch_heap_block(this);
        let hash =
            Self::hash_of::<*const *mut rt::c_void, HashEqHash<*mut Isolate>, *mut rt::c_void>(this, &raw const key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<map_slot_type<*mut Isolate, vector<T, allocator<T>>>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq::offset(&raw const seq)));
            prefetch_to_local_cache(slot_array.add(probe_seq::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_ = g.match_(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq::offset_with_i(&raw const seq, match_.deref() as usize);
                    if Self::equal_to_mutrtcvoid(this, &raw const key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<map_slot_type<*mut Isolate, vector<T, allocator<T>>>>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*<BitMask<u32, 16>>::inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.mask_empty().to_bool() {
                return Self::end::<map_slot_type<*mut Isolate, vector<T, allocator<T>>>>(this);
            }
            probe_seq::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn equal_to_mutrtcvoid(
        this: *const Self,
        key: *const *mut rt::c_void,
        slot: *mut map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
    ) -> bool {
        hash_policy_traits::<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>::apply::<
            *mut EqualElementMutrtcvoid,
            *mut pair<*mut Isolate, vector<T, allocator<T>>>,
            bool,
            FlatHashMapPolicyBase,
            EqualElementMutrtcvoid,
            *mut pair<*mut Isolate, vector<T, allocator<T>>>,
        >(
            &mut {
                let mut v = rt::room!(EqualElementMutrtcvoid);
                v.rhs = std::ptr::null_mut::<rt::c_void>();
                _ = *Self::eq_ref_const::<HashEqEq<*mut Isolate>>(this);
                v
            },
            common_policy_traits::<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>::element::<
                map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
                pair<*mut Isolate, vector<T, allocator<T>>>,
                FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>,
            >(slot),
        )
    }

    /// Requires that lhs does not have a full SOO slot.
    #[inline]
    pub unsafe fn move_common(
        rhs_is_full_soo: bool,
        rhs_alloc: *mut allocator<i8>,
        lhs: *mut CommonFields,
        rhs: *mut CommonFields,
    ) where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        if common_policy_traits::<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>::transfer_uses_memcpy::<false>(
        ) || !rhs_is_full_soo
        {
            *lhs = *rhs;
        } else {
            CommonFields::move_non_heap_or_soo_fields(lhs, rhs);
            common_policy_traits::<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>::transfer::<
                allocator<i8>,
                map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
                FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>,
                false,
            >(
                rhs_alloc,
                Self::to_slot::<map_slot_type<*mut Isolate, vector<T, allocator<T>>>>(CommonFields::soo_data_mut(lhs)),
                Self::to_slot::<map_slot_type<*mut Isolate, vector<T, allocator<T>>>>(CommonFields::soo_data_mut(rhs)),
            );
        }
    }

    #[inline]
    pub unsafe fn assign_impl(this: *mut Self, that: *mut Self) -> *mut Self
    where
        Self: P,
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        // We don't bother checking for this/that aliasing. We just need to avoid
        // breaking the invariants in that case.
        Self::destructor_impl(this);
        Self::move_common(
            Self::is_full_soo::<map_slot_type<*mut Isolate, vector<T, allocator<T>>>>(that),
            Self::char_alloc_ref(that),
            Self::common(this),
            Self::common(that),
        );
        copy_alloc(Self::char_alloc_ref(this), Self::char_alloc_ref(that), rt::zeroed!(integral_constant<bool>));
        *Self::common(that) = CommonFields::create_default_no_soo_enabled();
        this
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_isolate(
        this: *mut Self,
        key: *const *mut Isolate,
    ) -> pair<*mut map_slot_type<*mut Isolate, vector<T, allocator<T>>>, bool>
    where
        FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>: Value,
    {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<map_slot_type<*mut Isolate, vector<T, allocator<T>>>>(this);
            if Self::equal_to::<
                *mut Isolate,
                map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
                *mut Isolate,
                HashEqEq<*mut Isolate>,
                pair<*mut Isolate, vector<T, allocator<T>>>,
                FlatHashMapPolicyBase,
            >(this, *key, a)
            {
                return pair::with_u1(
                    Self::single_slot::<map_slot_type<*mut Isolate, vector<T, allocator<T>>>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyIsolate = {
            let mut v = rt::room!(HashKeyIsolate);
            _ = *Self::hash_ref::<HashEqHash<*mut Isolate>>(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<*mut Isolate, vector<T, allocator<T>>>>(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyIsolate::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_isolate(
        this: *mut Self,
        key: *const *mut Isolate,
    ) -> pair<*mut map_slot_type<*mut Isolate, vector<T, allocator<T>>>, bool>
    where
        FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>: Value,
    {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_isolate(this, key)
        } else {
            Self::find_or_prepare_insert_large::<
                *mut Isolate,
                map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
                HashEqHash<*mut Isolate>,
                *mut Isolate,
                (),
                (),
            >(this, *key)
        }
    }
}

impl<T: Copy> raw_hash_set<FlatHashMapPolicy<i32, T>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn extract(
        ret: *mut node_handle<T>,
        this: *mut Self,
        position: raw_hash_set_const_iterator<FlatHashMapPolicy<i32, T>, map_slot_type<i32, T>>,
    ) where
        node_handle<T>: rt::Destroy,
        pair<i32, T>: json_parser::ConstructCopy<*mut pair<i32, T>, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + json_parser::ConstructCopy<*mut pair<i32, T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        raw_hash_set_iterator::<FlatHashMapPolicy<i32, T>, map_slot_type<i32, T>>::assert_is_full(
            &raw const position.inner,
            c"extract()".as_ptr(),
        );
        let alloc_ = allocator::<pair<i32, T>>::new::<i8>(*Self::char_alloc_ref(this));
        CommonAccess::transfer::<T>(ret, alloc_, position.slot());
        let _node = rt::guard(ret);
        Self::erase_meta_only::<map_slot_type<i32, T>>(this, position);
        core::mem::forget(_node);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn extract_i32(ret: *mut node_handle<T>, this: *mut Self, key: *const i32)
    where
        node_handle<T>: rt::Destroy,
        pair<i32, T>: json_parser::ConstructCopy<*mut pair<i32, T>, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + json_parser::ConstructCopy<*mut pair<i32, T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        let it = Self::find::<i32, map_slot_type<i32, T>, (), (), Hash<i32>>(this, key);
        if it.unchecked_equals(Self::end::<map_slot_type<i32, T>>(this)) {
            *ret = node_handle::<T>::new();
        } else {
            Self::extract(
                ret,
                this,
                raw_hash_set_const_iterator::<FlatHashMapPolicy<i32, T>, map_slot_type<i32, T>>::new(it),
            );
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_i32(this: *mut Self, to: *mut map_slot_type<i32, T>, from: *mut map_slot_type<i32, T>)
    where
        pair<i32, T>: json_parser::ConstructCopy<*mut pair<i32, T>, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + json_parser::ConstructCopy<*mut pair<i32, T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        let mut alloc_ = allocator::<pair<i32, T>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<i32, T>>::transfer_pair_allocator_ptr_2::<0, 0>(
            &raw mut alloc_,
            to,
            from,
        );
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_i32(
        this: *mut Self,
        key: *const i32,
    ) -> pair<*mut map_slot_type<i32, T>, bool>
    where
        FlatHashMapPolicy<i32, T>: Value,
    {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<map_slot_type<i32, T>>(this);
            if Self::equal_to::<i32, map_slot_type<i32, T>, i32, equal_to<i32>, pair<i32, T>, FlatHashMapPolicyBase>(
                this, *key, a,
            ) {
                return pair::with_u1(Self::single_slot::<map_slot_type<i32, T>>(this), false);
            }
        }
        let mut hash_key: HashKeyI32I32 = {
            let mut v = rt::room!(HashKeyI32I32);
            _ = *Self::hash_ref::<Hash<i32>>(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<i32, T>>(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyI32I32::get_hash),
            )),
            true,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find_or_prepare_insert_i32(this: *mut Self, key: *const i32) -> pair<*mut map_slot_type<i32, T>, bool>
    where
        FlatHashMapPolicy<i32, T>: Value,
    {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_i32(this, key)
        } else {
            Self::find_or_prepare_insert_large::<i32, map_slot_type<i32, T>, Hash<i32>, i32, (), ()>(this, *key)
        }
    }
}

impl<T: Copy, U: Copy> raw_hash_set<FlatHashMapPolicy<*const T, U>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_ptr_ref<Args1: Copy>(
        this: *mut Self,
        slot: *mut map_slot_type<*const T, U>,
        args: *mut *const T,
        args_3: *mut U,
    ) where
        *mut pair<*const T, U>:
            ConstructAt<*const T, *mut U, *mut *const T, Args1> + ConstructAt<*const T, *mut U, *mut *const T, Args1>,
    {
        let mut alloc_ = allocator::<pair<*const T, U>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<*const T, U>>::construct_ptr_pair_allocator::<Args1>(
            &raw mut alloc_,
            slot,
            args,
            args_3,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_ptr_map_slot_type_ptr(
        this: *mut Self,
        to: *mut map_slot_type<*const T, U>,
        from: *mut map_slot_type<*const T, U>,
    ) {
        let mut alloc_ = allocator::<pair<*const T, U>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<*const T, U>>::transfer_ptr_pair_allocator_ptr(
            &raw mut alloc_,
            to,
            from,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_at_ptr_map_slot_type_ptr<Args1: Copy>(
        this: *mut Self,
        slot: *mut map_slot_type<*const T, U>,
        args: *mut *const T,
        args_3: *mut U,
    ) where
        *mut pair<*const T, U>:
            ConstructAt<*const T, *mut U, *mut *const T, Args1> + ConstructAt<*const T, *mut U, *mut *const T, Args1>,
    {
        Self::construct_ptr_ptr_ref::<Args1>(this, slot, args, args_3);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

impl<T: Copy, Args1: Copy> raw_hash_set<FlatHashMapPolicy<T, Args1>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_move<U: Copy>(
        this: *mut Self,
        slot: *mut map_slot_type<T, Args1>,
        args: *const U,
        args_3: *mut Args1,
    ) where
        allocator_traits<allocator<pair<T, Args1>>>: memory::Construct<allocator<pair<T, Args1>>, pair<T, Args1>, U, *mut Args1, *const U, Args1>
            + memory::Construct<allocator<pair<T, Args1>>, pair<T, Args1>, U, *mut Args1, *const U, Args1>,
    {
        let mut alloc_ = allocator::<pair<T, Args1>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, Args1>>::construct_pair_allocator::<U>(
            &raw mut alloc_,
            slot,
            args,
            args_3,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_at_map_slot_type_ptr<U: Copy>(
        this: *mut Self,
        slot: *mut map_slot_type<T, Args1>,
        args: *const U,
        args_3: *mut Args1,
    ) where
        allocator_traits<allocator<pair<T, Args1>>>: memory::Construct<allocator<pair<T, Args1>>, pair<T, Args1>, U, *mut Args1, *const U, Args1>
            + memory::Construct<allocator<pair<T, Args1>>, pair<T, Args1>, U, *mut Args1, *const U, Args1>,
    {
        Self::construct_ptr_move::<U>(this, slot, args, args_3);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

impl<T: Copy> raw_hash_set<FlatHashSetPolicy<*const T>> {
    #[inline]
    pub unsafe fn construct_ptr_ptr(this: *mut Self, slot: *mut *const T, args: *mut T) {
        let mut alloc_ = allocator::<*const T>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<*const T>>::construct_ptr_allocator(&raw mut alloc_, slot, args);
    }
}

impl<T: Copy, U: Copy> raw_hash_set<FlatHashMapPolicy<T, vector<U, allocator<U>>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_map_slot_type_ptr_2(
        this: *mut Self,
        to: *mut map_slot_type<T, vector<U, allocator<U>>>,
        from: *mut map_slot_type<T, vector<U, allocator<U>>>,
    ) where
        map_slot_policy<T, vector<U, allocator<U>>>: flat_hash_map::Destroy<
                allocator<pair<T, vector<U, allocator<U>>>>,
                map_slot_type<T, vector<U, allocator<U>>>,
            >,
    {
        let mut alloc_ = allocator::<pair<T, vector<U, allocator<U>>>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, vector<U, allocator<U>>>>::transfer::<
            allocator<pair<T, vector<U, allocator<U>>>>,
            map_slot_type<T, vector<U, allocator<U>>>,
            FlatHashMapPolicy<T, vector<U, allocator<U>>>,
            false,
        >(&raw mut alloc_, to, from);
    }
}

impl<T: Copy> raw_hash_set<FlatHashMapPolicy<basic_string<i8>, T>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_string_map_slot_type_ptr(
        this: *mut Self,
        to: *mut map_slot_type<basic_string<i8>, T>,
        from: *mut map_slot_type<basic_string<i8>, T>,
    ) where
        pair<basic_string<i8>, T>:
            json_parser::ConstructCopy<*mut pair<basic_string<i8>, T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        let mut alloc_ = allocator::<pair<basic_string<i8>, T>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<basic_string<i8>, T>>::transfer_string_pair_allocator_ptr(
            &raw mut alloc_,
            to,
            from,
        );
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn hash_of_ptr_string(this: *const Self, slot: *mut map_slot_type<basic_string<i8>, T>) -> usize {
        hash_policy_traits::<FlatHashMapPolicy<basic_string<i8>, T>>::apply_flat_hash_map_policy::<
            HashElementStringHash,
            usize,
            *const basic_string<i8>,
            *mut T,
        >(
            &mut HashElementStringHash::new(
                *Self::hash_ref_const::<StringHash>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashMapPolicy<basic_string<i8>, T>>::element::<
                map_slot_type<basic_string<i8>, T>,
                pair<basic_string<i8>, T>,
                FlatHashMapPolicy<basic_string<i8>, T>,
            >(slot),
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>
{
    #[inline]
    pub unsafe fn transfer_map_slot_type_ptr_3<const N: bool>(
        this: *mut Self,
        to: *mut map_slot_type<T, U>,
        from: *mut map_slot_type<T, U>,
    ) {
        let mut alloc_ = ZoneAllocator::<pair<T, U>>::from_other::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, U>>::transfer_pair_zone_allocator_ptr_2::<N>(
            &raw mut alloc_,
            to,
            from,
        );
    }
}

impl<T: Copy, Params0: Copy, Params1: Copy> raw_hash_set_2<FlatHashSetPolicy<*mut T>, Params0, Params1> {
    #[inline]
    pub unsafe fn transfer(this: *mut Self, to: *mut *mut T, from: *mut *mut T) {
        let mut alloc_ = allocator::<*mut T>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<*mut T>>::transfer_ptr::<allocator<*mut T>>(&raw mut alloc_, to, from);
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr(this: *const Self, key: *mut T) -> usize
    where
        HashElement<Params0, false, 8>: Call_5<T, *mut T>,
    {
        <HashElement<Params0, false, 8> as Call_5<T, *mut T>>::call(
            &HashElement::<Params0, false, 8>::new_2(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr_ptr_ptr(this: *const Self, slot: *mut *mut T) -> usize
    where
        HashElement<Params0, false, 8>: container_memory::Call_3<*mut T, *mut T, usize, *mut *mut T, (), ()>,
    {
        hash_policy_traits::<FlatHashSetPolicy<*mut T>>::apply::<
            *mut HashElement<Params0, false, 8>,
            *mut *mut T,
            usize,
            FlatHashSetPolicy<*mut T>,
            HashElement<Params0, false, 8>,
            *mut *mut T,
        >(
            &mut HashElement::<Params0, false, 8>::new_2(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicy<*mut T>>::element::<*mut T, *mut T, FlatHashSetPolicy<*mut T>>(
                slot,
            ),
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> raw_hash_set_2<FlatHashSetPolicy<T>, ObjectHasher, KeyEqualSafe> {
    #[inline]
    pub unsafe fn transfer_tagged_ptr(this: *mut Self, to: *mut T, from: *mut T) {
        let mut alloc_ = allocator::<T>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<T>>::transfer_ptr_2::<allocator<T>>(&raw mut alloc_, to, from);
    }

    #[inline(always)]
    pub unsafe fn hash_of<U: Copy>(this: *const Self, key: Tagged<U>) -> usize {
        HashElementObjectHasher::new_2(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed())
            .call_tagged::<U>(key)
    }
}

impl<K: Copy> raw_hash_set<FlatHashSetPolicy<K>> {
    #[inline(always)]
    pub unsafe fn equal_to_3<T: Copy>(this: *const Self, key: *const K, slot: *mut K) -> bool
    where
        EqualElement<K, T, *const K>: container_memory::Call_3<*const K, K, bool, *mut K, (), ()>,
    {
        hash_policy_traits::<FlatHashSetPolicy<K>>::apply_flat_hash_set_policy::<
            EqualElement<K, T, *const K>,
            bool,
            *mut K,
            (),
            (),
            (),
        >(
            &mut {
                let mut v = rt::room::<EqualElement<K, T, *const K>>();
                v.rhs = key;
                _ = *Self::eq_ref_const::<T>(this);
                v
            },
            common_policy_traits::<FlatHashSetPolicy<K>>::element::<K, K, FlatHashSetPolicy<K>>(slot),
        )
    }
}

impl<Policy: Copy, K: Copy> raw_hash_set_3<Policy, hash<K>> {
    #[inline(always)]
    pub unsafe fn hash_of<T: Copy>(this: *const Self, key: T) -> usize
    where
        HashElement<hash<K>, false, 8>: Call_4<T>,
    {
        <HashElement<hash<K>, false, 8> as Call_4<T>>::call(
            &HashElement::<hash<K>, false, 8>::new_2(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small<T: Copy>(this: *mut Self, key: *const K) -> pair<*mut *mut T, bool>
    where
        Self: FindOrPrepareInsertSoo_4<K, T>,
    {
        <Self as FindOrPrepareInsertSoo_4<K, T>>::find_or_prepare_insert_soo(this, key)
    }
}

#[cfg(feature = "v8")]
impl<Policy: Copy> raw_hash_set_2<Policy, ObjectHasher, KeyEqualSafe> {
    #[inline(always)]
    pub unsafe fn hash_of_ptr_2<T: Copy, U: Copy, V: Copy>(this: *const Self, slot: *mut T) -> usize
    where
        V: Apply<HashElementObjectHasher, *mut U, usize, HashElementObjectHasher, *mut U>,
        Policy: Element<T, U>,
    {
        hash_policy_traits::<Policy>::apply::<HashElementObjectHasher, *mut U, usize, V, HashElementObjectHasher, *mut U>(
            HashElementObjectHasher::new_2(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            common_policy_traits::<Policy>::element::<T, U, Policy>(slot),
        )
    }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, T: Copy> RawHashSetZoneAllocator<Policy, Hash<u32>, equal_to<u32>, ZoneAllocator<T>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo<U: Copy, V: Copy>(this: *mut Self, key: *const u32) -> pair<*mut U, bool>
    where
        Self: ToSlot<U>,
        Policy: Value_2<Hash<u32>, equal_to<u32>, ZoneAllocator<T>> + Element<U, T>,
        V: Apply<*mut EqualElementU32, *mut T, bool, EqualElementU32, *mut T>,
    {
        let mut slot = Self::single_slot::<U>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<u32, U, u32, V>(this, *key, slot) {
            return pair::<*mut U, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyU32 = {
            let mut v = rt::room!(HashKeyU32);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        slot = <Self as ToSlot<U>>::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyU32::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> raw_hash_set<FlatHashMapPolicy<*const HeapObjectHeader, T>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_heap_object_header(
        this: *mut Self,
        key: *const *const HeapObjectHeader,
    ) -> pair<*mut map_slot_type<*const HeapObjectHeader, T>, bool>
    where
        FlatHashMapPolicy<*const HeapObjectHeader, T>: Value,
    {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<map_slot_type<*const HeapObjectHeader, T>>(this);
            if Self::equal_to::<
                *const HeapObjectHeader,
                map_slot_type<*const HeapObjectHeader, T>,
                *const HeapObjectHeader,
                HashEqEq<*const HeapObjectHeader>,
                pair<*const HeapObjectHeader, T>,
                FlatHashMapPolicyBase,
            >(this, *key, a)
            {
                return pair::with_u1(Self::single_slot::<map_slot_type<*const HeapObjectHeader, T>>(this), false);
            }
        }
        let mut hash_key: HashKeyHeapObjectHeader = {
            let mut v = rt::room!(HashKeyHeapObjectHeader);
            _ = *Self::hash_ref::<HashEqHash<*const HeapObjectHeader>>(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<*const HeapObjectHeader, T>>(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyHeapObjectHeader::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_heap_object_header(
        this: *mut Self,
        key: *const *const HeapObjectHeader,
    ) -> pair<*mut map_slot_type<*const HeapObjectHeader, T>, bool>
    where
        FlatHashMapPolicy<*const HeapObjectHeader, T>: Value,
    {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_heap_object_header(this, key)
        } else {
            Self::find_or_prepare_insert_large::<
                *const HeapObjectHeader,
                map_slot_type<*const HeapObjectHeader, T>,
                HashEqHash<*const HeapObjectHeader>,
                *const HeapObjectHeader,
                pair<*const HeapObjectHeader, T>,
                FlatHashMapPolicyBase,
            >(this, *key)
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    RawHashSetZoneAllocator<
        FlatHashMapPolicy<*const AllocateOp, T>,
        HashEqHash<*const AllocateOp>,
        HashEqEq<*const AllocateOp>,
        ZoneAllocator<pair<*const AllocateOp, T>>,
    >
{
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_allocate_op(
        this: *mut Self,
        key: *const *const AllocateOp,
    ) -> pair<*mut map_slot_type<*const AllocateOp, T>, bool>
    where
        Self: ToSlot<map_slot_type<*const AllocateOp, T>>,
        FlatHashMapPolicy<*const AllocateOp, T>: Value_2<
                HashEqHash<*const AllocateOp>,
                HashEqEq<*const AllocateOp>,
                ZoneAllocator<pair<*const AllocateOp, T>>,
            >,
    {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *const AllocateOp,
                map_slot_type<*const AllocateOp, T>,
                *const AllocateOp,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<map_slot_type<*const AllocateOp, T>>(this))
            {
                return pair::with_u1(Self::single_slot::<map_slot_type<*const AllocateOp, T>>(this), false);
            }
        }
        let mut hash_key: HashKeyAllocateOp = {
            let mut v = rt::room!(HashKeyAllocateOp);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            <Self as ToSlot<map_slot_type<*const AllocateOp, T>>>::to_slot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyAllocateOp::get_hash),
            )),
            true,
        )
    }
}

impl<T: Copy> raw_hash_set<FlatHashMapPolicy<u32, T>> {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_u32(
        this: *mut Self,
        key: *const u32,
    ) -> pair<*mut map_slot_type<u32, T>, bool>
    where
        FlatHashMapPolicy<u32, T>: Value,
    {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<map_slot_type<u32, T>>(this);
            if Self::equal_to::<u32, map_slot_type<u32, T>, u32, equal_to<u32>, pair<u32, T>, FlatHashMapPolicyBase>(
                this, *key, a,
            ) {
                return pair::with_u1(Self::single_slot::<map_slot_type<u32, T>>(this), false);
            }
        }
        let mut hash_key: HashKeyU32 = {
            let mut v = rt::room!(HashKeyU32);
            _ = *Self::hash_ref::<Hash<u32>>(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<u32, T>>(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyU32::get_hash),
            )),
            true,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find_or_prepare_insert_u32(this: *mut Self, key: *const u32) -> pair<*mut map_slot_type<u32, T>, bool>
    where
        FlatHashMapPolicy<u32, T>: Value,
    {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_u32(this, key)
        } else {
            Self::find_or_prepare_insert_large::<
                u32,
                map_slot_type<u32, T>,
                Hash<u32>,
                u32,
                pair<u32, T>,
                FlatHashMapPolicyBase,
            >(this, *key)
        }
    }
}

impl<T: Copy> raw_hash_set<FlatHashMapPolicy<usize, T>> {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_usize(
        this: *mut Self,
        key: *const usize,
    ) -> pair<*mut map_slot_type<usize, T>, bool>
    where
        FlatHashMapPolicy<usize, T>: Value,
    {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<map_slot_type<usize, T>>(this);
            if Self::equal_to::<
                usize,
                map_slot_type<usize, T>,
                usize,
                equal_to<usize>,
                pair<usize, T>,
                FlatHashMapPolicyBase,
            >(this, *key, a)
            {
                return pair::with_u1(Self::single_slot::<map_slot_type<usize, T>>(this), false);
            }
        }
        let mut hash_key: HashKeyUsize = {
            let mut v = rt::room!(HashKeyUsize);
            _ = *Self::hash_ref::<Hash<usize>>(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<usize, T>>(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUsize::get_hash),
            )),
            true,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find_or_prepare_insert_usize(
        this: *mut Self,
        key: *const usize,
    ) -> pair<*mut map_slot_type<usize, T>, bool>
    where
        FlatHashMapPolicy<usize, T>: Value,
    {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_usize(this, key)
        } else {
            Self::find_or_prepare_insert_large::<usize, map_slot_type<usize, T>, Hash<usize>, usize, (), ()>(this, *key)
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    RawHashSetZoneAllocator<
        FlatHashMapPolicy<OpIndex, T>,
        Hash<OpIndex>,
        equal_to<OpIndex>,
        ZoneAllocator<pair<OpIndex, T>>,
    >
{
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_op_index(
        this: *mut Self,
        key: *const OpIndex,
    ) -> pair<*mut map_slot_type<OpIndex, T>, bool>
    where
        Self: ToSlot<map_slot_type<OpIndex, T>>,
        FlatHashMapPolicy<OpIndex, T>: Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, T>>>,
    {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<OpIndex, map_slot_type<OpIndex, T>, OpIndex, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<map_slot_type<OpIndex, T>>(this),
            ) {
                return pair::with_u1(Self::single_slot::<map_slot_type<OpIndex, T>>(this), false);
            }
        }
        let mut hash_key: HashKeyOpIndex = {
            let mut v = rt::room!(HashKeyOpIndex);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            <Self as ToSlot<map_slot_type<OpIndex, T>>>::to_slot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyOpIndex::get_hash),
            )),
            true,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    RawHashSetZoneAllocator<
        FlatHashMapPolicy<*mut BasicBlock, T>,
        HashEqHash<*mut BasicBlock>,
        HashEqEq<*mut BasicBlock>,
        ZoneAllocator<pair<*mut BasicBlock, T>>,
    >
{
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_basic_block_basic_block_ptr(
        this: *mut Self,
        key: *const *mut BasicBlock,
    ) -> pair<*mut map_slot_type<*mut BasicBlock, T>, bool>
    where
        Self: ToSlot<map_slot_type<*mut BasicBlock, T>>,
        FlatHashMapPolicy<*mut BasicBlock, T>:
            Value_2<HashEqHash<*mut BasicBlock>, HashEqEq<*mut BasicBlock>, ZoneAllocator<pair<*mut BasicBlock, T>>>,
    {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut BasicBlock,
                map_slot_type<*mut BasicBlock, T>,
                *mut BasicBlock,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<map_slot_type<*mut BasicBlock, T>>(this))
            {
                return pair::with_u1(Self::single_slot::<map_slot_type<*mut BasicBlock, T>>(this), false);
            }
        }
        let mut hash_key: HashKeyBasicBlock_2 = {
            let mut v = rt::room!(HashKeyBasicBlock_2);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            <Self as ToSlot<map_slot_type<*mut BasicBlock, T>>>::to_slot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyBasicBlock_2::get_hash),
            )),
            true,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    RawHashSetZoneAllocator<
        FlatHashMapPolicy<*mut InlinedAllocation, T>,
        HashEqHash<*mut InlinedAllocation>,
        HashEqEq<*mut InlinedAllocation>,
        ZoneAllocator<pair<*mut InlinedAllocation, T>>,
    >
{
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_inlined_allocation(
        this: *mut Self,
        key: *const *mut InlinedAllocation,
    ) -> pair<*mut map_slot_type<*mut InlinedAllocation, T>, bool>
    where
        Self: ToSlot<map_slot_type<*mut InlinedAllocation, T>>,
        FlatHashMapPolicy<*mut InlinedAllocation, T>: Value_2<
                HashEqHash<*mut InlinedAllocation>,
                HashEqEq<*mut InlinedAllocation>,
                ZoneAllocator<pair<*mut InlinedAllocation, T>>,
            >,
    {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<
                *mut InlinedAllocation,
                map_slot_type<*mut InlinedAllocation, T>,
                *mut InlinedAllocation,
                FlatHashMapPolicyBase,
            >(this, *key, Self::single_slot::<map_slot_type<*mut InlinedAllocation, T>>(this))
            {
                return pair::with_u1(Self::single_slot::<map_slot_type<*mut InlinedAllocation, T>>(this), false);
            }
        }
        let mut hash_key: HashKeyInlinedAllocation = {
            let mut v = rt::room!(HashKeyInlinedAllocation);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            <Self as ToSlot<map_slot_type<*mut InlinedAllocation, T>>>::to_slot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyInlinedAllocation::get_hash),
            )),
            true,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    RawHashSetZoneAllocator<
        FlatHashMapPolicy<*mut Phi, T>,
        HashEqHash<*mut Phi>,
        HashEqEq<*mut Phi>,
        ZoneAllocator<pair<*mut Phi, T>>,
    >
{
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_phi_phi(
        this: *mut Self,
        key: *const *mut Phi,
    ) -> pair<*mut map_slot_type<*mut Phi, T>, bool>
    where
        Self: ToSlot<map_slot_type<*mut Phi, T>>,
        FlatHashMapPolicy<*mut Phi, T>:
            Value_2<HashEqHash<*mut Phi>, HashEqEq<*mut Phi>, ZoneAllocator<pair<*mut Phi, T>>>,
    {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<*mut Phi, map_slot_type<*mut Phi, T>, *mut Phi, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut Phi, T>>(this),
            ) {
                return pair::with_u1(Self::single_slot::<map_slot_type<*mut Phi, T>>(this), false);
            }
        }
        let mut hash_key: HashKeyPhi = {
            let mut v = rt::room!(HashKeyPhi);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            <Self as ToSlot<map_slot_type<*mut Phi, T>>>::to_slot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyPhi::get_hash),
            )),
            true,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    RawHashSetZoneAllocator<
        FlatHashMapPolicy<*mut ValueNode, T>,
        HashEqHash<*mut ValueNode>,
        HashEqEq<*mut ValueNode>,
        ZoneAllocator<pair<*mut ValueNode, T>>,
    >
{
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_value_node(
        this: *mut Self,
        key: *const *mut ValueNode,
    ) -> pair<*mut map_slot_type<*mut ValueNode, T>, bool>
    where
        Self: ToSlot<map_slot_type<*mut ValueNode, T>>,
        FlatHashMapPolicy<*mut ValueNode, T>:
            Value_2<HashEqHash<*mut ValueNode>, HashEqEq<*mut ValueNode>, ZoneAllocator<pair<*mut ValueNode, T>>>,
    {
        if !Self::empty_when_small(this) {
            if Self::equal_to::<*mut ValueNode, map_slot_type<*mut ValueNode, T>, *mut ValueNode, FlatHashMapPolicyBase>(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut ValueNode, T>>(this),
            ) {
                return pair::with_u1(Self::single_slot::<map_slot_type<*mut ValueNode, T>>(this), false);
            }
        }
        let mut hash_key: HashKeyValueNode = {
            let mut v = rt::room!(HashKeyValueNode);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            <Self as ToSlot<map_slot_type<*mut ValueNode, T>>>::to_slot(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyValueNode::get_hash),
            )),
            true,
        )
    }
}

impl<Policy: Copy, T: Copy> rt::Destroy for raw_hash_set_3<Policy, hash<T>>
where
    raw_hash_set_3<Policy, hash<T>>: P,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut raw_hash_set_3<Policy, hash<T>>) { raw_hash_set_3::<Policy, hash<T>>::destroy(this) }
}

#[cfg(feature = "v8")]
pub type RawHashSetIteratorHeapObjectHeaderPtrFlatHashMapPolicyTraceDescriptor = raw_hash_set_iterator<
    FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>,
    map_slot_type<*const HeapObjectHeader, TraceDescriptor>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorHeapObjectHeaderPtrFlatHashMapPolicyWrapperInfo = raw_hash_set_iterator<
    FlatHashMapPolicy<*const HeapObjectHeader, WrapperInfo>,
    map_slot_type<*const HeapObjectHeader, WrapperInfo>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorHeapObjectHeaderPtrFlatHashMapPolicyHeapEntry = raw_hash_set_iterator<
    FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>,
    map_slot_type<*const HeapObjectHeader, *mut HeapEntry>,
>;

#[cfg(feature = "redline")]
pub type RawHashSetIteratorNodePtrFlatHashMapPolicy =
    raw_hash_set_iterator<FlatHashMapPolicy<*const Node, *mut Node>, map_slot_type<*const Node, *mut Node>>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorAstRawStringPtrFlatHashMapPolicy = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<*const AstRawString, i32>,
    HashEqHash<*const AstRawString>,
    HashEqEq<*const AstRawString>,
    ZoneAllocatorAstRawStringPtrPairI32,
    map_slot_type<*const AstRawString, i32>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorInstruction = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<*const Instruction, SourcePosition>,
    HashEqHash<*const Instruction>,
    HashEqEq<*const Instruction>,
    ZoneAllocatorInstruction,
    map_slot_type<*const Instruction, SourcePosition>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorAllocateOpAllocateOp = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<*const AllocateOp, *const AllocateOp>,
    HashEqHash<*const AllocateOp>,
    HashEqEq<*const AllocateOp>,
    ZoneAllocatorAllocateOpAllocateOp,
    map_slot_type<*const AllocateOp, *const AllocateOp>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorAllocateOpU32 = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<*const AllocateOp, u32>,
    HashEqHash<*const AllocateOp>,
    HashEqEq<*const AllocateOp>,
    ZoneAllocatorAllocateOpU32,
    map_slot_type<*const AllocateOp, u32>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorBasicBlockPtrFlatHashMapPolicyBasicBlock = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<*const BasicBlock, *const BasicBlock>,
    HashEqHash<*const BasicBlock>,
    HashEqEq<*const BasicBlock>,
    ZoneAllocatorBasicBlockBasicBlock,
    map_slot_type<*const BasicBlock, *const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorNodeBaseNodeBase = raw_hash_set_iterator<
    FlatHashMapPolicy<*const NodeBase, MaglevGraphLabellerNodeInfo>,
    map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorBasePage = RawHashSetIteratorHash<
    FlatHashMapPolicy<*mut BasePage, isize>,
    hash<*mut BasePage>,
    map_slot_type<*mut BasePage, isize>,
>;

pub type RawHashSetIteratorI32FlatHashMapPolicyI32 =
    raw_hash_set_iterator<FlatHashMapPolicy<i32, i32>, map_slot_type<i32, i32>>;

#[cfg(feature = "unittests")]
pub type RawHashSetIteratorI32FlatHashMapPolicyASTNode = raw_hash_set_iterator<
    FlatHashMapPolicy<i32, VectorASTNodePtrAllocator>,
    map_slot_type<i32, VectorASTNodePtrAllocator>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorI32FlatHashMapPolicyI32EqualTo = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicyOpIndexSnapshotTableKeyDoublyThreadedList,
    Hash<i32>,
    equal_to<i32>,
    ZoneAllocator<PairI32ConstOpIndex>,
    MapSlotTypeOpIndexSnapshotTableKeyDoublyThreadedList,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorI32FlatHashMapPolicyHeapEntry =
    raw_hash_set_iterator<FlatHashMapPolicy<i32, *mut HeapEntry>, map_slot_type<i32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorI32FlatHashMapPolicyGapMoveTargets =
    raw_hash_set_iterator<FlatHashMapPolicy<i32, GapMoveTargetsRegister>, map_slot_type<i32, GapMoveTargetsRegister>>;

#[cfg(feature = "unittests")]
pub type RawHashSetIteratorDFAStatePtrFlatHashMapPolicy =
    raw_hash_set_iterator<FlatHashMapPolicy<*mut DFAState, i32>, map_slot_type<*mut DFAState, i32>>;

#[cfg(feature = "unittests")]
pub type RawHashSetIteratorRegexp =
    raw_hash_set_iterator<FlatHashMapPolicy<*mut Regexp, i32>, map_slot_type<*mut Regexp, i32>>;

#[cfg(feature = "redline")]
pub type RawHashSetIteratorScope = raw_hash_set_iterator<
    FlatHashMapPolicy<*mut Scope, FlatHashSetStringView>,
    map_slot_type<*mut Scope, FlatHashSetStringView>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorOpIndexPairFlatHashMapPolicy = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicyStoreObservability,
    HashOpIndex,
    EqualToOpIndex,
    ZoneAllocator<PairOpIndexPairConst>,
    MapSlotTypeStoreObservability,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorU32FlatHashMapPolicyU32 = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<u32, u32>,
    Hash<u32>,
    equal_to<u32>,
    ZoneAllocatorU32PairU32,
    map_slot_type<u32, u32>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorU32FlatHashMapPolicyHeapEntry =
    raw_hash_set_iterator<FlatHashMapPolicy<u32, *mut HeapEntry>, map_slot_type<u32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorU32FlatHashMapPolicyRegallocLoopInfo =
    raw_hash_set_iterator<FlatHashMapPolicy<u32, RegallocLoopInfo>, map_slot_type<u32, RegallocLoopInfo>>;

pub type RawHashSetIteratorUsizeFlatHashMapPolicy =
    raw_hash_set_iterator<FlatHashMapPolicy<usize, i32>, map_slot_type<usize, i32>>;

#[cfg(feature = "unittests")]
pub type RawHashSetIteratorSnapshotScopeId = raw_hash_set_iterator<
    FlatHashMapPolicy<SnapshotScopeId, *mut SnapshotSourceScopeData>,
    map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorIsolatePtrFlatHashMapPolicyPooledVirtualMemory = raw_hash_set_iterator<
    FlatHashMapPolicy<*mut Isolate, VectorPooledVirtualMemory>,
    map_slot_type<*mut Isolate, VectorPooledVirtualMemory>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorIsolatePtrFlatHashMapPolicyPooledPage = raw_hash_set_iterator<
    FlatHashMapPolicy<*mut Isolate, VectorPooledPage>,
    map_slot_type<*mut Isolate, VectorPooledPage>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorMutablePage = RawHashSetIteratorHash<
    FlatHashMapPolicy<*mut MutablePage, UniquePtrTypedSlots>,
    HashMutablePage,
    map_slot_type<*mut MutablePage, UniquePtrTypedSlots>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorHeapObject =
    raw_hash_set_iterator_2<FlatHashMapPolicyHeapObject, ObjectHasher, KeyEqualSafe, MapSlotTypeHeapObject>;

pub type RawHashSetIteratorWasmCodePointer =
    raw_hash_set_iterator<FlatHashMapPolicy<WasmCodePointer, u32>, map_slot_type<WasmCodePointer, u32>>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorBlock = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<*mut Block, BlockPhis>,
    HashEqHash<*mut Block>,
    HashEqEq<*mut Block>,
    ZoneAllocatorBlockPtrPairBlockPhis,
    map_slot_type<*mut Block, BlockPhis>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorBlockIndex = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicyVariable,
    Hash<BlockIndex>,
    equal_to<BlockIndex>,
    ZoneAllocator<PairBlockIndex>,
    MapSlotTypeVariable,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorMemoryAddress = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>,
    Hash<MemoryAddress>,
    equal_to<MemoryAddress>,
    ZoneAllocatorMemoryAddress,
    map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorOpIndexFlatHashMapPolicyOpIndex = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicyOpIndexZoneVector,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstOpIndex>,
    MapSlotTypeOpIndexZoneVector,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorOpIndexFlatHashMapPolicyBaseData = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<OpIndex, BaseData>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexPairBaseData,
    map_slot_type<OpIndex, BaseData>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<OpIndex, BlockIndex>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexPairBlockIndex,
    map_slot_type<OpIndex, BlockIndex>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorOpIndexFlatHashMapPolicyBool = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicyBool,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstBool>,
    MapSlotTypeBool,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorOpIndexFlatHashMapPolicyMapMaskAndOr = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicyMapMaskAndOr,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstMapMaskAndOr>,
    MapSlotTypeMapMaskAndOr,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorOpIndexFlatHashMapPolicyValueType = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicyValueType,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstValueType>,
    MapSlotTypeValueType,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorOpIndexFlatHashMapPolicyStringEscapeAnalysisReducerDeduplicator =
    RawHashSetIteratorZoneAllocator<
        FlatHashMapPolicy<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>,
        Hash<OpIndex>,
        equal_to<OpIndex>,
        ZoneAllocatorOpIndexPairStringEscapeAnalysisReducerDeduplicator,
        map_slot_type<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>,
    >;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorStringVFlatHashMapPolicy = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicyElidedStringPart,
    Hash<V<String>>,
    equal_to<V<String>>,
    ZoneAllocator<PairStringVConst>,
    MapSlotTypeElidedStringPart,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorBasicBlockPtrFlatHashMapPolicyPhi = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<*mut BasicBlock, *mut ZoneVectorPhi>,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocatorBasicBlockPhi,
    map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorBasicBlockPtrFlatHashMapPolicyMaybeSnapshot = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicyMaybeSnapshot,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocator<PairBasicBlockPtr>,
    MapSlotTypeMaybeSnapshot,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorBasicBlockPtrFlatHashMapPolicyBasicBlock_2 = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<*mut BasicBlock, *mut BasicBlock>,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocatorBasicBlockBasicBlock_2,
    map_slot_type<*mut BasicBlock, *mut BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorDeoptFramePtrFlatHashMapPolicy = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicyRegister,
    HashEqHash<*mut DeoptFrame>,
    HashEqEq<*mut DeoptFrame>,
    ZoneAllocator<PairDeoptFramePtr>,
    MapSlotTypeRegister,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorInlinedAllocationBasicBlock = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<*mut InlinedAllocation, *mut BasicBlock>,
    HashEqHash<*mut InlinedAllocation>,
    HashEqEq<*mut InlinedAllocation>,
    ZoneAllocatorInlinedAllocationPtrPairBasicBlock,
    map_slot_type<*mut InlinedAllocation, *mut BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorInlinedAllocationCandidateStatus = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus>,
    HashEqHash<*mut InlinedAllocation>,
    HashEqEq<*mut InlinedAllocation>,
    ZoneAllocatorInlinedAllocationPtrPairCandidateStatus,
    map_slot_type<*mut InlinedAllocation, CandidateStatus>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorLoadTaggedField = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<*mut LoadTaggedField, *mut ValueNode>,
    HashEqHash<*mut LoadTaggedField>,
    HashEqEq<*mut LoadTaggedField>,
    ZoneAllocatorLoadTaggedField,
    map_slot_type<*mut LoadTaggedField, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorNodeBaseHashEqHash = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicySnapshotTableSnapshotNodeBase,
    HashEqHash<*mut NodeBase>,
    HashEqEq<*mut NodeBase>,
    ZoneAllocator<PairNodeBasePtr>,
    MapSlotTypeSnapshotTableSnapshotNodeBase,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorObjectField = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<ObjectField, SnapshotTableKeyObjectField>,
    Hash<ObjectField>,
    equal_to<ObjectField>,
    ZoneAllocatorObjectField,
    map_slot_type<ObjectField, SnapshotTableKeyObjectField>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorPhiPtrFlatHashMapPolicyValueNode = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicyValueNode,
    HashEqHash<*mut Phi>,
    HashEqEq<*mut Phi>,
    ZoneAllocator<PairPhiPtr>,
    MapSlotTypeValueNode,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorPhiPtrFlatHashMapPolicyPhi = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<*mut Phi, *mut Phi>,
    HashEqHash<*mut Phi>,
    HashEqEq<*mut Phi>,
    ZoneAllocatorPhi,
    map_slot_type<*mut Phi, *mut Phi>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorValueNodePtrFlatHashMapPolicyIsize = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<*mut ValueNode, isize>,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocatorValueNodePtrPairIsize,
    map_slot_type<*mut ValueNode, isize>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorValueNodePtrFlatHashMapPolicyBasicBlock = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<*mut ValueNode, *mut BasicBlock>,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocatorValueNodePtrPairBasicBlock,
    map_slot_type<*mut ValueNode, *mut BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorValueNodePtrFlatHashMapPolicyValueNode = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<*mut ValueNode, *mut ValueNode>,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocatorValueNodePtrPairValueNode,
    map_slot_type<*mut ValueNode, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorHeapObjectHeaderPtrFlatHashSetPolicy =
    raw_hash_set_iterator<FlatHashSetPolicy<*const HeapObjectHeader>, *const HeapObjectHeader>;

#[cfg(feature = "redline")]
pub type RawHashSetIteratorBinding = raw_hash_set_iterator<FlatHashSetPolicy<*const Binding>, *const Binding>;

#[cfg(feature = "redline")]
pub type RawHashSetIteratorNodePtrFlatHashSetPolicy =
    raw_hash_set_iterator<FlatHashSetPolicy<*const Node>, *const Node>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorAstRawStringPtrFlatHashSetPolicy =
    raw_hash_set_iterator<FlatHashSetPolicy<*const AstRawString>, *const AstRawString>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorPackNode = raw_hash_set_iterator<FlatHashSetPolicy<*const PackNode>, *const PackNode>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorHeapObjectHeaderPtrFlatHashSetPolicy_2 =
    raw_hash_set_iterator<FlatHashSetPolicy<*mut HeapObjectHeader>, *mut HeapObjectHeader>;

#[cfg(feature = "unittests")]
pub type RawHashSetIteratorStringDictionaryEntryFlatHashSetPolicy =
    raw_hash_set_iterator<FlatHashSetPolicyString, DictionaryEntry<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type RawHashSetIteratorI32VectorDictionaryEntryFlatHashSetPolicy =
    raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<VectorI32Allocator>>, DictionaryEntry<VectorI32Allocator>>;

#[cfg(feature = "unittests")]
pub type RawHashSetIteratorU8VectorDictionaryEntryFlatHashSetPolicy =
    raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<VectorWasmType>>, DictionaryEntry<VectorWasmType>>;

#[cfg(feature = "unittests")]
pub type RawHashSetIteratorU16VectorDictionaryEntryFlatHashSetPolicy =
    raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<VectorU16Allocator>>, DictionaryEntry<VectorU16Allocator>>;

pub type RawHashSetIteratorI32FlatHashSetPolicy = raw_hash_set_iterator<FlatHashSetPolicy<i32>, i32>;

#[cfg(feature = "unittests")]
pub type RawHashSetIteratorDFAStatePtrFlatHashSetPolicy =
    raw_hash_set_iterator_2<FlatHashSetPolicy<*mut DFAState>, StateHash, StateEqual, *mut DFAState>;

#[cfg(feature = "unittests")]
pub type RawHashSetIteratorPrefilter =
    raw_hash_set_iterator_2<FlatHashSetPolicy<*mut Prefilter>, PrefilterHash, PrefilterEqual, *mut Prefilter>;

#[cfg(feature = "redline")]
pub type RawHashSetIteratorBinding_2 = raw_hash_set_iterator<FlatHashSetPolicy<*mut Binding>, *mut Binding>;

pub type RawHashSetIteratorStringFlatHashSetPolicy =
    raw_hash_set_iterator<FlatHashSetPolicy<basic_string<i8>>, basic_string<i8>>;

pub type RawHashSetIteratorStringView =
    raw_hash_set_iterator<FlatHashSetPolicyStringView, basic_string_view<i8, CharTraitsI8>>;

pub type RawHashSetIteratorU8FlatHashSetPolicy = raw_hash_set_iterator<FlatHashSetPolicy<u8>, u8>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorU32FlatHashSetPolicyU32Hash =
    RawHashSetIteratorZoneAllocator<FlatHashSetPolicy<u32>, Hash<u32>, equal_to<u32>, ZoneAllocator<u32>, u32>;

pub type RawHashSetIteratorU32FlatHashSetPolicyU32 = raw_hash_set_iterator<FlatHashSetPolicy<u32>, u32>;

pub type RawHashSetIteratorU16FlatHashSetPolicy = raw_hash_set_iterator<FlatHashSetPolicy<u16>, u16>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorIsolatePtrFlatHashSetPolicy =
    raw_hash_set_iterator<FlatHashSetPolicy<*mut Isolate>, *mut Isolate>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorNormalPage = raw_hash_set_iterator<FlatHashSetPolicy<*mut NormalPage>, *mut NormalPage>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorStringTaggedFlatHashSetPolicy =
    raw_hash_set_iterator_2<FlatHashSetPolicy<Tagged<String>>, ObjectHasher, KeyEqualSafe, Tagged<String>>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorJSObject = raw_hash_set_iterator_2<
    FlatHashSetPolicy<TaggedUnion<UnionCppHeapExternalObject>>,
    ObjectHasher,
    KeyEqualSafe,
    TaggedUnion<UnionCppHeapExternalObject>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorNone = RawHashSetIteratorZoneAllocator<
    FlatHashSetPolicy<V<None_>>,
    Hash<V<None_>>,
    equal_to<V<None_>>,
    ZoneAllocator<V<None_>>,
    V<None_>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorBasicBlockPtrFlatHashSetPolicy = RawHashSetIteratorZoneAllocator<
    FlatHashSetPolicy<*mut BasicBlock>,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocator<*mut BasicBlock>,
    *mut BasicBlock,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorDeoptFramePtrFlatHashSetPolicy = RawHashSetIteratorZoneAllocator<
    FlatHashSetPolicy<*mut DeoptFrame>,
    HashEqHash<*mut DeoptFrame>,
    HashEqEq<*mut DeoptFrame>,
    ZoneAllocator<*mut DeoptFrame>,
    *mut DeoptFrame,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorPhiPtrFlatHashSetPolicy = RawHashSetIteratorZoneAllocator<
    FlatHashSetPolicy<*mut Phi>,
    HashEqHash<*mut Phi>,
    HashEqEq<*mut Phi>,
    ZoneAllocator<*mut Phi>,
    *mut Phi,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorValueNodePtrFlatHashSetPolicy = RawHashSetIteratorZoneAllocator<
    FlatHashSetPolicy<*mut ValueNode>,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocator<*mut ValueNode>,
    *mut ValueNode,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorVirtualObject =
    raw_hash_set_iterator<FlatHashSetPolicy<*mut VirtualObject>, *mut VirtualObject>;

#[cfg(feature = "torque_base")]
pub type RawHashSetIteratorUsizePairNodeHashMapPolicy =
    RawHashSetIteratorHash<NodeHashMapPolicy, HashUsizeSymbol, *mut PairUsizePairConstItem>;

#[cfg(feature = "torque_base")]
pub type RawHashSetIteratorItem = RawHashSetIteratorHash<NodeHashSetPolicy, hash<Item>, *mut Item>;

pub trait Deref<T>: Sized {
    unsafe fn deref(this: *const Self) -> T;
}

impl<T: Copy, U: Copy, Params0: Copy> Deref<*mut pair<*mut T, U>>
    for RawHashSetIteratorHash<FlatHashMapPolicy<*mut T, U>, Params0, map_slot_type<*mut T, U>>
{
    #[inline(always)]
    unsafe fn deref(this: *const Self) -> *mut pair<*mut T, U> {
        RawHashSetIteratorHash::<FlatHashMapPolicy<*mut T, U>, Params0, map_slot_type<*mut T, U>>::deref(this)
    }
}

#[cfg(feature = "torque_base")]
impl Deref<*const Item> for RawHashSetIteratorItem {
    #[inline(always)]
    unsafe fn deref(this: *const Self) -> *const Item { RawHashSetIteratorItem::deref_item(this) }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, T: Copy> Inc for raw_hash_set_iterator<Policy, T> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self { raw_hash_set_iterator::<Policy, T>::inc(this) }
}

pub trait Ne: Sized {
    unsafe fn ne(a: Self, b: Self) -> bool;
}

impl<Policy: Copy, T: Copy> Ne for *const raw_hash_set_iterator<Policy, T> {
    #[inline(always)]
    unsafe fn ne(a: Self, b: Self) -> bool { ne::<Policy, T>(a, b) }
}

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorHeapObjectHeaderPtrFlatHashMapPolicy = raw_hash_set_const_iterator<
    FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>,
    map_slot_type<*const HeapObjectHeader, TraceDescriptor>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorInstruction = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<*const Instruction, SourcePosition>,
    HashEqHash<*const Instruction>,
    HashEqEq<*const Instruction>,
    ZoneAllocatorInstruction,
    map_slot_type<*const Instruction, SourcePosition>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorAllocateOpAllocateOp = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<*const AllocateOp, *const AllocateOp>,
    HashEqHash<*const AllocateOp>,
    HashEqEq<*const AllocateOp>,
    ZoneAllocatorAllocateOpAllocateOp,
    map_slot_type<*const AllocateOp, *const AllocateOp>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorAllocateOpU32 = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<*const AllocateOp, u32>,
    HashEqHash<*const AllocateOp>,
    HashEqEq<*const AllocateOp>,
    ZoneAllocatorAllocateOpU32,
    map_slot_type<*const AllocateOp, u32>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorI32FlatHashMapPolicy = raw_hash_set_const_iterator<
    FlatHashMapPolicy<i32, GapMoveTargetsRegister>,
    map_slot_type<i32, GapMoveTargetsRegister>,
>;

#[cfg(feature = "unittests")]
pub type RawHashSetConstIteratorRegexp =
    raw_hash_set_const_iterator<FlatHashMapPolicy<*mut Regexp, i32>, map_slot_type<*mut Regexp, i32>>;

pub type RawHashSetConstIteratorUsize =
    raw_hash_set_const_iterator<FlatHashMapPolicy<usize, i32>, map_slot_type<usize, i32>>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorIsolatePtrFlatHashMapPolicyPooledVirtualMemory = raw_hash_set_const_iterator<
    FlatHashMapPolicy<*mut Isolate, VectorPooledVirtualMemory>,
    map_slot_type<*mut Isolate, VectorPooledVirtualMemory>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorIsolatePtrFlatHashMapPolicyPooledPage = raw_hash_set_const_iterator<
    FlatHashMapPolicy<*mut Isolate, VectorPooledPage>,
    map_slot_type<*mut Isolate, VectorPooledPage>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorHeapObject =
    raw_hash_set_const_iterator_2<FlatHashMapPolicyHeapObject, ObjectHasher, KeyEqualSafe, MapSlotTypeHeapObject>;

pub type RawHashSetConstIteratorWasmCodePointer =
    raw_hash_set_const_iterator<FlatHashMapPolicy<WasmCodePointer, u32>, map_slot_type<WasmCodePointer, u32>>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorBlock = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<*mut Block, BlockPhis>,
    HashEqHash<*mut Block>,
    HashEqEq<*mut Block>,
    ZoneAllocatorBlockPtrPairBlockPhis,
    map_slot_type<*mut Block, BlockPhis>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorOpIndexBlockIndex = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<OpIndex, BlockIndex>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexPairBlockIndex,
    map_slot_type<OpIndex, BlockIndex>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorOpIndexBool = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicyBool,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstBool>,
    MapSlotTypeBool,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorOpIndexMapMaskAndOr = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicyMapMaskAndOr,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstMapMaskAndOr>,
    MapSlotTypeMapMaskAndOr,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorOpIndexValueType = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicyValueType,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstValueType>,
    MapSlotTypeValueType,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorStringVFlatHashMapPolicy = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicyElidedStringPart,
    Hash<V<String>>,
    equal_to<V<String>>,
    ZoneAllocator<PairStringVConst>,
    MapSlotTypeElidedStringPart,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorBasicBlockPtrFlatHashMapPolicy = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<*mut BasicBlock, *mut ZoneVectorPhi>,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocatorBasicBlockPhi,
    map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorDeoptFramePtrFlatHashMapPolicy = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicyRegister,
    HashEqHash<*mut DeoptFrame>,
    HashEqEq<*mut DeoptFrame>,
    ZoneAllocator<PairDeoptFramePtr>,
    MapSlotTypeRegister,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorInlinedAllocation = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus>,
    HashEqHash<*mut InlinedAllocation>,
    HashEqEq<*mut InlinedAllocation>,
    ZoneAllocatorInlinedAllocationPtrPairCandidateStatus,
    map_slot_type<*mut InlinedAllocation, CandidateStatus>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorNodeBase = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicySnapshotTableSnapshotNodeBase,
    HashEqHash<*mut NodeBase>,
    HashEqEq<*mut NodeBase>,
    ZoneAllocator<PairNodeBasePtr>,
    MapSlotTypeSnapshotTableSnapshotNodeBase,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorObjectField = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<ObjectField, SnapshotTableKeyObjectField>,
    Hash<ObjectField>,
    equal_to<ObjectField>,
    ZoneAllocatorObjectField,
    map_slot_type<ObjectField, SnapshotTableKeyObjectField>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorPhiPtrFlatHashMapPolicyValueNode = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicyValueNode,
    HashEqHash<*mut Phi>,
    HashEqEq<*mut Phi>,
    ZoneAllocator<PairPhiPtr>,
    MapSlotTypeValueNode,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorPhiPtrFlatHashMapPolicyPhi = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<*mut Phi, *mut Phi>,
    HashEqHash<*mut Phi>,
    HashEqEq<*mut Phi>,
    ZoneAllocatorPhi,
    map_slot_type<*mut Phi, *mut Phi>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorValueNodePtrFlatHashMapPolicyIsize = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<*mut ValueNode, isize>,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocatorValueNodePtrPairIsize,
    map_slot_type<*mut ValueNode, isize>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorValueNodePtrFlatHashMapPolicyValueNode = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<*mut ValueNode, *mut ValueNode>,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocatorValueNodePtrPairValueNode,
    map_slot_type<*mut ValueNode, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorHeapObjectHeaderPtrFlatHashSetPolicy =
    raw_hash_set_const_iterator<FlatHashSetPolicy<*const HeapObjectHeader>, *const HeapObjectHeader>;

#[cfg(feature = "redline")]
pub type RawHashSetConstIteratorBinding =
    raw_hash_set_const_iterator<FlatHashSetPolicy<*const Binding>, *const Binding>;

#[cfg(feature = "redline")]
pub type RawHashSetConstIteratorNode = raw_hash_set_const_iterator<FlatHashSetPolicy<*const Node>, *const Node>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorPackNode =
    raw_hash_set_const_iterator<FlatHashSetPolicy<*const PackNode>, *const PackNode>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorHeapObjectHeaderPtrFlatHashSetPolicy_2 =
    raw_hash_set_const_iterator<FlatHashSetPolicy<*mut HeapObjectHeader>, *mut HeapObjectHeader>;

pub type RawHashSetConstIteratorI32FlatHashSetPolicy = raw_hash_set_const_iterator<FlatHashSetPolicy<i32>, i32>;

#[cfg(feature = "unittests")]
pub type RawHashSetConstIteratorPrefilter =
    raw_hash_set_const_iterator_2<FlatHashSetPolicy<*mut Prefilter>, PrefilterHash, PrefilterEqual, *mut Prefilter>;

#[cfg(feature = "redline")]
pub type RawHashSetConstIteratorBinding_2 = raw_hash_set_const_iterator<FlatHashSetPolicy<*mut Binding>, *mut Binding>;

pub type RawHashSetConstIteratorString =
    raw_hash_set_const_iterator<FlatHashSetPolicy<basic_string<i8>>, basic_string<i8>>;

pub type RawHashSetConstIteratorStringView =
    raw_hash_set_const_iterator<FlatHashSetPolicyStringView, basic_string_view<i8, CharTraitsI8>>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorU32 =
    RawHashSetConstIteratorZoneAllocator<FlatHashSetPolicy<u32>, Hash<u32>, equal_to<u32>, ZoneAllocator<u32>, u32>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorIsolatePtrFlatHashSetPolicy =
    raw_hash_set_const_iterator<FlatHashSetPolicy<*mut Isolate>, *mut Isolate>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorStringTaggedFlatHashSetPolicy =
    raw_hash_set_const_iterator_2<FlatHashSetPolicy<Tagged<String>>, ObjectHasher, KeyEqualSafe>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorNone = RawHashSetConstIteratorZoneAllocator<
    FlatHashSetPolicy<V<None_>>,
    Hash<V<None_>>,
    equal_to<V<None_>>,
    ZoneAllocator<V<None_>>,
    V<None_>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorBasicBlockPtrFlatHashSetPolicy = RawHashSetConstIteratorZoneAllocator<
    FlatHashSetPolicy<*mut BasicBlock>,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocator<*mut BasicBlock>,
    *mut BasicBlock,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorDeoptFramePtrFlatHashSetPolicy = RawHashSetConstIteratorZoneAllocator<
    FlatHashSetPolicy<*mut DeoptFrame>,
    HashEqHash<*mut DeoptFrame>,
    HashEqEq<*mut DeoptFrame>,
    ZoneAllocator<*mut DeoptFrame>,
    *mut DeoptFrame,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorPhiPtrFlatHashSetPolicy = RawHashSetConstIteratorZoneAllocator<
    FlatHashSetPolicy<*mut Phi>,
    HashEqHash<*mut Phi>,
    HashEqEq<*mut Phi>,
    ZoneAllocator<*mut Phi>,
    *mut Phi,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorValueNodePtrFlatHashSetPolicy = RawHashSetConstIteratorZoneAllocator<
    FlatHashSetPolicy<*mut ValueNode>,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocator<*mut ValueNode>,
    *mut ValueNode,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorVirtualObject =
    raw_hash_set_const_iterator<FlatHashSetPolicy<*mut VirtualObject>, *mut VirtualObject>;

#[cfg(feature = "v8")]
impl<Policy: Copy, T: Copy> Inc for raw_hash_set_const_iterator<Policy, T> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self { raw_hash_set_const_iterator::<Policy, T>::inc(this) }
}

impl<Policy: Copy, T: Copy> Ne for *const raw_hash_set_const_iterator<Policy, T> {
    #[inline(always)]
    unsafe fn ne(a: Self, b: Self) -> bool { ne_const_iterator_2::<Policy, T>(a, b) }
}

pub trait New<const N: bool>: Sized {
    unsafe fn new() -> Self;
}

impl<Policy: Copy, const N: bool> New<N> for raw_hash_set<Policy>
where
    CommonFields: CreateDefault<N>,
{
    #[inline(always)]
    unsafe fn new() -> Self { raw_hash_set::<Policy>::new::<N>() }
}

impl<Policy: Copy, Params0: Copy, Params1: Copy, const N: bool> New<N> for raw_hash_set_2<Policy, Params0, Params1>
where
    CommonFields: CreateDefault<N>,
{
    #[inline(always)]
    unsafe fn new() -> Self { raw_hash_set_2::<Policy, Params0, Params1>::new::<N>() }
}

pub trait Construct_4<InputIter, T, U, V, const N: bool>: Sized {
    unsafe fn construct(
        this: *mut Self,
        first: InputIter,
        last: InputIter,
        reservation_size: usize,
        hash: T,
        eq: U,
        alloc_: V,
    );
}

impl<U: Copy, V: Copy, W: Copy, T: Copy, const N: bool> Construct_4<__wrap_iter<U>, V, W, allocator<T>, N>
    for raw_hash_set<FlatHashSetPolicy<T>>
where
    CommonFields: CreateDefault<N>,
    FlatHashSetPolicy<T>: Value,
    __wrap_iter<U>: Sub<U>,
    Self: InsertRange<__wrap_iter<U>>,
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        first: __wrap_iter<U>,
        last: __wrap_iter<U>,
        reservation_size: usize,
        hash: V,
        eq: W,
        alloc_: allocator<T>,
    ) {
        raw_hash_set::<FlatHashSetPolicy<T>>::construct_with_first::<U, V, W, N>(
            this,
            first,
            last,
            reservation_size,
            hash,
            eq,
            alloc_,
        )
    }
}

#[cfg(feature = "redline")]
impl
    Construct_4<
        RawHashSetConstIteratorStringView,
        *const StringHash,
        *const StringEq,
        *const AllocatorStringViewBasicStringView,
        false,
    > for raw_hash_set<FlatHashSetPolicyStringView>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        first: RawHashSetConstIteratorStringView,
        last: RawHashSetConstIteratorStringView,
        reservation_size: usize,
        hash: *const StringHash,
        eq: *const StringEq,
        alloc_: *const AllocatorStringViewBasicStringView,
    ) {
        raw_hash_set::<FlatHashSetPolicyStringView>::construct_with_first_const_iterator(
            this,
            first,
            last,
            reservation_size,
            hash,
            eq,
            alloc_,
        )
    }
}

pub trait ConstructCopy: Sized {
    unsafe fn construct_copy(this: *mut Self, that: *const Self);
}

#[cfg(feature = "v8")]
impl ConstructCopy for raw_hash_set<FlatHashSetPolicy<i32>> {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, that: *const Self) {
        raw_hash_set::<FlatHashSetPolicy<i32>>::construct_copy(this, that)
    }
}

#[cfg(feature = "unittests")]
impl ConstructCopy for RawHashSetU32ZoneAllocator {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, that: *const Self) {
        RawHashSetU32ZoneAllocator::construct_copy(this, that)
    }
}

pub trait NewMove<const N: bool, T, U, V, const M: bool>: Sized {
    unsafe fn new_move(that: *mut Self) -> Self;
}

impl<Policy: Copy, const N: bool, T: Copy, U: Copy, V: Copy, const M: bool> NewMove<N, T, U, V, M>
    for raw_hash_set<Policy>
where
    CommonFields: CreateDefault<M>,
{
    #[inline(always)]
    unsafe fn new_move(that: *mut Self) -> Self { raw_hash_set::<Policy>::new_move::<N, T, U, V, M>(that) }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy, U: Copy> NewMove<false, U, (), (), false>
    for RawHashSetZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>>
{
    #[inline(always)]
    unsafe fn new_move(that: *mut Self) -> Self {
        RawHashSetZoneAllocator::<Policy, Params0, Params1, ZoneAllocator<T>>::new_move::<U>(that)
    }
}

#[cfg(feature = "v8")]
impl NewMove<false, (), (), (), false> for RawHashSetJSObject {
    #[inline(always)]
    unsafe fn new_move(that: *mut Self) -> Self { RawHashSetJSObject::new_move(that) }
}

pub trait Destroy<const N: u32>: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl<Policy: Copy, const N: u32> Destroy<N> for raw_hash_set<Policy>
where
    DtorPolicy: R<N, 8>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { raw_hash_set::<Policy>::destroy::<N>(this) }
}

impl<Policy: Copy, Params0: Copy, Params1: Copy> Destroy<0> for raw_hash_set_2<Policy, Params0, Params1>
where
    Self: DestructorImpl,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { raw_hash_set_2::<Policy, Params0, Params1>::destroy(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Destroy<0>
    for RawHashSetZoneAllocator<FlatHashSetPolicy<*mut T>, HashEqHash<*mut T>, HashEqEq<*mut T>, ZoneAllocator<*mut T>>
where
    Self: P,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        RawHashSetZoneAllocator::<FlatHashSetPolicy<*mut T>, HashEqHash<*mut T>, HashEqEq<*mut T>, ZoneAllocator<*mut T>>::destroy_3(this)
    }
}

pub trait Erase<Policy, T>: Sized {
    unsafe fn erase(this: *mut Self, it: raw_hash_set_iterator<Policy, T>);
}

#[cfg(feature = "unittests")]
impl Erase<FlatHashMapPolicy<*mut Regexp, i32>, map_slot_type<*mut Regexp, i32>> for RawHashSetI32Regexp {
    #[inline(always)]
    unsafe fn erase(this: *mut Self, it: RawHashSetIteratorRegexp) {
        RawHashSetI32Regexp::erase_raw_hash_set_iterator::<map_slot_type<*mut Regexp, i32>>(this, it)
    }
}

#[cfg(feature = "redline")]
impl Erase<FlatHashMapPolicyBinding, MapSlotTypeBinding> for raw_hash_set<FlatHashMapPolicyBinding> {
    #[inline(always)]
    unsafe fn erase(this: *mut Self, it: raw_hash_set_iterator<FlatHashMapPolicyBinding, MapSlotTypeBinding>) {
        raw_hash_set::<FlatHashMapPolicyBinding>::erase_raw_hash_set_iterator::<MapSlotTypeBinding>(this, it)
    }
}

impl<T: Copy> Erase<FlatHashSetPolicy<T>, T> for raw_hash_set<FlatHashSetPolicy<T>> {
    #[inline(always)]
    unsafe fn erase(this: *mut Self, it: raw_hash_set_iterator<FlatHashSetPolicy<T>, T>) {
        raw_hash_set::<FlatHashSetPolicy<T>>::erase_raw_hash_set_iterator::<T>(this, it)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    Erase<
        FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>,
        map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
    > for raw_hash_set<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>
where
    T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn erase(
        this: *mut Self,
        it: raw_hash_set_iterator<
            FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>,
            map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
        >,
    ) {
        raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>::erase_raw_hash_set_iterator_2(
            this, it,
        )
    }
}

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableHeapObjectHeaderTraceDescriptor =
    RawHashSetEmplaceDecomposable<FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableHeapObjectHeaderWrapperInfo =
    RawHashSetEmplaceDecomposable<FlatHashMapPolicy<*const HeapObjectHeader, WrapperInfo>>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableAstRawString = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashMapPolicy<*const AstRawString, i32>,
    HashEqHash<*const AstRawString>,
    HashEqEq<*const AstRawString>,
    ZoneAllocatorAstRawStringPtrPairI32,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableInstruction = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashMapPolicy<*const Instruction, SourcePosition>,
    HashEqHash<*const Instruction>,
    HashEqEq<*const Instruction>,
    ZoneAllocatorInstruction,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableNodeBase =
    RawHashSetEmplaceDecomposable<FlatHashMapPolicy<*const NodeBase, MaglevGraphLabellerNodeInfo>>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableBasePage =
    RawHashSetEmplaceDecomposable_2<FlatHashMapPolicy<*mut BasePage, isize>, hash<*mut BasePage>>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableI32FlatHashMapPolicyI32Hash = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashMapPolicyOpIndexSnapshotTableKeyDoublyThreadedList,
    Hash<i32>,
    equal_to<i32>,
    ZoneAllocator<PairI32ConstOpIndex>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableI32FlatHashMapPolicyI32 =
    RawHashSetEmplaceDecomposable<FlatHashMapPolicy<i32, *mut HeapEntry>>;

#[cfg(feature = "unittests")]
pub type RawHashSetEmplaceDecomposableDFAStatePtrFlatHashMapPolicy =
    RawHashSetEmplaceDecomposable<FlatHashMapPolicy<*mut DFAState, i32>>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableOpIndexPairFlatHashMapPolicy = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashMapPolicyStoreObservability,
    HashOpIndex,
    EqualToOpIndex,
    ZoneAllocator<PairOpIndexPairConst>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableU32FlatHashMapPolicyU32 = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashMapPolicy<u32, u32>,
    Hash<u32>,
    equal_to<u32>,
    ZoneAllocatorU32PairU32,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableU32FlatHashMapPolicyHeapEntry =
    RawHashSetEmplaceDecomposable<FlatHashMapPolicy<u32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableU32FlatHashMapPolicyRegallocLoopInfo =
    RawHashSetEmplaceDecomposable<FlatHashMapPolicy<u32, RegallocLoopInfo>>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableIsolatePooledVirtualMemory =
    RawHashSetEmplaceDecomposable<FlatHashMapPolicy<*mut Isolate, VectorPooledVirtualMemory>>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableIsolatePooledPage =
    RawHashSetEmplaceDecomposable<FlatHashMapPolicy<*mut Isolate, VectorPooledPage>>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableMutablePage =
    RawHashSetEmplaceDecomposable_2<FlatHashMapPolicy<*mut MutablePage, UniquePtrTypedSlots>, HashMutablePage>;

pub type RawHashSetEmplaceDecomposableWasmCodePointer =
    RawHashSetEmplaceDecomposable<FlatHashMapPolicy<WasmCodePointer, u32>>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableBlock = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashMapPolicy<*mut Block, BlockPhis>,
    HashEqHash<*mut Block>,
    HashEqEq<*mut Block>,
    ZoneAllocatorBlockPtrPairBlockPhis,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableMemoryAddress = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>,
    Hash<MemoryAddress>,
    equal_to<MemoryAddress>,
    ZoneAllocatorMemoryAddress,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableOpIndexFlatHashMapPolicyBaseData = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashMapPolicy<OpIndex, BaseData>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexPairBaseData,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableOpIndexFlatHashMapPolicyBlockIndex = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashMapPolicy<OpIndex, BlockIndex>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexPairBlockIndex,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableOpIndexFlatHashMapPolicyBool = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashMapPolicyBool,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstBool>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableOpIndexFlatHashMapPolicyMapMaskAndOr = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashMapPolicyMapMaskAndOr,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstMapMaskAndOr>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableOpIndexFlatHashMapPolicyValueType = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashMapPolicyValueType,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstValueType>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableStringVFlatHashMapPolicy = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashMapPolicyElidedStringPart,
    Hash<V<String>>,
    equal_to<V<String>>,
    ZoneAllocator<PairStringVConst>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableDeoptFramePtrFlatHashMapPolicy = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashMapPolicyRegister,
    HashEqHash<*mut DeoptFrame>,
    HashEqEq<*mut DeoptFrame>,
    ZoneAllocator<PairDeoptFramePtr>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableInlinedAllocation = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus>,
    HashEqHash<*mut InlinedAllocation>,
    HashEqEq<*mut InlinedAllocation>,
    ZoneAllocatorInlinedAllocationPtrPairCandidateStatus,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableObjectField = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashMapPolicy<ObjectField, SnapshotTableKeyObjectField>,
    Hash<ObjectField>,
    equal_to<ObjectField>,
    ZoneAllocatorObjectField,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableValueNodePtrFlatHashMapPolicyIsize = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashMapPolicy<*mut ValueNode, isize>,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocatorValueNodePtrPairIsize,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableValueNodePtrFlatHashMapPolicyBasicBlock =
    RawHashSetEmplaceDecomposableZoneAllocator<
        FlatHashMapPolicy<*mut ValueNode, *mut BasicBlock>,
        HashEqHash<*mut ValueNode>,
        HashEqEq<*mut ValueNode>,
        ZoneAllocatorValueNodePtrPairBasicBlock,
    >;

#[cfg(feature = "unittests")]
pub type RawHashSetEmplaceDecomposableI32VectorDictionaryEntryFlatHashSetPolicy =
    RawHashSetEmplaceDecomposable<FlatHashSetPolicy<DictionaryEntry<VectorI32Allocator>>>;

#[cfg(feature = "unittests")]
pub type RawHashSetEmplaceDecomposableU8 =
    RawHashSetEmplaceDecomposable<FlatHashSetPolicy<DictionaryEntry<VectorWasmType>>>;

#[cfg(feature = "unittests")]
pub type RawHashSetEmplaceDecomposableU16 =
    RawHashSetEmplaceDecomposable<FlatHashSetPolicy<DictionaryEntry<VectorU16Allocator>>>;

#[cfg(feature = "unittests")]
pub type RawHashSetEmplaceDecomposableDFAStatePtrFlatHashSetPolicy =
    RawHashSetEmplaceDecomposableFlatHashSetPolicy<FlatHashSetPolicy<*mut DFAState>, StateHash, StateEqual>;

#[cfg(feature = "unittests")]
pub type RawHashSetEmplaceDecomposablePrefilter =
    RawHashSetEmplaceDecomposableFlatHashSetPolicy<FlatHashSetPolicy<*mut Prefilter>, PrefilterHash, PrefilterEqual>;

pub type RawHashSetEmplaceDecomposableString = RawHashSetEmplaceDecomposable<FlatHashSetPolicy<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableU32FlatHashSetPolicy =
    RawHashSetEmplaceDecomposableZoneAllocator<FlatHashSetPolicy<u32>, Hash<u32>, equal_to<u32>, ZoneAllocator<u32>>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableStringTaggedFlatHashSetPolicy =
    RawHashSetEmplaceDecomposableFlatHashSetPolicy<FlatHashSetPolicy<Tagged<String>>, ObjectHasher, KeyEqualSafe>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableJSObject = RawHashSetEmplaceDecomposableFlatHashSetPolicy<
    FlatHashSetPolicy<TaggedUnion<UnionCppHeapExternalObject>>,
    ObjectHasher,
    KeyEqualSafe,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableNone = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashSetPolicy<V<None_>>,
    Hash<V<None_>>,
    equal_to<V<None_>>,
    ZoneAllocator<V<None_>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableBasicBlock = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashSetPolicy<*mut BasicBlock>,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocator<*mut BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableDeoptFramePtrFlatHashSetPolicy = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashSetPolicy<*mut DeoptFrame>,
    HashEqHash<*mut DeoptFrame>,
    HashEqEq<*mut DeoptFrame>,
    ZoneAllocator<*mut DeoptFrame>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposablePhi = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashSetPolicy<*mut Phi>,
    HashEqHash<*mut Phi>,
    HashEqEq<*mut Phi>,
    ZoneAllocator<*mut Phi>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetEmplaceDecomposableValueNodePtrFlatHashSetPolicy = RawHashSetEmplaceDecomposableZoneAllocator<
    FlatHashSetPolicy<*mut ValueNode>,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocator<*mut ValueNode>,
>;

#[cfg(feature = "torque_base")]
pub type RawHashSetEmplaceDecomposableItem = RawHashSetEmplaceDecomposable_2<NodeHashSetPolicy, hash<Item>>;

pub trait Call_2<T, U, V, K, Args0>: Sized {
    unsafe fn call(this: *const Self, key: Args0, args: Args0, args_3: *mut U) -> pair<V, bool>;
}

pub trait Call<T, U, Args0>: Sized {
    unsafe fn call(this: *const Self, key: *const T, args: *const T) -> pair<U, bool>;
}

#[cfg(feature = "v8")]
impl
    container_memory::Call_2<
        *const *const HeapObjectHeader,
        *mut *const HeapObjectHeader,
        TraceDescriptor,
        pair<RawHashSetIteratorHeapObjectHeaderPtrFlatHashMapPolicyTraceDescriptor, bool>,
        *const HeapObjectHeader,
        *const HeapObjectHeader,
        *mut TraceDescriptor,
    > for RawHashSetEmplaceDecomposableHeapObjectHeaderTraceDescriptor
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const *const HeapObjectHeader,
        args: *mut *const HeapObjectHeader,
        args_3: *mut TraceDescriptor,
    ) -> pair<RawHashSetIteratorHeapObjectHeaderPtrFlatHashMapPolicyTraceDescriptor, bool> {
        RawHashSetEmplaceDecomposableHeapObjectHeaderTraceDescriptor::call::<
            TraceDescriptor,
            *const HeapObjectHeader,
            *mut TraceDescriptor,
        >(this, key, args, args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    container_memory::Call_2<
        *const T,
        *mut T,
        *mut U,
        pair<raw_hash_set_iterator<FlatHashMapPolicy<T, V>, map_slot_type<T, V>>, bool>,
        T,
        T,
        *mut U,
    > for RawHashSetEmplaceDecomposable<FlatHashMapPolicy<T, V>>
where
    raw_hash_set<FlatHashMapPolicy<T, V>>: FindOrPrepareInsert<T, map_slot_type<T, V>, (), ()>,
    *mut pair<T, V>: ConstructAt<T, *mut U, T, *mut U> + ConstructAt<T, *mut U, T, *mut U>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const T,
        args: *mut T,
        args_3: *mut *mut U,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<T, V>, map_slot_type<T, V>>, bool> {
        RawHashSetEmplaceDecomposable::<FlatHashMapPolicy<T, V>>::call::<*mut U, T, *mut U>(this, key, args, args_3)
    }
}

#[cfg(feature = "unittests")]
impl
    container_memory::Call_2<
        *const *mut DFAState,
        *mut *mut DFAState,
        i32,
        pair<RawHashSetIteratorDFAStatePtrFlatHashMapPolicy, bool>,
        *mut DFAState,
        *mut *mut DFAState,
        i32,
    > for RawHashSetEmplaceDecomposableDFAStatePtrFlatHashMapPolicy
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const *mut DFAState,
        args: *mut *mut DFAState,
        args_3: *mut i32,
    ) -> pair<RawHashSetIteratorDFAStatePtrFlatHashMapPolicy, bool> {
        RawHashSetEmplaceDecomposableDFAStatePtrFlatHashMapPolicy::call::<i32, *mut *mut DFAState, i32>(
            this, key, args, args_3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    container_memory::Call_2<
        *const u32,
        *mut u32,
        SnapshotTableSnapshot<*mut ValueNode>,
        PairRawHashSetIterator_8,
        u32,
        u32,
        SnapshotTableSnapshot<*mut ValueNode>,
    > for RawHashSetEmplaceDecomposable<FlatHashMapPolicySnapshotTableSnapshotU32>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const u32,
        args: *mut u32,
        args_3: *mut SnapshotTableSnapshot<*mut ValueNode>,
    ) -> PairRawHashSetIterator_8 {
        RawHashSetEmplaceDecomposable::<FlatHashMapPolicySnapshotTableSnapshotU32>::call::<
            SnapshotTableSnapshot<*mut ValueNode>,
            u32,
            SnapshotTableSnapshot<*mut ValueNode>,
        >(this, key, args, args_3)
    }
}

#[cfg(feature = "v8")]
impl
    container_memory::Call_2<
        *const usize,
        *mut usize,
        Handle<HeapNumber>,
        PairRawHashSetIterator_9,
        usize,
        usize,
        Handle<HeapNumber>,
    > for RawHashSetEmplaceDecomposable<FlatHashMapPolicyHeapNumber>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const usize,
        args: *mut usize,
        args_3: *mut Handle<HeapNumber>,
    ) -> PairRawHashSetIterator_9 {
        RawHashSetEmplaceDecomposable::<FlatHashMapPolicyHeapNumber>::call::<
            Handle<HeapNumber>,
            usize,
            Handle<HeapNumber>,
        >(this, key, args, args_3)
    }
}

#[cfg(feature = "v8")]
impl
    container_memory::Call_2<
        *const WasmCodePointer,
        *mut WasmCodePointer,
        u32,
        pair<RawHashSetIteratorWasmCodePointer, bool>,
        WasmCodePointer,
        WasmCodePointer,
        *mut u32,
    > for RawHashSetEmplaceDecomposableWasmCodePointer
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const WasmCodePointer,
        args: *mut WasmCodePointer,
        args_3: *mut u32,
    ) -> pair<RawHashSetIteratorWasmCodePointer, bool> {
        RawHashSetEmplaceDecomposableWasmCodePointer::call::<u32, WasmCodePointer, *mut u32>(this, key, args, args_3)
    }
}

#[cfg(feature = "v8")]
impl
    container_memory::Call_2<
        *const *const HeapObjectHeader,
        *mut *const HeapObjectHeader,
        WrapperInfo,
        pair<RawHashSetIteratorHeapObjectHeaderPtrFlatHashMapPolicyWrapperInfo, bool>,
        *const HeapObjectHeader,
        *mut *const HeapObjectHeader,
        *mut WrapperInfo,
    > for RawHashSetEmplaceDecomposableHeapObjectHeaderWrapperInfo
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const *const HeapObjectHeader,
        args: *mut *const HeapObjectHeader,
        args_3: *mut WrapperInfo,
    ) -> pair<RawHashSetIteratorHeapObjectHeaderPtrFlatHashMapPolicyWrapperInfo, bool> {
        RawHashSetEmplaceDecomposableHeapObjectHeaderWrapperInfo::call_ptr::<*mut WrapperInfo>(this, key, args, args_3)
    }
}

#[cfg(feature = "v8")]
impl
    container_memory::Call_2<
        *const *const NodeBase,
        *mut *const NodeBase,
        MaglevGraphLabellerNodeInfo,
        pair<RawHashSetIteratorNodeBaseNodeBase, bool>,
        *const NodeBase,
        *mut *const NodeBase,
        MaglevGraphLabellerNodeInfo,
    > for RawHashSetEmplaceDecomposableNodeBase
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const *const NodeBase,
        args: *mut *const NodeBase,
        args_3: *mut MaglevGraphLabellerNodeInfo,
    ) -> pair<RawHashSetIteratorNodeBaseNodeBase, bool> {
        RawHashSetEmplaceDecomposableNodeBase::call_ptr::<MaglevGraphLabellerNodeInfo>(this, key, args, args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    container_memory::Call_2<
        *const T,
        *mut T,
        U,
        pair<
            RawHashSetIteratorZoneAllocator<
                FlatHashMapPolicy<T, U>,
                V,
                W,
                ZoneAllocator<pair<T, U>>,
                map_slot_type<T, U>,
            >,
            bool,
        >,
        T,
        *mut T,
        *mut X,
    > for RawHashSetEmplaceDecomposableZoneAllocator<FlatHashMapPolicy<T, U>, V, W, ZoneAllocator<pair<T, U>>>
where
    RawHashSetZoneAllocator<FlatHashMapPolicy<T, U>, V, W, ZoneAllocator<pair<T, U>>>:
        FindOrPrepareInsertSmall<T, map_slot_type<T, U>, ()> + ToSlot<map_slot_type<T, U>>,
    HashElement<V, true, 0>: container_memory::Call<T, T>,
    FlatHashMapPolicy<T, U>: Value_2<V, W, ZoneAllocator<pair<T, U>>>,
    FunctionRef_4: function_ref::New<*mut HashKey<V, T, true, 0>, HashKey<V, T, true, 0>>,
    *mut pair<T, U>: ConstructAt<T, U, *mut T, *mut X> + ConstructAt<T, U, *mut T, *mut X>,
    EqualElement<T, W>: container_memory::Call_2<T, *const T, U, bool, T, *const T, *mut U>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const T,
        args: *mut T,
        args_3: *mut U,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<FlatHashMapPolicy<T, U>, V, W, ZoneAllocator<pair<T, U>>, map_slot_type<T, U>>,
        bool,
    > {
        RawHashSetEmplaceDecomposableZoneAllocator::<FlatHashMapPolicy<T, U>, V, W, ZoneAllocator<pair<T, U>>>::call::<
            *mut T,
            *mut T,
            *mut X,
        >(this, key, args, args_3)
    }
}

#[cfg(feature = "v8")]
impl
    container_memory::Call_2<
        *const *const Instruction,
        *mut *const Instruction,
        SourcePosition,
        pair<RawHashSetIteratorInstruction, bool>,
        *const Instruction,
        *const Instruction,
        SourcePosition,
    > for RawHashSetEmplaceDecomposableInstruction
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const *const Instruction,
        args: *mut *const Instruction,
        args_3: *mut SourcePosition,
    ) -> pair<RawHashSetIteratorInstruction, bool> {
        RawHashSetEmplaceDecomposableInstruction::call::<*mut *const Instruction, *const Instruction, SourcePosition>(
            this, key, args, args_3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    container_memory::Call_2<
        *const u32,
        *mut u32,
        u32,
        pair<RawHashSetIteratorU32FlatHashMapPolicyU32, bool>,
        u32,
        u32,
        u32,
    > for RawHashSetEmplaceDecomposableU32FlatHashMapPolicyU32
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const u32,
        args: *mut u32,
        args_3: *mut u32,
    ) -> pair<RawHashSetIteratorU32FlatHashMapPolicyU32, bool> {
        RawHashSetEmplaceDecomposableU32FlatHashMapPolicyU32::call::<*mut u32, u32, u32>(this, key, args, args_3)
    }
}

#[cfg(feature = "v8")]
impl
    container_memory::Call_2<
        *const OpIndex,
        *const OpIndex,
        BlockIndex,
        pair<RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex, bool>,
        OpIndex,
        OpIndex,
        BlockIndex,
    > for RawHashSetEmplaceDecomposableOpIndexFlatHashMapPolicyBlockIndex
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const OpIndex,
        args: *const OpIndex,
        args_3: *mut BlockIndex,
    ) -> pair<RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex, bool> {
        RawHashSetEmplaceDecomposableOpIndexFlatHashMapPolicyBlockIndex::call::<*const OpIndex, OpIndex, BlockIndex>(
            this, key, args, args_3,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    container_memory::Call_2<
        *const OpIndex,
        *mut OpIndex,
        SnapshotTableKey<T, NoKeyData>,
        pair<
            RawHashSetIteratorZoneAllocator<
                FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>,
                Hash<OpIndex>,
                equal_to<OpIndex>,
                ZoneAllocator<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
                map_slot_type<OpIndex, SnapshotTableKey<T, NoKeyData>>,
            >,
            bool,
        >,
        OpIndex,
        OpIndex,
        SnapshotTableKey<T, NoKeyData>,
    >
    for RawHashSetEmplaceDecomposableZoneAllocator<
        FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>,
        Hash<OpIndex>,
        equal_to<OpIndex>,
        ZoneAllocator<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
    >
where
    RawHashSetZoneAllocator<
        FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>,
        Hash<OpIndex>,
        equal_to<OpIndex>,
        ZoneAllocator<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
    >: ToSlot<map_slot_type<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
    FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>:
        Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const OpIndex,
        args: *mut OpIndex,
        args_3: *mut SnapshotTableKey<T, NoKeyData>,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            ZoneAllocator<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
            map_slot_type<OpIndex, SnapshotTableKey<T, NoKeyData>>,
        >,
        bool,
    > {
        RawHashSetEmplaceDecomposableZoneAllocator::<
            FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            ZoneAllocator<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
        >::call::<*mut OpIndex, OpIndex, SnapshotTableKey<T, NoKeyData>>(this, key, args, args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    container_memory::Call_2<
        *const T,
        *mut T,
        pair<U, V>,
        pair<
            RawHashSetIteratorZoneAllocator<
                FlatHashMapPolicy<T, pair<U, V>>,
                W,
                X,
                ZoneAllocator<pair<T, pair<U, V>>>,
                map_slot_type<T, pair<U, V>>,
            >,
            bool,
        >,
        T,
        Y,
        pair<U, V>,
    >
    for RawHashSetEmplaceDecomposableZoneAllocator<
        FlatHashMapPolicy<T, pair<U, V>>,
        W,
        X,
        ZoneAllocator<pair<T, pair<U, V>>>,
    >
where
    RawHashSetZoneAllocator<FlatHashMapPolicy<T, pair<U, V>>, W, X, ZoneAllocator<pair<T, pair<U, V>>>>:
        FindOrPrepareInsertSmall<T, map_slot_type<T, pair<U, V>>, ()> + ToSlot<map_slot_type<T, pair<U, V>>>,
    HashElement<W, true, 0>: container_memory::Call<T, T>,
    FlatHashMapPolicy<T, pair<U, V>>: Value_2<W, X, ZoneAllocator<pair<T, pair<U, V>>>>,
    FunctionRef_4: function_ref::New<*mut HashKey<W, T, true, 0>, HashKey<W, T, true, 0>>,
    EqualElement<T, X>: container_memory::Call_2<T, *const T, pair<U, V>, bool, T, *const T, *mut pair<U, V>>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const T,
        args: *mut T,
        args_3: *mut pair<U, V>,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, pair<U, V>>,
            W,
            X,
            ZoneAllocator<pair<T, pair<U, V>>>,
            map_slot_type<T, pair<U, V>>,
        >,
        bool,
    > {
        RawHashSetEmplaceDecomposableZoneAllocator::<
            FlatHashMapPolicy<T, pair<U, V>>,
            W,
            X,
            ZoneAllocator<pair<T, pair<U, V>>>,
        >::call::<*mut T, Y, pair<U, V>>(this, key, args, args_3)
    }
}

#[cfg(feature = "v8")]
impl
    container_memory::Call_2<
        *const *mut InlinedAllocation,
        *mut *mut InlinedAllocation,
        CandidateStatus,
        pair<RawHashSetIteratorInlinedAllocationCandidateStatus, bool>,
        *mut InlinedAllocation,
        *mut InlinedAllocation,
        CandidateStatus,
    > for RawHashSetEmplaceDecomposableInlinedAllocation
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const *mut InlinedAllocation,
        args: *mut *mut InlinedAllocation,
        args_3: *mut CandidateStatus,
    ) -> pair<RawHashSetIteratorInlinedAllocationCandidateStatus, bool> {
        RawHashSetEmplaceDecomposableInlinedAllocation::call::<
            *mut *mut InlinedAllocation,
            *mut InlinedAllocation,
            CandidateStatus,
        >(this, key, args, args_3)
    }
}

#[cfg(feature = "v8")]
impl
    container_memory::Call_2<
        *const ObjectField,
        *mut ObjectField,
        SnapshotTableKeyObjectField,
        pair<RawHashSetIteratorObjectField, bool>,
        ObjectField,
        ObjectField,
        SnapshotTableKeyObjectField,
    > for RawHashSetEmplaceDecomposableObjectField
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const ObjectField,
        args: *mut ObjectField,
        args_3: *mut SnapshotTableKeyObjectField,
    ) -> pair<RawHashSetIteratorObjectField, bool> {
        RawHashSetEmplaceDecomposableObjectField::call::<*mut ObjectField, ObjectField, SnapshotTableKeyObjectField>(
            this, key, args, args_3,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, Args1: Copy, Params0: Copy>
    Call_2<
        T,
        Args1,
        RawHashSetIteratorHash<FlatHashMapPolicy<*mut T, Args1>, Params0, map_slot_type<*mut T, Args1>>,
        *mut T,
        *const *mut T,
    > for RawHashSetEmplaceDecomposable_2<FlatHashMapPolicy<*mut T, Args1>, Params0>
where
    raw_hash_set_3<FlatHashMapPolicy<*mut T, Args1>, Params0>: FindOrPrepareInsertSmall_3<*mut T, map_slot_type<*mut T, Args1>>
        + HashOf_2<*mut T, *mut T>
        + Construct_3<T, Args1, *const *mut T>,
    EqualElement<*mut T, HashEqEq<*mut T>>:
        container_memory::Call_2<*mut T, *const *mut T, Args1, bool, *mut T, *const *mut T, *mut Args1>,
    FlatHashMapPolicy<*mut T, Args1>: Value_4<Params0>,
    FunctionRef_4: function_ref::New<*mut HashKey<Params0, *mut T, false, 8>, HashKey<Params0, *mut T, false, 8>>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const *mut T,
        args: *const *mut T,
        args_3: *mut Args1,
    ) -> pair<RawHashSetIteratorHash<FlatHashMapPolicy<*mut T, Args1>, Params0, map_slot_type<*mut T, Args1>>, bool>
    {
        RawHashSetEmplaceDecomposable_2::<FlatHashMapPolicy<*mut T, Args1>, Params0>::call(this, key, args, args_3)
    }
}

#[cfg(feature = "v8")]
impl
    container_memory::Call_2<
        *const i32,
        *mut i32,
        DoublyThreadedList<SnapshotTableKeyKeyDataOpIndex, OffsetListTraits>,
        pair<RawHashSetIteratorI32FlatHashMapPolicyI32EqualTo, bool>,
        i32,
        i32,
        DoublyThreadedList<SnapshotTableKeyKeyDataOpIndex, OffsetListTraits>,
    > for RawHashSetEmplaceDecomposableI32FlatHashMapPolicyI32Hash
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const i32,
        args: *mut i32,
        args_3: *mut DoublyThreadedList<SnapshotTableKeyKeyDataOpIndex, OffsetListTraits>,
    ) -> pair<RawHashSetIteratorI32FlatHashMapPolicyI32EqualTo, bool> {
        RawHashSetEmplaceDecomposableI32FlatHashMapPolicyI32Hash::call_move_2::<i32>(this, key, args, args_3)
    }
}

#[cfg(feature = "v8")]
impl
    container_memory::Call_2<
        *const *mut Block,
        *mut *mut Block,
        BlockPhis,
        pair<RawHashSetIteratorBlock, bool>,
        *mut Block,
        *mut *mut Block,
        BlockPhis,
    > for RawHashSetEmplaceDecomposableBlock
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const *mut Block,
        args: *mut *mut Block,
        args_3: *mut BlockPhis,
    ) -> pair<RawHashSetIteratorBlock, bool> {
        RawHashSetEmplaceDecomposableBlock::call_move_2::<*mut *mut Block>(this, key, args, args_3)
    }
}

#[cfg(feature = "v8")]
impl
    container_memory::Call_2<
        *const OpIndex,
        *mut OpIndex,
        BaseData,
        pair<RawHashSetIteratorOpIndexFlatHashMapPolicyBaseData, bool>,
        OpIndex,
        OpIndex,
        BaseData,
    > for RawHashSetEmplaceDecomposableOpIndexFlatHashMapPolicyBaseData
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const OpIndex,
        args: *mut OpIndex,
        args_3: *mut BaseData,
    ) -> pair<RawHashSetIteratorOpIndexFlatHashMapPolicyBaseData, bool> {
        RawHashSetEmplaceDecomposableOpIndexFlatHashMapPolicyBaseData::call_move_2::<OpIndex>(this, key, args, args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    Call_2<
        Isolate,
        vector<T, allocator<T>>,
        raw_hash_set_iterator<
            FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>,
            map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
        >,
        *mut Isolate,
        *const *mut Isolate,
    > for RawHashSetEmplaceDecomposable<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>
where
    FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>: Value,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const *mut Isolate,
        args: *const *mut Isolate,
        args_3: *mut vector<T, allocator<T>>,
    ) -> pair<
        raw_hash_set_iterator<
            FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>,
            map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
        >,
        bool,
    > {
        RawHashSetEmplaceDecomposable::<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>::call_isolate(
            this, key, args, args_3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    container_memory::Call_2<
        *const MemoryAddress,
        *mut MemoryAddress,
        SnapshotTableKeyKeyDataOpIndex,
        pair<RawHashSetIteratorMemoryAddress, bool>,
        MemoryAddress,
        MemoryAddress,
        SnapshotTableKeyKeyDataOpIndex,
    > for RawHashSetEmplaceDecomposableMemoryAddress
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const MemoryAddress,
        args: *mut MemoryAddress,
        args_3: *mut SnapshotTableKeyKeyDataOpIndex,
    ) -> pair<RawHashSetIteratorMemoryAddress, bool> {
        RawHashSetEmplaceDecomposableMemoryAddress::call_memory_address(this, key, args, args_3)
    }
}

impl<K: Copy, T: Copy, U: Copy>
    container_memory::Call_3<*const K, K, pair<raw_hash_set_iterator<FlatHashSetPolicy<K>, K>, bool>, K, T, U>
    for RawHashSetEmplaceDecomposable<FlatHashSetPolicy<K>>
where
    raw_hash_set<FlatHashSetPolicy<K>>: FindOrPrepareInsert<K, K, T, U> + Construct<K, K, K>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const K,
        args: *mut K,
    ) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<K>, K>, bool> {
        RawHashSetEmplaceDecomposable::<FlatHashSetPolicy<K>>::call_move::<T, U>(this, key, args)
    }
}

impl<K: Copy, T: Copy> Call<K, raw_hash_set_iterator<FlatHashSetPolicy<T>, T>, *const K>
    for RawHashSetEmplaceDecomposable<FlatHashSetPolicy<T>>
where
    raw_hash_set<FlatHashSetPolicy<T>>: FindOrPrepareInsert<K, T, (), ()> + Construct<T, K, *const K>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const K,
        args: *const K,
    ) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<T>, T>, bool> {
        RawHashSetEmplaceDecomposable::<FlatHashSetPolicy<T>>::call_2::<K>(this, key, args)
    }
}

impl<K: Copy, Params0: Copy, Params1: Copy, Args0: Copy>
    container_memory::Call_3<
        *const K,
        K,
        pair<raw_hash_set_iterator_2<FlatHashSetPolicy<K>, Params0, Params1, K>, bool>,
        Args0,
        (),
        (),
    > for RawHashSetEmplaceDecomposableFlatHashSetPolicy<FlatHashSetPolicy<K>, Params0, Params1>
where
    raw_hash_set_2<FlatHashSetPolicy<K>, Params0, Params1>:
        FindOrPrepareInsertSoo_3<K, K> + HashOf<K> + Construct_2<K, K, Args0>,
    FlatHashSetPolicy<K>: Value_3<Params0, Params1>,
    FunctionRef_4: function_ref::New<*mut HashKey<Params0, K, false, 8>, HashKey<Params0, K, false, 8>>,
    EqualElement<K, Params1>: DecomposeValue<*mut K, bool, EqualElement<K, Params1>, *mut K>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const K,
        args: *mut K,
    ) -> pair<raw_hash_set_iterator_2<FlatHashSetPolicy<K>, Params0, Params1, K>, bool> {
        RawHashSetEmplaceDecomposableFlatHashSetPolicy::<FlatHashSetPolicy<K>, Params0, Params1>::call::<Args0>(
            this, key, args,
        )
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, Params0: Copy, Params1: Copy, T: Copy>
    container_memory::Call_3<
        *const K,
        K,
        pair<RawHashSetIteratorZoneAllocator<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>, K>, bool>,
        K,
        T,
        (),
    > for RawHashSetEmplaceDecomposableZoneAllocator<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>>
where
    RawHashSetZoneAllocator<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>>:
        FindOrPrepareInsertSoo_2<K, K, T>,
    HashElement<Params0, true, 0>: container_memory::Call<K, K>,
    FlatHashSetPolicy<K>: Value_2<Params0, Params1, ZoneAllocator<K>>,
    FunctionRef_4: function_ref::New<*mut HashKey<Params0, K, true, 0>, HashKey<Params0, K, true, 0>>,
    EqualElement<K, Params1>: container_memory::Call_3<K, K, bool, *mut K, (), ()>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const K,
        args: *mut K,
    ) -> pair<RawHashSetIteratorZoneAllocator<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>, K>, bool> {
        RawHashSetEmplaceDecomposableZoneAllocator::<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>>::call_move::<T>(this, key, args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Call<Tagged<T>, RawHashSetIteratorJSObject, *const Tagged<T>> for RawHashSetEmplaceDecomposableJSObject
where
    RawHashSetJSObject: FindOrPrepareInsertSoo_3<Tagged<T>, TaggedUnion<UnionCppHeapExternalObject>>,
    FunctionRef_4:
        function_ref::New<*mut HashKey<ObjectHasher, Tagged<T>, false, 8>, HashKey<ObjectHasher, Tagged<T>, false, 8>>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const Tagged<T>,
        args: *const Tagged<T>,
    ) -> pair<RawHashSetIteratorJSObject, bool> {
        RawHashSetEmplaceDecomposableJSObject::call_tagged::<T>(this, key, args)
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, Params0: Copy, Params1: Copy>
    Call<K, RawHashSetIteratorZoneAllocator<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>, K>, *const K>
    for RawHashSetEmplaceDecomposableZoneAllocator<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>>
where
    RawHashSetZoneAllocator<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>>:
        FindOrPrepareInsertSoo_2<K, K, ()>,
    HashElement<Params0, true, 0>: container_memory::Call<K, K>,
    FlatHashSetPolicy<K>: Value_2<Params0, Params1, ZoneAllocator<K>>,
    FunctionRef_4: function_ref::New<*mut HashKey<Params0, K, true, 0>, HashKey<Params0, K, true, 0>>,
    EqualElement<K, Params1>: container_memory::Call_3<K, K, bool, *mut K, (), ()>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: *const K,
        args: *const K,
    ) -> pair<RawHashSetIteratorZoneAllocator<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>, K>, bool> {
        RawHashSetEmplaceDecomposableZoneAllocator::<FlatHashSetPolicy<K>, Params0, Params1, ZoneAllocator<K>>::call_2(
            this, key, args,
        )
    }
}

#[cfg(feature = "torque_base")]
impl Call<Item, RawHashSetIteratorItem, Item> for RawHashSetEmplaceDecomposableItem {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const Item, args: *const Item) -> pair<RawHashSetIteratorItem, bool> {
        RawHashSetEmplaceDecomposableItem::call_item(this, key, args)
    }
}

pub trait Construct_3<T, Args1, Args0>: Sized {
    unsafe fn construct(this: *mut Self, slot: *mut map_slot_type<*mut T, Args1>, args: Args0, args_3: *mut Args1);
}

pub trait Construct<T, U, Args0>: Sized {
    unsafe fn construct(this: *mut Self, slot: *mut T, args: U);
}

pub trait Construct_2<T, U, Args0>: Sized {
    unsafe fn construct(this: *mut Self, slot: *mut T, args: U);
}

#[cfg(feature = "v8")]
impl Construct_3<BasePage, isize, *const *mut BasePage> for RawHashSetBasePage {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        slot: *mut map_slot_type<*mut BasePage, isize>,
        args: *const *mut BasePage,
        args_3: *mut isize,
    ) {
        RawHashSetBasePage::construct(this, slot, args, args_3)
    }
}

#[cfg(feature = "v8")]
impl Construct_3<MutablePage, UniquePtrTypedSlots, *const *mut MutablePage> for RawHashSetMutablePage {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        slot: *mut map_slot_type<*mut MutablePage, UniquePtrTypedSlots>,
        args: *const *mut MutablePage,
        args_3: *mut UniquePtrTypedSlots,
    ) {
        RawHashSetMutablePage::construct(this, slot, args, args_3)
    }
}

impl<T: Copy> Construct<*const T, *const T, *const T> for raw_hash_set<FlatHashSetPolicy<*const T>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, slot: *mut *const T, args: *const T) {
        raw_hash_set::<FlatHashSetPolicy<*const T>>::construct_ptr::<*const T>(this, slot, args)
    }
}

impl<T: Copy> Construct<*mut T, *mut T, *mut T> for raw_hash_set<FlatHashSetPolicy<*mut T>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, slot: *mut *mut T, args: *mut T) {
        raw_hash_set::<FlatHashSetPolicy<*mut T>>::construct_ptr::<*mut T>(this, slot, args)
    }
}

impl<T: Copy> Construct<i32, i32, T> for raw_hash_set<FlatHashSetPolicy<i32>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, slot: *mut i32, args: i32) {
        raw_hash_set::<FlatHashSetPolicy<i32>>::construct_ptr::<T>(this, slot, args)
    }
}

impl<T: Copy> Construct<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>, T>
    for raw_hash_set<FlatHashSetPolicyStringView>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        slot: *mut basic_string_view<i8, CharTraitsI8>,
        args: basic_string_view<i8, CharTraitsI8>,
    ) {
        raw_hash_set::<FlatHashSetPolicyStringView>::construct_ptr::<T>(this, slot, args)
    }
}

impl Construct<u8, u8, u8> for raw_hash_set<FlatHashSetPolicy<u8>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, slot: *mut u8, args: u8) {
        raw_hash_set::<FlatHashSetPolicy<u8>>::construct_ptr::<u8>(this, slot, args)
    }
}

impl Construct<u32, u32, u32> for raw_hash_set<FlatHashSetPolicy<u32>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, slot: *mut u32, args: u32) {
        raw_hash_set::<FlatHashSetPolicy<u32>>::construct_ptr::<u32>(this, slot, args)
    }
}

impl Construct<u16, u16, u16> for raw_hash_set<FlatHashSetPolicy<u16>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, slot: *mut u16, args: u16) {
        raw_hash_set::<FlatHashSetPolicy<u16>>::construct_ptr::<u16>(this, slot, args)
    }
}

impl<T: Copy> Construct<*const T, *mut T, *const *mut T> for raw_hash_set<FlatHashSetPolicy<*const T>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, slot: *mut *const T, args: *mut T) {
        raw_hash_set::<FlatHashSetPolicy<*const T>>::construct_ptr_ptr(this, slot, args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Construct<DictionaryEntry<T>, *const DictionaryEntry<T>, *const DictionaryEntry<T>>
    for raw_hash_set<FlatHashSetPolicy<DictionaryEntry<T>>>
where
    T: json_parser::ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, slot: *mut DictionaryEntry<T>, args: *const DictionaryEntry<T>) {
        raw_hash_set::<FlatHashSetPolicy<DictionaryEntry<T>>>::construct_ptr_dictionary_entry(this, slot, args)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> Construct_2<*mut T, *mut T, *mut U>
    for raw_hash_set_2<FlatHashSetPolicy<*mut T>, V, W>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, slot: *mut *mut T, args: *mut T) {
        raw_hash_set_2::<FlatHashSetPolicy<*mut T>, V, W>::construct::<*mut U>(this, slot, args)
    }
}

#[cfg(feature = "v8")]
impl Construct_2<Tagged<String>, Tagged<String>, Tagged<String>> for RawHashSetString_2 {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, slot: *mut Tagged<String>, args: Tagged<String>) {
        RawHashSetString_2::construct::<Tagged<String>>(this, slot, args)
    }
}

#[cfg(feature = "unittests")]
impl Construct<basic_string<i8>, *mut basic_string<i8>, *mut basic_string<i8>> for RawHashSetI8 {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, slot: *mut basic_string<i8>, args: *mut basic_string<i8>) {
        RawHashSetI8::construct_ptr_string(this, slot, args)
    }
}

#[cfg(feature = "unittests")]
impl Construct<u8, i8, *const i8> for raw_hash_set<FlatHashSetPolicy<u8>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, slot: *mut u8, args: i8) {
        raw_hash_set::<FlatHashSetPolicy<u8>>::construct_ptr_i8(this, slot, args)
    }
}

#[cfg(feature = "unittests")]
impl Construct<u32, i32, *const i32> for raw_hash_set<FlatHashSetPolicy<u32>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, slot: *mut u32, args: i32) {
        raw_hash_set::<FlatHashSetPolicy<u32>>::construct_ptr_i32(this, slot, args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Construct_2<TaggedUnion<UnionCppHeapExternalObject>, Tagged<T>, *const Tagged<T>> for RawHashSetJSObject {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, slot: *mut TaggedUnion<UnionCppHeapExternalObject>, args: Tagged<T>) {
        RawHashSetJSObject::construct_tagged::<T>(this, slot, args)
    }
}

pub trait DestructorImpl: Sized {
    unsafe fn destructor_impl(this: *mut Self);
}

#[cfg(feature = "v8")]
impl DestructorImpl for RawHashSetHeapObject {
    #[inline(always)]
    unsafe fn destructor_impl(this: *mut Self) { RawHashSetHeapObject::destructor_impl_heap_object(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy, Params0: Copy, Params1: Copy> DestructorImpl for raw_hash_set_2<FlatHashSetPolicy<T>, Params0, Params1> {
    #[inline(always)]
    unsafe fn destructor_impl(this: *mut Self) {
        raw_hash_set_2::<FlatHashSetPolicy<T>, Params0, Params1>::destructor_impl(this)
    }
}

pub trait EqualTo<T, U, K, V, W>: Sized {
    unsafe fn equal_to(this: *const Self, key: T, slot: *mut U) -> bool;
}

#[cfg(feature = "unittests")]
impl EqualTo<FastTypeIdType, MapSlotTypeFn, FastTypeIdType, (), ()> for raw_hash_set<FlatHashMapPolicyFn> {
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: FastTypeIdType, slot: *mut MapSlotTypeFn) -> bool {
        raw_hash_set::<FlatHashMapPolicyFn>::equal_to::<
            FastTypeIdType,
            MapSlotTypeFn,
            FastTypeIdType,
            equal_to<FastTypeIdType>,
            PairFastTypeIdType,
            FlatHashMapPolicyBase,
        >(this, key, slot)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> EqualTo<*const HeapObjectHeader, T, *const HeapObjectHeader, V, W>
    for raw_hash_set<U>
where
    U: Element<T, V>,
    W: Apply<*mut EqualElementHeapObjectHeader, *mut V, bool, EqualElementHeapObjectHeader, *mut V>,
{
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: *const HeapObjectHeader, slot: *mut T) -> bool {
        raw_hash_set::<U>::equal_to::<
            *const HeapObjectHeader,
            T,
            *const HeapObjectHeader,
            HashEqEq<*const HeapObjectHeader>,
            V,
            W,
        >(this, key, slot)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> EqualTo<*mut T, map_slot_type<U, V>, *mut T, (), ()>
    for raw_hash_set<FlatHashMapPolicy<U, V>>
where
    EqualElement<*mut T, HashEqEq<U>>: container_memory::Call_2<U, *const U, V, bool, U, *const U, *mut V>,
{
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: *mut T, slot: *mut map_slot_type<U, V>) -> bool {
        raw_hash_set::<FlatHashMapPolicy<U, V>>::equal_to::<
            *mut T,
            map_slot_type<U, V>,
            *mut T,
            HashEqEq<U>,
            pair<U, V>,
            FlatHashMapPolicyBase,
        >(this, key, slot)
    }
}

#[cfg(feature = "v8")]
impl EqualTo<*const NodeBase, map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>, *const NodeBase, (), ()>
    for RawHashSetNodeInfo
{
    #[inline(always)]
    unsafe fn equal_to(
        this: *const Self,
        key: *const NodeBase,
        slot: *mut map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>,
    ) -> bool {
        RawHashSetNodeInfo::equal_to::<
            *const NodeBase,
            map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>,
            *const NodeBase,
            HashEqEq<*const NodeBase>,
            pair<*const NodeBase, MaglevGraphLabellerNodeInfo>,
            FlatHashMapPolicyBase,
        >(this, key, slot)
    }
}

impl<T: Copy> EqualTo<i32, map_slot_type<i32, T>, i32, (), ()> for raw_hash_set<FlatHashMapPolicy<i32, T>> {
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: i32, slot: *mut map_slot_type<i32, T>) -> bool {
        raw_hash_set::<FlatHashMapPolicy<i32, T>>::equal_to::<
            i32,
            map_slot_type<i32, T>,
            i32,
            equal_to<i32>,
            pair<i32, T>,
            FlatHashMapPolicyBase,
        >(this, key, slot)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> EqualTo<u32, T, u32, V, W> for raw_hash_set<U>
where
    U: Element<T, V>,
    W: Apply<*mut EqualElementU32, *mut V, bool, EqualElementU32, *mut V>,
{
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: u32, slot: *mut T) -> bool {
        raw_hash_set::<U>::equal_to::<u32, T, u32, equal_to<u32>, V, W>(this, key, slot)
    }
}

impl<T: Copy> EqualTo<usize, map_slot_type<usize, T>, usize, (), ()> for raw_hash_set<FlatHashMapPolicy<usize, T>> {
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: usize, slot: *mut map_slot_type<usize, T>) -> bool {
        raw_hash_set::<FlatHashMapPolicy<usize, T>>::equal_to::<
            usize,
            map_slot_type<usize, T>,
            usize,
            equal_to<usize>,
            pair<usize, T>,
            FlatHashMapPolicyBase,
        >(this, key, slot)
    }
}

#[cfg(feature = "unittests")]
impl EqualTo<SnapshotScopeId, map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>, SnapshotScopeId, (), ()>
    for RawHashSetSnapshotSourceScopeData
{
    #[inline(always)]
    unsafe fn equal_to(
        this: *const Self,
        key: SnapshotScopeId,
        slot: *mut map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>,
    ) -> bool {
        RawHashSetSnapshotSourceScopeData::equal_to::<
            SnapshotScopeId,
            map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>,
            SnapshotScopeId,
            equal_to<SnapshotScopeId>,
            pair<SnapshotScopeId, *mut SnapshotSourceScopeData>,
            FlatHashMapPolicyBase,
        >(this, key, slot)
    }
}

#[cfg(feature = "v8")]
impl EqualTo<WasmCodePointer, map_slot_type<WasmCodePointer, u32>, WasmCodePointer, (), ()> for RawHashSetU32 {
    #[inline(always)]
    unsafe fn equal_to(
        this: *const Self,
        key: WasmCodePointer,
        slot: *mut map_slot_type<WasmCodePointer, u32>,
    ) -> bool {
        RawHashSetU32::equal_to::<
            WasmCodePointer,
            map_slot_type<WasmCodePointer, u32>,
            WasmCodePointer,
            equal_to<WasmCodePointer>,
            pair<WasmCodePointer, u32>,
            FlatHashMapPolicyBase,
        >(this, key, slot)
    }
}

#[cfg(feature = "v8")]
impl EqualTo<*mut HeapObjectHeader, *const HeapObjectHeader, *mut HeapObjectHeader, (), ()>
    for raw_hash_set<FlatHashSetPolicy<*const HeapObjectHeader>>
{
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: *mut HeapObjectHeader, slot: *mut *const HeapObjectHeader) -> bool {
        raw_hash_set::<FlatHashSetPolicy<*const HeapObjectHeader>>::equal_to::<
            *mut HeapObjectHeader,
            *const HeapObjectHeader,
            *mut HeapObjectHeader,
            HashEqEq<*const HeapObjectHeader>,
            *const HeapObjectHeader,
            FlatHashSetPolicy<*const HeapObjectHeader>,
        >(this, key, slot)
    }
}

#[cfg(feature = "redline")]
impl EqualTo<*mut Binding, *const Binding, *mut Binding, (), ()> for raw_hash_set<FlatHashSetPolicy<*const Binding>> {
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: *mut Binding, slot: *mut *const Binding) -> bool {
        raw_hash_set::<FlatHashSetPolicy<*const Binding>>::equal_to::<
            *mut Binding,
            *const Binding,
            *mut Binding,
            HashEqEq<*const Binding>,
            *const Binding,
            FlatHashSetPolicy<*const Binding>,
        >(this, key, slot)
    }
}

#[cfg(feature = "redline")]
impl EqualTo<*mut Node, *const Node, *mut Node, (), ()> for raw_hash_set<FlatHashSetPolicy<*const Node>> {
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: *mut Node, slot: *mut *const Node) -> bool {
        raw_hash_set::<FlatHashSetPolicy<*const Node>>::equal_to::<
            *mut Node,
            *const Node,
            *mut Node,
            HashEqEq<*const Node>,
            *const Node,
            FlatHashSetPolicy<*const Node>,
        >(this, key, slot)
    }
}

#[cfg(feature = "v8")]
impl EqualTo<*const AstRawString, *const AstRawString, *const AstRawString, (), ()>
    for raw_hash_set<FlatHashSetPolicy<*const AstRawString>>
{
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: *const AstRawString, slot: *mut *const AstRawString) -> bool {
        raw_hash_set::<FlatHashSetPolicy<*const AstRawString>>::equal_to::<
            *const AstRawString,
            *const AstRawString,
            *const AstRawString,
            HashEqEq<*const AstRawString>,
            *const AstRawString,
            FlatHashSetPolicy<*const AstRawString>,
        >(this, key, slot)
    }
}

#[cfg(feature = "v8")]
impl EqualTo<*const PackNode, *const PackNode, *const PackNode, (), ()>
    for raw_hash_set<FlatHashSetPolicy<*const PackNode>>
{
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: *const PackNode, slot: *mut *const PackNode) -> bool {
        raw_hash_set::<FlatHashSetPolicy<*const PackNode>>::equal_to::<
            *const PackNode,
            *const PackNode,
            *const PackNode,
            HashEqEq<*const PackNode>,
            *const PackNode,
            FlatHashSetPolicy<*const PackNode>,
        >(this, key, slot)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> EqualTo<*mut T, *mut T, *mut T, (), ()> for raw_hash_set<FlatHashSetPolicy<*mut T>> {
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: *mut T, slot: *mut *mut T) -> bool {
        raw_hash_set::<FlatHashSetPolicy<*mut T>>::equal_to::<
            *mut T,
            *mut T,
            *mut T,
            HashEqEq<*mut T>,
            *mut T,
            FlatHashSetPolicy<*mut T>,
        >(this, key, slot)
    }
}

#[cfg(feature = "v8")]
impl EqualTo<i32, i32, i32, (), ()> for raw_hash_set<FlatHashSetPolicy<i32>> {
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: i32, slot: *mut i32) -> bool {
        raw_hash_set::<FlatHashSetPolicy<i32>>::equal_to::<i32, i32, i32, equal_to<i32>, i32, FlatHashSetPolicy<i32>>(
            this, key, slot,
        )
    }
}

#[cfg(feature = "redline")]
impl EqualTo<*const basic_string<i8>, basic_string_view<i8, CharTraitsI8>, basic_string<i8>, (), ()>
    for raw_hash_set<FlatHashSetPolicyStringView>
{
    #[inline(always)]
    unsafe fn equal_to(
        this: *const Self,
        key: *const basic_string<i8>,
        slot: *mut basic_string_view<i8, CharTraitsI8>,
    ) -> bool {
        raw_hash_set::<FlatHashSetPolicyStringView>::equal_to::<
            *const basic_string<i8>,
            basic_string_view<i8, CharTraitsI8>,
            basic_string<i8>,
            StringEq,
            basic_string_view<i8, CharTraitsI8>,
            FlatHashSetPolicyStringView,
        >(this, key, slot)
    }
}

#[cfg(feature = "unittests")]
impl EqualTo<u8, u8, u8, (), ()> for raw_hash_set<FlatHashSetPolicy<u8>> {
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: u8, slot: *mut u8) -> bool {
        raw_hash_set::<FlatHashSetPolicy<u8>>::equal_to::<u8, u8, u8, equal_to<u8>, u8, FlatHashSetPolicy<u8>>(
            this, key, slot,
        )
    }
}

#[cfg(feature = "unittests")]
impl EqualTo<u16, u16, u16, (), ()> for raw_hash_set<FlatHashSetPolicy<u16>> {
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: u16, slot: *mut u16) -> bool {
        raw_hash_set::<FlatHashSetPolicy<u16>>::equal_to::<u16, u16, u16, equal_to<u16>, u16, FlatHashSetPolicy<u16>>(
            this, key, slot,
        )
    }
}

#[cfg(feature = "unittests")]
impl EqualTo<*const basic_string<i8>, MapSlotTypeFnPair, basic_string<i8>, (), ()>
    for raw_hash_set<FlatHashMapPolicyFnPair>
{
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: *const basic_string<i8>, slot: *mut MapSlotTypeFnPair) -> bool {
        raw_hash_set::<FlatHashMapPolicyFnPair>::equal_to_string(this, key, slot)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    EqualTo<basic_string_view<i8, CharTraitsI8>, T, basic_string_view<i8, CharTraitsI8>, V, W> for raw_hash_set<U>
where
    U: Element<T, V>,
    W: Apply<EqualElementStringView, *mut V, bool, EqualElementStringView, *mut V>,
{
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: basic_string_view<i8, CharTraitsI8>, slot: *mut T) -> bool {
        raw_hash_set::<U>::equal_to_2::<basic_string_view<i8, CharTraitsI8>, T, StringEq, V, W>(this, key, slot)
    }
}

#[cfg(feature = "v8")]
impl EqualTo<*const i8, MapSlotTypeHeapEntry, *const i8, (), ()> for raw_hash_set<FlatHashMapPolicyHeapEntry> {
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: *const i8, slot: *mut MapSlotTypeHeapEntry) -> bool {
        raw_hash_set::<FlatHashMapPolicyHeapEntry>::equal_to_2::<
            *const i8,
            MapSlotTypeHeapEntry,
            StringEq,
            PairStringBasicStringConstHeapEntry,
            FlatHashMapPolicyBase,
        >(this, key, slot)
    }
}

#[cfg(feature = "unittests")]
impl EqualTo<i8, u8, i8, (), ()> for raw_hash_set<FlatHashSetPolicy<u8>> {
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: i8, slot: *mut u8) -> bool {
        raw_hash_set::<FlatHashSetPolicy<u8>>::equal_to_2::<i8, u8, equal_to<u8>, u8, FlatHashSetPolicy<u8>>(
            this, key, slot,
        )
    }
}

#[cfg(feature = "unittests")]
impl EqualTo<i32, u32, i32, (), ()> for raw_hash_set<FlatHashSetPolicy<u32>> {
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: i32, slot: *mut u32) -> bool {
        raw_hash_set::<FlatHashSetPolicy<u32>>::equal_to_2::<i32, u32, equal_to<u32>, u32, FlatHashSetPolicy<u32>>(
            this, key, slot,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    EqualTo<*const *mut rt::c_void, map_slot_type<*mut Isolate, vector<T, allocator<T>>>, *mut rt::c_void, (), ()>
    for raw_hash_set<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>
{
    #[inline(always)]
    unsafe fn equal_to(
        this: *const Self,
        key: *const *mut rt::c_void,
        slot: *mut map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
    ) -> bool {
        raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>::equal_to_mutrtcvoid(this, key, slot)
    }
}

#[cfg(feature = "redline")]
impl EqualTo<*mut Identifier, *const Node, *mut Identifier, (), ()> for raw_hash_set<FlatHashSetPolicy<*const Node>> {
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: *mut Identifier, slot: *mut *const Node) -> bool {
        raw_hash_set::<FlatHashSetPolicy<*const Node>>::equal_to_identifier(this, key, slot)
    }
}

#[cfg(feature = "unittests")]
impl
    EqualTo<
        *const DictionaryEntry<basic_string<i8>>,
        DictionaryEntry<basic_string<i8>>,
        DictionaryEntry<basic_string<i8>>,
        (),
        (),
    > for raw_hash_set<FlatHashSetPolicyString>
{
    #[inline(always)]
    unsafe fn equal_to(
        this: *const Self,
        key: *const DictionaryEntry<basic_string<i8>>,
        slot: *mut DictionaryEntry<basic_string<i8>>,
    ) -> bool {
        raw_hash_set::<FlatHashSetPolicyString>::equal_to_3::<EqualToString>(this, key, slot)
    }
}

#[cfg(feature = "unittests")]
impl
    EqualTo<
        *const DictionaryEntry<VectorI32Allocator>,
        DictionaryEntry<VectorI32Allocator>,
        DictionaryEntry<VectorI32Allocator>,
        (),
        (),
    > for RawHashSetI32Vector
{
    #[inline(always)]
    unsafe fn equal_to(
        this: *const Self,
        key: *const DictionaryEntry<VectorI32Allocator>,
        slot: *mut DictionaryEntry<VectorI32Allocator>,
    ) -> bool {
        RawHashSetI32Vector::equal_to_3::<equal_to<DictionaryEntry<VectorI32Allocator>>>(this, key, slot)
    }
}

#[cfg(feature = "unittests")]
impl
    EqualTo<
        *const DictionaryEntry<VectorU16Allocator>,
        DictionaryEntry<VectorU16Allocator>,
        DictionaryEntry<VectorU16Allocator>,
        (),
        (),
    > for RawHashSetU16
{
    #[inline(always)]
    unsafe fn equal_to(
        this: *const Self,
        key: *const DictionaryEntry<VectorU16Allocator>,
        slot: *mut DictionaryEntry<VectorU16Allocator>,
    ) -> bool {
        RawHashSetU16::equal_to_3::<equal_to<DictionaryEntry<VectorU16Allocator>>>(this, key, slot)
    }
}

#[cfg(feature = "unittests")]
impl EqualTo<*const basic_string<i8>, basic_string<i8>, basic_string<i8>, (), ()> for RawHashSetI8 {
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: *const basic_string<i8>, slot: *mut basic_string<i8>) -> bool {
        RawHashSetI8::equal_to_3::<StringEq>(this, key, slot)
    }
}

#[cfg(feature = "unittests")]
impl
    EqualTo<
        *const DictionaryEntry<VectorWasmType>,
        DictionaryEntry<VectorWasmType>,
        DictionaryEntry<VectorWasmType>,
        (),
        (),
    > for RawHashSetU8
{
    #[inline(always)]
    unsafe fn equal_to(
        this: *const Self,
        key: *const DictionaryEntry<VectorWasmType>,
        slot: *mut DictionaryEntry<VectorWasmType>,
    ) -> bool {
        RawHashSetU8::equal_to_u8(this, key, slot)
    }
}

pub trait HashOf_2<T, K>: Sized {
    unsafe fn hash_of(this: *const Self, key: T) -> usize;
}

pub trait HashOf<K>: Sized {
    unsafe fn hash_of(this: *const Self, key: K) -> usize;
}

impl<T: Copy, K: Copy, Policy: Copy> HashOf_2<T, K> for raw_hash_set_3<Policy, hash<K>>
where
    HashElement<hash<K>, false, 8>: Call_4<T>,
{
    #[inline(always)]
    unsafe fn hash_of(this: *const Self, key: T) -> usize { raw_hash_set_3::<Policy, hash<K>>::hash_of::<T>(this, key) }
}

#[cfg(feature = "v8")]
impl HashOf_2<*mut MutablePage, *mut MutablePage> for RawHashSetMutablePage {
    #[inline(always)]
    unsafe fn hash_of(this: *const Self, key: *mut MutablePage) -> usize {
        RawHashSetMutablePage::hash_of_mutable_page(this, key)
    }
}

#[cfg(feature = "v8")]
impl HashOf<TaggedHeapObject> for RawHashSetHeapObject {
    #[inline(always)]
    unsafe fn hash_of(this: *const Self, key: TaggedHeapObject) -> usize {
        RawHashSetHeapObject::hash_of_heap_object(this, key)
    }
}

impl<T: Copy, Params0: Copy, Params1: Copy> HashOf<*mut T>
    for raw_hash_set_2<FlatHashSetPolicy<*mut T>, Params0, Params1>
where
    HashElement<Params0, false, 8>: Call_5<T, *mut T>,
{
    #[inline(always)]
    unsafe fn hash_of(this: *const Self, key: *mut T) -> usize {
        raw_hash_set_2::<FlatHashSetPolicy<*mut T>, Params0, Params1>::hash_of_ptr(this, key)
    }
}

#[cfg(feature = "v8")]
impl<U: Copy, T: Copy> HashOf<Tagged<U>> for raw_hash_set_2<FlatHashSetPolicy<T>, ObjectHasher, KeyEqualSafe> {
    #[inline(always)]
    unsafe fn hash_of(this: *const Self, key: Tagged<U>) -> usize {
        raw_hash_set_2::<FlatHashSetPolicy<T>, ObjectHasher, KeyEqualSafe>::hash_of::<U>(this, key)
    }
}

pub trait ToSlot<T>: Sized {
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut T;
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<*const AstRawString, i32>> for RawHashSetAstRawString {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*const AstRawString, i32> {
        RawHashSetAstRawString::to_slot_i32(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<*const Instruction, SourcePosition>> for RawHashSetInstruction {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*const Instruction, SourcePosition> {
        RawHashSetInstruction::to_slot_source_position(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<*const AllocateOp, *const AllocateOp>> for RawHashSetAllocateOpAllocateOp {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*const AllocateOp, *const AllocateOp> {
        RawHashSetAllocateOpAllocateOp::to_slot_allocate_op(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<*const AllocateOp, u32>> for RawHashSetAllocateOpU32 {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*const AllocateOp, u32> {
        RawHashSetAllocateOpU32::to_slot_u32(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<*const BasicBlock, *const BasicBlock>>
    for RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock
{
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*const BasicBlock, *const BasicBlock> {
        RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock::to_slot_basic_block(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<MapSlotTypeOpIndexSnapshotTableKeyDoublyThreadedList> for RawHashSetI32PairZoneAllocator {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut MapSlotTypeOpIndexSnapshotTableKeyDoublyThreadedList {
        RawHashSetI32PairZoneAllocator::to_slot_op_index_snapshot_table_key_doubly_threaded_list(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<MapSlotTypeStoreObservability> for RawHashSetOpIndexPairPairZoneAllocator {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut MapSlotTypeStoreObservability {
        RawHashSetOpIndexPairPairZoneAllocator::to_slot_store_observability(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<u32, u32>> for RawHashSetU32PairZoneAllocator {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<u32, u32> {
        RawHashSetU32PairZoneAllocator::to_slot_u32(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<*mut Block, BlockPhis>> for RawHashSetBlock {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*mut Block, BlockPhis> {
        RawHashSetBlock::to_slot_block_phis(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<MapSlotTypeVariable> for RawHashSetBlockIndex {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut MapSlotTypeVariable { RawHashSetBlockIndex::to_slot_variable(buf) }
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>> for RawHashSetMemoryAddress {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex> {
        RawHashSetMemoryAddress::to_slot_op_index_snapshot_table_key(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<MapSlotTypeOpIndexZoneVector> for RawHashSetOpIndexPairZoneAllocatorOpIndex {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut MapSlotTypeOpIndexZoneVector {
        RawHashSetOpIndexPairZoneAllocatorOpIndex::to_slot_op_index_zone_vector(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<OpIndex, BaseData>> for RawHashSetOpIndexPairZoneAllocatorBaseData {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<OpIndex, BaseData> {
        RawHashSetOpIndexPairZoneAllocatorBaseData::to_slot_base_data(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<OpIndex, BlockIndex>> for RawHashSetOpIndexPairZoneAllocatorBlockIndex {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<OpIndex, BlockIndex> {
        RawHashSetOpIndexPairZoneAllocatorBlockIndex::to_slot_block_index(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<MapSlotTypeBool> for RawHashSetOpIndexPairZoneAllocatorBool {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut MapSlotTypeBool {
        RawHashSetOpIndexPairZoneAllocatorBool::to_slot_bool(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<MapSlotTypeMapMaskAndOr> for RawHashSetOpIndexPairZoneAllocatorMapMaskAndOr {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut MapSlotTypeMapMaskAndOr {
        RawHashSetOpIndexPairZoneAllocatorMapMaskAndOr::to_slot_map_mask_and_or(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<MapSlotTypeValueType> for RawHashSetOpIndexPairZoneAllocatorValueType {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut MapSlotTypeValueType {
        RawHashSetOpIndexPairZoneAllocatorValueType::to_slot_value_type(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>>
    for RawHashSetOpIndexPairZoneAllocatorStringEscapeAnalysisReducerDeduplicator
{
    #[inline(always)]
    unsafe fn to_slot(
        buf: *mut rt::c_void,
    ) -> *mut map_slot_type<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator> {
        RawHashSetOpIndexPairZoneAllocatorStringEscapeAnalysisReducerDeduplicator::to_slot_string_escape_analysis_reducer_deduplicator(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<MapSlotTypeElidedStringPart> for RawHashSetString {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut MapSlotTypeElidedStringPart {
        RawHashSetString::to_slot_elided_string_part(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi>> for RawHashSetBasicBlockPtrPairZoneAllocatorPhi {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi> {
        RawHashSetBasicBlockPtrPairZoneAllocatorPhi::to_slot_phi_ptr_pair_zone_vector_ptr(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<MapSlotTypeMaybeSnapshot> for RawHashSetBasicBlockPtrPairZoneAllocatorMaybeSnapshot {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut MapSlotTypeMaybeSnapshot {
        RawHashSetBasicBlockPtrPairZoneAllocatorMaybeSnapshot::to_slot_maybe_snapshot(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<*mut BasicBlock, *mut BasicBlock>> for RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock_2 {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*mut BasicBlock, *mut BasicBlock> {
        RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock_2::to_slot_basic_block(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<MapSlotTypeRegister> for RawHashSetDeoptFramePtrPairZoneAllocator {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut MapSlotTypeRegister {
        RawHashSetDeoptFramePtrPairZoneAllocator::to_slot_register(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<*mut InlinedAllocation, *mut BasicBlock>> for RawHashSetInlinedAllocationBasicBlock {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*mut InlinedAllocation, *mut BasicBlock> {
        RawHashSetInlinedAllocationBasicBlock::to_slot_basic_block(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<*mut InlinedAllocation, CandidateStatus>> for RawHashSetInlinedAllocationCandidateStatus {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*mut InlinedAllocation, CandidateStatus> {
        RawHashSetInlinedAllocationCandidateStatus::to_slot_candidate_status(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<*mut LoadTaggedField, *mut ValueNode>> for RawHashSetLoadTaggedField {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*mut LoadTaggedField, *mut ValueNode> {
        RawHashSetLoadTaggedField::to_slot_value_node_ptr(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<MapSlotTypeSnapshotTableSnapshotNodeBase> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut MapSlotTypeSnapshotTableSnapshotNodeBase {
        RawHashSetNodeBase::to_slot_snapshot_table_snapshot(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<ObjectField, SnapshotTableKeyObjectField>> for RawHashSetObjectField {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<ObjectField, SnapshotTableKeyObjectField> {
        RawHashSetObjectField::to_slot_key(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<MapSlotTypeValueNode> for RawHashSetPhiPtrPairZoneAllocatorValueNode {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut MapSlotTypeValueNode {
        RawHashSetPhiPtrPairZoneAllocatorValueNode::to_slot_value_node_ptr_snapshot_table_key(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<*mut Phi, *mut Phi>> for RawHashSetPhiPtrPairZoneAllocatorPhi {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*mut Phi, *mut Phi> {
        RawHashSetPhiPtrPairZoneAllocatorPhi::to_slot_phi_ptr(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<*mut ValueNode, isize>> for RawHashSetValueNodePtrPairZoneAllocatorIsize {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*mut ValueNode, isize> {
        RawHashSetValueNodePtrPairZoneAllocatorIsize::to_slot_isize(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<*mut ValueNode, *mut BasicBlock>> for RawHashSetValueNodePtrPairZoneAllocatorBasicBlock {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*mut ValueNode, *mut BasicBlock> {
        RawHashSetValueNodePtrPairZoneAllocatorBasicBlock::to_slot_basic_block(buf)
    }
}

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<*mut ValueNode, *mut ValueNode>> for RawHashSetValueNodePtrPairZoneAllocatorValueNode {
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type<*mut ValueNode, *mut ValueNode> {
        RawHashSetValueNodePtrPairZoneAllocatorValueNode::to_slot_value_node_ptr(buf)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, Params0: Copy, Params1: Copy> ToSlot<T>
    for RawHashSetZoneAllocator<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>>
{
    #[inline(always)]
    unsafe fn to_slot(buf: *mut rt::c_void) -> *mut T {
        RawHashSetZoneAllocator::<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>>::to_slot(buf)
    }
}

pub trait AssignImpl: Sized {
    unsafe fn assign_impl(this: *mut Self, that: *mut Self) -> *mut Self;
}

#[cfg(feature = "v8")]
impl<T: Copy> AssignImpl for raw_hash_set<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>
where
    Self: P,
    T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn assign_impl(this: *mut Self, that: *mut Self) -> *mut Self {
        raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>::assign_impl(this, that)
    }
}

#[cfg(feature = "v8")]
impl AssignImpl for raw_hash_set<FlatHashSetPolicy<*mut HeapObjectHeader>> {
    #[inline(always)]
    unsafe fn assign_impl(this: *mut Self, that: *mut Self) -> *mut Self {
        raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::assign_impl_heap_object_header(this, that)
    }
}

pub trait FindOrPrepareInsertSoo<K, T, U, V>: Sized {
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const K) -> pair<*mut T, bool>;
}

pub trait FindOrPrepareInsertSoo_2<K, T, U>: Sized {
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const K) -> pair<*mut T, bool>;
}

pub trait FindOrPrepareInsertSoo_3<K, T>: Sized {
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const K) -> pair<*mut T, bool>;
}

pub trait FindOrPrepareInsertSoo_4<K, T>: Sized {
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const K) -> pair<*mut *mut T, bool>;
}

#[cfg(feature = "v8")]
impl<T: Copy, Policy: Copy, U: Copy, V: Copy> FindOrPrepareInsertSoo<i32, T, U, V> for raw_hash_set<Policy>
where
    Policy: Element<T, U> + Value,
    V: Apply<*mut EqualElementI32I32, *mut U, bool, EqualElementI32I32, *mut U>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const i32) -> pair<*mut T, bool> {
        raw_hash_set::<Policy>::find_or_prepare_insert_soo::<T, U, V>(this, key)
    }
}

#[cfg(feature = "v8")]
impl<U: Copy, Policy: Copy, T: Copy, V: Copy> FindOrPrepareInsertSoo_2<u32, U, V>
    for RawHashSetZoneAllocator<Policy, Hash<u32>, equal_to<u32>, ZoneAllocator<T>>
where
    Self: ToSlot<U>,
    Policy: Value_2<Hash<u32>, equal_to<u32>, ZoneAllocator<T>> + Element<U, T>,
    V: Apply<*mut EqualElementU32, *mut T, bool, EqualElementU32, *mut T>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const u32) -> pair<*mut U, bool> {
        RawHashSetZoneAllocator::<Policy, Hash<u32>, equal_to<u32>, ZoneAllocator<T>>::find_or_prepare_insert_soo::<U, V>(
            this, key,
        )
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo<WasmCodePointer, map_slot_type<WasmCodePointer, u32>, (), ()> for RawHashSetU32 {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const WasmCodePointer) -> PairWasmCodePointer {
        RawHashSetU32::find_or_prepare_insert_soo_wasm_code_pointer(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo_2<OpIndex, map_slot_type<OpIndex, BlockIndex>, ()>
    for RawHashSetOpIndexPairZoneAllocatorBlockIndex
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const OpIndex) -> PairOpIndexMapSlotTypePtr_2 {
        RawHashSetOpIndexPairZoneAllocatorBlockIndex::find_or_prepare_insert_soo_op_index(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo<*const HeapObjectHeader, *const HeapObjectHeader, (), ()>
    for raw_hash_set<FlatHashSetPolicy<*const HeapObjectHeader>>
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(
        this: *mut Self,
        key: *const *const HeapObjectHeader,
    ) -> pair<*mut *const HeapObjectHeader, bool> {
        raw_hash_set::<FlatHashSetPolicy<*const HeapObjectHeader>>::find_or_prepare_insert_soo_heap_object_header(
            this, key,
        )
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo<*mut HeapObjectHeader, *const HeapObjectHeader, (), ()>
    for raw_hash_set<FlatHashSetPolicy<*const HeapObjectHeader>>
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(
        this: *mut Self,
        key: *const *mut HeapObjectHeader,
    ) -> pair<*mut *const HeapObjectHeader, bool> {
        raw_hash_set::<FlatHashSetPolicy<*const HeapObjectHeader>>::find_or_prepare_insert_soo_heap_object_header_2(
            this, key,
        )
    }
}

#[cfg(feature = "redline")]
impl FindOrPrepareInsertSoo<*mut Binding, *const Binding, (), ()> for raw_hash_set<FlatHashSetPolicy<*const Binding>> {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const *mut Binding) -> pair<*mut *const Binding, bool> {
        raw_hash_set::<FlatHashSetPolicy<*const Binding>>::find_or_prepare_insert_soo_binding(this, key)
    }
}

#[cfg(feature = "redline")]
impl FindOrPrepareInsertSoo<*mut Node, *const Node, (), ()> for raw_hash_set<FlatHashSetPolicy<*const Node>> {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const *mut Node) -> pair<*mut *const Node, bool> {
        raw_hash_set::<FlatHashSetPolicy<*const Node>>::find_or_prepare_insert_soo_node(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo<*const AstRawString, *const AstRawString, (), ()>
    for raw_hash_set<FlatHashSetPolicy<*const AstRawString>>
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(
        this: *mut Self,
        key: *const *const AstRawString,
    ) -> pair<*mut *const AstRawString, bool> {
        raw_hash_set::<FlatHashSetPolicy<*const AstRawString>>::find_or_prepare_insert_soo_ast_raw_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo<*const PackNode, *const PackNode, (), ()>
    for raw_hash_set<FlatHashSetPolicy<*const PackNode>>
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(
        this: *mut Self,
        key: *const *const PackNode,
    ) -> pair<*mut *const PackNode, bool> {
        raw_hash_set::<FlatHashSetPolicy<*const PackNode>>::find_or_prepare_insert_soo_pack_node(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo<*mut HeapObjectHeader, *mut HeapObjectHeader, (), ()>
    for raw_hash_set<FlatHashSetPolicy<*mut HeapObjectHeader>>
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(
        this: *mut Self,
        key: *const *mut HeapObjectHeader,
    ) -> pair<*mut *mut HeapObjectHeader, bool> {
        raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::find_or_prepare_insert_soo_heap_object_header(
            this, key,
        )
    }
}

#[cfg(feature = "unittests")]
impl FindOrPrepareInsertSoo_3<*mut DFAState, *mut DFAState> for RawHashSetDFAState {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const *mut DFAState) -> pair<*mut *mut DFAState, bool> {
        RawHashSetDFAState::find_or_prepare_insert_soo_dfa_state(this, key)
    }
}

#[cfg(feature = "unittests")]
impl FindOrPrepareInsertSoo_3<*mut Prefilter, *mut Prefilter> for RawHashSetPrefilter {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(
        this: *mut Self,
        key: *const *mut Prefilter,
    ) -> pair<*mut *mut Prefilter, bool> {
        RawHashSetPrefilter::find_or_prepare_insert_soo_prefilter(this, key)
    }
}

#[cfg(feature = "redline")]
impl FindOrPrepareInsertSoo<*mut Binding, *mut Binding, (), ()> for raw_hash_set<FlatHashSetPolicy<*mut Binding>> {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const *mut Binding) -> pair<*mut *mut Binding, bool> {
        raw_hash_set::<FlatHashSetPolicy<*mut Binding>>::find_or_prepare_insert_soo_binding(this, key)
    }
}

#[cfg(feature = "unittests")]
impl FindOrPrepareInsertSoo<i8, u8, (), ()> for raw_hash_set<FlatHashSetPolicy<u8>> {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const i8) -> pair<*mut u8, bool> {
        raw_hash_set::<FlatHashSetPolicy<u8>>::find_or_prepare_insert_soo_i8(this, key)
    }
}

#[cfg(feature = "unittests")]
impl FindOrPrepareInsertSoo<u8, u8, (), ()> for raw_hash_set<FlatHashSetPolicy<u8>> {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const u8) -> pair<*mut u8, bool> {
        raw_hash_set::<FlatHashSetPolicy<u8>>::find_or_prepare_insert_soo_u8(this, key)
    }
}

#[cfg(feature = "unittests")]
impl FindOrPrepareInsertSoo<u32, u32, (), ()> for raw_hash_set<FlatHashSetPolicy<u32>> {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const u32) -> pair<*mut u32, bool> {
        raw_hash_set::<FlatHashSetPolicy<u32>>::find_or_prepare_insert_soo_u32(this, key)
    }
}

#[cfg(feature = "unittests")]
impl FindOrPrepareInsertSoo<u16, u16, (), ()> for raw_hash_set<FlatHashSetPolicy<u16>> {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const u16) -> pair<*mut u16, bool> {
        raw_hash_set::<FlatHashSetPolicy<u16>>::find_or_prepare_insert_soo_u16(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo<*mut Isolate, *mut Isolate, (), ()> for raw_hash_set<FlatHashSetPolicy<*mut Isolate>> {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const *mut Isolate) -> pair<*mut *mut Isolate, bool> {
        raw_hash_set::<FlatHashSetPolicy<*mut Isolate>>::find_or_prepare_insert_soo_isolate(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo<*mut NormalPage, *mut NormalPage, (), ()>
    for raw_hash_set<FlatHashSetPolicy<*mut NormalPage>>
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(
        this: *mut Self,
        key: *const *mut NormalPage,
    ) -> pair<*mut *mut NormalPage, bool> {
        raw_hash_set::<FlatHashSetPolicy<*mut NormalPage>>::find_or_prepare_insert_soo_normal_page(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo_3<Tagged<String>, Tagged<String>> for RawHashSetString_2 {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const Tagged<String>) -> PairStringTaggedPtr {
        RawHashSetString_2::find_or_prepare_insert_soo_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo_3<Tagged<CppGCManagedBase>, TaggedUnion<UnionCppHeapExternalObject>>
    for RawHashSetJSObject
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(
        this: *mut Self,
        key: *const Tagged<CppGCManagedBase>,
    ) -> PairJSObjectUnionTaggedPtr {
        RawHashSetJSObject::find_or_prepare_insert_soo_cpp_gc_managed_base(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo_3<Tagged<CppHeapExternalObject>, TaggedUnion<UnionCppHeapExternalObject>>
    for RawHashSetJSObject
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(
        this: *mut Self,
        key: *const Tagged<CppHeapExternalObject>,
    ) -> PairJSObjectUnionTaggedPtr {
        RawHashSetJSObject::find_or_prepare_insert_soo_cpp_heap_external_object(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo_3<Tagged<ExternalString>, TaggedUnion<UnionCppHeapExternalObject>> for RawHashSetJSObject {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(
        this: *mut Self,
        key: *const Tagged<ExternalString>,
    ) -> PairJSObjectUnionTaggedPtr {
        RawHashSetJSObject::find_or_prepare_insert_soo_external_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo_3<Tagged<JSObject>, TaggedUnion<UnionCppHeapExternalObject>> for RawHashSetJSObject {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const Tagged<JSObject>) -> PairJSObjectUnionTaggedPtr {
        RawHashSetJSObject::find_or_prepare_insert_soo_js_object(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo_2<V<None_>, V<None_>, ()> for RawHashSetNone {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const V<None_>) -> PairNone {
        RawHashSetNone::find_or_prepare_insert_soo_none(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo_2<*mut BasicBlock, *mut BasicBlock, ()> for RawHashSetBasicBlockPtrZoneAllocator {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(
        this: *mut Self,
        key: *const *mut BasicBlock,
    ) -> pair<*mut *mut BasicBlock, bool> {
        RawHashSetBasicBlockPtrZoneAllocator::find_or_prepare_insert_soo_basic_block(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo_2<*mut DeoptFrame, *mut DeoptFrame, ()> for RawHashSetDeoptFramePtrZoneAllocator {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(
        this: *mut Self,
        key: *const *mut DeoptFrame,
    ) -> pair<*mut *mut DeoptFrame, bool> {
        RawHashSetDeoptFramePtrZoneAllocator::find_or_prepare_insert_soo_deopt_frame(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo_2<*mut Phi, *mut Phi, ()> for RawHashSetPhiPtrZoneAllocator {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const *mut Phi) -> pair<*mut *mut Phi, bool> {
        RawHashSetPhiPtrZoneAllocator::find_or_prepare_insert_soo_phi(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo_2<*mut Phi, *mut ValueNode, ()> for RawHashSetValueNodePtrZoneAllocator {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const *mut Phi) -> pair<*mut *mut ValueNode, bool> {
        RawHashSetValueNodePtrZoneAllocator::find_or_prepare_insert_soo_phi(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo_2<*mut ValueNode, *mut ValueNode, ()> for RawHashSetValueNodePtrZoneAllocator {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(
        this: *mut Self,
        key: *const *mut ValueNode,
    ) -> pair<*mut *mut ValueNode, bool> {
        RawHashSetValueNodePtrZoneAllocator::find_or_prepare_insert_soo_value_node(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSoo<*mut VirtualObject, *mut VirtualObject, (), ()>
    for raw_hash_set<FlatHashSetPolicy<*mut VirtualObject>>
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(
        this: *mut Self,
        key: *const *mut VirtualObject,
    ) -> pair<*mut *mut VirtualObject, bool> {
        raw_hash_set::<FlatHashSetPolicy<*mut VirtualObject>>::find_or_prepare_insert_soo_virtual_object(this, key)
    }
}

#[cfg(feature = "torque_base")]
impl FindOrPrepareInsertSoo_4<pair<usize, *mut Symbol>, PairUsizePairConstItem>
    for raw_hash_set_3<NodeHashMapPolicy, HashUsizeSymbol>
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(
        this: *mut Self,
        key: *const pair<usize, *mut Symbol>,
    ) -> pair<*mut *mut PairUsizePairConstItem, bool> {
        raw_hash_set_3::<NodeHashMapPolicy, HashUsizeSymbol>::find_or_prepare_insert_soo(this, key)
    }
}

#[cfg(feature = "torque_base")]
impl FindOrPrepareInsertSoo_4<Item, Item> for RawHashSetItem {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const Item) -> pair<*mut *mut Item, bool> {
        RawHashSetItem::find_or_prepare_insert_soo(this, key)
    }
}

pub trait FindOrPrepareInsertSmall<K, T, U>: Sized {
    unsafe fn find_or_prepare_insert_small(this: *mut Self, key: *const K) -> pair<*mut T, bool>;
}

pub trait FindOrPrepareInsertSmall_3<K, T>: Sized {
    unsafe fn find_or_prepare_insert_small(this: *mut Self, key: *const K) -> pair<*mut T, bool>;
}

pub trait FindOrPrepareInsertSmall_4<K, T>: Sized {
    unsafe fn find_or_prepare_insert_small(this: *mut Self, key: *const K) -> pair<*mut T, bool>;
}

#[cfg(feature = "unittests")]
pub trait FindOrPrepareInsertSmall_2<T>: Sized {
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const DictionaryEntry<T>,
    ) -> pair<*mut DictionaryEntry<T>, bool>;
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*const AstRawString, map_slot_type<*const AstRawString, i32>, ()>
    for RawHashSetAstRawString
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *const AstRawString,
    ) -> PairAstRawStringPtrMapSlotTypePtr {
        RawHashSetAstRawString::find_or_prepare_insert_small_ast_raw_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*const Instruction, map_slot_type<*const Instruction, SourcePosition>, ()>
    for RawHashSetInstruction
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(this: *mut Self, key: *const *const Instruction) -> PairInstruction {
        RawHashSetInstruction::find_or_prepare_insert_small_instruction(this, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsertSmall<*const AllocateOp, map_slot_type<*const AllocateOp, T>, ()>
    for RawHashSetZoneAllocator<
        FlatHashMapPolicy<*const AllocateOp, T>,
        HashEqHash<*const AllocateOp>,
        HashEqEq<*const AllocateOp>,
        ZoneAllocator<pair<*const AllocateOp, T>>,
    >
where
    Self: ToSlot<map_slot_type<*const AllocateOp, T>>,
    FlatHashMapPolicy<*const AllocateOp, T>:
        Value_2<HashEqHash<*const AllocateOp>, HashEqEq<*const AllocateOp>, ZoneAllocator<pair<*const AllocateOp, T>>>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *const AllocateOp,
    ) -> pair<*mut map_slot_type<*const AllocateOp, T>, bool> {
        RawHashSetZoneAllocator::<
            FlatHashMapPolicy<*const AllocateOp, T>,
            HashEqHash<*const AllocateOp>,
            HashEqEq<*const AllocateOp>,
            ZoneAllocator<pair<*const AllocateOp, T>>,
        >::find_or_prepare_insert_small_allocate_op(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*const BasicBlock, map_slot_type<*const BasicBlock, *const BasicBlock>, ()>
    for RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *const BasicBlock,
    ) -> PairBasicBlockPtrMapSlotTypePtr {
        RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock::find_or_prepare_insert_small_basic_block_basic_block_ptr_flat_hash_map_policy(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall_3<*mut BasePage, map_slot_type<*mut BasePage, isize>> for RawHashSetBasePage {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BasePage,
    ) -> PairBasePagePtrMapSlotTypePtr {
        RawHashSetBasePage::find_or_prepare_insert_small_base_page(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<i32, MapSlotTypeOpIndexSnapshotTableKeyDoublyThreadedList, ()>
    for RawHashSetI32PairZoneAllocator
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const i32,
    ) -> pair<*mut MapSlotTypeOpIndexSnapshotTableKeyDoublyThreadedList, bool> {
        RawHashSetI32PairZoneAllocator::find_or_prepare_insert_small_i32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<pair<OpIndex, i32>, MapSlotTypeStoreObservability, ()>
    for RawHashSetOpIndexPairPairZoneAllocator
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const pair<OpIndex, i32>,
    ) -> pair<*mut MapSlotTypeStoreObservability, bool> {
        RawHashSetOpIndexPairPairZoneAllocator::find_or_prepare_insert_small_op_index_pair(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<u32, map_slot_type<u32, u32>, ()> for RawHashSetU32PairZoneAllocator {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(this: *mut Self, key: *const u32) -> PairU32MapSlotTypePtr {
        RawHashSetU32PairZoneAllocator::find_or_prepare_insert_small::<
            u32,
            map_slot_type<u32, u32>,
            FlatHashMapPolicyBase,
        >(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<OpIndex, map_slot_type<OpIndex, BlockIndex>, ()>
    for RawHashSetOpIndexPairZoneAllocatorBlockIndex
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(this: *mut Self, key: *const OpIndex) -> PairOpIndexMapSlotTypePtr_2 {
        RawHashSetOpIndexPairZoneAllocatorBlockIndex::find_or_prepare_insert_small::<
            OpIndex,
            map_slot_type<OpIndex, BlockIndex>,
            (),
        >(this, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> FindOrPrepareInsertSmall<T, U, X>
    for RawHashSetZoneAllocator<FlatHashSetPolicy<U>, V, W, ZoneAllocator<U>>
where
    Self: FindOrPrepareInsertSoo_2<T, U, X>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(this: *mut Self, key: *const T) -> pair<*mut U, bool> {
        RawHashSetZoneAllocator::<FlatHashSetPolicy<U>, V, W, ZoneAllocator<U>>::find_or_prepare_insert_small::<T, U, X>(
            this, key,
        )
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall_3<*mut MutablePage, map_slot_type<*mut MutablePage, UniquePtrTypedSlots>>
    for RawHashSetMutablePage
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut MutablePage,
    ) -> PairMutablePagePtrMapSlotTypePtr {
        RawHashSetMutablePage::find_or_prepare_insert_small_mutable_page(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall_4<TaggedHeapObject, MapSlotTypeHeapObject> for RawHashSetHeapObject {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const TaggedHeapObject,
    ) -> pair<*mut MapSlotTypeHeapObject, bool> {
        RawHashSetHeapObject::find_or_prepare_insert_small_heap_object(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Block, map_slot_type<*mut Block, BlockPhis>, ()> for RawHashSetBlock {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(this: *mut Self, key: *const *mut Block) -> PairBlockPtrMapSlotTypePtr {
        RawHashSetBlock::find_or_prepare_insert_small_block(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<BlockIndex, MapSlotTypeVariable, ()> for RawHashSetBlockIndex {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const BlockIndex,
    ) -> pair<*mut MapSlotTypeVariable, bool> {
        RawHashSetBlockIndex::find_or_prepare_insert_small_block_index(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<OpIndex, MapSlotTypeOpIndexZoneVector, ()> for RawHashSetOpIndexPairZoneAllocatorOpIndex {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const OpIndex,
    ) -> pair<*mut MapSlotTypeOpIndexZoneVector, bool> {
        RawHashSetOpIndexPairZoneAllocatorOpIndex::find_or_prepare_insert_small_op_index(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<OpIndex, map_slot_type<OpIndex, BaseData>, ()>
    for RawHashSetOpIndexPairZoneAllocatorBaseData
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(this: *mut Self, key: *const OpIndex) -> PairOpIndexMapSlotTypePtr {
        RawHashSetOpIndexPairZoneAllocatorBaseData::find_or_prepare_insert_small_op_index(this, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsertSmall<OpIndex, map_slot_type<OpIndex, SnapshotTableKey<T, NoKeyData>>, ()>
    for RawHashSetZoneAllocator<
        FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>,
        Hash<OpIndex>,
        equal_to<OpIndex>,
        ZoneAllocator<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
    >
where
    Self: ToSlot<map_slot_type<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
    FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>:
        Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const OpIndex,
    ) -> pair<*mut map_slot_type<OpIndex, SnapshotTableKey<T, NoKeyData>>, bool> {
        RawHashSetZoneAllocator::<
            FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            ZoneAllocator<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
        >::find_or_prepare_insert_small_op_index(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<OpIndex, map_slot_type<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>, ()>
    for RawHashSetOpIndexPairZoneAllocatorStringEscapeAnalysisReducerDeduplicator
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(this: *mut Self, key: *const OpIndex) -> PairOpIndexMapSlotTypePtr_3 {
        RawHashSetOpIndexPairZoneAllocatorStringEscapeAnalysisReducerDeduplicator::find_or_prepare_insert_small_op_index(
            this, key,
        )
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<V<String>, MapSlotTypeElidedStringPart, ()> for RawHashSetString {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const V<String>,
    ) -> pair<*mut MapSlotTypeElidedStringPart, bool> {
        RawHashSetString::find_or_prepare_insert_small_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsertSmall<*mut BasicBlock, map_slot_type<*mut BasicBlock, T>, ()>
    for RawHashSetZoneAllocator<
        FlatHashMapPolicy<*mut BasicBlock, T>,
        HashEqHash<*mut BasicBlock>,
        HashEqEq<*mut BasicBlock>,
        ZoneAllocator<pair<*mut BasicBlock, T>>,
    >
where
    Self: ToSlot<map_slot_type<*mut BasicBlock, T>>,
    FlatHashMapPolicy<*mut BasicBlock, T>:
        Value_2<HashEqHash<*mut BasicBlock>, HashEqEq<*mut BasicBlock>, ZoneAllocator<pair<*mut BasicBlock, T>>>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BasicBlock,
    ) -> pair<*mut map_slot_type<*mut BasicBlock, T>, bool> {
        RawHashSetZoneAllocator::<
            FlatHashMapPolicy<*mut BasicBlock, T>,
            HashEqHash<*mut BasicBlock>,
            HashEqEq<*mut BasicBlock>,
            ZoneAllocator<pair<*mut BasicBlock, T>>,
        >::find_or_prepare_insert_small_basic_block_basic_block_ptr(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut DeoptFrame, MapSlotTypeRegister, ()> for RawHashSetDeoptFramePtrPairZoneAllocator {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut DeoptFrame,
    ) -> pair<*mut MapSlotTypeRegister, bool> {
        RawHashSetDeoptFramePtrPairZoneAllocator::find_or_prepare_insert_small_deopt_frame(this, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsertSmall<*mut InlinedAllocation, map_slot_type<*mut InlinedAllocation, T>, ()>
    for RawHashSetZoneAllocator<
        FlatHashMapPolicy<*mut InlinedAllocation, T>,
        HashEqHash<*mut InlinedAllocation>,
        HashEqEq<*mut InlinedAllocation>,
        ZoneAllocator<pair<*mut InlinedAllocation, T>>,
    >
where
    Self: ToSlot<map_slot_type<*mut InlinedAllocation, T>>,
    FlatHashMapPolicy<*mut InlinedAllocation, T>: Value_2<
            HashEqHash<*mut InlinedAllocation>,
            HashEqEq<*mut InlinedAllocation>,
            ZoneAllocator<pair<*mut InlinedAllocation, T>>,
        >,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut InlinedAllocation,
    ) -> pair<*mut map_slot_type<*mut InlinedAllocation, T>, bool> {
        RawHashSetZoneAllocator::<
            FlatHashMapPolicy<*mut InlinedAllocation, T>,
            HashEqHash<*mut InlinedAllocation>,
            HashEqEq<*mut InlinedAllocation>,
            ZoneAllocator<pair<*mut InlinedAllocation, T>>,
        >::find_or_prepare_insert_small_inlined_allocation(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadTaggedField, map_slot_type<*mut LoadTaggedField, *mut ValueNode>, ()>
    for RawHashSetLoadTaggedField
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(this: *mut Self, key: *const *mut LoadTaggedField) -> PairLoadTaggedField {
        RawHashSetLoadTaggedField::find_or_prepare_insert_small_load_tagged_field(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Abort, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Abort,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_abort(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut AllocateElementsArray, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut AllocateElementsArray,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_allocate_elements_array(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut AllocationBlock, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut AllocationBlock,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_allocation_block(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ArgumentsElements, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ArgumentsElements,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_arguments_elements(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ArgumentsLength, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ArgumentsLength,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_arguments_length(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut AssertInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut AssertInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_assert_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut AssertPeeled, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut AssertPeeled,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_assert_peeled(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut AssertRangeFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut AssertRangeFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_assert_range_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut AssertRangeInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut AssertRangeInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_assert_range_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut AssumeMap, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut AssumeMap,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_assume_map(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut AssumeType, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut AssumeType,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_assume_type(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BigIntBinaryOperation, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BigIntBinaryOperation,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_bigint_binary_operation(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BigIntCompare, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BigIntCompare,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_bigint_compare(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BigIntNegate, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BigIntNegate,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_bigint_negate(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BranchIfFloat64Compare, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BranchIfFloat64Compare,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_branch_if_float64_compare(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BranchIfFloat64IsHole, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BranchIfFloat64IsHole,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_branch_if_float64_is_hole(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BranchIfFloat64IsUndefinedOrHole, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BranchIfFloat64IsUndefinedOrHole,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_branch_if_float64_is_undefined_or_hole(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BranchIfFloat64ToBooleanTrue, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BranchIfFloat64ToBooleanTrue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_branch_if_float64_to_boolean_true(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BranchIfHoleyFloat64ToBooleanTrue, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BranchIfHoleyFloat64ToBooleanTrue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_branch_if_holey_float64_to_boolean_true(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BranchIfInt32BitwiseAndNonZero, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BranchIfInt32BitwiseAndNonZero,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_branch_if_int32_bitwise_and_non_zero(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BranchIfInt32Compare, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BranchIfInt32Compare,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_branch_if_int32_compare(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BranchIfInt32ToBooleanTrue, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BranchIfInt32ToBooleanTrue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_branch_if_int32_to_boolean_true(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BranchIfIntPtrToBooleanTrue, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BranchIfIntPtrToBooleanTrue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_branch_if_int_ptr_to_boolean_true(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BranchIfJSReceiver, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BranchIfJSReceiver,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_branch_if_js_receiver(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BranchIfReferenceEqual, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BranchIfReferenceEqual,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_branch_if_reference_equal(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BranchIfRootConstant, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BranchIfRootConstant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_branch_if_root_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BranchIfSmi, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BranchIfSmi,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_branch_if_smi(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BranchIfToBooleanTrue, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BranchIfToBooleanTrue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_branch_if_to_boolean_true(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BranchIfTypedArrayBounds, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BranchIfTypedArrayBounds,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_branch_if_typed_array_bounds(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BranchIfUint32Compare, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BranchIfUint32Compare,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_branch_if_uint32_compare(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BranchIfUndefinedOrNull, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BranchIfUndefinedOrNull,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_branch_if_undefined_or_null(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BranchIfUndetectable, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BranchIfUndetectable,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_branch_if_undetectable(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut BuiltinStringFromCharCode, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BuiltinStringFromCharCode,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_builtin_string_from_char_code(this, key)
    }
}

#[cfg(feature = "v8")]
impl
    FindOrPrepareInsertSmall<
        *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        MapSlotTypeSnapshotTableSnapshotNodeBase,
        (),
    > for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_builtin_string_prototype_char_code_or_code_point_at(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut maglev_ir::Call, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut maglev_ir::Call,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_call(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CallBuiltin, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CallBuiltin,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_call_builtin(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CallForwardVarargs, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CallForwardVarargs,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_call_forward_varargs(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CallKnownApiFunction, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CallKnownApiFunction,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_call_known_api_function(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CallKnownBuiltin, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CallKnownBuiltin,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_call_known_builtin(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CallKnownJSFunction, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CallKnownJSFunction,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_call_known_js_function(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CallRuntime, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CallRuntime,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_call_runtime(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CallSelf, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CallSelf,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_call_self(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CallWithArrayLike, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CallWithArrayLike,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_call_with_array_like(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CallWithSpread, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CallWithSpread,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_call_with_spread(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ChangeFloat64ToHoleyFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ChangeFloat64ToHoleyFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_change_float64_to_holey_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ChangeInt32ToFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ChangeInt32ToFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_change_int32_to_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ChangeInt32ToHoleyFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ChangeInt32ToHoleyFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_change_int32_to_holey_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ChangeIntPtrToFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ChangeIntPtrToFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_change_int_ptr_to_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ChangeUint32ToFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ChangeUint32ToFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_change_uint32_to_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ChangeUint32ToHoleyFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ChangeUint32ToHoleyFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_change_uint32_to_holey_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckCacheIndicesNotCleared, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckCacheIndicesNotCleared,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_cache_indices_not_cleared(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckConstructResult, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckConstructResult,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_construct_result(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckDerivedConstructResult, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckDerivedConstructResult,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_derived_construct_result(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckDetectableCallable, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckDetectableCallable,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_detectable_callable(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckDynamicValue, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckDynamicValue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_dynamic_value(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckFloat64IsSmi, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckFloat64IsSmi,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_float64_is_smi(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckFloat64SameValue, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckFloat64SameValue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_float64_same_value(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckHeapObject, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckHeapObject,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_heap_object(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckHoleyFloat64IsSmi, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckHoleyFloat64IsSmi,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_holey_float64_is_smi(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckHoleyFloat64NotHoleOrUndefined, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckHoleyFloat64NotHoleOrUndefined,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_holey_float64_not_hole_or_undefined(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckHomomorphicMap, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckHomomorphicMap,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_homomorphic_map(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckInstanceType, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckInstanceType,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_instance_type(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckInt32Condition, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckInt32Condition,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_int32_condition(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckInt32IsSmi, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckInt32IsSmi,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_int32_is_smi(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckIntPtrIsSmi, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckIntPtrIsSmi,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_int_ptr_is_smi(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckJSDataViewBounds, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckJSDataViewBounds,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_js_data_view_bounds(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckJSReceiverOrNullOrUndefined, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckJSReceiverOrNullOrUndefined,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_js_receiver_or_null_or_undefined(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckMaglevType, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckMaglevType,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_maglev_type(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckMaps, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckMaps,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_maps(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckMapsWithAlreadyLoadedMap, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckMapsWithAlreadyLoadedMap,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_maps_with_already_loaded_map(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckMapsWithMigration, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckMapsWithMigration,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_maps_with_migration(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckMapsWithMigrationAndDeopt, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckMapsWithMigrationAndDeopt,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_maps_with_migration_and_deopt(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckNotHole, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckNotHole,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_not_hole(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckNotUndefined, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckNotUndefined,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_not_undefined(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckNumber, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckNumber,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_number(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckSmi, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckSmi,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_smi(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckString, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckString,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckStringOrOddball, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckStringOrOddball,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_string_or_oddball(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckStringOrStringWrapper, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckStringOrStringWrapper,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_string_or_string_wrapper(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckSymbol, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckSymbol,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_symbol(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckTypedArrayBounds, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckTypedArrayBounds,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_typed_array_bounds(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckTypedArrayValid, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckTypedArrayValid,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_typed_array_valid(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckUint32IsSmi, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckUint32IsSmi,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_uint32_is_smi(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckValue, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckValue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_value(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckValueEqualsInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckValueEqualsInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_value_equals_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckValueEqualsString, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckValueEqualsString,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_check_value_equals_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedFloat64ToInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedFloat64ToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_float64_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedFloat64ToSmiSizedInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedFloat64ToSmiSizedInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_float64_to_smi_sized_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedFloat64ToUint32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedFloat64ToUint32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_float64_to_uint32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedHoleyFloat64ToFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedHoleyFloat64ToFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_holey_float64_to_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedHoleyFloat64ToInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedHoleyFloat64ToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_holey_float64_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedHoleyFloat64ToSmiSizedInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedHoleyFloat64ToSmiSizedInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_holey_float64_to_smi_sized_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedHoleyFloat64ToUint32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedHoleyFloat64ToUint32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_holey_float64_to_uint32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedInt32ToUint32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedInt32ToUint32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_int32_to_uint32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedIntPtrToInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedIntPtrToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_int_ptr_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedIntPtrToUint32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedIntPtrToUint32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_int_ptr_to_uint32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedInternalizedString, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedInternalizedString,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_internalized_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedNumberOrOddballToFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedNumberOrOddballToFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_number_or_oddball_to_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedNumberOrOddballToHoleyFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedNumberOrOddballToHoleyFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_number_or_oddball_to_holey_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedNumberOrOddballToUint8Clamped, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedNumberOrOddballToUint8Clamped,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_number_or_oddball_to_uint8_clamped(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedNumberToFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedNumberToFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_number_to_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedNumberToInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedNumberToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_number_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedObjectToIndex, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedObjectToIndex,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_object_to_index(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedSmiDecrement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedSmiDecrement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_smi_decrement(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedSmiIncrement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedSmiIncrement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_smi_increment(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedSmiSizedInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedSmiSizedInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_smi_sized_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedSmiTagFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedSmiTagFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_smi_tag_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedSmiTagHoleyFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedSmiTagHoleyFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_smi_tag_holey_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedSmiTagInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedSmiTagInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_smi_tag_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedSmiTagIntPtr, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedSmiTagIntPtr,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_smi_tag_int_ptr(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedSmiTagUint32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedSmiTagUint32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_smi_tag_uint32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedSmiUntag, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedSmiUntag,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_smi_untag(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckedUint32ToInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckedUint32ToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checked_uint32_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CheckpointedJump, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CheckpointedJump,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_checkpointed_jump(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ConsStringMap, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ConsStringMap,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_cons_string_map(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ConstantGapMove, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ConstantGapMove,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_constant_gap_move(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut maglev_ir::Construct, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut maglev_ir::Construct,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_construct(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ConstructForwardVarargs, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ConstructForwardVarargs,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_construct_forward_varargs(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ConstructWithSpread, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ConstructWithSpread,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_construct_with_spread(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ConvertHoleToUndefined, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ConvertHoleToUndefined,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_convert_hole_to_undefined(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ConvertReceiver, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ConvertReceiver,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_convert_receiver(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CreateArrayLiteral, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CreateArrayLiteral,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_create_array_literal(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CreateClosure, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CreateClosure,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_create_closure(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CreateFastArrayElements, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CreateFastArrayElements,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_create_fast_array_elements(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CreateFunctionContext, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CreateFunctionContext,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_create_function_context(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CreateObjectLiteral, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CreateObjectLiteral,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_create_object_literal(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CreateRegExpLiteral, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CreateRegExpLiteral,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_create_regexp_literal(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CreateShallowArrayLiteral, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CreateShallowArrayLiteral,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_create_shallow_array_literal(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut CreateShallowObjectLiteral, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut CreateShallowObjectLiteral,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_create_shallow_object_literal(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Dead, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Dead,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_dead(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut DeadValue, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut DeadValue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_dead_value(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut DebugBreak, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut DebugBreak,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_debug_break(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut DefineKeyedOwnGeneric, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut DefineKeyedOwnGeneric,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_define_keyed_own_generic(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut DefineNamedOwnGeneric, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut DefineNamedOwnGeneric,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_define_named_own_generic(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut DeleteProperty, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut DeleteProperty,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_delete_property(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Deopt, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Deopt,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_deopt(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut EnsureWritableFastElements, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut EnsureWritableFastElements,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_ensure_writable_fast_elements(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ExtendPropertiesBackingStore, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ExtendPropertiesBackingStore,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_extend_properties_backing_store(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut FastCreateClosure, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut FastCreateClosure,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_fast_create_closure(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64Abs, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64Abs,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_abs(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64Add, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64Add,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_add(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64Compare, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64Compare,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_compare(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64Constant, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64Constant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64CountLeadingZeros, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64CountLeadingZeros,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_count_leading_zeros(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64Divide, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64Divide,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_divide(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64Exponentiate, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64Exponentiate,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_exponentiate(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64Ieee754Binary, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64Ieee754Binary,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_ieee754_binary(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64Ieee754Unary, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64Ieee754Unary,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_ieee754_unary(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64Max, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64Max,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_max(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64Min, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64Min,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_min(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64Modulus, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64Modulus,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_modulus(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64Multiply, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64Multiply,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_multiply(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64Negate, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64Negate,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_negate(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64Round, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64Round,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_round(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64RoundToFloat32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64RoundToFloat32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_round_to_float32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64SameValue, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64SameValue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_same_value(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64SpeculateSafeAdd, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64SpeculateSafeAdd,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_speculate_safe_add(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64Sqrt, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64Sqrt,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_sqrt(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64Subtract, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64Subtract,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_subtract(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64ToBoolean, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64ToBoolean,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_to_boolean(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64ToSilencedFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64ToSilencedFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_to_silenced_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64ToString, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64ToString,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_to_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64ToTagged, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64ToTagged,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_to_tagged(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Float64ToUint8Clamped, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Float64ToUint8Clamped,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_float64_to_uint8_clamped(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ForInNext, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ForInNext,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_for_in_next(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ForInPrepare, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ForInPrepare,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_for_in_prepare(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut FulfillPromise, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut FulfillPromise,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_fulfill_promise(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut FunctionEntryStackCheck, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut FunctionEntryStackCheck,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_function_entry_stack_check(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GapMove, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GapMove,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_gap_move(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GeneratorRestoreRegister, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GeneratorRestoreRegister,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generator_restore_register(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GeneratorStore, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GeneratorStore,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generator_store(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericAdd, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericAdd,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_add(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericBitwiseAnd, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericBitwiseAnd,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_bitwise_and(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericBitwiseNot, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericBitwiseNot,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_bitwise_not(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericBitwiseOr, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericBitwiseOr,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_bitwise_or(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericBitwiseXor, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericBitwiseXor,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_bitwise_xor(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericDecrement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericDecrement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_decrement(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericDivide, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericDivide,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_divide(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericEqual, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericEqual,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_equal(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericExponentiate, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericExponentiate,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_exponentiate(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericGreaterThan, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericGreaterThan,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_greater_than(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericGreaterThanOrEqual, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericGreaterThanOrEqual,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_greater_than_or_equal(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericIncrement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericIncrement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_increment(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericLessThan, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericLessThan,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_less_than(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericLessThanOrEqual, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericLessThanOrEqual,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_less_than_or_equal(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericModulus, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericModulus,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_modulus(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericMultiply, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericMultiply,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_multiply(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericNegate, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericNegate,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_negate(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericShiftLeft, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericShiftLeft,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_shift_left(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericShiftRight, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericShiftRight,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_shift_right(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericShiftRightLogical, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericShiftRightLogical,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_shift_right_logical(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericStrictEqual, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericStrictEqual,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_strict_equal(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GenericSubtract, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GenericSubtract,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_generic_subtract(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GetContinuationPreservedEmbedderData, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GetContinuationPreservedEmbedderData,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_get_continuation_preserved_embedder_data(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GetIterator, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GetIterator,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_get_iterator(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GetKeyedGeneric, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GetKeyedGeneric,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_get_keyed_generic(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GetSecondReturnedValue, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GetSecondReturnedValue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_get_second_returned_value(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut GetTemplateObject, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut GetTemplateObject,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_get_template_object(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut HandleNoHeapWritesInterrupt, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut HandleNoHeapWritesInterrupt,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_handle_no_heap_writes_interrupt(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut HasInPrototypeChain, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut HasInPrototypeChain,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_has_in_prototype_chain(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut HeapConstant, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut HeapConstant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_heap_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut HoleyFloat64Constant, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut HoleyFloat64Constant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_holey_float64_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut HoleyFloat64IsUndefinedOrHole, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut HoleyFloat64IsUndefinedOrHole,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_holey_float64_is_undefined_or_hole(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut HoleyFloat64ToTagged, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut HoleyFloat64ToTagged,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_holey_float64_to_tagged(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Identity, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Identity,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_identity(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut InitialValue, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut InitialValue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_initial_value(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32AbsWithOverflow, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32AbsWithOverflow,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_abs_with_overflow(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32Add, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32Add,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_add(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32AddWithOverflow, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32AddWithOverflow,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_add_with_overflow(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32BitwiseAnd, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32BitwiseAnd,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_bitwise_and(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32BitwiseNot, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32BitwiseNot,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_bitwise_not(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32BitwiseOr, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32BitwiseOr,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_bitwise_or(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32BitwiseXor, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32BitwiseXor,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_bitwise_xor(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32Compare, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32Compare,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_compare(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32Constant, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32Constant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32CountLeadingZeros, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32CountLeadingZeros,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_count_leading_zeros(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32Decrement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32Decrement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_decrement(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32DecrementWithOverflow, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32DecrementWithOverflow,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_decrement_with_overflow(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32Divide, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32Divide,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_divide(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32DivideWithOverflow, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32DivideWithOverflow,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_divide_with_overflow(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32Increment, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32Increment,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_increment(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32IncrementWithOverflow, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32IncrementWithOverflow,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_increment_with_overflow(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32ModulusWithOverflow, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32ModulusWithOverflow,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_modulus_with_overflow(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32Multiply, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32Multiply,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_multiply(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32MultiplyOverflownBits, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32MultiplyOverflownBits,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_multiply_overflown_bits(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32MultiplyWithOverflow, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32MultiplyWithOverflow,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_multiply_with_overflow(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32NegateWithOverflow, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32NegateWithOverflow,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_negate_with_overflow(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32ShiftLeft, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32ShiftLeft,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_shift_left(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32ShiftRight, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32ShiftRight,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_shift_right(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32ShiftRightLogical, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32ShiftRightLogical,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_shift_right_logical(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32Subtract, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32Subtract,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_subtract(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32SubtractWithOverflow, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32SubtractWithOverflow,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_subtract_with_overflow(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32ToBoolean, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32ToBoolean,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_to_boolean(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32ToNumber, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32ToNumber,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_to_number(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32ToString, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32ToString,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_to_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Int32ToUint8Clamped, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Int32ToUint8Clamped,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int32_to_uint8_clamped(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut IntPtrConstant, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut IntPtrConstant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int_ptr_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut IntPtrToBoolean, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut IntPtrToBoolean,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int_ptr_to_boolean(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut IntPtrToNumber, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut IntPtrToNumber,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_int_ptr_to_number(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Jump, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Jump,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_jump(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut JumpLoop, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut JumpLoop,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_jump_loop(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadContextSlot, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadContextSlot,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_context_slot(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadContextSlotNoCells, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadContextSlotNoCells,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_context_slot_no_cells(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadDataViewByteLength, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadDataViewByteLength,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_data_view_byte_length(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadDataViewDataPointer, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadDataViewDataPointer,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_data_view_data_pointer(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadDictionaryField, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadDictionaryField,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_dictionary_field(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadDoubleConstantTypedArrayElement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadDoubleConstantTypedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_double_constant_typed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadDoubleDataViewElement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadDoubleDataViewElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_double_data_view_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadDoubleTypedArrayElement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadDoubleTypedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_double_typed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadEnumCacheLength, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadEnumCacheLength,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_enum_cache_length(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadFixedArrayElement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadFixedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_fixed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadFixedDoubleArrayElement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadFixedDoubleArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_fixed_double_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadGlobal, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadGlobal,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_global(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadHoleyFixedDoubleArrayElement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadHoleyFixedDoubleArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_holey_fixed_double_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadInt32DataViewElement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadInt32DataViewElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_int32_data_view_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadNamedFromSuperGeneric, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadNamedFromSuperGeneric,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_named_from_super_generic(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadNamedGeneric, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadNamedGeneric,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_named_generic(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadSignedIntConstantTypedArrayElement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadSignedIntConstantTypedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_signed_int_constant_typed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadSignedIntTypedArrayElement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadSignedIntTypedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_signed_int_typed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadTaggedField, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadTaggedField,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_tagged_field(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadTaggedFieldByFieldIndex, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadTaggedFieldByFieldIndex,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_tagged_field_by_field_index(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadTypedArrayLength, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadTypedArrayLength,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_typed_array_length(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadUint32DataViewElement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadUint32DataViewElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_uint32_data_view_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl
    FindOrPrepareInsertSmall<
        *mut LoadUnsignedIntConstantTypedArrayElement,
        MapSlotTypeSnapshotTableSnapshotNodeBase,
        (),
    > for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadUnsignedIntConstantTypedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_unsigned_int_constant_typed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LoadUnsignedIntTypedArrayElement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LoadUnsignedIntTypedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_load_unsigned_int_typed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut LogicalNot, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut LogicalNot,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_logical_not(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut MajorGCForCompilerTesting, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut MajorGCForCompilerTesting,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_major_gc_for_compiler_testing(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut MapPrototypeGet, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut MapPrototypeGet,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_map_prototype_get(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut MapPrototypeGetInt32Key, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut MapPrototypeGetInt32Key,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_map_prototype_get_int32_key(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut MaybeGrowFastElements, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut MaybeGrowFastElements,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_maybe_grow_fast_elements(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut MigrateMapIfNeeded, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut MigrateMapIfNeeded,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_migrate_map_if_needed(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut NewConsString, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut NewConsString,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_new_cons_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut NumberToString, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut NumberToString,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_number_to_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ObjectIsArray, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ObjectIsArray,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_object_is_array(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ProcessWasmArgument, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ProcessWasmArgument,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_process_wasm_argument(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ReduceInterruptBudgetForLoop, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ReduceInterruptBudgetForLoop,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_reduce_interrupt_budget_for_loop(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ReduceInterruptBudgetForReturn, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ReduceInterruptBudgetForReturn,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_reduce_interrupt_budget_for_return(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut RegisterInput, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut RegisterInput,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_register_input(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut RestLength, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut RestLength,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_rest_length(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Retain, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Retain,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_retain(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Return, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Return,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_return(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ReturnedValue, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ReturnedValue,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_returned_value(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut RootConstant, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut RootConstant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_root_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut SetContinuationPreservedEmbedderData, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut SetContinuationPreservedEmbedderData,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_set_continuation_preserved_embedder_data(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut SetKeyedGeneric, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut SetKeyedGeneric,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_set_keyed_generic(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut SetNamedGeneric, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut SetNamedGeneric,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_set_named_generic(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut SetPendingMessage, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut SetPendingMessage,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_set_pending_message(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut SetPrototypeHas, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut SetPrototypeHas,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_set_prototype_has(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut SmiConstant, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut SmiConstant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_smi_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut SmiToString, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut SmiToString,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_smi_to_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreContextSlotWithWriteBarrier, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreContextSlotWithWriteBarrier,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_context_slot_with_write_barrier(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreDoubleConstantTypedArrayElement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreDoubleConstantTypedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_double_constant_typed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreDoubleDataViewElement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreDoubleDataViewElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_double_data_view_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreDoubleTypedArrayElement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreDoubleTypedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_double_typed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreFixedArrayElementNoWriteBarrier, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreFixedArrayElementNoWriteBarrier,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_fixed_array_element_no_write_barrier(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreFixedArrayElementWithWriteBarrier, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreFixedArrayElementWithWriteBarrier,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_fixed_array_element_with_write_barrier(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreFixedDoubleArrayElement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreFixedDoubleArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_fixed_double_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreFixedDoubleArrayHole, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreFixedDoubleArrayHole,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_fixed_double_array_hole(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreFixedHoleyDoubleArrayElement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreFixedHoleyDoubleArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_fixed_holey_double_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreFloat64ContextCell, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreFloat64ContextCell,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_float64_context_cell(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreGlobal, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreGlobal,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_global(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreInArrayLiteralGeneric, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreInArrayLiteralGeneric,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_in_array_literal_generic(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreInt32ContextCell, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreInt32ContextCell,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_int32_context_cell(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreInt32DataViewElement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreInt32DataViewElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_int32_data_view_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreIntConstantTypedArrayElement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreIntConstantTypedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_int_constant_typed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreIntTypedArrayElement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreIntTypedArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_int_typed_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreMap, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreMap,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_map(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreSmiContextCell, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreSmiContextCell,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_smi_context_cell(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreTaggedFieldNoWriteBarrier, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreTaggedFieldNoWriteBarrier,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_tagged_field_no_write_barrier(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StoreTaggedFieldWithWriteBarrier, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreTaggedFieldWithWriteBarrier,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_tagged_field_with_write_barrier(this, key)
    }
}

#[cfg(feature = "v8")]
impl
    FindOrPrepareInsertSmall<
        *mut StoreTrustedPointerFieldWithWriteBarrier,
        MapSlotTypeSnapshotTableSnapshotNodeBase,
        (),
    > for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StoreTrustedPointerFieldWithWriteBarrier,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_store_trusted_pointer_field_with_write_barrier(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StringAt, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StringAt,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_string_at(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StringConcat, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StringConcat,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_string_concat(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StringEqual, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StringEqual,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_string_equal(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StringIndexOf, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StringIndexOf,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_string_index_of(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StringLength, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StringLength,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_string_length(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StringLocaleCompareIntl, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StringLocaleCompareIntl,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_string_locale_compare_intl(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StringSlice, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StringSlice,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_string_slice(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut StringSubstring, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut StringSubstring,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_string_substring(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Switch, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Switch,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_switch(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TaggedCountLeadingZeros, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TaggedCountLeadingZeros,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_tagged_count_leading_zeros(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TaggedEqual, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TaggedEqual,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_tagged_equal(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TaggedIndexConstant, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TaggedIndexConstant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_tagged_index_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TaggedNotEqual, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TaggedNotEqual,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_tagged_not_equal(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TestInstanceOf, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TestInstanceOf,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_test_instance_of(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TestTypeOf, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TestTypeOf,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_test_type_of(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TestUndetectable, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TestUndetectable,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_test_undetectable(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Throw, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Throw,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_throw(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ThrowIfNotCallable, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ThrowIfNotCallable,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_throw_if_not_callable(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ThrowIfNotSuperConstructor, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ThrowIfNotSuperConstructor,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_throw_if_not_super_constructor(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ThrowReferenceErrorIfTdzHole, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ThrowReferenceErrorIfTdzHole,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_throw_reference_error_if_tdz_hole(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ThrowSuperAlreadyCalledIfNotTdzHole, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ThrowSuperAlreadyCalledIfNotTdzHole,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_throw_super_already_called_if_not_tdz_hole(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ThrowSuperNotCalledIfTdzHole, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ThrowSuperNotCalledIfTdzHole,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_throw_super_not_called_if_tdz_hole(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ToBoolean, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ToBoolean,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_to_boolean(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ToBooleanLogicalNot, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ToBooleanLogicalNot,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_to_boolean_logical_not(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ToName, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ToName,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_to_name(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ToNumberOrNumeric, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ToNumberOrNumeric,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_to_number_or_numeric(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ToObject, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ToObject,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_to_object(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut ToString, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ToString,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_to_string(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TransitionAndStoreArrayElement, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TransitionAndStoreArrayElement,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_transition_and_store_array_element(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TransitionElementsKind, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TransitionElementsKind,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_transition_elements_kind(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TransitionElementsKindOrCheckMap, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TransitionElementsKindOrCheckMap,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_transition_elements_kind_or_check_map(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Trap, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Trap,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_trap(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TruncateCheckedNumberAsSafeIntToInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TruncateCheckedNumberAsSafeIntToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_truncate_checked_number_as_safe_int_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TruncateCheckedNumberOrOddballToInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TruncateCheckedNumberOrOddballToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_truncate_checked_number_or_oddball_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TruncateFloat64AsSafeIntToInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TruncateFloat64AsSafeIntToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_truncate_float64_as_safe_int_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TruncateFloat64ToInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TruncateFloat64ToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_truncate_float64_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TruncateHoleyFloat64AsSafeIntToInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TruncateHoleyFloat64AsSafeIntToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_truncate_holey_float64_as_safe_int_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TruncateHoleyFloat64ToInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TruncateHoleyFloat64ToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_truncate_holey_float64_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TruncateUint32ToInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TruncateUint32ToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_truncate_uint32_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TruncateUnsafeNumberAsSafeIntToInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TruncateUnsafeNumberAsSafeIntToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_truncate_unsafe_number_as_safe_int_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TruncateUnsafeNumberOrOddballToInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TruncateUnsafeNumberOrOddballToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_truncate_unsafe_number_or_oddball_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TrustedConstant, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TrustedConstant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_trusted_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut TurbofanStaticAssert, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut TurbofanStaticAssert,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_turbofan_static_assert(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Uint32Constant, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Uint32Constant,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_uint32_constant(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Uint32ToNumber, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Uint32ToNumber,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_uint32_to_number(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Uint32ToUint8Clamped, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Uint32ToUint8Clamped,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_uint32_to_uint8_clamped(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut UnsafeFloat64ToHoleyFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut UnsafeFloat64ToHoleyFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_unsafe_float64_to_holey_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut UnsafeFloat64ToInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut UnsafeFloat64ToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_unsafe_float64_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut UnsafeHoleyFloat64ToFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut UnsafeHoleyFloat64ToFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_unsafe_holey_float64_to_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut UnsafeHoleyFloat64ToInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut UnsafeHoleyFloat64ToInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_unsafe_holey_float64_to_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut UnsafeInt32ToUint32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut UnsafeInt32ToUint32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_unsafe_int32_to_uint32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut UnsafeNumberOrOddballToFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut UnsafeNumberOrOddballToFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_unsafe_number_or_oddball_to_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut UnsafeNumberOrOddballToHoleyFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut UnsafeNumberOrOddballToHoleyFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_unsafe_number_or_oddball_to_holey_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut UnsafeNumberToFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut UnsafeNumberToFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_unsafe_number_to_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut UnsafeSmiTagFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut UnsafeSmiTagFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_unsafe_smi_tag_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut UnsafeSmiTagHoleyFloat64, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut UnsafeSmiTagHoleyFloat64,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_unsafe_smi_tag_holey_float64(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut UnsafeSmiTagInt32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut UnsafeSmiTagInt32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_unsafe_smi_tag_int32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut UnsafeSmiTagIntPtr, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut UnsafeSmiTagIntPtr,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_unsafe_smi_tag_int_ptr(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut UnsafeSmiTagUint32, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut UnsafeSmiTagUint32,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_unsafe_smi_tag_uint32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut UnsafeSmiUntag, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut UnsafeSmiUntag,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_unsafe_smi_untag(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut UnwrapStringWrapper, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut UnwrapStringWrapper,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_unwrap_string_wrapper(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut UpdateJSArrayLength, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut UpdateJSArrayLength,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_update_js_array_length(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut VirtualObject, MapSlotTypeSnapshotTableSnapshotNodeBase, ()> for RawHashSetNodeBase {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut VirtualObject,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_virtual_object(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut WeakMapPrototypeGet, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>
    for RawHashSetNodeBase
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut WeakMapPrototypeGet,
    ) -> pair<*mut MapSlotTypeSnapshotTableSnapshotNodeBase, bool> {
        RawHashSetNodeBase::find_or_prepare_insert_small_weak_map_prototype_get(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<ObjectField, map_slot_type<ObjectField, SnapshotTableKeyObjectField>, ()>
    for RawHashSetObjectField
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(this: *mut Self, key: *const ObjectField) -> PairObjectField {
        RawHashSetObjectField::find_or_prepare_insert_small_object_field(this, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsertSmall<*mut Phi, map_slot_type<*mut Phi, T>, ()>
    for RawHashSetZoneAllocator<
        FlatHashMapPolicy<*mut Phi, T>,
        HashEqHash<*mut Phi>,
        HashEqEq<*mut Phi>,
        ZoneAllocator<pair<*mut Phi, T>>,
    >
where
    Self: ToSlot<map_slot_type<*mut Phi, T>>,
    FlatHashMapPolicy<*mut Phi, T>: Value_2<HashEqHash<*mut Phi>, HashEqEq<*mut Phi>, ZoneAllocator<pair<*mut Phi, T>>>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut Phi,
    ) -> pair<*mut map_slot_type<*mut Phi, T>, bool> {
        RawHashSetZoneAllocator::<
            FlatHashMapPolicy<*mut Phi, T>,
            HashEqHash<*mut Phi>,
            HashEqEq<*mut Phi>,
            ZoneAllocator<pair<*mut Phi, T>>,
        >::find_or_prepare_insert_small_phi_phi(this, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsertSmall<*mut ValueNode, map_slot_type<*mut ValueNode, T>, ()>
    for RawHashSetZoneAllocator<
        FlatHashMapPolicy<*mut ValueNode, T>,
        HashEqHash<*mut ValueNode>,
        HashEqEq<*mut ValueNode>,
        ZoneAllocator<pair<*mut ValueNode, T>>,
    >
where
    Self: ToSlot<map_slot_type<*mut ValueNode, T>>,
    FlatHashMapPolicy<*mut ValueNode, T>:
        Value_2<HashEqHash<*mut ValueNode>, HashEqEq<*mut ValueNode>, ZoneAllocator<pair<*mut ValueNode, T>>>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const *mut ValueNode,
    ) -> pair<*mut map_slot_type<*mut ValueNode, T>, bool> {
        RawHashSetZoneAllocator::<
            FlatHashMapPolicy<*mut ValueNode, T>,
            HashEqHash<*mut ValueNode>,
            HashEqEq<*mut ValueNode>,
            ZoneAllocator<pair<*mut ValueNode, T>>,
        >::find_or_prepare_insert_small_value_node(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsertSmall<*mut Phi, map_slot_type<*mut ValueNode, *mut ValueNode>, ()>
    for RawHashSetValueNodePtrPairZoneAllocatorValueNode
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(this: *mut Self, key: *const *mut Phi) -> PairValueNodePtrMapSlotTypePtr_3 {
        RawHashSetValueNodePtrPairZoneAllocatorValueNode::find_or_prepare_insert_small_phi_value_node(this, key)
    }
}

#[cfg(feature = "unittests")]
impl FindOrPrepareInsertSmall_2<basic_string<i8>> for raw_hash_set<FlatHashSetPolicyString> {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const DictionaryEntry<basic_string<i8>>,
    ) -> PairStringDictionaryEntryPtrBool {
        raw_hash_set::<FlatHashSetPolicyString>::find_or_prepare_insert_small_string_dictionary_entry_flat_hash_set_policy(this, key)
    }
}

#[cfg(feature = "unittests")]
impl FindOrPrepareInsertSmall_2<VectorI32Allocator> for RawHashSetI32Vector {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const DictionaryEntry<VectorI32Allocator>,
    ) -> PairI32VectorDictionaryEntryPtrBool {
        RawHashSetI32Vector::find_or_prepare_insert_small_i32_vector_dictionary_entry_flat_hash_set_policy(this, key)
    }
}

#[cfg(feature = "unittests")]
impl FindOrPrepareInsertSmall_2<VectorWasmType> for RawHashSetU8 {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const DictionaryEntry<VectorWasmType>,
    ) -> PairU8VectorDictionaryEntryPtrBool {
        RawHashSetU8::find_or_prepare_insert_small_u8(this, key)
    }
}

#[cfg(feature = "unittests")]
impl FindOrPrepareInsertSmall_2<VectorU16Allocator> for RawHashSetU16 {
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        this: *mut Self,
        key: *const DictionaryEntry<VectorU16Allocator>,
    ) -> PairU16VectorDictionaryEntryPtrBool {
        RawHashSetU16::find_or_prepare_insert_small_u16(this, key)
    }
}

impl<K: Copy, T: Copy, Params0: Copy, Params1: Copy> FindOrPrepareInsertSmall_4<K, T>
    for raw_hash_set_2<FlatHashSetPolicy<T>, Params0, Params1>
where
    Self: FindOrPrepareInsertSoo_3<K, T>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(this: *mut Self, key: *const K) -> pair<*mut T, bool> {
        raw_hash_set_2::<FlatHashSetPolicy<T>, Params0, Params1>::find_or_prepare_insert_small::<K>(this, key)
    }
}

impl<K: Copy, T: Copy, Policy: Copy> FindOrPrepareInsertSmall_3<K, *mut T> for raw_hash_set_3<Policy, hash<K>>
where
    Self: FindOrPrepareInsertSoo_4<K, T>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(this: *mut Self, key: *const K) -> pair<*mut *mut T, bool> {
        raw_hash_set_3::<Policy, hash<K>>::find_or_prepare_insert_small::<T>(this, key)
    }
}

pub trait FindOrPrepareInsertLarge<K, T>: Sized {
    unsafe fn find_or_prepare_insert_large(this: *mut Self, key: K) -> pair<*mut T, bool>;
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Params0: Copy> FindOrPrepareInsertLarge<*mut T, map_slot_type<*mut T, U>>
    for raw_hash_set_3<FlatHashMapPolicy<*mut T, U>, Params0>
where
    Self: HashOf_2<*mut T, *mut T>,
    EqualElement<*mut T, HashEqEq<*mut T>>:
        container_memory::Call_2<*mut T, *const *mut T, U, bool, *mut T, *const *mut T, *mut U>,
    FlatHashMapPolicy<*mut T, U>: Value_4<Params0>,
    FunctionRef_4: function_ref::New<*mut HashKey<Params0, *mut T, false, 8>, HashKey<Params0, *mut T, false, 8>>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_large(this: *mut Self, key: *mut T) -> pair<*mut map_slot_type<*mut T, U>, bool> {
        raw_hash_set_3::<FlatHashMapPolicy<*mut T, U>, Params0>::find_or_prepare_insert_large(this, key)
    }
}

#[cfg(feature = "torque_base")]
impl FindOrPrepareInsertLarge<pair<usize, *mut Symbol>, *mut PairUsizePairConstItem>
    for raw_hash_set_3<NodeHashMapPolicy, HashUsizeSymbol>
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_large(
        this: *mut Self,
        key: pair<usize, *mut Symbol>,
    ) -> pair<*mut *mut PairUsizePairConstItem, bool> {
        raw_hash_set_3::<NodeHashMapPolicy, HashUsizeSymbol>::find_or_prepare_insert_large_usize(this, key)
    }
}

pub trait InsertRange<InputIt>: Sized {
    unsafe fn insert_range(this: *mut Self, first: InputIt, last: InputIt);
}

#[cfg(feature = "redline")]
impl InsertRange<__wrap_iter<*const *mut Binding>> for raw_hash_set<FlatHashSetPolicy<*const Binding>> {
    #[inline(always)]
    unsafe fn insert_range(
        this: *mut Self,
        first: __wrap_iter<*const *mut Binding>,
        last: __wrap_iter<*const *mut Binding>,
    ) {
        raw_hash_set::<FlatHashSetPolicy<*const Binding>>::insert_range_binding(this, first, last)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> InsertRange<__wrap_iter<*const DictionaryEntry<T>>>
    for raw_hash_set<FlatHashSetPolicy<DictionaryEntry<T>>>
where
    Self: FindOrPrepareInsertSmall_2<T>
        + EqualTo<*const DictionaryEntry<T>, DictionaryEntry<T>, DictionaryEntry<T>, (), ()>,
    HashElement<Hash<DictionaryEntry<T>>, true, 0>:
        container_memory::Call<*const DictionaryEntry<T>, DictionaryEntry<T>>,
    FlatHashSetPolicy<DictionaryEntry<T>>: Value,
    FunctionRef_4: function_ref::New<
            *mut HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
            HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
        >,
    T: json_parser::ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn insert_range(
        this: *mut Self,
        first: __wrap_iter<*const DictionaryEntry<T>>,
        last: __wrap_iter<*const DictionaryEntry<T>>,
    ) {
        raw_hash_set::<FlatHashSetPolicy<DictionaryEntry<T>>>::insert_range(this, first, last)
    }
}

#[cfg(feature = "unittests")]
impl InsertRange<__wrap_iter<*mut basic_string<i8>>> for RawHashSetI8 {
    #[inline(always)]
    unsafe fn insert_range(
        this: *mut Self,
        first: __wrap_iter<*mut basic_string<i8>>,
        last: __wrap_iter<*mut basic_string<i8>>,
    ) {
        RawHashSetI8::insert_range_string(this, first, last)
    }
}

#[cfg(feature = "redline")]
impl InsertRange<RawHashSetConstIteratorStringView> for raw_hash_set<FlatHashSetPolicyStringView> {
    #[inline(always)]
    unsafe fn insert_range(
        this: *mut Self,
        first: RawHashSetConstIteratorStringView,
        last: RawHashSetConstIteratorStringView,
    ) {
        raw_hash_set::<FlatHashSetPolicyStringView>::insert_range_const_iterator(this, first, last)
    }
}

pub trait FindOrPrepareInsert<K, T, U, V>: Sized {
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const K) -> pair<*mut T, bool>;
}

pub trait FindOrPrepareInsert_2<K, T, U, V>: Sized {
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const K) -> pair<*mut T, bool>;
}

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsert<*const HeapObjectHeader, map_slot_type<*const HeapObjectHeader, T>, (), ()>
    for raw_hash_set<FlatHashMapPolicy<*const HeapObjectHeader, T>>
where
    FlatHashMapPolicy<*const HeapObjectHeader, T>: Value,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(
        this: *mut Self,
        key: *const *const HeapObjectHeader,
    ) -> pair<*mut map_slot_type<*const HeapObjectHeader, T>, bool> {
        raw_hash_set::<FlatHashMapPolicy<*const HeapObjectHeader, T>>::find_or_prepare_insert_heap_object_header(
            this, key,
        )
    }
}

#[cfg(feature = "redline")]
impl FindOrPrepareInsert<*mut Node, map_slot_type<*const Node, *mut Node>, (), ()> for RawHashSetNode {
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const *mut Node) -> PairNodePtrMapSlotTypePtr {
        RawHashSetNode::find_or_prepare_insert_node(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsert<*const NodeBase, map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>, (), ()>
    for RawHashSetNodeInfo
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const *const NodeBase) -> PairNodeBasePtrMapSlotTypePtr {
        RawHashSetNodeInfo::find_or_prepare_insert_node_base(this, key)
    }
}

#[cfg(feature = "unittests")]
impl FindOrPrepareInsert<i32, map_slot_type<i32, i32>, (), ()> for RawHashSetI32I32 {
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const i32) -> PairI32MapSlotTypePtr {
        RawHashSetI32I32::find_or_prepare_insert::<
            i32,
            map_slot_type<i32, i32>,
            pair<i32, i32>,
            Hash<i32>,
            (),
            FlatHashMapPolicyBase,
            (),
        >(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsert<WasmCodePointer, map_slot_type<WasmCodePointer, u32>, (), ()> for RawHashSetU32 {
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const WasmCodePointer) -> PairWasmCodePointer {
        RawHashSetU32::find_or_prepare_insert::<
            WasmCodePointer,
            map_slot_type<WasmCodePointer, u32>,
            (),
            Hash<WasmCodePointer>,
            (),
            (),
            (),
        >(this, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> FindOrPrepareInsert<T, *const U, V, W>
    for raw_hash_set<FlatHashSetPolicy<*const U>>
where
    Self: FindOrPrepareInsertSoo<T, *const U, (), ()> + EqualTo<T, *const U, T, V, W>,
    HashElement<HashEqHash<*const U>, true, 0>: container_memory::Call<T, T>,
    FlatHashSetPolicy<*const U>: Value,
    FunctionRef_4:
        function_ref::New<*mut HashKey<HashEqHash<*const U>, T, true, 0>, HashKey<HashEqHash<*const U>, T, true, 0>>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const T) -> pair<*mut *const U, bool> {
        raw_hash_set::<FlatHashSetPolicy<*const U>>::find_or_prepare_insert::<
            T,
            *const U,
            (),
            HashEqHash<*const U>,
            V,
            (),
            W,
        >(this, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsert<*mut T, *mut T, (), ()> for raw_hash_set<FlatHashSetPolicy<*mut T>>
where
    Self: FindOrPrepareInsertSoo<*mut T, *mut T, (), ()>,
    HashElement<HashEqHash<*mut T>, true, 0>: container_memory::Call<*mut T, *mut T>,
    FlatHashSetPolicy<*mut T>: Value,
    FunctionRef_4: function_ref::New<
            *mut HashKey<HashEqHash<*mut T>, *mut T, true, 0>,
            HashKey<HashEqHash<*mut T>, *mut T, true, 0>,
        >,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const *mut T) -> pair<*mut *mut T, bool> {
        raw_hash_set::<FlatHashSetPolicy<*mut T>>::find_or_prepare_insert::<
            *mut T,
            *mut T,
            (),
            HashEqHash<*mut T>,
            (),
            (),
            (),
        >(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsert<i32, i32, (), ()> for raw_hash_set<FlatHashSetPolicy<i32>> {
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const i32) -> pair<*mut i32, bool> {
        raw_hash_set::<FlatHashSetPolicy<i32>>::find_or_prepare_insert::<
            i32,
            i32,
            i32,
            Hash<i32>,
            (),
            FlatHashSetPolicy<i32>,
            (),
        >(this, key)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> FindOrPrepareInsert<T, u8, (), ()> for raw_hash_set<FlatHashSetPolicy<u8>>
where
    Self: FindOrPrepareInsertSoo<T, u8, (), ()> + EqualTo<T, u8, T, (), ()>,
    HashElementU8Hash: container_memory::Call<T, T>,
    FunctionRef_4: function_ref::New<*mut HashKey<Hash<u8>, T, true, 0>, HashKey<Hash<u8>, T, true, 0>>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const T) -> pair<*mut u8, bool> {
        raw_hash_set::<FlatHashSetPolicy<u8>>::find_or_prepare_insert::<T, u8, (), Hash<u8>, (), (), ()>(this, key)
    }
}

#[cfg(feature = "unittests")]
impl FindOrPrepareInsert<u32, u32, (), ()> for raw_hash_set<FlatHashSetPolicy<u32>> {
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const u32) -> pair<*mut u32, bool> {
        raw_hash_set::<FlatHashSetPolicy<u32>>::find_or_prepare_insert::<
            u32,
            u32,
            (),
            Hash<u32>,
            u32,
            (),
            FlatHashSetPolicy<u32>,
        >(this, key)
    }
}

#[cfg(feature = "unittests")]
impl FindOrPrepareInsert<u16, u16, (), ()> for raw_hash_set<FlatHashSetPolicy<u16>> {
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const u16) -> pair<*mut u16, bool> {
        raw_hash_set::<FlatHashSetPolicy<u16>>::find_or_prepare_insert::<u16, u16, (), Hash<u16>, (), (), ()>(this, key)
    }
}

#[cfg(feature = "unittests")]
impl FindOrPrepareInsert<i32, map_slot_type<i32, VectorASTNodePtrAllocator>, (), ()> for RawHashSetASTNode {
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const i32) -> PairI32MapSlotTypePtr_2 {
        RawHashSetASTNode::find_or_prepare_insert_i32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsert<i32, map_slot_type<i32, *mut HeapEntry>, (), ()> for RawHashSetHeapEntryI32 {
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const i32) -> PairI32MapSlotTypePtr_3 {
        RawHashSetHeapEntryI32::find_or_prepare_insert_i32(this, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsert<i32, map_slot_type<i32, GapMoveTargets<T>>, (), ()>
    for raw_hash_set<FlatHashMapPolicy<i32, GapMoveTargets<T>>>
where
    FlatHashMapPolicy<i32, GapMoveTargets<T>>: Value,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(
        this: *mut Self,
        key: *const i32,
    ) -> pair<*mut map_slot_type<i32, GapMoveTargets<T>>, bool> {
        raw_hash_set::<FlatHashMapPolicy<i32, GapMoveTargets<T>>>::find_or_prepare_insert_i32(this, key)
    }
}

#[cfg(feature = "v8")]
impl FindOrPrepareInsert<i32, map_slot_type<i32, GapMoveTargetsRegister>, (), ()> for RawHashSetGapMoveTargets {
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const i32) -> PairI32MapSlotTypePtr_4 {
        RawHashSetGapMoveTargets::find_or_prepare_insert_i32(this, key)
    }
}

#[cfg(feature = "unittests")]
impl FindOrPrepareInsert<*mut DFAState, map_slot_type<*mut DFAState, i32>, (), ()> for RawHashSetI32DFAState {
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const *mut DFAState) -> PairDFAState {
        RawHashSetI32DFAState::find_or_prepare_insert_dfa_state(this, key)
    }
}

#[cfg(feature = "redline")]
impl FindOrPrepareInsert<*mut Scope, map_slot_type<*mut Scope, FlatHashSetStringView>, (), ()>
    for RawHashSetStringView
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const *mut Scope) -> PairScopePtrMapSlotTypePtr {
        RawHashSetStringView::find_or_prepare_insert_scope(this, key)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Policy: Copy, U: Copy, V: Copy> FindOrPrepareInsert_2<basic_string<i8>, T, U, V> for raw_hash_set<Policy>
where
    Self: EqualTo<*const basic_string<i8>, T, basic_string<i8>, (), ()>,
    Policy: Value + Element<T, U>,
    V: Apply<EqualElementStringView, *mut U, bool, EqualElementStringView, *mut U>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const basic_string<i8>) -> pair<*mut T, bool> {
        raw_hash_set::<Policy>::find_or_prepare_insert_string::<T, U, V>(this, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> FindOrPrepareInsert<basic_string_view<i8, CharTraitsI8>, map_slot_type<T, U>, (), ()>
    for raw_hash_set<FlatHashMapPolicy<T, U>>
where
    FlatHashMapPolicy<T, U>: Value,
    EqualElementStringView: DecomposePair<T, U, bool, EqualElementStringView, *mut pair<T, U>>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(
        this: *mut Self,
        key: *const basic_string_view<i8, CharTraitsI8>,
    ) -> pair<*mut map_slot_type<T, U>, bool> {
        raw_hash_set::<FlatHashMapPolicy<T, U>>::find_or_prepare_insert_string_view::<
            map_slot_type<T, U>,
            pair<T, U>,
            FlatHashMapPolicyBase,
        >(this, key)
    }
}

#[cfg(feature = "redline")]
impl FindOrPrepareInsert<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>, (), ()>
    for raw_hash_set<FlatHashSetPolicyStringView>
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(
        this: *mut Self,
        key: *const basic_string_view<i8, CharTraitsI8>,
    ) -> PairStringViewPtrBool {
        raw_hash_set::<FlatHashSetPolicyStringView>::find_or_prepare_insert_string_view::<
            basic_string_view<i8, CharTraitsI8>,
            basic_string_view<i8, CharTraitsI8>,
            FlatHashSetPolicyStringView,
        >(this, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsert<u32, map_slot_type<u32, T>, (), ()> for raw_hash_set<FlatHashMapPolicy<u32, T>>
where
    FlatHashMapPolicy<u32, T>: Value,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const u32) -> pair<*mut map_slot_type<u32, T>, bool> {
        raw_hash_set::<FlatHashMapPolicy<u32, T>>::find_or_prepare_insert_u32(this, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsert<usize, map_slot_type<usize, T>, (), ()> for raw_hash_set<FlatHashMapPolicy<usize, T>>
where
    FlatHashMapPolicy<usize, T>: Value,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const usize) -> pair<*mut map_slot_type<usize, T>, bool> {
        raw_hash_set::<FlatHashMapPolicy<usize, T>>::find_or_prepare_insert_usize(this, key)
    }
}

#[cfg(feature = "unittests")]
impl FindOrPrepareInsert<SnapshotScopeId, map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>, (), ()>
    for RawHashSetSnapshotSourceScopeData
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const SnapshotScopeId) -> PairSnapshotScopeId {
        RawHashSetSnapshotSourceScopeData::find_or_prepare_insert_snapshot_scope_id(this, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsert<*mut Isolate, map_slot_type<*mut Isolate, vector<T, allocator<T>>>, (), ()>
    for raw_hash_set<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>
where
    FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>: Value,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(
        this: *mut Self,
        key: *const *mut Isolate,
    ) -> pair<*mut map_slot_type<*mut Isolate, vector<T, allocator<T>>>, bool> {
        raw_hash_set::<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>::find_or_prepare_insert_isolate(
            this, key,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> FindOrPrepareInsert_2<DictionaryEntry<T>, DictionaryEntry<T>, (), ()>
    for raw_hash_set<FlatHashSetPolicy<DictionaryEntry<T>>>
where
    Self: FindOrPrepareInsertSmall_2<T>
        + EqualTo<*const DictionaryEntry<T>, DictionaryEntry<T>, DictionaryEntry<T>, (), ()>,
    HashElement<Hash<DictionaryEntry<T>>, true, 0>:
        container_memory::Call<*const DictionaryEntry<T>, DictionaryEntry<T>>,
    FlatHashSetPolicy<DictionaryEntry<T>>: Value,
    FunctionRef_4: function_ref::New<
            *mut HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
            HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
        >,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(
        this: *mut Self,
        key: *const DictionaryEntry<T>,
    ) -> pair<*mut DictionaryEntry<T>, bool> {
        raw_hash_set::<FlatHashSetPolicy<DictionaryEntry<T>>>::find_or_prepare_insert_dictionary_entry(this, key)
    }
}

#[cfg(feature = "unittests")]
impl FindOrPrepareInsert<i32, u32, (), ()> for raw_hash_set<FlatHashSetPolicy<u32>> {
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const i32) -> pair<*mut u32, bool> {
        raw_hash_set::<FlatHashSetPolicy<u32>>::find_or_prepare_insert_u32_flat_hash_set_policy(this, key)
    }
}

pub trait EmplaceAt<T, U, V, Args2, Args1>: Sized {
    unsafe fn emplace_at(
        this: *mut Self,
        slot: *mut map_slot_type<T, U>,
        args: *const piecewise_construct_t,
        args_3: *mut Args1,
        args_4: *mut Args2,
    );
}

#[cfg(feature = "v8")]
impl
    EmplaceAt<
        *const NodeBase,
        MaglevGraphLabellerNodeInfo,
        *const *const NodeBase,
        tuple_5,
        tuple<*const *const NodeBase>,
    > for RawHashSetNodeInfo
{
    #[inline(always)]
    unsafe fn emplace_at(
        this: *mut Self,
        slot: *mut map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>,
        args: *const piecewise_construct_t,
        args_3: *mut tuple<*const *const NodeBase>,
        args_4: *mut tuple_5,
    ) {
        RawHashSetNodeInfo::emplace_at_tuple(this, slot, args, args_3, args_4)
    }
}

#[cfg(feature = "unittests")]
impl EmplaceAt<i32, VectorASTNodePtrAllocator, *const i32, tuple_5, tuple<*const i32>> for RawHashSetASTNode {
    #[inline(always)]
    unsafe fn emplace_at(
        this: *mut Self,
        slot: *mut map_slot_type<i32, VectorASTNodePtrAllocator>,
        args: *const piecewise_construct_t,
        args_3: *mut tuple<*const i32>,
        args_4: *mut tuple_5,
    ) {
        RawHashSetASTNode::emplace_at_tuple(this, slot, args, args_3, args_4)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> EmplaceAt<*mut T, U, *const *mut T, tuple_5, tuple<*const *mut T>>
    for raw_hash_set<FlatHashMapPolicy<*mut T, U>>
where
    U: scope::New,
{
    #[inline(always)]
    unsafe fn emplace_at(
        this: *mut Self,
        slot: *mut map_slot_type<*mut T, U>,
        args: *const piecewise_construct_t,
        args_3: *mut tuple<*const *mut T>,
        args_4: *mut tuple_5,
    ) {
        raw_hash_set::<FlatHashMapPolicy<*mut T, U>>::emplace_at_tuple(this, slot, args, args_3, args_4)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> EmplaceAt<i32, GapMoveTargets<T>, *const i32, tuple_5, tuple<*const i32>>
    for raw_hash_set<FlatHashMapPolicy<i32, GapMoveTargets<T>>>
{
    #[inline(always)]
    unsafe fn emplace_at(
        this: *mut Self,
        slot: *mut map_slot_type<i32, GapMoveTargets<T>>,
        args: *const piecewise_construct_t,
        args_3: *mut tuple<*const i32>,
        args_4: *mut tuple_5,
    ) {
        raw_hash_set::<FlatHashMapPolicy<i32, GapMoveTargets<T>>>::emplace_at_2::<*const i32, tuple_5>(
            this, slot, args, args_3, args_4,
        )
    }
}

#[cfg(feature = "v8")]
impl EmplaceAt<i32, GapMoveTargetsRegister, *const i32, tuple_5, tuple<*const i32>> for RawHashSetGapMoveTargets {
    #[inline(always)]
    unsafe fn emplace_at(
        this: *mut Self,
        slot: *mut map_slot_type<i32, GapMoveTargetsRegister>,
        args: *const piecewise_construct_t,
        args_3: *mut tuple<*const i32>,
        args_4: *mut tuple_5,
    ) {
        RawHashSetGapMoveTargets::emplace_at_2::<*const i32, tuple_5>(this, slot, args, args_3, args_4)
    }
}

impl<T: Copy, U: Copy, V: Copy> EmplaceAt<basic_string<i8>, T, *mut U, V, tuple<*mut U>>
    for raw_hash_set<FlatHashMapPolicy<basic_string<i8>, T>>
where
    map_slot_policy<basic_string<i8>, T>: container_memory::Construct_2<
            allocator<pair<basic_string<i8>, T>>,
            basic_string<i8>,
            T,
            *mut U,
            V,
            tuple<*mut U>,
        >,
{
    #[inline(always)]
    unsafe fn emplace_at(
        this: *mut Self,
        slot: *mut map_slot_type<basic_string<i8>, T>,
        args: *const piecewise_construct_t,
        args_3: *mut tuple<*mut U>,
        args_4: *mut V,
    ) {
        raw_hash_set::<FlatHashMapPolicy<basic_string<i8>, T>>::emplace_at_2::<*mut U, V>(
            this, slot, args, args_3, args_4,
        )
    }
}

pub trait Control: Sized {
    unsafe fn control(this: *const Self) -> *mut ctrl_t;
}

impl<T: Copy, U: Copy, Params0: Copy> Control for raw_hash_set_3<FlatHashMapPolicy<*mut T, U>, Params0> {
    #[inline(always)]
    unsafe fn control(this: *const Self) -> *mut ctrl_t {
        raw_hash_set_3::<FlatHashMapPolicy<*mut T, U>, Params0>::control_2(this)
    }
}

#[cfg(feature = "torque_base")]
impl Control for raw_hash_set_3<NodeHashMapPolicy, HashUsizeSymbol> {
    #[inline(always)]
    unsafe fn control(this: *const Self) -> *mut ctrl_t {
        raw_hash_set_3::<NodeHashMapPolicy, HashUsizeSymbol>::control(this)
    }
}

#[cfg(feature = "torque_base")]
impl Control for RawHashSetItem {
    #[inline(always)]
    unsafe fn control(this: *const Self) -> *mut ctrl_t { RawHashSetItem::control(this) }
}

pub trait GetDestroySlotFn_3: Sized {
    unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)>;
}

pub trait GetDestroySlotFn: Sized {
    unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)>;
}

pub trait GetDestroySlotFn_4: Sized {
    unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)>;
}

pub trait GetDestroySlotFn_2: Sized {
    unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)>;
}

#[cfg(feature = "v8")]
impl GetDestroySlotFn_3 for RawHashSetBasePage {
    #[inline(always)]
    unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        RawHashSetBasePage::get_destroy_slot_fn()
    }
}

#[cfg(feature = "unittests")]
impl GetDestroySlotFn for RawHashSetI32DFAState {
    #[inline(always)]
    unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        RawHashSetI32DFAState::get_destroy_slot_fn()
    }
}

#[cfg(feature = "unittests")]
impl GetDestroySlotFn for RawHashSetI32Usize {
    #[inline(always)]
    unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        RawHashSetI32Usize::get_destroy_slot_fn()
    }
}

#[cfg(feature = "v8")]
impl GetDestroySlotFn for RawHashSetPooledVirtualMemory {
    #[inline(always)]
    unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        RawHashSetPooledVirtualMemory::get_destroy_slot_fn()
    }
}

#[cfg(feature = "v8")]
impl GetDestroySlotFn for RawHashSetPooledPage {
    #[inline(always)]
    unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        RawHashSetPooledPage::get_destroy_slot_fn()
    }
}

#[cfg(feature = "v8")]
impl GetDestroySlotFn_3 for RawHashSetMutablePage {
    #[inline(always)]
    unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        RawHashSetMutablePage::get_destroy_slot_fn()
    }
}

#[cfg(feature = "v8")]
impl GetDestroySlotFn_4 for RawHashSetHeapObject {
    #[inline(always)]
    unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        RawHashSetHeapObject::get_destroy_slot_fn()
    }
}

#[cfg(feature = "v8")]
impl GetDestroySlotFn_2 for RawHashSetDeoptFramePtrPairZoneAllocator {
    #[inline(always)]
    unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        RawHashSetDeoptFramePtrPairZoneAllocator::get_destroy_slot_fn()
    }
}

#[cfg(feature = "v8")]
impl GetDestroySlotFn for raw_hash_set<FlatHashSetPolicy<*mut HeapObjectHeader>> {
    #[inline(always)]
    unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::get_destroy_slot_fn()
    }
}

#[cfg(feature = "unittests")]
impl GetDestroySlotFn_4 for RawHashSetDFAState {
    #[inline(always)]
    unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        RawHashSetDFAState::get_destroy_slot_fn()
    }
}

#[cfg(feature = "v8")]
impl GetDestroySlotFn_2 for RawHashSetU32ZoneAllocator {
    #[inline(always)]
    unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        RawHashSetU32ZoneAllocator::get_destroy_slot_fn()
    }
}

#[cfg(feature = "v8")]
impl GetDestroySlotFn for raw_hash_set<FlatHashSetPolicy<*mut NormalPage>> {
    #[inline(always)]
    unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        raw_hash_set::<FlatHashSetPolicy<*mut NormalPage>>::get_destroy_slot_fn()
    }
}

#[cfg(feature = "v8")]
impl GetDestroySlotFn_2 for RawHashSetDeoptFramePtrZoneAllocator {
    #[inline(always)]
    unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        RawHashSetDeoptFramePtrZoneAllocator::get_destroy_slot_fn()
    }
}

#[cfg(feature = "v8")]
impl GetDestroySlotFn_2 for RawHashSetValueNodePtrZoneAllocator {
    #[inline(always)]
    unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        RawHashSetValueNodePtrZoneAllocator::get_destroy_slot_fn()
    }
}

pub trait GetDeallocBackingArrayFn: Sized {
    unsafe fn get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>;
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> GetDeallocBackingArrayFn for raw_hash_set<FlatHashMapPolicy<T, U>> {
    #[inline(always)]
    unsafe fn get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        raw_hash_set::<FlatHashMapPolicy<T, U>>::get_dealloc_backing_array_fn()
    }
}

#[cfg(feature = "v8")]
impl GetDeallocBackingArrayFn for raw_hash_set<FlatHashSetPolicy<i32>> {
    #[inline(always)]
    unsafe fn get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        raw_hash_set::<FlatHashSetPolicy<i32>>::get_dealloc_backing_array_fn()
    }
}

#[cfg(feature = "unittests")]
impl GetDeallocBackingArrayFn for raw_hash_set<FlatHashSetPolicy<u32>> {
    #[inline(always)]
    unsafe fn get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        raw_hash_set::<FlatHashSetPolicy<u32>>::get_dealloc_backing_array_fn()
    }
}

#[cfg(feature = "unittests")]
impl GetDeallocBackingArrayFn for raw_hash_set<FlatHashSetPolicy<u8>> {
    #[inline(always)]
    unsafe fn get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        raw_hash_set::<FlatHashSetPolicy<u8>>::get_dealloc_backing_array_fn_u8()
    }
}

#[cfg(feature = "unittests")]
impl GetDeallocBackingArrayFn for raw_hash_set<FlatHashSetPolicy<u16>> {
    #[inline(always)]
    unsafe fn get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        raw_hash_set::<FlatHashSetPolicy<u16>>::get_dealloc_backing_array_fn_u16()
    }
}

pub trait GetDtorPolicy: Sized {
    unsafe fn get_dtor_policy() -> *const DtorPolicy;
}

#[cfg(feature = "v8")]
impl GetDtorPolicy for RawHashSetBasePage {
    #[inline(always)]
    unsafe fn get_dtor_policy() -> *const DtorPolicy { RawHashSetBasePage::get_dtor_policy_base_page() }
}

#[cfg(feature = "v8")]
impl GetDtorPolicy for RawHashSetMutablePage {
    #[inline(always)]
    unsafe fn get_dtor_policy() -> *const DtorPolicy { RawHashSetMutablePage::get_dtor_policy() }
}

#[cfg(feature = "torque_base")]
impl GetDtorPolicy for raw_hash_set_3<NodeHashMapPolicy, HashUsizeSymbol> {
    #[inline(always)]
    unsafe fn get_dtor_policy() -> *const DtorPolicy {
        raw_hash_set_3::<NodeHashMapPolicy, HashUsizeSymbol>::get_dtor_policy()
    }
}

#[cfg(feature = "torque_base")]
impl GetDtorPolicy for RawHashSetItem {
    #[inline(always)]
    unsafe fn get_dtor_policy() -> *const DtorPolicy { RawHashSetItem::get_dtor_policy() }
}

pub trait Value: Sized {
    unsafe fn value() -> &'static rt::Const<PolicyFunctions>;
}

pub trait Value_2<Params0, Params1, Params2>: Sized {
    unsafe fn value() -> &'static rt::Const<PolicyFunctions>;
}

pub trait Value_4<Params0>: Sized {
    unsafe fn value() -> &'static rt::Const<PolicyFunctions>;
}

pub trait Value_3<Params0, Params1>: Sized {
    unsafe fn value() -> &'static rt::Const<PolicyFunctions>;
}

#[cfg(feature = "v8")]
impl Value for FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_PTR_FLAT_HASH_MAP_POLICY
    }
}

#[cfg(feature = "v8")]
impl Value_2<Hash<V<None_>>, equal_to<V<None_>>, ZoneAllocator<V<None_>>> for FlatHashSetPolicy<V<None_>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_NONE }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*mut Phi>, HashEqEq<*mut Phi>, ZoneAllocator<PairPhiPtr>> for FlatHashMapPolicyValueNode {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_PHI_PTR_FLAT_HASH_MAP_POLICY_2
    }
}

#[cfg(feature = "redline")]
impl Value for FlatHashMapPolicy<*mut Scope, FlatHashSetStringView> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_SCOPE }
}

#[cfg(feature = "v8")]
impl Value_4<HashMutablePage> for FlatHashMapPolicy<*mut MutablePage, UniquePtrTypedSlots> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_MUTABLE_PAGE }
}

#[cfg(feature = "unittests")]
impl Value for FlatHashMapPolicy<*mut DFAState, i32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_DFA_STATE_PTR_FLAT_HASH_MAP_POLICY
    }
}

#[cfg(feature = "v8")]
impl Value for FlatHashMapPolicy<*const NodeBase, MaglevGraphLabellerNodeInfo> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_NODE_BASE }
}

#[cfg(feature = "v8")]
impl Value for FlatHashMapPolicy<WasmCodePointer, u32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_WASM_CODE_POINTER }
}

#[cfg(feature = "redline")]
impl Value for FlatHashSetPolicyStringView {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_STRING_VIEW_FLAT_HASH_SET_POLICY
    }
}

#[cfg(feature = "v8")]
impl Value for FlatHashMapPolicyHeapEntry {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_STRING }
}

#[cfg(feature = "v8")]
impl Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocatorOpIndexPairBlockIndex>
    for FlatHashMapPolicy<OpIndex, BlockIndex>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_2
    }
}

#[cfg(feature = "unittests")]
impl Value for FlatHashMapPolicy<usize, i32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_USIZE }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*mut ValueNode>, HashEqEq<*mut ValueNode>, ZoneAllocatorValueNodePtrPairValueNode>
    for FlatHashMapPolicy<*mut ValueNode, *mut ValueNode>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY_2
    }
}

#[cfg(feature = "v8")]
impl Value_3<ObjectHasher, KeyEqualSafe> for FlatHashMapPolicyHeapObject {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT }
}

#[cfg(feature = "v8")]
impl Value for FlatHashMapPolicy<*const HeapObjectHeader, WrapperInfo> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_PTR_FLAT_HASH_MAP_POLICY_3
    }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*mut BasicBlock>, HashEqEq<*mut BasicBlock>, ZoneAllocatorBasicBlockPhi>
    for FlatHashMapPolicy<*mut BasicBlock, *mut ZoneVectorPhi>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_4
    }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*mut NodeBase>, HashEqEq<*mut NodeBase>, ZoneAllocator<PairNodeBasePtr>>
    for FlatHashMapPolicySnapshotTableSnapshotNodeBase
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_NODE_BASE_HASH_EQ_HASH }
}

#[cfg(feature = "v8")]
impl Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<PairOpIndexConstBool>> for FlatHashMapPolicyBool {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_4
    }
}

#[cfg(feature = "v8")]
impl Value_3<ObjectHasher, KeyEqualSafe> for FlatHashSetPolicy<TaggedUnion<UnionCppHeapExternalObject>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_JS_OBJECT }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*const BasicBlock>, HashEqEq<*const BasicBlock>, ZoneAllocatorBasicBlockBasicBlock>
    for FlatHashMapPolicy<*const BasicBlock, *const BasicBlock>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_2
    }
}

#[cfg(feature = "v8")]
impl Value for FlatHashMapPolicy<*mut Isolate, VectorPooledPage> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_ISOLATE_PTR_FLAT_HASH_MAP_POLICY
    }
}

#[cfg(feature = "v8")]
impl Value for FlatHashMapPolicyGapMoveTargets_2 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_4 }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*mut DeoptFrame>, HashEqEq<*mut DeoptFrame>, ZoneAllocator<PairDeoptFramePtr>>
    for FlatHashMapPolicyRegister
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_DEOPT_FRAME_PTR_FLAT_HASH_MAP_POLICY
    }
}

#[cfg(feature = "v8")]
impl Value_2<Hash<MemoryAddress>, equal_to<MemoryAddress>, ZoneAllocatorMemoryAddress>
    for FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_MEMORY_ADDRESS }
}

#[cfg(feature = "v8")]
impl
    Value_2<
        HashEqHash<*mut InlinedAllocation>,
        HashEqEq<*mut InlinedAllocation>,
        ZoneAllocatorInlinedAllocationPtrPairCandidateStatus,
    > for FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_INLINED_ALLOCATION_2 }
}

#[cfg(feature = "v8")]
impl Value_4<hash<*mut BasePage>> for FlatHashMapPolicy<*mut BasePage, isize> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_BASE_PAGE }
}

#[cfg(feature = "v8")]
impl Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<PairOpIndexConstOpIndex>>
    for FlatHashMapPolicyOpIndexZoneVector
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_3
    }
}

#[cfg(feature = "v8")]
impl Value_2<Hash<V<String>>, equal_to<V<String>>, ZoneAllocator<PairStringVConst>>
    for FlatHashMapPolicyElidedStringPart
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_STRING_V_FLAT_HASH_MAP_POLICY
    }
}

#[cfg(feature = "v8")]
impl Value for FlatHashMapPolicy<i32, *mut HeapEntry> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY }
}

#[cfg(feature = "v8")]
impl Value for FlatHashMapPolicyHeapNumber {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::GET_POLICY_FUNCTIONS_VALUE_USIZE
    }
}

#[cfg(feature = "unittests")]
impl Value for FlatHashMapPolicy<i32, i32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY
    }
}

#[cfg(feature = "v8")]
impl Value for FlatHashMapPolicy<*mut Isolate, VectorPooledVirtualMemory> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_ISOLATE_PTR_FLAT_HASH_MAP_POLICY_2
    }
}

#[cfg(feature = "v8")]
impl Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocatorOpIndexPairStringEscapeAnalysisReducerDeduplicator>
    for FlatHashMapPolicy<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_7
    }
}

#[cfg(feature = "v8")]
impl Value_2<Hash<i32>, equal_to<i32>, ZoneAllocator<PairI32ConstOpIndex>>
    for FlatHashMapPolicyOpIndexSnapshotTableKeyDoublyThreadedList
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_I32
    }
}

#[cfg(feature = "redline")]
impl Value for FlatHashMapPolicy<*const Node, *mut Node> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY
    }
}

#[cfg(feature = "unittests")]
impl Value for FlatHashSetPolicy<DictionaryEntry<VectorWasmType>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_U8_VECTOR_DICTIONARY_ENTRY_FLAT_HASH_SET_POLICY
    }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*const AllocateOp>, HashEqEq<*const AllocateOp>, ZoneAllocatorAllocateOpU32>
    for FlatHashMapPolicy<*const AllocateOp, u32>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_ALLOCATE_OP }
}

#[cfg(feature = "unittests")]
impl Value for FlatHashMapPolicy<i32, VectorASTNodePtrAllocator> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_2 }
}

#[cfg(feature = "v8")]
impl Value for FlatHashMapPolicySnapshotTableSnapshotU32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY_3 }
}

#[cfg(feature = "v8")]
impl Value_2<HashOpIndex, EqualToOpIndex, ZoneAllocator<PairOpIndexPairConst>> for FlatHashMapPolicyStoreObservability {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_PAIR_FLAT_HASH_MAP_POLICY
    }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*const Instruction>, HashEqEq<*const Instruction>, ZoneAllocatorInstruction>
    for FlatHashMapPolicy<*const Instruction, SourcePosition>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_INSTRUCTION }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*mut ValueNode>, HashEqEq<*mut ValueNode>, ZoneAllocatorValueNodePtrPairIsize>
    for FlatHashMapPolicy<*mut ValueNode, isize>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY
    }
}

#[cfg(feature = "v8")]
impl Value for FlatHashMapPolicy<i32, GapMoveTargetsRegister> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_3 }
}

#[cfg(feature = "v8")]
impl Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocatorOpIndexPairBaseData>
    for FlatHashMapPolicy<OpIndex, BaseData>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY
    }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*const AstRawString>, HashEqEq<*const AstRawString>, ZoneAllocatorAstRawStringPtrPairI32>
    for FlatHashMapPolicy<*const AstRawString, i32>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_AST_RAW_STRING_PTR_FLAT_HASH_MAP_POLICY
    }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*mut ValueNode>, HashEqEq<*mut ValueNode>, ZoneAllocatorValueNodePtrPairBasicBlock>
    for FlatHashMapPolicy<*mut ValueNode, *mut BasicBlock>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY_3
    }
}

#[cfg(feature = "unittests")]
impl Value for FlatHashMapPolicy<*mut Regexp, i32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_REGEXP }
}

#[cfg(feature = "v8")]
impl Value_2<Hash<u32>, equal_to<u32>, ZoneAllocatorU32PairU32> for FlatHashMapPolicy<u32, u32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY_U32
    }
}

#[cfg(feature = "v8")]
impl Value for FlatHashMapPolicy<u32, RegallocLoopInfo> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY_2 }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*mut BasicBlock>, HashEqEq<*mut BasicBlock>, ZoneAllocatorBasicBlockBasicBlock_2>
    for FlatHashMapPolicy<*mut BasicBlock, *mut BasicBlock>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY
    }
}

#[cfg(feature = "unittests")]
impl Value for FlatHashSetPolicy<DictionaryEntry<VectorI32Allocator>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_I32_VECTOR_DICTIONARY_ENTRY_FLAT_HASH_SET_POLICY
    }
}

#[cfg(feature = "unittests")]
impl Value for FlatHashSetPolicy<basic_string<i8>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_SET_POLICY }
}

#[cfg(feature = "v8")]
impl
    Value_2<
        HashEqHash<*mut InlinedAllocation>,
        HashEqEq<*mut InlinedAllocation>,
        ZoneAllocatorInlinedAllocationPtrPairBasicBlock,
    > for FlatHashMapPolicy<*mut InlinedAllocation, *mut BasicBlock>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_INLINED_ALLOCATION }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*mut BasicBlock>, HashEqEq<*mut BasicBlock>, ZoneAllocator<PairBasicBlockPtr>>
    for FlatHashMapPolicyMaybeSnapshot
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_PTR_FLAT_HASH_MAP_POLICY_3
    }
}

#[cfg(feature = "v8")]
impl Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<PairOpIndexConstMapMaskAndOr>>
    for FlatHashMapPolicyMapMaskAndOr
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_5
    }
}

#[cfg(feature = "v8")]
impl Value for FlatHashMapPolicyGapMoveTargets {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_2
    }
}

#[cfg(feature = "unittests")]
impl Value for FlatHashMapPolicyFnPair {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_MAP_POLICY }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*mut Block>, HashEqEq<*mut Block>, ZoneAllocatorBlockPtrPairBlockPhis>
    for FlatHashMapPolicy<*mut Block, BlockPhis>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_BLOCK }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*const AllocateOp>, HashEqEq<*const AllocateOp>, ZoneAllocatorAllocateOpAllocateOp>
    for FlatHashMapPolicy<*const AllocateOp, *const AllocateOp>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_ALLOCATE_OP_2 }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*mut Phi>, HashEqEq<*mut Phi>, ZoneAllocatorPhi> for FlatHashMapPolicy<*mut Phi, *mut Phi> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_PHI_PTR_FLAT_HASH_MAP_POLICY
    }
}

#[cfg(feature = "v8")]
impl Value_2<Hash<ObjectField>, equal_to<ObjectField>, ZoneAllocatorObjectField>
    for FlatHashMapPolicy<ObjectField, SnapshotTableKeyObjectField>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_OBJECT_FIELD }
}

#[cfg(feature = "unittests")]
impl Value for FlatHashMapPolicy<SnapshotScopeId, *mut SnapshotSourceScopeData> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_SNAPSHOT_SCOPE_ID }
}

#[cfg(feature = "unittests")]
impl Value for FlatHashSetPolicy<DictionaryEntry<VectorU16Allocator>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_U16_VECTOR_DICTIONARY_ENTRY_FLAT_HASH_SET_POLICY
    }
}

#[cfg(feature = "unittests")]
impl Value for FlatHashSetPolicyString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_STRING_DICTIONARY_ENTRY_FLAT_HASH_SET_POLICY
    }
}

#[cfg(feature = "v8")]
impl Value_2<Hash<BlockIndex>, equal_to<BlockIndex>, ZoneAllocator<PairBlockIndex>> for FlatHashMapPolicyVariable {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_BLOCK_INDEX }
}

#[cfg(feature = "v8")]
impl Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<PairOpIndexConstValueType>>
    for FlatHashMapPolicyValueType
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_6
    }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*mut LoadTaggedField>, HashEqEq<*mut LoadTaggedField>, ZoneAllocatorLoadTaggedField>
    for FlatHashMapPolicy<*mut LoadTaggedField, *mut ValueNode>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_LOAD_TAGGED_FIELD }
}

#[cfg(feature = "unittests")]
impl Value for FlatHashMapPolicyMoveOnlyAny {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_MAP_POLICY_2
    }
}

#[cfg(feature = "v8")]
impl Value_3<ObjectHasher, KeyEqualSafe> for FlatHashSetPolicy<Tagged<String>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_STRING_TAGGED_FLAT_HASH_SET_POLICY
    }
}

#[cfg(feature = "redline")]
impl Value for FlatHashMapPolicyBinding {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_STRING_VIEW_FLAT_HASH_MAP_POLICY
    }
}

#[cfg(feature = "unittests")]
impl Value for FlatHashMapPolicyFn {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_FAST_TYPE_ID_TYPE }
}

#[cfg(feature = "v8")]
impl Value for FlatHashMapPolicy<u32, *mut HeapEntry> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY }
}

#[cfg(feature = "v8")]
impl Value for FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_PTR_FLAT_HASH_MAP_POLICY_2
    }
}

#[cfg(feature = "redline")]
impl Value for FlatHashSetPolicy<*const Binding> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_BINDING_2 }
}

#[cfg(feature = "v8")]
impl Value for FlatHashSetPolicy<*const PackNode> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_PACK_NODE }
}

#[cfg(feature = "v8")]
impl Value for FlatHashSetPolicy<*const AstRawString> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_AST_RAW_STRING_PTR_FLAT_HASH_SET_POLICY
    }
}

#[cfg(feature = "redline")]
impl Value for FlatHashSetPolicy<*const Node> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_NODE_PTR_FLAT_HASH_SET_POLICY
    }
}

#[cfg(feature = "v8")]
impl Value for FlatHashSetPolicy<*const HeapObjectHeader> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_PTR_FLAT_HASH_SET_POLICY_2
    }
}

#[cfg(feature = "redline")]
impl Value for FlatHashSetPolicy<*mut Binding> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_BINDING }
}

#[cfg(feature = "torque_base")]
impl Value_4<HashUsizeSymbol> for NodeHashMapPolicy {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::GET_POLICY_FUNCTIONS_VALUE_USIZE
    }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*mut Phi>, HashEqEq<*mut Phi>, ZoneAllocator<*mut Phi>> for FlatHashSetPolicy<*mut Phi> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_PHI_PTR_FLAT_HASH_SET_POLICY
    }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*mut BasicBlock>, HashEqEq<*mut BasicBlock>, ZoneAllocator<*mut BasicBlock>>
    for FlatHashSetPolicy<*mut BasicBlock>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_PTR_FLAT_HASH_SET_POLICY
    }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*mut ValueNode>, HashEqEq<*mut ValueNode>, ZoneAllocator<*mut ValueNode>>
    for FlatHashSetPolicy<*mut ValueNode>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_PTR_FLAT_HASH_SET_POLICY
    }
}

#[cfg(feature = "v8")]
impl Value for FlatHashSetPolicy<*mut Isolate> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_ISOLATE_PTR_FLAT_HASH_SET_POLICY
    }
}

#[cfg(feature = "unittests")]
impl Value_3<PrefilterHash, PrefilterEqual> for FlatHashSetPolicy<*mut Prefilter> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_PREFILTER }
}

#[cfg(feature = "v8")]
impl Value for FlatHashSetPolicy<*mut NormalPage> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_NORMAL_PAGE }
}

#[cfg(feature = "v8")]
impl Value_2<HashEqHash<*mut DeoptFrame>, HashEqEq<*mut DeoptFrame>, ZoneAllocator<*mut DeoptFrame>>
    for FlatHashSetPolicy<*mut DeoptFrame>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_DEOPT_FRAME_PTR_FLAT_HASH_SET_POLICY
    }
}

#[cfg(feature = "torque_base")]
impl Value_4<hash<Item>> for NodeHashSetPolicy {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_ITEM }
}

#[cfg(feature = "v8")]
impl Value for FlatHashSetPolicy<*mut VirtualObject> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_VIRTUAL_OBJECT }
}

#[cfg(feature = "unittests")]
impl Value_3<StateHash, StateEqual> for FlatHashSetPolicy<*mut DFAState> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_DFA_STATE_PTR_FLAT_HASH_SET_POLICY
    }
}

#[cfg(feature = "v8")]
impl Value for FlatHashSetPolicy<*mut HeapObjectHeader> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> {
        &GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_PTR_FLAT_HASH_SET_POLICY
    }
}

#[cfg(feature = "v8")]
impl Value for FlatHashSetPolicy<i32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_SET_POLICY }
}

#[cfg(feature = "unittests")]
impl Value for FlatHashSetPolicy<u16> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_U16_FLAT_HASH_SET_POLICY }
}

#[cfg(feature = "unittests")]
impl Value for FlatHashSetPolicy<u32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_U32 }
}

#[cfg(feature = "v8")]
impl Value_2<Hash<u32>, equal_to<u32>, ZoneAllocator<u32>> for FlatHashSetPolicy<u32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_SET_POLICY }
}

#[cfg(feature = "unittests")]
impl Value for FlatHashSetPolicy<u8> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<PolicyFunctions> { &GET_POLICY_FUNCTIONS_VALUE_U8_FLAT_HASH_SET_POLICY }
}

/// Friend access for free functions in raw_hash_set.h.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashtableFreeFunctionsAccess {
    pub _empty: u8,
}

#[cfg(feature = "v8")]
impl scope::Call<*const ctrl_t, *mut rt::c_void> for HashtableFreeFunctionsAccessEraseIfClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, ctrl: *const ctrl_t, slot_void: *mut rt::c_void) {
        HashtableFreeFunctionsAccessEraseIfClosure::call(this, ctrl, slot_void)
    }
}

pub static DEFAULT_ITER_SLOT: rt::Global<i8> = rt::Global::zeroed();

/// We need one full byte followed by a sentinel byte for iterator::operator++.
pub static SOO_CONTROL: rt::Const<[ctrl_t; 2]> = rt::Const::new([0, ctrl_t_::SENTINEL]);

/// We need one full byte followed by a sentinel byte for iterator::operator++.
pub static INSERT_ITERATOR_CONTROL: rt::Const<[ctrl_t; 2]> = rt::Const::new([0, ctrl_t_::SENTINEL]);

/// Returns "random" seed.
#[inline]
pub unsafe fn random_seed() -> usize {
    let increment: usize = 0xad53;
    *RANDOM_SEED_COUNTER.p() = (*RANDOM_SEED_COUNTER.p()).wrapping_add(increment);
    let value = *RANDOM_SEED_COUNTER.p();
    value ^ RANDOM_SEED_COUNTER.p() as usize
}

rt::thread_local! { pub static RANDOM_SEED_COUNTER: usize; }

pub unsafe fn should_rehash_for_bug_detection(capacity: usize) -> bool {
    // Note: we can't use the abseil-random library because abseil-random
    // depends on swisstable. We want to return true with probability
    // `min(1, rehash_probability_constant() / capacity())`. In order to do this,
    // we probe based on a random hash and see if the offset is less than
    // rehash_probability_constant().
    probe_seq::offset(&probe(ProbeCapacity { capacity }, hash_of(&random_seed()))) < rehash_probability_constant()
}

/// Returns the offset of the new element after resize from capacity 1 to 3.
pub unsafe fn resize1_to3_new_offset(hash: usize) -> usize {
    // After resize from capacity 1 to 3, we always have exactly the slot with
    // index 1 occupied, so we need to insert either at index 0 or index 2.
    hash & 2
}

/// Returns the address of the ith slot in slots where each slot occupies
/// slot_size.
#[inline]
pub unsafe fn slot_address(slot_array: *mut rt::c_void, slot: usize, slot_size: usize) -> *mut rt::c_void {
    (slot_array as *mut i8).add(slot.wrapping_mul(slot_size)) as *mut rt::c_void
}

/// Returns the address of the slot `i` iterations after `slot` assuming each
/// slot has the specified size.
#[inline]
pub unsafe fn next_slot(slot: *mut rt::c_void, slot_size: usize, i: usize) -> *mut rt::c_void {
    (slot as usize).wrapping_add(slot_size.wrapping_mul(i)) as *mut rt::c_void
}

/// Returns the address of the slot just before `slot` assuming each slot has the
/// specified size.
#[inline]
pub unsafe fn prev_slot(slot: *mut rt::c_void, slot_size: usize) -> *mut rt::c_void {
    (slot as usize).wrapping_sub(slot_size) as *mut rt::c_void
}

/// Returns next per-table seed.
/// Must be defined out-of-line to avoid MSVC error C2482 on some platforms,
/// which is caused by non-constexpr initialization.
pub unsafe fn next_hash_table_seed() -> u8 { random_seed() as u8 }

/// Returns a pointer to a generation to use for an empty hashtable.
pub unsafe fn empty_generation() -> *mut u8 {
    if swisstable_generations_enabled() {
        let num_empty_generations: usize = 1024;
        return (EMPTY_GENERATIONS.p() as *const u8).add(random_seed() % num_empty_generations) as *mut u8;
    }
    std::ptr::null_mut::<u8>()
}

pub static EMPTY_GENERATIONS: rt::Const<[u8; 1024]> = rt::Const::new(rt::zeroed());

impl CommonFieldsGenerationInfoEnabled {
    /// Whether we should rehash on insert in order to detect bugs of using invalid
    /// references. We rehash on the first insertion after reserved_growth reaches
    /// 0 after a call to reserve. We also do a rehash with low probability
    /// whenever reserved_growth is zero.
    pub unsafe fn should_rehash_for_bug_detection_on_insert(this: *const Self, capacity: usize) -> bool {
        if (*this).reserved_growth == Self::RESERVED_GROWTH_JUST_RAN_OUT {
            return true;
        }
        if (*this).reserved_growth > 0 {
            return false;
        }
        should_rehash_for_bug_detection(capacity)
    }

    /// Similar to above, except that we don't depend on reserved_growth.
    pub unsafe fn should_rehash_for_bug_detection_on_move(this: *const Self, capacity: usize) -> bool {
        should_rehash_for_bug_detection(capacity)
    }
}

/// Probes an array of control bits using a probe sequence,
/// and returns the mask corresponding to the first group with a deleted or empty
/// slot.
#[inline]
pub unsafe fn probe_till_first_non_full_group(
    ctrl: *const ctrl_t,
    seq: *mut probe_seq,
    capacity: usize,
) -> NonIterableBitMask<u32, 16> {
    loop {
        let g = GroupSse2Impl::new(ctrl.add(probe_seq::offset(seq)));
        let mask = g.mask_empty_or_deleted();
        if mask.to_bool() {
            return mask;
        }
        probe_seq::next(seq);
    }
}

pub unsafe fn find_first_non_full_from_h1(cap: usize, ctrl: *const ctrl_t, h1: usize) -> FindInfo {
    let mut seq = probe_h1(ProbeCapacity { capacity: cap }, h1);
    if is_empty_or_deleted(*ctrl.add(probe_seq::offset(&raw const seq))) {
        // probe_length=
        return FindInfo { offset: probe_seq::offset(&raw const seq), probe_length: 0 };
    }
    let mask = probe_till_first_non_full_group(ctrl, &raw mut seq, cap);
    FindInfo {
        offset: probe_seq::offset_with_i(&raw const seq, mask.lowest_bit_set() as usize),
        probe_length: probe_seq::index(&raw const seq),
    }
}

/// Probes an array of control bits using a probe sequence derived from `hash`,
/// and returns the offset corresponding to the first deleted or empty slot.
///
/// Behavior when the entire table is full is undefined.
///
/// NOTE: this function must work with tables having both empty and deleted
/// slots in the same group. Such tables appear during `erase()`.
pub unsafe fn find_first_non_full(cap: usize, ctrl: *const ctrl_t, hash: usize) -> FindInfo {
    find_first_non_full_from_h1(cap, ctrl, hash)
}

/// Same as `find_first_non_full`, but returns the mask corresponding to the
/// first group with a deleted or empty slot.
pub unsafe fn find_first_non_full_group(common: CommonFields, hash: usize) -> PairFindInfo {
    let mut seq = probe_common_fields(common, hash);
    let mask = probe_till_first_non_full_group(common.control(), &raw mut seq, common.capacity());
    PairFindInfo::with_t1(
        FindInfo { offset: probe_seq::offset(&raw const seq), probe_length: probe_seq::index(&raw const seq) },
        mask,
    )
}

/// Whether a table fits in half a group. A half-group table fits entirely into a
/// probing group, i.e., has a capacity < `Group::WIDTH`.
///
/// In half-group mode we are able to use the whole capacity. The extra control
/// bytes give us at least one "empty" control byte to stop the iteration.
/// This is important to make 1 a valid capacity.
///
/// In half-group mode only the first `capacity` control bytes after the sentinel
/// are valid. The rest contain dummy ctrl_t::kEmpty values that do not
/// represent a real slot.
#[inline]
pub unsafe fn is_half_group(capacity: usize) -> bool { capacity < GroupSse2Impl::WIDTH - 1 }

pub unsafe fn iterate_over_full_slots_impl<Fn_: Copy>(c: CommonFields, slot_size: usize, cb: Fn_)
where
    Fn_: Call_3,
{
    let cap = c.capacity();
    let mut ctrl = c.control() as *const ctrl_t;
    let mut slot = c.slot_array(cap);
    if is_half_group(cap) {
        // Mirrored/cloned control bytes in half-group table are also located in the
        // first group (starting from position 0). We are taking group from position
        // `capacity` in order to avoid duplicates.

        // Half-group tables capacity fits into portable group, where
        // GroupPortableImpl::mask_full is more efficient for the
        // capacity <= GroupPortableImpl::WIDTH.
        // Group starts from kSentinel slot, so indices in the mask will
        // be increased by 1.
        let mask = GroupPortableImpl::new(ctrl.add(cap)).mask_full();
        ctrl = ctrl.sub(1);
        slot = prev_slot(slot, slot_size);
        let mut begin = mask.begin();
        let end = mask.end();
        while ne_usize(begin, end) {
            let i = begin.deref();
            <Fn_ as Call_3>::call(&raw const cb, ctrl.offset(i as isize), slot_address(slot, i as usize, slot_size));
            BitMaskUsize::inc(&raw mut begin);
        }
        return;
    }
    let mut remaining = c.size();
    while remaining != 0 {
        let range = GroupSse2Impl::new(ctrl).mask_full();
        let mut begin = range.begin();
        let end = range.end();
        while ne_u32(begin, end) {
            let i = begin.deref();
            <Fn_ as Call_3>::call(&raw const cb, ctrl.offset(i as isize), slot_address(slot, i as usize, slot_size));
            remaining = remaining.wrapping_sub(1);
            <BitMask<u32, 16>>::inc(&raw mut begin);
        }
        ctrl = ctrl.add(GroupSse2Impl::WIDTH);
        slot = next_slot(slot, slot_size, GroupSse2Impl::WIDTH);
    }
    // NOTE: erasure of the current element is allowed in callback for
    // absl::erase_if specialization. So we use `>=`.
}

pub unsafe fn iterate_over_full_slots_impl_fn(c: CommonFields, slot_size: usize, cb: FunctionRef_14) {
    let cap = c.capacity();
    let mut ctrl = c.control() as *const ctrl_t;
    let mut slot = c.slot_array(cap);
    if is_half_group(cap) {
        // Mirrored/cloned control bytes in half-group table are also located in the
        // first group (starting from position 0). We are taking group from position
        // `capacity` in order to avoid duplicates.

        // Half-group tables capacity fits into portable group, where
        // GroupPortableImpl::mask_full is more efficient for the
        // capacity <= GroupPortableImpl::WIDTH.
        // Group starts from kSentinel slot, so indices in the mask will
        // be increased by 1.
        let mask = GroupPortableImpl::new(ctrl.add(cap)).mask_full();
        ctrl = ctrl.sub(1);
        slot = prev_slot(slot, slot_size);
        let mut begin = mask.begin();
        let end = mask.end();
        while ne_usize(begin, end) {
            let i = begin.deref();
            cb.call(ctrl.offset(i as isize), slot_address(slot, i as usize, slot_size));
            BitMaskUsize::inc(&raw mut begin);
        }
        return;
    }
    let mut remaining = c.size();
    while remaining != 0 {
        let range = GroupSse2Impl::new(ctrl).mask_full();
        let mut begin = range.begin();
        let end = range.end();
        while ne_u32(begin, end) {
            let i = begin.deref();
            cb.call(ctrl.offset(i as isize), slot_address(slot, i as usize, slot_size));
            remaining = remaining.wrapping_sub(1);
            <BitMask<u32, 16>>::inc(&raw mut begin);
        }
        ctrl = ctrl.add(GroupSse2Impl::WIDTH);
        slot = next_slot(slot, slot_size, GroupSse2Impl::WIDTH);
    }
    // NOTE: erasure of the current element is allowed in callback for
    // absl::erase_if specialization. So we use `>=`.
}

impl CommonFields {
    pub unsafe fn assert_in_soo_mode_impl(this: *const Self) {}

    pub unsafe fn assert_not_debug_capacity_impl(this: *const Self) {
        let cap = (*this).maybe_invalid_capacity();
        if cap.is_destroyed() {
            let absl_raw_log_internal_basename: *const i8 =
                c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.cc".as_ptr().add(53);
            raw_log(log_severity::FATAL, absl_raw_log_internal_basename, 297, c"Use of destroyed hash table.".as_ptr());
            rt::trap();
        }
        if swisstable_generations_enabled() && cap.is_moved_from() {
            if cap.is_self_moved_from() {
                // If this log triggers, then a hash table was move-assigned to itself
                // and then used again later without being reinitialized.
                let absl_raw_log_internal_basename: *const i8 =
                    c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.cc".as_ptr().add(53);
                raw_log(
                    log_severity::FATAL,
                    absl_raw_log_internal_basename,
                    303,
                    c"Use of self-move-assigned hash table.".as_ptr(),
                );
                rt::trap();
            }
            let absl_raw_log_internal_basename: *const i8 =
                c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.cc".as_ptr().add(53);
            raw_log(
                log_severity::FATAL,
                absl_raw_log_internal_basename,
                305,
                c"Use of moved-from hash table.".as_ptr(),
            );
            rt::trap();
        }
    }

    pub unsafe fn annotate_for_bug_detection_on_move_impl(
        this: *mut Self,
        that: *mut Self,
        policy: *const PolicyFunctions,
    ) {
        if !swisstable_generations_enabled() {
            return;
        }
        Self::set_capacity(
            that,
            if this == that {
                HashtableCapacity::create_self_moved_from()
            } else {
                HashtableCapacity::create_moved_from()
            },
        );
        if !(*this).maybe_invalid_capacity().is_valid()
            || (*this).capacity() == (*(*policy).alloc_policy).base.soo_capacity() as usize
        {
            return;
        }
        if !(*this).empty() && (*this).should_rehash_for_bug_detection_on_move() {
            resize_allocated_table_with_seed_change(this, policy, (*this).capacity());
        }
    }
}

/// Applies the following mapping to every byte in the control array:
///   * DELETED -> kEmpty
///   * kEmpty -> kEmpty
///   * _ -> DELETED
/// PRECONDITION:
///   IsValidCapacity(capacity)
///   ctrl[capacity] == ctrl_t::kSentinel
///   ctrl[i] != ctrl_t::kSentinel for all i < capacity
pub unsafe fn convert_deleted_to_empty_and_full_to_deleted(ctrl: *mut ctrl_t, capacity: usize) {
    let mut pos = ctrl;
    while pos < ctrl.add(capacity) {
        GroupSse2Impl::new(pos).convert_special_to_empty_and_full_to_deleted(pos);
        pos = pos.add(GroupSse2Impl::WIDTH);
    }
    // Copy the cloned ctrl bytes.
    rt::memcpy_inline(ctrl.add(capacity).add(1) as *mut rt::c_void, ctrl as *const rt::c_void, num_cloned_bytes());
    *ctrl.add(capacity) = ctrl_t_::SENTINEL;
}

/// Iterates over all full slots and calls `cb(const ctrl_t*, void*)`.
/// No insertion to the table is allowed during `cb` call.
/// Erasure is allowed only for the element passed to the callback.
/// The table must not be in SOO mode.
pub unsafe fn iterate_over_full_slots(c: *const CommonFields, slot_size: usize, cb: FunctionRef_14) {
    iterate_over_full_slots_impl_fn(*c, slot_size, cb);
}

impl CommonFields {
    /// Initializes the GrowthInfo assuming we can grow `growth_left` elements
    /// and there are no DELETED slots in the table.
    pub unsafe fn init_growth_left_no_deleted(this: *mut Self, growth_left: usize, capacity: usize) {
        if capacity <= GrowthInfoLowerBound::MAX_GROWTH_LEFT_LOWER_BOUND {
            HashtableInlineData::set_growth_info_lower_bound(
                &raw mut (*this).inline_data,
                GrowthInfoLowerBound::new(growth_left as u8),
            );
        } else {
            let lower_bound = growth_left.min(GrowthInfoLowerBound::MAX_GROWTH_LEFT_LOWER_BOUND);
            HashtableInlineData::set_growth_info_lower_bound(
                &raw mut (*this).inline_data,
                GrowthInfoLowerBound::new(lower_bound as u8),
            );
            Self::set_growth_info_overflow(this, growth_left.wrapping_sub(lower_bound));
        }
    }

    /// The number of slots we can still fill without needing to rehash.
    /// Hot code paths should try to work with get_growth_left_lower_bound() instead.
    pub unsafe fn get_growth_left_total_slow(this: *const Self, capacity: usize) -> usize {
        let mut result = (*this).inline_data.growth_info_lower_bound().get_growth_left() as usize;
        if capacity > GrowthInfoLowerBound::MAX_GROWTH_LEFT_LOWER_BOUND {
            result = result.wrapping_add((*this).get_overflow_growth_left());
        }
        result
    }

    /// Modifies the GrowthInfo to mark full element as empty.
    pub unsafe fn overwrite_full_as_empty(this: *mut Self) {
        if ((*this).inline_data.growth_info_lower_bound().get_growth_left() as usize)
            < GrowthInfoLowerBound::MAX_GROWTH_LEFT_LOWER_BOUND
        {
            HashtableInlineData::overwrite_full_as_empty_in_lower_bound(&raw mut (*this).inline_data);
        } else {
            Self::set_growth_info_overflow(this, (*this).get_overflow_growth_left().wrapping_add(1));
        }
    }

    /// Returns a GrowthInfoLowerBound object containing the information
    /// about minimum growth left.
    /// It guarantees that get_growth_left() will be > 0 if GetGrowthLeftTotal() > 0.
    /// It may optionally borrow some growth left from the full_growth_info.
    pub unsafe fn rebalance_growth_left_lower_bound(this: *mut Self, capacity: usize) -> GrowthInfoLowerBound {
        let growth_left_lower_bound = (*this).get_growth_info_lower_bound();
        // For tables with deleted slots, we often call rebalance even if
        // we have growth left in the lower bound.
        if capacity <= GrowthInfoLowerBound::MAX_GROWTH_LEFT_LOWER_BOUND
            || growth_left_lower_bound.has_deleted_and_growth_left()
        {
            growth_left_lower_bound
        } else {
            Self::rebalance_growth_left_lower_bound_large_capacity(this)
        }
    }

    #[inline(never)]
    pub unsafe fn rebalance_growth_left_lower_bound_large_capacity(this: *mut Self) -> GrowthInfoLowerBound {
        let overflow_growth_left = (*this).get_overflow_growth_left();
        let lower_bound_growth_left = (*this).get_growth_left_lower_bound();
        let overflow_to_lower_bound_size = overflow_growth_left
            .min(GrowthInfoLowerBound::MAX_GROWTH_LEFT_LOWER_BOUND.wrapping_sub(lower_bound_growth_left));
        Self::set_growth_info_overflow(this, overflow_growth_left.wrapping_sub(overflow_to_lower_bound_size));
        HashtableInlineData::increment_growth_info_lower_bound(
            &raw mut (*this).inline_data,
            overflow_to_lower_bound_size,
        );
        let result = (*this).get_growth_info_lower_bound();
        result
    }

    pub unsafe fn infoz_from_control(this: *const Self, ctrl: *mut ctrl_t) -> HashtablezInfoHandle {
        // growth_info is stored before control bytes.
        let mut res = rt::room!(HashtablezInfoHandle);
        let src = (ctrl as *mut i8)
            .offset((metadata_before_control_size(/* has_infoz= */ true, (*this).capacity()) as isize).wrapping_neg())
            as *mut rt::c_void;
        rt::memcpy_inline(&raw mut res as *mut rt::c_void, src, size_of::<HashtablezInfoHandle>());
        res
    }

    pub unsafe fn infoz_ptr(this: *const Self) -> HashtablezInfoHandle {
        Self::infoz_from_control(this, (*this).control())
    }

    pub unsafe fn set_infoz(this: *mut Self, mut infoz: HashtablezInfoHandle) {
        let dst = ((*this).control() as *mut i8)
            .offset((metadata_before_control_size(/* has_infoz= */ true, (*this).capacity()) as isize).wrapping_neg())
            as *mut rt::c_void;
        rt::memcpy_inline(dst, &raw mut infoz as *const rt::c_void, size_of::<HashtablezInfoHandle>());
    }
}

/// Leading parameters match `operator new(size_t)` and
/// `operator delete(void*, size_t)` so callers set up those argument registers
/// once before branching on `is_custom_alloc`.
///
/// The prototypes below only exist to silence -Wmissing-prototypes.
/// We define these functions with external linkage so compiler does not split
/// `policy` into scalar arguments at every caller.
#[inline(never)]
#[cold]
pub unsafe fn custom_allocate(
    alloc_size: usize,
    policy: *const AllocPolicy,
    common: *mut CommonFields,
) -> *mut rt::c_void {
    let custom = policy as *const CustomAllocPolicy;
    rt::known((*custom).alloc_)(CustomAllocPolicy::get_char_alloc(custom, common), alloc_size)
}

#[inline(never)]
#[cold]
pub unsafe fn custom_deallocate(
    backing_array: *mut rt::c_void,
    alloc_size: usize,
    policy: *const AllocPolicy,
    common: *mut CommonFields,
) {
    let custom = policy as *const CustomAllocPolicy;
    rt::known((*custom).dealloc)(CustomAllocPolicy::get_char_alloc(custom, common), backing_array, alloc_size);
}

pub unsafe fn dealloc_backing_array_impl_with_capacity(
    c: *mut CommonFields,
    policy: *const AllocPolicy,
    capacity: usize,
    ctrl: *mut ctrl_t,
    slot_size: usize,
    has_infoz: bool,
    blocked_element_count: usize,
) {
    let layout = RawHashSetLayout::with_capacity(
        capacity,
        slot_size,
        (*policy).base.slot_align_mask as usize,
        has_infoz,
        blocked_element_count,
    );
    let backing_array =
        ctrl.offset((RawHashSetLayout::control_offset(&raw const layout) as isize).wrapping_neg()) as *mut rt::c_void;
    let alloc_size = RawHashSetLayout::alloc_size(&raw const layout);
    // Unpoison before returning the memory to the allocator.
    if !(*policy).base.is_custom_alloc() {
        deallocate_backing_array(c as *mut rt::c_void, backing_array, alloc_size);
    } else {
        custom_deallocate(backing_array, alloc_size, policy, c);
    }
}

pub unsafe fn dealloc_backing_array_impl(c: *mut CommonFields, policy: *const AllocPolicy) {
    dealloc_backing_array_impl_with_capacity(
        c,
        policy,
        (*c).capacity(),
        (*c).control(),
        (*policy).base.slot_size as usize,
        (*c).has_infoz(),
        (*c).blocked_element_count(),
    );
}

/// Deallocates the backing array and unregister infoz if necessary.
/// REQUIRES: c.capacity > raw_hash_set::default_capacity().
pub unsafe fn unregister_and_dealloc_backing_array(
    c: *mut CommonFields,
    policy: *const DtorPolicy,
    dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
    alloc_: *mut rt::c_void,
) {
    HashtablezInfoHandle::unregister(&mut CommonFields::infoz(c));
    // Read `c.capacity()` after `unregister()` so `inline_data` does not need
    // to be spilled across the cold `unsample_slow` call (it is reloaded afterward
    // for `has_infoz()` and `blocked_element_count()` anyway).
    let layout = RawHashSetLayout::with_capacity(
        (*c).capacity(),
        (*policy).slot_size as usize,
        (*policy).slot_align_mask as usize,
        (*c).has_infoz(),
        (*c).blocked_element_count(),
    );
    let backing_array =
        (*c).control().offset((RawHashSetLayout::control_offset(&raw const layout) as isize).wrapping_neg())
            as *mut rt::c_void;
    // Unpoison before returning the memory to the allocator.
    rt::known(dealloc)(alloc_, backing_array, RawHashSetLayout::alloc_size(&raw const layout));
}

pub unsafe fn reset_growth_left(capacity: usize, occupied_elements: usize, common: *mut CommonFields) {
    CommonFields::init_growth_left_no_deleted(
        common,
        capacity_to_growth(capacity).wrapping_sub(occupied_elements),
        capacity,
    );
}

/// Finds guaranteed to exists empty slot from the given position.
/// NOTE: this function is almost never triggered inside of the
/// DropDeletesWithoutResize, so we keep it simple.
/// The table is rather sparse, so empty slot will be found very quickly.
pub unsafe fn find_empty_slot(start: usize, end: usize, ctrl: *const ctrl_t) -> usize {
    for i in start..end {
        if is_empty(*ctrl.add(i)) {
            return i;
        }
    }
    rt::trap();
}

/// Finds guaranteed to exist full slot starting from the given position.
/// NOTE: this function is only triggered for rehash(0), when we need to
/// go back to SOO state, so we keep it simple.
pub unsafe fn find_first_full_slot(start: usize, end: usize, ctrl: *const ctrl_t) -> usize {
    for i in start..end {
        if is_full(*ctrl.add(i)) {
            return i;
        }
    }
    rt::trap();
}

pub unsafe fn prepare_insert_common(common: *mut CommonFields) { CommonFields::increment_size(common); }

/// Sets sanitizer poisoning for slot corresponding to control byte being set.
#[inline]
pub unsafe fn do_sanitize_on_set_ctrl(c: CommonFields, i: usize, h: ctrl_t, slot_size: usize) {
    let cap = c.capacity();
    (c.slot_array(cap) as *const i8).add(i.wrapping_mul(slot_size));
    is_full(h);
}

/// Sets `ctrl[i]` to `h`.
///
/// Unlike setting it directly, this function will perform bounds checks and
/// mirror the value to the cloned tail if necessary.
#[inline]
pub unsafe fn set_ctrl_no_sanitize_impl(cap: usize, ctrl: *mut ctrl_t, i: usize, h: ctrl_t) {
    // Select the base pointer rather than the index so `ctrl + cap + 1` does not
    // depend on `i`. When inlined, it can reuse `ctrl + cap` from `slot_array`
    // and be hoisted out of loops.
    let cloned_ctrl_base: *mut ctrl_t = if i < num_cloned_bytes() { ctrl.add(cap).add(1) } else { ctrl };
    *ctrl.add(i) = h;
    *cloned_ctrl_base.add(i) = h;
}

#[inline]
pub unsafe fn set_ctrl(c: CommonFields, cap: usize, ctrl: *mut ctrl_t, i: usize, h: ctrl_t, slot_size: usize) {
    do_sanitize_on_set_ctrl(c, i, h, slot_size);
    set_ctrl_no_sanitize_impl(cap, ctrl, i, h);
}

#[inline]
pub unsafe fn set_ctrl_u8(c: CommonFields, cap: usize, ctrl: *mut ctrl_t, i: usize, h: u8, slot_size: usize) {
    set_ctrl(c, cap, ctrl, i, h as ctrl_t, slot_size);
}

/// Sets `ctrl[i]` to `ctrl_t::kSentinel`.
///
/// Unlike setting it directly, this function will perform bounds checks and
/// mirror the value to the cloned tail if necessary.
#[inline]
pub unsafe fn block_ctrl(cap: usize, ctrl: *mut ctrl_t, i: usize) {
    set_ctrl_no_sanitize_impl(cap, ctrl, i, ctrl_t_::SENTINEL);
}

/// Like set_ctrl, but in a single group table, we can save some operations when
/// setting the cloned control byte.
#[inline]
pub unsafe fn set_ctrl_in_single_group_table(
    c: CommonFields,
    cap: usize,
    ctrl: *mut ctrl_t,
    i: usize,
    h: ctrl_t,
    slot_size: usize,
) {
    do_sanitize_on_set_ctrl(c, i, h, slot_size);
    *ctrl.add(i) = h;
    *ctrl.add(i.wrapping_add(cap).wrapping_add(1)) = h;
}

/// Overload for setting to an occupied `h2_t` rather than a special `ctrl_t`.
#[inline]
pub unsafe fn set_ctrl_in_single_group_table_u8(
    c: CommonFields,
    cap: usize,
    ctrl: *mut ctrl_t,
    i: usize,
    h: u8,
    slot_size: usize,
) {
    set_ctrl_in_single_group_table(c, cap, ctrl, i, h as ctrl_t, slot_size);
}

pub unsafe fn block_control_bytes(capacity: usize, ctrl: *mut ctrl_t, mut blocked_element_count: usize) {
    while blocked_element_count > 0 {
        block_ctrl(capacity, ctrl, capacity.wrapping_sub(blocked_element_count));
        blocked_element_count -= 1;
    }
}

pub unsafe fn drop_deletes_without_resize_and_prepare_insert(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    new_hash: usize,
    capacity: usize,
) -> *mut rt::c_void {
    let set = common as *mut rt::c_void;
    let ctrl = (*common).control();
    let slot_array = (*common).slot_array(capacity);
    // Algorithm:
    // - mark all DELETED slots as EMPTY
    // - mark all FULL slots as DELETED
    // - for each slot marked as DELETED
    //     hash = Hash(element)
    //     target = find_first_non_full(hash)
    //     if target is in the same group
    //       mark slot as FULL
    //     else if target is EMPTY
    //       transfer element to target
    //       mark slot as EMPTY
    //       mark target as FULL
    //     else if target is DELETED
    //       swap current element with target element
    //       mark target as FULL
    //       repeat procedure for current slot with moved from element (target)
    let blocked_element_count = (*common).blocked_element_count();
    convert_deleted_to_empty_and_full_to_deleted(ctrl, capacity);
    block_control_bytes(capacity, ctrl, blocked_element_count);
    let hash_fn = PolicyFunctions::hash_fn(policy, common);
    let hasher = (*policy).hash_slot;
    let transfer_n = (*policy).transfer_n;
    let slot_size = (*policy).slot_size as usize;
    let mut total_probe_length: usize = 0;
    let mut slot_ptr = slot_address(slot_array, 0, slot_size);
    // The index of an empty slot that can be used as temporary memory for
    // the swap operation.
    let unknown_id: usize = usize::MAX;
    let mut tmp_space_id = unknown_id;
    let mut i: usize = 0;
    while i != capacity {
        'next: {
            if is_empty(*ctrl.add(i)) {
                tmp_space_id = i;
                break 'next;
            }
            if !is_deleted(*ctrl.add(i)) {
                break 'next;
            }
            let hash: usize = rt::known(hasher)(hash_fn, slot_ptr, (*common).seed().seed());
            let target = find_first_non_full(capacity, ctrl, hash);
            let new_i = target.offset;
            total_probe_length = total_probe_length.wrapping_add(target.probe_length);
            // Verify if the old and new i fall within the same group wrt the hash.
            // If they do, we don't need to move the object as it falls already in the
            // best probe we can.
            let probe_offset = probe_seq::offset(&probe(ProbeCapacity { capacity }, hash));
            let h2 = self::h2(hash);
            let probe_index = DropDeletesWithoutResizeAndPrepareInsertClosure { probe_offset, capacity };
            // Element doesn't move.
            if DropDeletesWithoutResizeAndPrepareInsertClosure::call(&raw const probe_index, new_i)
                == DropDeletesWithoutResizeAndPrepareInsertClosure::call(&raw const probe_index, i)
            {
                set_ctrl_u8(*common, capacity, ctrl, i, h2, slot_size);
                break 'next;
            }
            let new_slot_ptr = slot_address(slot_array, new_i, slot_size);
            if is_empty(*ctrl.add(new_i)) {
                // Transfer element to the empty spot.
                // set_ctrl poisons/unpoisons the slots so we have to call it at the
                // right time.
                set_ctrl_u8(*common, capacity, ctrl, new_i, h2, slot_size);
                rt::known(transfer_n)(set, new_slot_ptr, slot_ptr, 1);
                set_ctrl(*common, capacity, ctrl, i, ctrl_t_::EMPTY, slot_size);
                // Initialize or change empty space id.
                tmp_space_id = i;
            } else {
                set_ctrl_u8(*common, capacity, ctrl, new_i, h2, slot_size);
                // Until we are done rehashing, DELETED marks previously FULL slots.

                if tmp_space_id == unknown_id {
                    tmp_space_id = find_empty_slot(i.wrapping_add(1), capacity, ctrl);
                }
                let tmp_space = slot_address(slot_array, tmp_space_id, slot_size);
                // Swap i and new_i elements.
                rt::known(transfer_n)(set, tmp_space, new_slot_ptr, 1);
                rt::known(transfer_n)(set, new_slot_ptr, slot_ptr, 1);
                rt::known(transfer_n)(set, slot_ptr, tmp_space, 1);
                // repeat the processing of the ith slot
                i = i.wrapping_sub(1);
                slot_ptr = prev_slot(slot_ptr, slot_size);
            }
        }
        i = i.wrapping_add(1);
        slot_ptr = next_slot(slot_ptr, slot_size, 1);
    }
    // Prepare insert for the new element.
    prepare_insert_common(common);
    reset_growth_left(capacity, (*common).size().wrapping_add(blocked_element_count), common);
    let find_info = find_first_non_full(capacity, ctrl, new_hash);
    set_ctrl_u8(*common, capacity, ctrl, find_info.offset, self::h2(new_hash), slot_size);
    HashtablezInfoHandle::record_insert_miss(&mut CommonFields::infoz(common), new_hash, find_info.probe_length);
    HashtablezInfoHandle::record_rehash(&mut CommonFields::infoz(common), total_probe_length);
    slot_address(slot_array, find_info.offset, slot_size)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DropDeletesWithoutResizeAndPrepareInsertClosure {
    pub probe_offset: usize,
    pub capacity: usize,
}

impl DropDeletesWithoutResizeAndPrepareInsertClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, pos: usize) -> usize {
        (pos.wrapping_sub((*this).probe_offset) & (*this).capacity) / GroupSse2Impl::WIDTH
    }
}

pub unsafe fn was_never_full(capacity: usize, ctrl: *mut ctrl_t, index: usize) -> bool {
    if is_single_group(capacity) {
        return true;
    }
    let index_before = index.wrapping_sub(GroupSse2Impl::WIDTH) & capacity;
    let empty_after = GroupSse2Impl::new(ctrl.add(index)).mask_empty();
    let empty_before = GroupSse2Impl::new(ctrl.add(index_before)).mask_empty();
    // We count how many consecutive non empties we have to the right and to the
    // left of `it`. If the sum is >= WIDTH then there is at least one probe
    // window that might have seen a full group.
    empty_before.to_bool()
        && empty_after.to_bool()
        && (empty_after.trailing_zeros() as usize + empty_before.leading_zeros() as usize) < GroupSse2Impl::WIDTH
}

/// Updates the control bytes to indicate a completely empty table such that all
/// control bytes are kEmpty except for the kSentinel bytes.
/// If the table has blocked elements, last `blocked_element_count` are set to
/// kSentinel.
pub unsafe fn reset_ctrl(
    capacity: usize,
    ctrl: *mut ctrl_t,
    slot_array: *mut rt::c_void,
    slot_size: usize,
    blocked_element_count: usize,
) {
    if capacity <= TWO_GROUP_CAPACITY {
        if is_small_capacity(capacity) {
            return;
        }
        rt::memset_inline(ctrl as *mut rt::c_void, ctrl_t_::EMPTY as i32, GroupSse2Impl::WIDTH);
        rt::memset_inline(ctrl.add(capacity) as *mut rt::c_void, ctrl_t_::EMPTY as i32, GroupSse2Impl::WIDTH);
        if capacity == TWO_GROUP_CAPACITY {
            rt::memset_inline(
                ctrl.add(GroupSse2Impl::WIDTH) as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
        }
    } else {
        rt::memset(
            ctrl as *mut rt::c_void,
            ctrl_t_::EMPTY as i32,
            capacity.wrapping_add(1).wrapping_add(num_cloned_bytes()),
        );
    }
    *ctrl.add(capacity) = ctrl_t_::SENTINEL;
    block_control_bytes(capacity, ctrl, blocked_element_count);
}

pub const TWO_GROUP_CAPACITY: usize = 2 * GroupSse2Impl::WIDTH - 1;

/// Initializes control bytes for growing from capacity 1 to 3.
/// `orig_h2` is placed in the position `soo_slot_index()`.
/// `new_h2` is placed in the position `new_offset`.
#[inline(always)]
pub unsafe fn initialize_three_elements_control_bytes(
    orig_h2: u8,
    new_h2: u8,
    new_offset: usize,
    new_ctrl: *mut ctrl_t,
) {
    // The first 8 bytes, where SOO slot original and mirrored positions are
    // replaced with 0.
    // Result will look like: E0ESE0EE
    let soo_h2 = orig_h2 as usize;
    let new_h2_xor_empty = (new_h2 ^ ctrl_t_::EMPTY as u8) as usize;
    // Fill the original and mirrored bytes for SOO slot.
    // Result will look like:
    // EHESEHEE
    // Where H = soo_h2, E = kEmpty, S = kSentinel.
    let mut first_ctrl_bytes = soo_h2.wrapping_shl(8usize.wrapping_mul(soo_slot_index()) as u32)
        | FIRST_CTRL_BYTES_WITH_ZEROES
        | soo_h2.wrapping_shl((8 * MIRRORED_SOO_SLOT_INDEX) as u32);
    // Replace original and mirrored empty bytes for the new position.
    // Result for new_offset 0 will look like:
    // NHESNHEE
    // Where H = soo_h2, N = H2(new_hash), E = kEmpty, S = kSentinel.
    // Result for new_offset 2 will look like:
    // EHNSEHNE
    first_ctrl_bytes ^= new_h2_xor_empty.wrapping_shl(8usize.wrapping_mul(new_offset) as u32);
    let new_mirrored_offset = new_offset.wrapping_add(NEW_CAPACITY).wrapping_add(1);
    first_ctrl_bytes ^= new_h2_xor_empty.wrapping_shl(8usize.wrapping_mul(new_mirrored_offset) as u32);
    // Fill last bytes with kEmpty.
    rt::memset_inline(new_ctrl.add(NEW_CAPACITY) as *mut rt::c_void, ctrl_t_::EMPTY as i32, GroupSse2Impl::WIDTH);
    // Overwrite the first 8 bytes with first_ctrl_bytes.
    store64(new_ctrl as *mut rt::c_void, first_ctrl_bytes);
    // Example for group size 16:
    // new_ctrl after 1st memset =      ???EEEEEEEEEEEEEEEE
    // new_offset 0:
    // new_ctrl after 2nd store  =      NHESNHEEEEEEEEEEEEE
    // new_offset 2:
    // new_ctrl after 2nd store  =      EHNSEHNEEEEEEEEEEEE

    // Example for group size 8:
    // new_ctrl after 1st memset =      ???EEEEEEEE
    // new_offset 0:
    // new_ctrl after 2nd store  =      NHESNHEEEEE
    // new_offset 2:
    // new_ctrl after 2nd store  =      EHNSEHNEEEE
}

pub const NEW_CAPACITY: usize = 3;

pub const MIRRORED_SOO_SLOT_INDEX: usize = 5;

/// The first 8 bytes, where SOO slot original and mirrored positions are
/// replaced with 0.
/// Result will look like: E0ESE0EE
pub const FIRST_CTRL_BYTES_WITH_ZEROES: usize = 9259401387916132480;

/// Clears the backing array and sets the common fields to the default values for
/// empty non-allocated tables. REQUIRES: c.capacity > policy.soo_capacity.
pub unsafe fn clear_backing_array_no_reuse(c: *mut CommonFields, policy: *const AllocPolicy) {
    // We need to record infoz before calling dealloc, which will unregister
    // infoz. Check `is_sampled()` once so `c.infoz()` is not re-evaluated before
    // each cold Hashtablez call.
    let infoz = CommonFields::infoz(c);
    infoz.is_sampled();
    dealloc_backing_array_impl(c, policy);
    *c = if (*policy).base.soo_enabled {
        CommonFields::new(soo_tag_t { _empty: 0 })
    } else {
        CommonFields::from_non_soo_tag_t(non_soo_tag_t { _empty: 0 })
    };
}

pub trait SingleSlotAddress<const SOO_ENABLED: bool>: Sized {
    unsafe fn single_slot_address(c: *mut CommonFields) -> *mut rt::c_void;
}

pub unsafe fn single_slot_address_no_soo_enabled(c: *mut CommonFields) -> *mut rt::c_void { (*c).single_non_soo_slot() }

pub unsafe fn single_slot_address_soo_enabled(c: *mut CommonFields) -> *mut rt::c_void { CommonFields::soo_data_mut(c) }

impl SingleSlotAddress<false> for *mut CommonFields {
    #[inline(always)]
    unsafe fn single_slot_address(c: Self) -> *mut rt::c_void { single_slot_address_no_soo_enabled(c) }
}

impl SingleSlotAddress<true> for *mut CommonFields {
    #[inline(always)]
    unsafe fn single_slot_address(c: Self) -> *mut rt::c_void { single_slot_address_soo_enabled(c) }
}

pub trait DecrementSmallSize<const SOO_ENABLED: bool>: Sized {
    unsafe fn decrement_small_size(c: *mut CommonFields);
}

pub unsafe fn decrement_small_size_no_soo_enabled(c: *mut CommonFields) { CommonFields::decrement_size(c); }

pub unsafe fn decrement_small_size_soo_enabled(c: *mut CommonFields) { CommonFields::set_empty_soo(c); }

impl DecrementSmallSize<false> for *mut CommonFields {
    #[inline(always)]
    unsafe fn decrement_small_size(c: Self) { decrement_small_size_no_soo_enabled(c) }
}

impl DecrementSmallSize<true> for *mut CommonFields {
    #[inline(always)]
    unsafe fn decrement_small_size(c: Self) { decrement_small_size_soo_enabled(c) }
}

pub unsafe fn destruct_soo(
    c: *mut CommonFields,
    policy: *const DtorPolicy,
    dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
    alloc_: *mut rt::c_void,
) {
    if (*c).is_small() {
        rt::known((*policy).destroy_slot)(c as *mut rt::c_void, CommonFields::soo_data_mut(c));
        return;
    }
    if !(*policy).destroy_slot.is_none() {
        destroy_slots(c, (*policy).slot_size as usize, (*policy).destroy_slot);
    }
    unregister_and_dealloc_backing_array(c, policy, dealloc, alloc_);
}

pub unsafe fn destruct_non_soo(
    c: *mut CommonFields,
    policy: *const DtorPolicy,
    dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
    alloc_: *mut rt::c_void,
) {
    if !(*policy).destroy_slot.is_none() {
        if (*c).is_small() {
            if !(*c).empty_when_small() {
                const { assert!(MAX_SMALL_CAPACITY == 1) };
                rt::known((*policy).destroy_slot)(c as *mut rt::c_void, (*c).single_non_soo_slot());
            }
        } else {
            destroy_slots(c, (*policy).slot_size as usize, (*policy).destroy_slot);
        }
    }
    unregister_and_dealloc_backing_array(c, policy, dealloc, alloc_);
}

/// Type-erased versions of raw_hash_set::erase_meta_only{small,large}.
pub unsafe fn erase_meta_only_small(c: *mut CommonFields, soo_enabled: bool, slot_size: usize) {
    if soo_enabled {
        CommonFields::set_empty_soo(c);
        return;
    }
    CommonFields::decrement_size(c);
    HashtablezInfoHandle::record_erase(&mut CommonFields::infoz(c));
}

pub unsafe fn erase_meta_only_large(c: *mut CommonFields, index: usize, slot_size: usize) {
    CommonFields::decrement_size(c);
    HashtablezInfoHandle::record_erase(&mut CommonFields::infoz(c));
    let cap = (*c).capacity();
    let ctrl = (*c).control();
    if was_never_full(cap, ctrl, index) {
        set_ctrl(*c, cap, ctrl, index, ctrl_t_::EMPTY, slot_size);
        CommonFields::overwrite_full_as_empty(c);
        return;
    }
    CommonFields::overwrite_full_as_deleted(c);
    set_ctrl(*c, cap, ctrl, index, ctrl_t_::DELETED, slot_size);
}

/// Clears the backing array, either modifying it in place, or creating a new one
/// based on the value of "reuse". REQUIRES: c.capacity > MaxSmallCapacity().
pub unsafe fn clear_backing_array(c: *mut CommonFields, policy: *const AllocPolicy, reuse: bool) {
    if reuse {
        let blocked_element_count = (*c).blocked_element_count();
        CommonFields::set_size_to_zero(c);
        let cap = (*c).capacity();
        let ctrl = (*c).control();
        let slot_array = (*c).slot_array(cap);
        reset_ctrl(cap, ctrl, slot_array, (*policy).base.slot_size as usize, blocked_element_count);
        reset_growth_left(cap, blocked_element_count, c);
        HashtablezInfoHandle::record_storage_changed(&mut CommonFields::infoz(c), 0, (*c).capacity());
    } else {
        clear_backing_array_no_reuse(c, policy);
    }
}

/// Destroys all full slots in the backing array.
/// REQUIRES: !is_small(c.capacity()).
/// REQUIRES: destroy_slot != nullptr.
#[inline(never)]
pub unsafe fn destroy_slots(
    c: *mut CommonFields,
    slot_size: usize,
    mut destroy_slot: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)>,
) {
    let destroy_slot_wrapper = DestroySlotsClosure { destroy_slot: &raw mut destroy_slot, c };
    iterate_over_full_slots_impl::<DestroySlotsClosure>(*c, slot_size, destroy_slot_wrapper);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DestroySlotsClosure {
    pub destroy_slot: *mut Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)>,
    pub c: *mut CommonFields,
}

impl DestroySlotsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const ctrl_t, slot: *mut rt::c_void) {
        rt::known(*(*this).destroy_slot)((*this).c as *mut rt::c_void, slot);
    }
}

pub trait Call_3: Sized {
    unsafe fn call(this: *const Self, p1: *const ctrl_t, that_slot: *mut rt::c_void);
}

impl Call_3 for DestroySlotsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *const ctrl_t, slot: *mut rt::c_void) {
        DestroySlotsClosure::call(this, p1, slot)
    }
}

/// Type erased version of raw_hash_set::clear.
pub unsafe fn clear<const SOO_ENABLED: bool>(
    c: *mut CommonFields,
    policy: *const AllocPolicy,
    destroy_slot: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)>,
) where
    *mut CommonFields: SingleSlotAddress<SOO_ENABLED> + DecrementSmallSize<SOO_ENABLED>,
{
    if swisstable_generations_enabled() && (*c).maybe_invalid_capacity().is_moved_from() {
        CommonFields::set_capacity_usize(c, (*policy).base.soo_capacity() as usize);
    }
    let cap = (*c).capacity();
    if (*c).is_small() {
        // In the small case, we keep the backing array allocation because the
        // memory overhead is small compared to the potential benefits of reuse.
        if !(*c).empty_when_small() {
            if !destroy_slot.is_none() {
                rt::known(destroy_slot)(
                    c as *mut rt::c_void,
                    <*mut CommonFields as SingleSlotAddress<SOO_ENABLED>>::single_slot_address(c),
                );
            }
            <*mut CommonFields as DecrementSmallSize<SOO_ENABLED>>::decrement_small_size(c);
            HashtablezInfoHandle::record_storage_changed(&mut CommonFields::infoz(c), 0, cap);
        }
    } else {
        if !destroy_slot.is_none() {
            destroy_slots(c, (*policy).base.slot_size as usize, destroy_slot);
        }
        // Iterating over this container is O(bucket_count()). When bucket_count()
        // is much greater than size(), iteration becomes prohibitively expensive.
        clear_backing_array_no_reuse(c, policy);
    }
}

pub trait Destruct<const SOO_ENABLED: bool>: Sized {
    unsafe fn destruct(
        c: *mut CommonFields,
        policy: *const DtorPolicy,
        dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
        alloc_: *mut rt::c_void,
    );
}

/// Destructs all elements and deallocates the backing array tables.
/// For kSooEnabled = true:
/// REQUIRES: !c.is_small || !c.empty()
/// REQUIRES: !c.is_small || policy.destroy_slot != nullptr
/// For kSooEnabled = false:
/// REQUIRES: c.capacity > 0.
pub unsafe fn destruct_with_dealloc_and_alloc_no_soo_enabled(
    c: *mut CommonFields,
    policy: *const DtorPolicy,
    dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
    alloc_: *mut rt::c_void,
) {
    destruct_non_soo(c, policy, dealloc, alloc_);
}

pub unsafe fn destruct_with_dealloc_and_alloc_soo_enabled(
    c: *mut CommonFields,
    policy: *const DtorPolicy,
    dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
    alloc_: *mut rt::c_void,
) {
    destruct_soo(c, policy, dealloc, alloc_);
}

impl Destruct<false> for *mut CommonFields {
    #[inline(always)]
    unsafe fn destruct(
        c: Self,
        policy: *const DtorPolicy,
        dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
        alloc_: *mut rt::c_void,
    ) {
        destruct_with_dealloc_and_alloc_no_soo_enabled(c, policy, dealloc, alloc_)
    }
}

impl Destruct<true> for *mut CommonFields {
    #[inline(always)]
    unsafe fn destruct(
        c: Self,
        policy: *const DtorPolicy,
        dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
        alloc_: *mut rt::c_void,
    ) {
        destruct_with_dealloc_and_alloc_soo_enabled(c, policy, dealloc, alloc_)
    }
}

/// REQUIRES: std::is_empty_v<Alloc>
pub unsafe fn destruct_with_dealloc<const SOO_ENABLED: bool>(
    c: *mut CommonFields,
    policy: *const DtorPolicy,
    dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
) where
    *mut CommonFields: Destruct<SOO_ENABLED>,
{
    <*mut CommonFields as Destruct<SOO_ENABLED>>::destruct(c, policy, dealloc, /* alloc= */ c as *mut rt::c_void);
}

/// REQUIRES: std::is_empty_v<Alloc> && dealloc == STANDARD_DEALLOC_BACKING_ARRAY_FN
pub unsafe fn destruct<const SOO_ENABLED: bool>(c: *mut CommonFields, policy: *const DtorPolicy)
where
    *mut CommonFields: Destruct<SOO_ENABLED>,
{
    destruct_with_dealloc::<SOO_ENABLED>(c, policy, *STANDARD_DEALLOC_BACKING_ARRAY_FN.p());
}

/// Asserts that hash and equal functors provided by the user are consistent,
/// meaning that `eq(k1, k2)` implies `hash(k1)==hash(k2)`.
pub unsafe fn assert_hash_eq_consistent_impl(
    common: *mut CommonFields,
    mut hash_fn: *const rt::c_void,
    mut hash_slot: Option<unsafe fn(*const rt::c_void, *mut rt::c_void, usize) -> usize>,
    slot_size: usize,
    soo_enabled: bool,
    mut hash: usize,
    mut key: *const rt::c_void,
    mut equal: Option<unsafe fn(*mut rt::c_void, *const rt::c_void, *mut rt::c_void) -> bool>,
) {
    let seed = (*common).seed().seed();
    let assert_consistent = AssertHashEqConsistentImplClosure {
        equal: &raw mut equal,
        common,
        key: &raw mut key,
        hash: &raw mut hash,
        hash_slot: &raw mut hash_slot,
        hash_fn: &raw mut hash_fn,
        seed: &raw const seed,
    };
    if (*common).is_small() {
        // kSooEnabled=
        // kSooEnabled=
        AssertHashEqConsistentImplClosure::call(
            &raw const assert_consistent,
            /* unused */ std::ptr::null::<ctrl_t>(),
            if soo_enabled {
                single_slot_address_soo_enabled(common)
            } else {
                single_slot_address_no_soo_enabled(common)
            },
        );
        return;
    }
    // We only do validation for small tables so that it's constant time.
    if (*common).capacity() > 16 {
        return;
    }
    iterate_over_full_slots(
        common,
        slot_size,
        FunctionRef_14::new::<*const AssertHashEqConsistentImplClosure, *const AssertHashEqConsistentImplClosure>(
            &raw const assert_consistent,
        ),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertHashEqConsistentImplClosure {
    pub equal: *mut Option<unsafe fn(*mut rt::c_void, *const rt::c_void, *mut rt::c_void) -> bool>,
    pub common: *mut CommonFields,
    pub key: *mut *const rt::c_void,
    pub hash: *mut usize,
    pub hash_slot: *mut Option<unsafe fn(*const rt::c_void, *mut rt::c_void, usize) -> usize>,
    pub hash_fn: *mut *const rt::c_void,
    pub seed: *const usize,
}

impl AssertHashEqConsistentImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const ctrl_t, slot: *mut rt::c_void) {
        let is_key_equal: bool = rt::known(*(*this).equal)((*this).common as *mut rt::c_void, *(*this).key, slot);
        if !is_key_equal {
            return;
        }
        let is_hash_equal = *(*this).hash == rt::known(*(*this).hash_slot)(*(*this).hash_fn, slot, *(*this).seed);
    }
}

impl wasm_wrappers::Call<*const ctrl_t, *mut rt::c_void> for AssertHashEqConsistentImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *const ctrl_t, slot: *mut rt::c_void) {
        AssertHashEqConsistentImplClosure::call(this, p1, slot)
    }
}

/// Finds the first non-full slot in the probe sequence of `h1` in the large
/// table with control bytes `new_ctrl`, marks it as full with `h2` and transfers
/// `src_slot` into it. `new_ctrl` is passed explicitly rather than read from `c`
/// so that the function can be used while `c` still stores SOO data in place of
/// the control pointer.
/// This function is shared by the cold paths that move elements to new
/// positions (growth of probed elements, rehash and reserve).
/// Returns the probe length.
#[inline(never)]
pub unsafe fn transfer_slot_to_new_position(
    c: *mut CommonFields,
    policy: *const PolicyFunctions,
    new_ctrl: *mut ctrl_t,
    src_slot: *mut rt::c_void,
    h1: usize,
    h2: u8,
) -> usize {
    let new_capacity = (*c).capacity();
    let target = find_first_non_full_from_h1(new_capacity, new_ctrl, h1);
    set_ctrl_no_sanitize_impl(new_capacity, new_ctrl, target.offset, h2 as ctrl_t);
    let slot_size = (*policy).slot_size as usize;
    let dst_slot = slot_address(
        new_ctrl.add(num_control_bytes_for_large_table(new_capacity)) as *mut rt::c_void,
        target.offset,
        slot_size,
    );
    rt::known((*policy).transfer_n)(c as *mut rt::c_void, dst_slot, src_slot, 1);
    target.probe_length
}

/// Iterates over full slots in the old table, finds new positions for them and
/// transfers the slots to the new backing array (`new_ctrl`, `new_slots`).
/// `common` must already have the new capacity and the new seed. `new_ctrl` and
/// `new_slots` are passed explicitly rather than read from `common` so that the
/// old slot may still be stored inline in `common` (full SOO table).
/// This function is used for reserving or rehashing non-empty tables.
/// This use case is rare so the function is type erased.
/// Returns the total probe length.
pub unsafe fn find_new_positions_and_transfer_slots(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    old_ctrl: *const ctrl_t,
    mut old_slots: *mut rt::c_void,
    old_capacity: usize,
    mut new_ctrl: *mut ctrl_t,
    mut new_slots: *mut rt::c_void,
) -> usize {
    let mut hash_fn = PolicyFunctions::hash_fn(policy, common);
    let slot_size = (*policy).slot_size as usize;
    let seed = (*common).seed().seed();
    let new_capacity = (*common).capacity();
    let insert_slot = FindNewPositionsAndTransferSlotsClosure {
        new_capacity: &raw const new_capacity,
        policy,
        common,
        new_slots: &raw mut new_slots,
        hash_fn: &raw mut hash_fn,
        seed: &raw const seed,
        new_ctrl: &raw mut new_ctrl,
    };
    if is_small_capacity(old_capacity) {
        if (*common).size() == 1 {
            FindNewPositionsAndTransferSlotsClosure::call(&raw const insert_slot, old_slots);
        }
        return 0;
    }
    let mut total_probe_length: usize = 0;
    for i in 0..old_capacity {
        if is_full(*old_ctrl.add(i)) {
            total_probe_length = total_probe_length
                .wrapping_add(FindNewPositionsAndTransferSlotsClosure::call(&raw const insert_slot, old_slots));
        }
        old_slots = next_slot(old_slots, slot_size, 1);
    }
    total_probe_length
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindNewPositionsAndTransferSlotsClosure {
    pub new_capacity: *const usize,
    pub policy: *const PolicyFunctions,
    pub common: *mut CommonFields,
    pub new_slots: *mut *mut rt::c_void,
    pub hash_fn: *mut *const rt::c_void,
    pub seed: *const usize,
    pub new_ctrl: *mut *mut ctrl_t,
}

impl FindNewPositionsAndTransferSlotsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut rt::c_void) -> usize {
        if is_small_capacity(*(*this).new_capacity) {
            rt::known((*(*this).policy).transfer_n)((*this).common as *mut rt::c_void, *(*this).new_slots, slot, 1);
            return 0;
        }
        let hash: usize = rt::known((*(*this).policy).hash_slot)(*(*this).hash_fn, slot, *(*this).seed);
        transfer_slot_to_new_position((*this).common, (*this).policy, *(*this).new_ctrl, slot, hash, h2(hash))
    }
}

#[inline(never)]
#[cold]
pub unsafe fn report_growth_to_infoz_impl(
    common: *mut CommonFields,
    infoz: HashtablezInfoHandle,
    hash: usize,
    total_probe_length: usize,
    distance_from_desired: usize,
) {
    CommonFields::set_has_infoz(common);
    CommonFields::set_infoz(common, infoz);
}

#[inline(never)]
#[cold]
pub unsafe fn report_single_group_table_growth_to_infoz(common: *mut CommonFields, old_ctrl: *mut ctrl_t, hash: usize) {
    report_growth_to_infoz_impl(
        common,
        CommonFields::infoz_from_control(common, old_ctrl),
        hash,
        /* total_probe_length= */ 0,
        /* distance_from_desired= */ 0,
    );
}

#[inline(never)]
#[cold]
pub unsafe fn report_single_element_table_growth_to_infoz_and_force_sample(
    common: *mut CommonFields,
    policy: *const AllocPolicy,
    hasher: *mut rt::c_void,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
) {
    let infoz = forced_try_sample(policy as *const HashtableTypeInfo);
    CommonFields::generate_new_seed(common, /* has_infoz= */ true);
    report_growth_to_infoz_impl(
        common,
        infoz,
        rt::known(get_hash)(hasher, (*common).seed().seed()),
        /* total_probe_length= */ 0,
        /* distance_from_desired= */ 0,
    );
}

#[inline(never)]
#[cold]
pub unsafe fn report_insert_miss_to_infoz(common: *mut CommonFields, probe_length: usize, hash: usize) {
    HashtablezInfoHandle::record_insert_miss(&mut CommonFields::infoz(common), hash, probe_length);
}

#[inline(never)]
#[cold]
pub unsafe fn report_insert_miss_to_infoz_and_compute_hash(
    common: *mut CommonFields,
    probe_length: usize,
    hasher: *mut rt::c_void,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
) {
    HashtablezInfoHandle::record_insert_miss(
        &mut CommonFields::infoz(common),
        rt::known(get_hash)(hasher, (*common).seed().seed()),
        probe_length,
    );
}

#[inline(never)]
#[cold]
pub unsafe fn report_insert_miss_to_infoz_and_get_slot(
    common: *mut CommonFields,
    slot_size: usize,
    hash: usize,
    target: usize,
) -> *mut rt::c_void {
    let cap = (*common).capacity();
    let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
    while (target.wrapping_sub(probe_seq::offset(&raw const seq)) & cap) >= GroupSse2Impl::WIDTH {
        probe_seq::next(&raw mut seq);
    }
    HashtablezInfoHandle::record_insert_miss(&mut CommonFields::infoz(common), hash, probe_seq::index(&raw const seq));
    slot_address((*common).slot_array(cap), target, slot_size)
}

#[inline(never)]
#[cold]
pub unsafe fn report_growth_to_infoz(
    common: *mut CommonFields,
    old_ctrl: *mut ctrl_t,
    hash: usize,
    total_probe_length: usize,
    distance_from_desired: usize,
) {
    report_growth_to_infoz_impl(
        common,
        CommonFields::infoz_from_control(common, old_ctrl),
        hash,
        total_probe_length,
        distance_from_desired,
    );
}

/// Passed as `total_probe_length` to `report_resize_to_infoz` when the resize must
/// not be reported as a rehash.
pub const NO_REHASH: usize = usize::MAX;

#[inline(never)]
#[cold]
pub unsafe fn report_resize_to_infoz(
    common: *mut CommonFields,
    infoz: HashtablezInfoHandle,
    total_probe_length: usize,
) {
    CommonFields::set_has_infoz(common);
    CommonFields::set_infoz(common, infoz);
}

#[inline(never)]
#[cold]
pub unsafe fn report_resize_to_infoz_and_force_sample(
    common: *mut CommonFields,
    policy: *const AllocPolicy,
    total_probe_length: usize,
) {
    let infoz = forced_try_sample(policy as *const HashtableTypeInfo);
    CommonFields::set_has_infoz(common);
    CommonFields::set_infoz(common, infoz);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingArrayPtrs {
    pub ctrl: *mut ctrl_t,
    pub slots: *mut rt::c_void,
}

pub unsafe fn alloc_backing_array(
    common: *mut CommonFields,
    policy: *const AllocPolicy,
    layout: *const RawHashSetLayout,
) -> BackingArrayPtrs {
    // Perform a direct call in the common case to allow for profile-guided
    // heap optimization (PGHO) to understand which allocation function is used.
    let mem = if !(*policy).base.is_custom_alloc() {
        allocate_backing_array(common as *mut rt::c_void, RawHashSetLayout::alloc_size(layout))
    } else {
        custom_allocate(RawHashSetLayout::alloc_size(layout), policy, common)
    } as *mut i8;
    BackingArrayPtrs {
        ctrl: mem.add(RawHashSetLayout::control_offset(layout)) as *mut ctrl_t,
        slots: mem.add(RawHashSetLayout::slot_offset(layout)) as *mut rt::c_void,
    }
}

pub unsafe fn alloc_backing_array_usize(
    common: *mut CommonFields,
    policy: *const AllocPolicy,
    new_capacity: usize,
    slot_size: usize,
    has_infoz: bool,
    blocked_element_count: usize,
) -> BackingArrayPtrs {
    alloc_backing_array(
        common,
        policy,
        &RawHashSetLayout::with_capacity(
            new_capacity,
            slot_size,
            (*policy).base.slot_align_mask as usize,
            has_infoz,
            blocked_element_count,
        ),
    )
}

pub unsafe fn resize_empty_non_allocated_table_impl(
    common: *mut CommonFields,
    policy: *const AllocPolicy,
    new_capacity: usize,
    blocked_element_count: usize,
    force_infoz: bool,
) {
    let slot_size = (*policy).base.slot_size as usize;
    let slot_align_mask = (*policy).base.slot_align_mask as usize;
    CommonFields::set_capacity_usize(common, new_capacity);
    CommonFields::init_blocked_element_count(common, blocked_element_count);
    let has_infoz = (*policy).base.is_hashtablez_enabled() && (force_infoz || should_sample_next_table());
    let BackingArrayPtrs { ctrl: new_ctrl, slots: new_slots } = alloc_backing_array(
        common,
        policy,
        &RawHashSetLayout::with_capacity(new_capacity, slot_size, slot_align_mask, has_infoz, blocked_element_count),
    );
    CommonFields::set_control(common, new_ctrl);
    CommonFields::generate_new_seed(common, has_infoz);
    reset_ctrl(new_capacity, new_ctrl, new_slots, slot_size, blocked_element_count);
    reset_growth_left(new_capacity, blocked_element_count, common);
    if has_infoz {
        report_resize_to_infoz_and_force_sample(common, policy, 0);
    }
}

/// Resizes an allocated table or a full SOO table to `new_capacity`, changes the
/// table seed and transfers all elements to the new backing array.
/// Allocated tables keep their infoz. If `force_sample_soo`, the table must be a
/// full SOO table and it is forced to be sampled. If the table was still not
/// sampled, it is not resized.
/// It is rare to resize a table that is not empty or to resize an SOO table to
/// a large size, so this function is shared by all such cases and is kept out of
/// line.
/// Requires:
///   1. `new_capacity > policy.soo_capacity()`.
///   2. `common.capacity() > policy.soo_capacity()` OR `!common.empty()`.
#[inline(never)]
pub unsafe fn resize_table_with_seed_change_impl(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    new_capacity: usize,
    force_sample_soo: bool,
) {
    let alloc_policy = (*policy).alloc_policy;
    // Note: `has_infoz` determines the layout of the backing array and may be
    // set even if `infoz` is not sampled (see
    // `report_resize_to_infoz_and_force_sample`).
    let mut infoz = rt::room!(HashtablezInfoHandle);
    let has_infoz: bool;
    if force_sample_soo {
        _ = &raw mut infoz;
        _ = &mut forced_try_sample(alloc_policy as *const HashtableTypeInfo);
        // If the table was not sampled (including when hashtablez is disabled for
        // this table), do not resize.
        if !infoz.is_sampled() {
            return;
        }
        has_infoz = true;
    } else {
        has_infoz = (*common).has_infoz();
        _ = &raw mut infoz;
        _ = &mut CommonFields::infoz(common);
    }
    let old_capacity = (*common).capacity();
    let was_soo = old_capacity == (*alloc_policy).base.soo_capacity() as usize;
    // `old_ctrl` is not used for SOO tables.
    let old_ctrl: *mut ctrl_t = if was_soo { std::ptr::null_mut::<ctrl_t>() } else { (*common).control() };
    let old_slots: *mut rt::c_void = if was_soo {
        CommonFields::soo_data_mut(common)
    } else if is_small_capacity(old_capacity) {
        (*common).single_non_soo_slot()
    } else {
        (*common).slot_array(old_capacity)
    };
    let old_blocked_element_count = (*common).blocked_element_count();
    let slot_size = (*policy).slot_size as usize;
    CommonFields::set_capacity_usize(common, new_capacity);
    CommonFields::set_blocked_element_count_to_zero(common);
    let BackingArrayPtrs { ctrl: new_ctrl, slots: new_slots } = alloc_backing_array_usize(
        common,
        alloc_policy,
        new_capacity,
        slot_size,
        has_infoz,
        /* blocked_element_count= */ 0,
    );
    CommonFields::generate_new_seed(common, has_infoz);
    reset_ctrl(new_capacity, new_ctrl, new_slots, slot_size, /* blocked_element_count= */ 0);
    let total_probe_length =
        find_new_positions_and_transfer_slots(common, policy, old_ctrl, old_slots, old_capacity, new_ctrl, new_slots);
    // Control is set in `common` only after the transfer to avoid overriding
    // the SOO data.
    CommonFields::set_control(common, new_ctrl);
    // `old_ctrl` is `nullptr` iff `was_soo`. Checking `old_ctrl != nullptr`
    // instead of `!was_soo` avoids keeping `was_soo` (or `soo_capacity`) live
    // across the calls above, since `old_ctrl` is already kept live for
    // `dealloc_backing_array_impl`.
    if !old_ctrl.is_null() {
        dealloc_backing_array_impl_with_capacity(
            common,
            alloc_policy,
            old_capacity,
            old_ctrl,
            slot_size,
            has_infoz,
            old_blocked_element_count,
        );
    }
    reset_growth_left(new_capacity, (*common).size(), common);
    if has_infoz {
        // Forced sampling of a full SOO table is not reported as a rehash.
        report_resize_to_infoz(common, infoz, if force_sample_soo { NO_REHASH } else { total_probe_length });
    }
}

pub unsafe fn grow_into_single_group_shuffle_control_bytes(
    old_ctrl: *mut ctrl_t,
    old_capacity: usize,
    old_blocked_element_count: usize,
    new_ctrl: *mut ctrl_t,
    new_capacity: usize,
) {
    let half_width = GroupSse2Impl::WIDTH / 2;
    const { assert!(GroupSse2Impl::WIDTH == 8 || GroupSse2Impl::WIDTH == 16, "Group size is not supported.") };
    // NOTE: operations are done with compile time known size = 8.
    // Compiler optimizes that into single ASM operation.

    // Load the bytes from old_capacity. This contains
    // - the sentinel byte
    // - all the old control bytes
    // - the rest is filled with kEmpty bytes
    // Example:
    // old_ctrl =     012S012EEEEEEEEE...
    // copied_bytes = S012EEEE
    // Example with blocked elements:
    // old_ctrl =     01SS01SEEEEEEEEE...
    // copied_bytes = S01SEEEE
    let mut copied_bytes = load64(old_ctrl.add(old_capacity) as *const rt::c_void);
    // We change the sentinel byte to kEmpty before storing to both the start of
    // the new_ctrl, and past the end of the new_ctrl later for the new cloned
    // bytes. Note that this is faster than setting the sentinel byte to kEmpty
    // after the copy directly in new_ctrl because we are limited on store
    // bandwidth.
    // Replace the first byte kSentinel with kEmpty.
    // Resulting bytes will be shifted by one byte old control blocks.
    // Example:
    // old_ctrl = 012S012EEEEEEEEE...
    // before =   S012EEEE
    // after  =   E012EEEE
    copied_bytes ^= EMPTY_XOR_SENTINEL;
    if old_blocked_element_count > 0 {
        // Replacing blocked sentinel elements with kEmpty.
        let mut blocked_mask = ALL_BYTES_EMPTY_XOR_SENTINEL;
        // Keep old_blocked_element_count bytes in the mask.
        blocked_mask =
            blocked_mask.wrapping_shr(64usize.wrapping_sub(old_blocked_element_count.wrapping_mul(8)) as u32);
        // Shift the mask to the start of the blocked elements bytes.
        blocked_mask = blocked_mask
            .wrapping_shl(old_capacity.wrapping_sub(old_blocked_element_count).wrapping_add(1).wrapping_mul(8) as u32);
        // Example with blocked elements:
        // old_ctrl = 0SSS0SSEEEEEEEEE...
        // before =   E0SSEEEE
        // after  =   E0EEEEEE
        copied_bytes ^= blocked_mask;
    }
    if GroupSse2Impl::WIDTH == 8 {
        // With group size 8, we can grow with two write operations.
        store64(new_ctrl as *mut rt::c_void, copied_bytes);
        // Prepend kSentinel byte to the beginning of copied_bytes.
        // We have maximum 3 non-empty bytes at the beginning of copied_bytes for
        // group size 8.
        // Example:
        // old_ctrl = 012S012EEEE
        // before =   E012EEEE
        // after  =   SE012EEE
        copied_bytes = (copied_bytes << 8) ^ GROW_INTO_SINGLE_GROUP_SHUFFLE_CONTROL_BYTES_SENTINAL64;
        store64(new_ctrl.add(new_capacity) as *mut rt::c_void, copied_bytes);
        // Example for capacity 3:
        // old_ctrl = 012S012EEEE
        // After the first store:
        //           >!
        // new_ctrl = E012EEEE???????
        // After the second store:
        //                  >!
        // new_ctrl = E012EEESE012EEE
        return;
    }
    // Fill the second half of the main control bytes with kEmpty.
    // For small capacity that may write into mirrored control bytes.
    // It is fine as we will overwrite all the bytes later.
    rt::memset_inline(new_ctrl.add(half_width) as *mut rt::c_void, ctrl_t_::EMPTY as i32, half_width);
    // Fill the second half of the mirrored control bytes with kEmpty.
    rt::memset_inline(new_ctrl.add(new_capacity).add(half_width) as *mut rt::c_void, ctrl_t_::EMPTY as i32, half_width);
    // Copy the first half of the non-mirrored control bytes.
    store64(new_ctrl as *mut rt::c_void, copied_bytes);
    *new_ctrl.add(new_capacity) = ctrl_t_::SENTINEL;
    // Copy the first half of the mirrored control bytes.
    store64(new_ctrl.add(new_capacity).add(1) as *mut rt::c_void, copied_bytes);
    // Example for growth capacity 1->3:
    // old_ctrl =                  0S0EEEEEEEEEEEEEE
    // new_ctrl at the end =       E0ESE0EEEEEEEEEEEEE
    //                                    >!
    // new_ctrl after 1st memset = ????????EEEEEEEE???
    //                                       >!
    // new_ctrl after 2nd memset = ????????EEEEEEEEEEE
    //                            >!
    // new_ctrl after 1st store =  E0EEEEEEEEEEEEEEEEE
    // new_ctrl after kSentinel =  E0ESEEEEEEEEEEEEEEE
    //                                >!
    // new_ctrl after 2nd store =  E0ESE0EEEEEEEEEEEEE

    // Example for growth capacity 3->7:
    // old_ctrl =                  012S012EEEEEEEEEEEE
    // new_ctrl at the end =       E012EEESE012EEEEEEEEEEE
    //                                    >!
    // new_ctrl after 1st memset = ????????EEEEEEEE???????
    //                                           >!
    // new_ctrl after 2nd memset = ????????EEEEEEEEEEEEEEE
    //                            >!
    // new_ctrl after 1st store =  E012EEEEEEEEEEEEEEEEEEE
    // new_ctrl after kSentinel =  E012EEESEEEEEEEEEEEEEEE
    //                                >!
    // new_ctrl after 2nd store =  E012EEESE012EEEEEEEEEEE

    // Example for growth capacity 7->15:
    // old_ctrl =                  0123456S0123456EEEEEEEE
    // new_ctrl at the end =       E0123456EEEEEEESE0123456EEEEEEE
    //                                    >!
    // new_ctrl after 1st memset = ????????EEEEEEEE???????????????
    //                                                   >!
    // new_ctrl after 2nd memset = ????????EEEEEEEE???????EEEEEEEE
    //                            >!
    // new_ctrl after 1st store =  E0123456EEEEEEEE???????EEEEEEEE
    // new_ctrl after kSentinel =  E0123456EEEEEEES???????EEEEEEEE
    //                                            >!
    // new_ctrl after 2nd store =  E0123456EEEEEEESE0123456EEEEEEE
}

/// We change the sentinel byte to kEmpty before storing to both the start of
/// the new_ctrl, and past the end of the new_ctrl later for the new cloned
/// bytes. Note that this is faster than setting the sentinel byte to kEmpty
/// after the copy directly in new_ctrl because we are limited on store
/// bandwidth.
pub const EMPTY_XOR_SENTINEL: usize = (ctrl_t_::EMPTY as u8 as i32 ^ ctrl_t_::SENTINEL as u8 as i32) as usize;

/// Replacing blocked sentinel elements with kEmpty.
pub const ALL_BYTES_EMPTY_XOR_SENTINEL: usize =
    (ctrl_t_::EMPTY as u8 as i32 ^ ctrl_t_::SENTINEL as u8 as i32) as usize * 0x0101010101010101;

pub const GROW_INTO_SINGLE_GROUP_SHUFFLE_CONTROL_BYTES_SENTINAL64: usize = ctrl_t_::SENTINEL as u8 as usize;

/// Size of the buffer we allocate on stack for storing probed elements in
/// grow_to_next_capacity algorithm.
pub const PROBED_ELEMENTS_BUFFER_SIZE: usize = 512;

pub trait DecodeAndInsertImpl<ProbedItem>: Sized {
    unsafe fn decode_and_insert_impl(
        c: *mut CommonFields,
        policy: *const PolicyFunctions,
        start: *const ProbedItem,
        end: *const ProbedItem,
        old_slots: *mut rt::c_void,
    ) -> usize;
}

/// Decodes information about probed elements from contiguous memory.
/// Finds new position for each element and transfers it to the new slots.
/// Returns the total probe length.
#[inline(never)]
pub unsafe fn decode_and_insert_impl_probed_item4_bytes(
    c: *mut CommonFields,
    policy: *const PolicyFunctions,
    mut start: *const ProbedItemImpl32,
    end: *const ProbedItemImpl32,
    old_slots: *mut rt::c_void,
) -> usize {
    let new_ctrl = (*c).control();
    let slot_size = (*policy).slot_size as usize;
    let mut total_probe_length: usize = 0;
    while start < end {
        let old_index = (*start).source_offset() as usize;
        total_probe_length = total_probe_length.wrapping_add(transfer_slot_to_new_position(
            c,
            policy,
            new_ctrl,
            slot_address(old_slots, old_index, slot_size),
            (*start).h1() as usize,
            (*start).h2() as u8,
        ));
        start = start.add(1);
    }
    total_probe_length
}

#[inline(never)]
pub unsafe fn decode_and_insert_impl_probed_item16_bytes(
    c: *mut CommonFields,
    policy: *const PolicyFunctions,
    mut start: *const ProbedItemImpl122,
    end: *const ProbedItemImpl122,
    old_slots: *mut rt::c_void,
) -> usize {
    let new_ctrl = (*c).control();
    let slot_size = (*policy).slot_size as usize;
    let mut total_probe_length: usize = 0;
    while start < end {
        let old_index: usize = (*start).source_offset();
        total_probe_length = total_probe_length.wrapping_add(transfer_slot_to_new_position(
            c,
            policy,
            new_ctrl,
            slot_address(old_slots, old_index, slot_size),
            (*start).h1(),
            (*start).h2() as u8,
        ));
        start = start.add(1);
    }
    total_probe_length
}

#[inline(never)]
pub unsafe fn decode_and_insert_impl_probed_item8_bytes(
    c: *mut CommonFields,
    policy: *const PolicyFunctions,
    mut start: *const ProbedItemImpl64,
    end: *const ProbedItemImpl64,
    old_slots: *mut rt::c_void,
) -> usize {
    let new_ctrl = (*c).control();
    let slot_size = (*policy).slot_size as usize;
    let mut total_probe_length: usize = 0;
    while start < end {
        let old_index: usize = (*start).source_offset();
        total_probe_length = total_probe_length.wrapping_add(transfer_slot_to_new_position(
            c,
            policy,
            new_ctrl,
            slot_address(old_slots, old_index, slot_size),
            (*start).h1(),
            (*start).h2() as u8,
        ));
        start = start.add(1);
    }
    total_probe_length
}

impl DecodeAndInsertImpl<ProbedItemImpl32> for *mut CommonFields {
    #[inline(always)]
    unsafe fn decode_and_insert_impl(
        c: Self,
        policy: *const PolicyFunctions,
        start: *const ProbedItemImpl32,
        end: *const ProbedItemImpl32,
        old_slots: *mut rt::c_void,
    ) -> usize {
        decode_and_insert_impl_probed_item4_bytes(c, policy, start, end, old_slots)
    }
}

impl DecodeAndInsertImpl<ProbedItemImpl122> for *mut CommonFields {
    #[inline(always)]
    unsafe fn decode_and_insert_impl(
        c: Self,
        policy: *const PolicyFunctions,
        start: *const ProbedItemImpl122,
        end: *const ProbedItemImpl122,
        old_slots: *mut rt::c_void,
    ) -> usize {
        decode_and_insert_impl_probed_item16_bytes(c, policy, start, end, old_slots)
    }
}

impl DecodeAndInsertImpl<ProbedItemImpl64> for *mut CommonFields {
    #[inline(always)]
    unsafe fn decode_and_insert_impl(
        c: Self,
        policy: *const PolicyFunctions,
        start: *const ProbedItemImpl64,
        end: *const ProbedItemImpl64,
        old_slots: *mut rt::c_void,
    ) -> usize {
        decode_and_insert_impl_probed_item8_bytes(c, policy, start, end, old_slots)
    }
}

/// Sentinel value for the start of marked elements.
/// Signals that there are no marked elements.
pub const NO_MARKED_ELEMENTS_SENTINEL: usize = usize::MAX;

/// Process probed elements that did not fit into available buffers.
/// We marked them in control bytes as MARKED_FOR_SLOW_TRANSFER.
/// Hash recomputation and full probing is done here.
/// This use case should be extremely rare.
#[inline(never)]
pub unsafe fn process_probed_marked_elements(
    c: *mut CommonFields,
    policy: *const PolicyFunctions,
    old_ctrl: *mut ctrl_t,
    old_slots: *mut rt::c_void,
    start: usize,
) -> usize {
    let old_capacity = previous_capacity((*c).capacity());
    let slot_size = (*policy).slot_size as usize;
    let mut total_probe_length: usize = 0;
    let hash_fn = PolicyFunctions::hash_fn(policy, c);
    let hash_slot = (*policy).hash_slot;
    let seed = (*c).seed().seed();
    for old_index in start..old_capacity {
        if *old_ctrl.add(old_index) != ctrl_t_::MARKED_FOR_SLOW_TRANSFER {
            continue;
        }
        let src_slot = slot_address(old_slots, old_index, slot_size);
        let hash: usize = rt::known(hash_slot)(hash_fn, src_slot, seed);
        total_probe_length = total_probe_length.wrapping_add(transfer_slot_to_new_position(
            c,
            policy,
            (*c).control(),
            src_slot,
            hash,
            h2(hash),
        ));
    }
    total_probe_length
}

/// The largest old capacity for which it is guaranteed that all probed elements
/// fit in ProbedItemEncoder's local buffer.
/// For such tables, `encode_probed_element` is trivial.
pub const MAX_LOCAL_BUFFER_OLD_CAPACITY: usize = PROBED_ELEMENTS_BUFFER_SIZE / size_of::<ProbedItemImpl32>() - 1;

pub const MAX_LOCAL_BUFFER_NEW_CAPACITY: usize = 255;

const _: () = assert!(MAX_LOCAL_BUFFER_NEW_CAPACITY <= ProbedItemImpl32::MAX_NEW_CAPACITY as usize);

/// Initializes mirrored control bytes after
/// transfer_unprobed_elements_to_next_capacity.
pub unsafe fn initialize_mirrored_control_bytes(new_ctrl: *mut ctrl_t, new_capacity: usize) {
    rt::memcpy_inline(
        new_ctrl.add(new_capacity).add(1) as *mut rt::c_void,
        new_ctrl as *const rt::c_void,
        GroupSse2Impl::WIDTH - 1,
    );
    *new_ctrl.add(new_capacity) = ctrl_t_::SENTINEL;
}

/// Encodes probed elements into available memory.
/// At first, a local (on stack) buffer is used. The size of the buffer is
/// PROBED_ELEMENTS_BUFFER_SIZE bytes.
/// When the local buffer is full, we switch to `control` buffer. We are allowed
/// to overwrite `control` buffer till the `source_offset` byte. In case we have
/// no space in `control` buffer, we fallback to a naive algorithm for all the
/// rest of the probed elements. We mark elements as kSentinel in control bytes
/// and later process them fully. See ProcessMarkedElements for details. It
/// should be extremely rare.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProbedItemEncoder<ProbedItemType, const GUARANTEED_FIT_TO_BUFFER: bool, const N: usize> {
    pub common: *mut CommonFields,
    pub policy: *const PolicyFunctions,
    pub control: *mut ctrl_t,
    pub old_slots: *mut rt::c_void,
    pub new_capacity: usize,
    pub new_ctrl: *mut ctrl_t,
    pub new_slots: *mut rt::c_void,
    /// If local_buffer_full is false, then pos_/end_ are in the local buffer,
    /// otherwise, they're in the overflow buffer.
    pub pos: *mut ProbedItemType,
    pub end: *const rt::c_void,
    pub marked_elements_starting_position: usize,
    pub local_buffer_full: bool,
    pub buffer: [ProbedItemType; N],
}

pub type ProbedItemEncoderProbedItem4BytesNoGuaranteedFitToBuffer = ProbedItemEncoder<ProbedItemImpl32, false, 128>;

pub type ProbedItemEncoderProbedItem4BytesGuaranteedFitToBuffer = ProbedItemEncoder<ProbedItemImpl32, true, 128>;

pub type ProbedItemEncoderProbedItem16Bytes = ProbedItemEncoder<ProbedItemImpl122, false, 32>;

pub type ProbedItemEncoderProbedItem8Bytes = ProbedItemEncoder<ProbedItemImpl64, false, 64>;

impl<ProbedItemType: Copy, const GUARANTEED_FIT_TO_BUFFER: bool, const N: usize>
    ProbedItemEncoder<ProbedItemType, GUARANTEED_FIT_TO_BUFFER, N>
{
    #[inline]
    pub unsafe fn construct<const M: usize>(
        this: *mut Self,
        common: *mut CommonFields,
        policy: *const PolicyFunctions,
        control: *mut ctrl_t,
        old_slots: *mut rt::c_void,
        new_capacity: usize,
    ) {
        (*this).common = common;
        (*this).policy = policy;
        (*this).control = control;
        (*this).old_slots = old_slots;
        (*this).new_capacity = new_capacity;
        (*this).new_ctrl = (*common).control();
        (*this).new_slots = (*common).slot_array(new_capacity);
        (*this).pos = &raw mut (*this).buffer as *mut ProbedItemType;
        (*this).end = (&raw mut (*this).buffer as *mut ProbedItemType).add(M) as *const rt::c_void;
        (*this).marked_elements_starting_position = NO_MARKED_ELEMENTS_SENTINEL;
        (*this).local_buffer_full = false;
    }

    /// Transfers item to the first probe group if possible, otherwise encodes it
    /// into the best available location.
    #[inline]
    pub unsafe fn encode_probed_element(this: *mut Self, hash: usize, source_offset: usize)
    where
        Self: EncodeItem<ProbedItemType>,
        ProbedItemType: raw_hash_set_resize_impl::New,
    {
        let h1 = hash;
        let new_capacity = (*this).new_capacity;
        let old_capacity = previous_capacity(new_capacity);
        // Try to insert element into the first probe group.
        // new_ctrl is not yet fully initialized so we can't use regular search via
        // find_first_non_full.
        //
        // We can search in the first probe group only if it is located in already
        // initialized part of the table.
        if (h1 & old_capacity) < source_offset {
            let new_ctrl = (*this).new_ctrl;
            let offset = h1 & new_capacity;
            let new_g = GroupSse2Impl::new(new_ctrl.add(offset));
            let mask = new_g.mask_non_full();
            if mask.base.to_bool() {
                let new_index = offset.wrapping_add(mask.base.lowest_bit_set() as usize);
                *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                let slot_size = (*(*this).policy).slot_size as usize;
                let new_slot = slot_address((*this).new_slots, new_index, slot_size);
                let old_slot = slot_address((*this).old_slots, source_offset, slot_size);
                rt::known((*(*this).policy).transfer_n)((*this).common as *mut rt::c_void, new_slot, old_slot, 1);
                return;
            }
        }
        <Self as EncodeItem<ProbedItemType>>::encode_item(
            this,
            <ProbedItemType as raw_hash_set_resize_impl::New>::new(h2(hash), source_offset, h1),
        );
    }
}

impl<ProbedItemType: Copy, const N: usize> ProbedItemEncoder<ProbedItemType, false, N> {
    /// Decodes information about probed elements from all available sources.
    /// Finds new position for each element and transfers it to the new slots.
    /// Returns the total probe length.
    #[inline]
    pub unsafe fn decode_and_insert_to_table<const M: usize>(this: *const Self) -> usize
    where
        *mut CommonFields: DecodeAndInsertImpl<ProbedItemType>,
    {
        if (*this).pos as *const ProbedItemType == &raw const (*this).buffer as *const ProbedItemType {
            return 0;
        }
        let mut total_probe_length = <*mut CommonFields as DecodeAndInsertImpl<ProbedItemType>>::decode_and_insert_impl(
            (*this).common,
            (*this).policy,
            &raw const (*this).buffer as *const ProbedItemType,
            if (*this).local_buffer_full {
                (&raw const (*this).buffer as *const ProbedItemType).add(M)
            } else {
                (*this).pos
            },
            (*this).old_slots,
        );
        if !(*this).local_buffer_full {
            return total_probe_length;
        }
        total_probe_length = total_probe_length.wrapping_add(Self::decode_and_insert_to_table_overflow(this));
        total_probe_length
    }

    /// Encode item into the best available location.
    #[inline]
    pub unsafe fn encode_item(this: *mut Self, item: ProbedItemType)
    where
        Self: ProcessEncodeWithOverflow<ProbedItemType>,
    {
        if (*this).pos as *const rt::c_void >= (*this).end {
            <Self as ProcessEncodeWithOverflow<ProbedItemType>>::process_encode_with_overflow(this, item);
            return;
        }
        *(*this).pos = item;
        (*this).pos = (*this).pos.add(1);
    }

    #[inline]
    pub unsafe fn align_to_next_item(ptr: *mut rt::c_void) -> *mut ProbedItemType {
        align_up_to(ptr as usize, align_of::<ProbedItemType>()) as *mut ProbedItemType
    }

    #[inline]
    pub unsafe fn overflow_buffer_start(this: *const Self) -> *mut ProbedItemType {
        // We reuse GrowthInfo memory as well.
        Self::align_to_next_item(
            (*this).control.offset(
                (metadata_before_control_size(/* has_infoz= */ false, next_capacity(MAX_LOCAL_BUFFER_OLD_CAPACITY))
                    as isize)
                    .wrapping_neg(),
            ) as *mut rt::c_void,
        )
    }

    /// Decodes information about probed elements from control buffer and processes
    /// marked elements.
    /// Finds new position for each element and transfers it to the new slots.
    /// Returns the total probe length.
    #[inline(never)]
    pub unsafe fn decode_and_insert_to_table_overflow(this: *const Self) -> usize
    where
        *mut CommonFields: DecodeAndInsertImpl<ProbedItemType>,
    {
        let mut total_probe_length = <*mut CommonFields as DecodeAndInsertImpl<ProbedItemType>>::decode_and_insert_impl(
            (*this).common,
            (*this).policy,
            Self::overflow_buffer_start(this),
            (*this).pos,
            (*this).old_slots,
        );
        if (*this).marked_elements_starting_position == NO_MARKED_ELEMENTS_SENTINEL {
            return total_probe_length;
        }
        total_probe_length = total_probe_length.wrapping_add(process_probed_marked_elements(
            (*this).common,
            (*this).policy,
            (*this).control,
            (*this).old_slots,
            (*this).marked_elements_starting_position,
        ));
        total_probe_length
    }
}

impl ProbedItemEncoderProbedItem4BytesGuaranteedFitToBuffer {
    #[inline]
    pub unsafe fn decode_and_insert_to_table_probed_item4_bytes(this: *const Self) -> usize {
        if (*this).pos as *const ProbedItemImpl32 == &raw const (*this).buffer as *const ProbedItemImpl32 {
            return 0;
        }
        decode_and_insert_impl_probed_item4_bytes(
            (*this).common,
            (*this).policy,
            &raw const (*this).buffer as *const ProbedItemImpl32,
            (*this).pos,
            (*this).old_slots,
        )
    }

    #[inline]
    pub unsafe fn encode_item_probed_item4_bytes(this: *mut Self, item: ProbedItemImpl32) {
        *(*this).pos = item;
        (*this).pos = (*this).pos.add(1);
    }
}

impl ProbedItemEncoderProbedItem4BytesNoGuaranteedFitToBuffer {
    /// Encodes item when previously allocated buffer is full.
    /// At first that happens when local buffer is full.
    /// We switch from the local buffer to the control buffer.
    /// Every time this function is called, the available buffer is extended till
    /// `item.source_offset` byte in the control buffer.
    /// After the buffer is extended, this function wouldn't be called till the
    /// buffer is exhausted.
    ///
    /// If there's no space in the control buffer, we fallback to naive algorithm
    /// and mark probed elements as MARKED_FOR_SLOW_TRANSFER in the control buffer.
    /// In this case, we will call this function for every subsequent probed
    /// element.
    #[inline(never)]
    pub unsafe fn process_encode_with_overflow(this: *mut Self, item: ProbedItemImpl32) {
        if !(*this).local_buffer_full {
            (*this).local_buffer_full = true;
            (*this).pos = Self::overflow_buffer_start(this);
        }
        let source_offset = item.source_offset() as usize;
        // We are in fallback mode so we can't reuse control buffer anymore.
        // Probed elements are marked as MARKED_FOR_SLOW_TRANSFER in the control
        // buffer.
        if (*this).marked_elements_starting_position != NO_MARKED_ELEMENTS_SENTINEL {
            *(*this).control.add(source_offset) = ctrl_t_::MARKED_FOR_SLOW_TRANSFER;
            return;
        }
        // Refresh the end pointer to the new available position.
        // Invariant: if pos < end, then we have at least sizeof(ProbedItem) bytes
        // to write.
        (*this).end =
            (*this).control.add(source_offset).add(1).offset((size_of::<ProbedItemImpl32>() as isize).wrapping_neg())
                as *const rt::c_void;
        if ((*this).pos as *const rt::c_void) < (*this).end {
            *(*this).pos = item;
            (*this).pos = (*this).pos.add(1);
            return;
        }
        *(*this).control.add(source_offset) = ctrl_t_::MARKED_FOR_SLOW_TRANSFER;
        (*this).marked_elements_starting_position = source_offset;
        // Now we will always fall down to `ProcessEncodeWithOverflow`.
    }
}

impl ProbedItemEncoderProbedItem16Bytes {
    #[inline(never)]
    pub unsafe fn process_encode_with_overflow(this: *mut Self, item: ProbedItemImpl122) {
        if !(*this).local_buffer_full {
            (*this).local_buffer_full = true;
            (*this).pos = Self::overflow_buffer_start(this);
        }
        let source_offset: usize = item.source_offset();
        // We are in fallback mode so we can't reuse control buffer anymore.
        // Probed elements are marked as MARKED_FOR_SLOW_TRANSFER in the control
        // buffer.
        if (*this).marked_elements_starting_position != NO_MARKED_ELEMENTS_SENTINEL {
            *(*this).control.add(source_offset) = ctrl_t_::MARKED_FOR_SLOW_TRANSFER;
            return;
        }
        // Refresh the end pointer to the new available position.
        // Invariant: if pos < end, then we have at least sizeof(ProbedItem) bytes
        // to write.
        (*this).end =
            (*this).control.add(source_offset).add(1).offset((size_of::<ProbedItemImpl122>() as isize).wrapping_neg())
                as *const rt::c_void;
        if ((*this).pos as *const rt::c_void) < (*this).end {
            *(*this).pos = item;
            (*this).pos = (*this).pos.add(1);
            return;
        }
        *(*this).control.add(source_offset) = ctrl_t_::MARKED_FOR_SLOW_TRANSFER;
        (*this).marked_elements_starting_position = source_offset;
        // Now we will always fall down to `ProcessEncodeWithOverflow`.
    }

    pub const BUFFER_SIZE: usize = PROBED_ELEMENTS_BUFFER_SIZE / size_of::<ProbedItemImpl122>();
}

impl ProbedItemEncoderProbedItem8Bytes {
    #[inline(never)]
    pub unsafe fn process_encode_with_overflow(this: *mut Self, item: ProbedItemImpl64) {
        if !(*this).local_buffer_full {
            (*this).local_buffer_full = true;
            (*this).pos = Self::overflow_buffer_start(this);
        }
        let source_offset: usize = item.source_offset();
        // We are in fallback mode so we can't reuse control buffer anymore.
        // Probed elements are marked as MARKED_FOR_SLOW_TRANSFER in the control
        // buffer.
        if (*this).marked_elements_starting_position != NO_MARKED_ELEMENTS_SENTINEL {
            *(*this).control.add(source_offset) = ctrl_t_::MARKED_FOR_SLOW_TRANSFER;
            return;
        }
        // Refresh the end pointer to the new available position.
        // Invariant: if pos < end, then we have at least sizeof(ProbedItem) bytes
        // to write.
        (*this).end =
            (*this).control.add(source_offset).add(1).offset((size_of::<ProbedItemImpl64>() as isize).wrapping_neg())
                as *const rt::c_void;
        if ((*this).pos as *const rt::c_void) < (*this).end {
            *(*this).pos = item;
            (*this).pos = (*this).pos.add(1);
            return;
        }
        *(*this).control.add(source_offset) = ctrl_t_::MARKED_FOR_SLOW_TRANSFER;
        (*this).marked_elements_starting_position = source_offset;
        // Now we will always fall down to `ProcessEncodeWithOverflow`.
    }

    pub const BUFFER_SIZE: usize = PROBED_ELEMENTS_BUFFER_SIZE / size_of::<ProbedItemImpl64>();
}

pub const BUFFER_SIZE: usize = PROBED_ELEMENTS_BUFFER_SIZE / size_of::<ProbedItemImpl32>();

pub trait DecodeAndInsertToTable<const N: usize>: Sized {
    unsafe fn decode_and_insert_to_table(this: *const Self) -> usize;
}

impl<ProbedItemType: Copy, const N: usize, const M: usize> DecodeAndInsertToTable<M>
    for ProbedItemEncoder<ProbedItemType, false, N>
where
    *mut CommonFields: DecodeAndInsertImpl<ProbedItemType>,
{
    #[inline(always)]
    unsafe fn decode_and_insert_to_table(this: *const Self) -> usize {
        ProbedItemEncoder::<ProbedItemType, false, N>::decode_and_insert_to_table::<M>(this)
    }
}

impl DecodeAndInsertToTable<0> for ProbedItemEncoderProbedItem4BytesGuaranteedFitToBuffer {
    #[inline(always)]
    unsafe fn decode_and_insert_to_table(this: *const Self) -> usize {
        ProbedItemEncoderProbedItem4BytesGuaranteedFitToBuffer::decode_and_insert_to_table_probed_item4_bytes(this)
    }
}

pub trait EncodeItem<ProbedItemType>: Sized {
    unsafe fn encode_item(this: *mut Self, item: ProbedItemType);
}

impl<ProbedItemType: Copy, const N: usize> EncodeItem<ProbedItemType> for ProbedItemEncoder<ProbedItemType, false, N>
where
    Self: ProcessEncodeWithOverflow<ProbedItemType>,
{
    #[inline(always)]
    unsafe fn encode_item(this: *mut Self, item: ProbedItemType) {
        ProbedItemEncoder::<ProbedItemType, false, N>::encode_item(this, item)
    }
}

impl EncodeItem<ProbedItemImpl32> for ProbedItemEncoderProbedItem4BytesGuaranteedFitToBuffer {
    #[inline(always)]
    unsafe fn encode_item(this: *mut Self, item: ProbedItemImpl32) {
        ProbedItemEncoderProbedItem4BytesGuaranteedFitToBuffer::encode_item_probed_item4_bytes(this, item)
    }
}

pub trait ProcessEncodeWithOverflow<ProbedItemType>: Sized {
    unsafe fn process_encode_with_overflow(this: *mut Self, item: ProbedItemType);
}

impl ProcessEncodeWithOverflow<ProbedItemImpl32> for ProbedItemEncoderProbedItem4BytesNoGuaranteedFitToBuffer {
    #[inline(always)]
    unsafe fn process_encode_with_overflow(this: *mut Self, item: ProbedItemImpl32) {
        ProbedItemEncoderProbedItem4BytesNoGuaranteedFitToBuffer::process_encode_with_overflow(this, item)
    }
}

impl ProcessEncodeWithOverflow<ProbedItemImpl122> for ProbedItemEncoderProbedItem16Bytes {
    #[inline(always)]
    unsafe fn process_encode_with_overflow(this: *mut Self, item: ProbedItemImpl122) {
        ProbedItemEncoderProbedItem16Bytes::process_encode_with_overflow(this, item)
    }
}

impl ProcessEncodeWithOverflow<ProbedItemImpl64> for ProbedItemEncoderProbedItem8Bytes {
    #[inline(always)]
    unsafe fn process_encode_with_overflow(this: *mut Self, item: ProbedItemImpl64) {
        ProbedItemEncoderProbedItem8Bytes::process_encode_with_overflow(this, item)
    }
}

/// Grows to next capacity with specified encoder type.
/// Encoder is used to store probed elements that are processed later.
/// Different encoder is used depending on the capacity of the table.
/// Returns total probe length.
pub unsafe fn grow_to_next_capacity<T: Copy, const N: bool, const M: usize, const K: usize, const L: usize>(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    old_ctrl: *mut ctrl_t,
    old_slots: *mut rt::c_void,
    new_capacity: usize,
) -> usize
where
    GrowToNextCapacityClosure<ProbedItemEncoder<T, N, M>>: ToFn,
    ProbedItemEncoder<T, N, M>: DecodeAndInsertToTable<L>,
{
    rt::local!(ProbedItemEncoder<T, N, M>, encoder = ProbedItemEncoder::<T, N, M>::construct::<K>(common, policy, old_ctrl, old_slots, new_capacity));
    rt::known((*policy).transfer_unprobed_elements_to_next_capacity)(
        common,
        old_ctrl,
        encoder as *mut rt::c_void,
        old_slots,
        previous_capacity(new_capacity),
        <GrowToNextCapacityClosure<ProbedItemEncoder<T, N, M>> as ToFn>::to_fn(&GrowToNextCapacityClosure::<
            ProbedItemEncoder<T, N, M>,
        > {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    initialize_mirrored_control_bytes((*common).control(), new_capacity);
    <ProbedItemEncoder<T, N, M> as DecodeAndInsertToTable<L>>::decode_and_insert_to_table(encoder)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowToNextCapacityClosure<Encoder> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Encoder>,
}

impl GrowToNextCapacityClosure<ProbedItemEncoderProbedItem4BytesNoGuaranteedFitToBuffer> {
    #[inline]
    pub unsafe fn __invoke(probed_storage: *mut rt::c_void, hash: usize, source_offset: usize) {
        Self::call(std::ptr::null::<Self>(), probed_storage, hash, source_offset);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize)> { Some(Self::__invoke) }
}

impl GrowToNextCapacityClosure<ProbedItemEncoderProbedItem4BytesGuaranteedFitToBuffer> {
    #[inline]
    pub unsafe fn __invoke(probed_storage: *mut rt::c_void, hash: usize, source_offset: usize) {
        Self::call(std::ptr::null::<Self>(), probed_storage, hash, source_offset);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize)> { Some(Self::__invoke) }
}

impl GrowToNextCapacityClosure<ProbedItemEncoderProbedItem8Bytes> {
    #[inline]
    pub unsafe fn __invoke(probed_storage: *mut rt::c_void, hash: usize, source_offset: usize) {
        Self::call(std::ptr::null::<Self>(), probed_storage, hash, source_offset);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize)> { Some(Self::__invoke) }
}

impl GrowToNextCapacityClosure<ProbedItemEncoderProbedItem16Bytes> {
    #[inline]
    pub unsafe fn __invoke(probed_storage: *mut rt::c_void, hash: usize, source_offset: usize) {
        Self::call(std::ptr::null::<Self>(), probed_storage, hash, source_offset);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize)> { Some(Self::__invoke) }
}

impl<T: Copy, const N: bool, const M: usize> GrowToNextCapacityClosure<ProbedItemEncoder<T, N, M>> {
    #[inline]
    pub unsafe fn call(this: *const Self, probed_storage: *mut rt::c_void, hash: usize, source_offset: usize)
    where
        ProbedItemEncoder<T, N, M>: EncodeItem<T>,
        T: raw_hash_set_resize_impl::New,
    {
        let encoder_ptr = probed_storage as *mut ProbedItemEncoder<T, N, M>;
        ProbedItemEncoder::<T, N, M>::encode_probed_element(encoder_ptr, hash, source_offset);
    }
}

pub trait ToFn: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize)>;
}

impl ToFn for GrowToNextCapacityClosure<ProbedItemEncoderProbedItem8Bytes> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize)> {
        GrowToNextCapacityClosure::<ProbedItemEncoderProbedItem8Bytes>::to_fn(this)
    }
}

impl ToFn for GrowToNextCapacityClosure<ProbedItemEncoderProbedItem4BytesGuaranteedFitToBuffer> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize)> {
        GrowToNextCapacityClosure::<ProbedItemEncoderProbedItem4BytesGuaranteedFitToBuffer>::to_fn(this)
    }
}

impl ToFn for GrowToNextCapacityClosure<ProbedItemEncoderProbedItem16Bytes> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize)> {
        GrowToNextCapacityClosure::<ProbedItemEncoderProbedItem16Bytes>::to_fn(this)
    }
}

impl ToFn for GrowToNextCapacityClosure<ProbedItemEncoderProbedItem4BytesNoGuaranteedFitToBuffer> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize)> {
        GrowToNextCapacityClosure::<ProbedItemEncoderProbedItem4BytesNoGuaranteedFitToBuffer>::to_fn(this)
    }
}

/// Grows to next capacity for relatively small tables so that even if all
/// elements are probed, we don't need to overflow the local buffer.
/// Returns total probe length.
pub unsafe fn grow_to_next_capacity_that_fits_in_local_buffer(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    old_ctrl: *mut ctrl_t,
    old_slots: *mut rt::c_void,
    new_capacity: usize,
) -> usize {
    // kGuaranteedFitToBuffer=
    grow_to_next_capacity::<ProbedItemImpl32, true, 128, { BUFFER_SIZE }, 0>(
        common,
        policy,
        old_ctrl,
        old_slots,
        new_capacity,
    )
}

/// Grows to next capacity with different encodings. Returns total probe length.
/// These functions are useful to simplify profile analysis.
pub unsafe fn grow_to_next_capacity4_bytes_encoder(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    old_ctrl: *mut ctrl_t,
    old_slots: *mut rt::c_void,
    new_capacity: usize,
) -> usize {
    grow_to_next_capacity::<ProbedItemImpl32, false, 128, { BUFFER_SIZE }, { BUFFER_SIZE }>(
        common,
        policy,
        old_ctrl,
        old_slots,
        new_capacity,
    )
}

pub unsafe fn grow_to_next_capacity8_bytes_encoder(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    old_ctrl: *mut ctrl_t,
    old_slots: *mut rt::c_void,
    new_capacity: usize,
) -> usize {
    grow_to_next_capacity::<
        ProbedItemImpl64,
        false,
        64,
        { ProbedItemEncoderProbedItem8Bytes::BUFFER_SIZE },
        { ProbedItemEncoderProbedItem8Bytes::BUFFER_SIZE },
    >(common, policy, old_ctrl, old_slots, new_capacity)
}

pub unsafe fn grow_to_next_capacity16_bytes_encoder(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    old_ctrl: *mut ctrl_t,
    old_slots: *mut rt::c_void,
    new_capacity: usize,
) -> usize {
    grow_to_next_capacity::<
        ProbedItemImpl122,
        false,
        32,
        { ProbedItemEncoderProbedItem16Bytes::BUFFER_SIZE },
        { ProbedItemEncoderProbedItem16Bytes::BUFFER_SIZE },
    >(common, policy, old_ctrl, old_slots, new_capacity)
}

/// Grows to next capacity for tables with relatively large capacity so that we
/// can't guarantee that all probed elements fit in the local buffer. Returns
/// total probe length.
pub unsafe fn grow_to_next_capacity_overflow_local_buffer(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    old_ctrl: *mut ctrl_t,
    old_slots: *mut rt::c_void,
    new_capacity: usize,
) -> usize {
    if new_capacity <= ProbedItemImpl32::MAX_NEW_CAPACITY as usize {
        return grow_to_next_capacity4_bytes_encoder(common, policy, old_ctrl, old_slots, new_capacity);
    }
    if new_capacity <= ProbedItemImpl64::MAX_NEW_CAPACITY {
        return grow_to_next_capacity8_bytes_encoder(common, policy, old_ctrl, old_slots, new_capacity);
    }
    // 16 bytes encoding supports the maximum swisstable capacity.
    grow_to_next_capacity16_bytes_encoder(common, policy, old_ctrl, old_slots, new_capacity)
}

/// Dispatches to the appropriate `grow_to_next_capacity*` function based on the
/// capacity of the table. Returns total probe length.
#[inline(never)]
pub unsafe fn grow_to_next_capacity_dispatch(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    old_ctrl: *mut ctrl_t,
    old_slots: *mut rt::c_void,
    new_capacity: usize,
) -> usize {
    if new_capacity <= MAX_LOCAL_BUFFER_NEW_CAPACITY {
        grow_to_next_capacity_that_fits_in_local_buffer(common, policy, old_ctrl, old_slots, new_capacity)
    } else {
        grow_to_next_capacity_overflow_local_buffer(common, policy, old_ctrl, old_slots, new_capacity)
    }
}

pub unsafe fn increment_small_size_non_soo(common: *mut CommonFields, policy: *const AllocPolicy) {
    CommonFields::increment_size(common);
}

pub unsafe fn grow1_to3_and_prepare_insert(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    hasher: *mut rt::c_void,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
    has_infoz: bool,
    new_slots: *mut rt::c_void,
) -> *mut rt::c_void {
    // TODO(b/413062340): Refactor to reuse more code with
    // grow_soo_table_to_next_capacity_and_prepare_insert.
    // 1-element tables can't have any blocked elements.
    let old_capacity: usize = 1;
    let new_capacity: usize = 3;
    if !has_infoz {
        // When we're sampled, we already have a seed.
        CommonFields::generate_new_seed(common, /* has_infoz= */ false);
    }
    let new_hash: usize = rt::known(get_hash)(hasher, (*common).seed().seed());
    let new_h2 = h2(new_hash);
    let orig_hash: usize = rt::known((*policy).hash_slot)(
        PolicyFunctions::hash_fn(policy, common),
        (*common).single_non_soo_slot(),
        (*common).seed().seed(),
    );
    let offset = resize1_to3_new_offset(new_hash);
    let new_ctrl = (new_slots as *mut ctrl_t).offset((num_control_bytes(new_capacity) as isize).wrapping_neg());
    initialize_three_elements_control_bytes(h2(orig_hash), new_h2, offset, new_ctrl);
    // Read `old_slots` and `slot_size` after the hash calls to avoid keeping
    // them live across indirect calls.
    let old_slots = (*common).single_non_soo_slot();
    // old_slots == old_ctrl in case of capacity == 1.
    let old_ctrl = old_slots as *mut ctrl_t;
    CommonFields::set_control(common, new_ctrl);
    let slot_size = (*policy).slot_size as usize;
    let old_element_target = next_slot(new_slots, slot_size, 1);
    // Compute `new_element_target_slot` before `transfer_n` to free up registers
    // of `new_slots` and `offset`.
    let new_element_target_slot = slot_address(new_slots, offset, slot_size);
    rt::known((*policy).transfer_n)(common as *mut rt::c_void, old_element_target, old_slots, 1);
    // Group `common` updates together so `inline_data` is modified in a single
    // load-store sequence.
    CommonFields::set_capacity_usize(common, new_capacity);
    CommonFields::init_growth_left_no_deleted(common, new_capacity - 2, new_capacity);
    prepare_insert_common(common);
    if has_infoz {
        report_single_group_table_growth_to_infoz(common, old_ctrl, new_hash);
    }
    // Deallocate after `report_single_group_table_growth_to_infoz`, because it reads
    // infoz from old_ctrl.
    dealloc_backing_array_impl_with_capacity(
        common,
        (*policy).alloc_policy,
        old_capacity,
        old_ctrl,
        slot_size,
        has_infoz,
        /* blocked_element_count= */ 0,
    );
    new_element_target_slot
}

/// Grows to next capacity and prepares insert for the given new_hash.
/// Returns the offset of the new element.
pub unsafe fn grow_to_next_capacity_and_prepare_insert(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    new_hash: usize,
    old_capacity: usize,
) -> *mut rt::c_void {
    let new_capacity = next_capacity(old_capacity);
    let slot_size = (*policy).slot_size as usize;
    let alloc_policy = (*policy).alloc_policy;
    let BackingArrayPtrs { ctrl: new_ctrl, slots: new_slots } = alloc_backing_array_usize(
        common,
        alloc_policy,
        new_capacity,
        slot_size,
        (*common).has_infoz(),
        /* blocked_element_count= */ 0,
    );
    // Read old `common` fields after `alloc_backing_array` to avoid spilling them
    // across the call.
    let old_ctrl = (*common).control();
    let old_slots = (*common).slot_array(old_capacity);
    let old_blocked_element_count = (*common).blocked_element_count();
    let old_size = (*common).size();
    // Group all `common` updates together so `inline_data` is modified in a
    // single load-store sequence.
    CommonFields::set_capacity_usize(common, new_capacity);
    CommonFields::set_blocked_element_count_to_zero(common);
    CommonFields::set_control(common, new_ctrl);
    prepare_insert_common(common);
    reset_growth_left(new_capacity, old_size.wrapping_add(1), common);
    let new_h2 = h2(new_hash);
    let mut total_probe_length: usize = 0;
    let find_info: FindInfo;
    if is_single_group(new_capacity) {
        grow_into_single_group_shuffle_control_bytes(
            old_ctrl,
            old_capacity,
            old_blocked_element_count,
            new_ctrl,
            new_capacity,
        );
        // We put the new element either at the beginning or at the end of the
        // table with approximately equal probability.
        let offset: usize = if (new_hash & 1) != 0 { 0 } else { new_capacity.wrapping_sub(1) };
        set_ctrl_in_single_group_table_u8(*common, new_capacity, new_ctrl, offset, new_h2, slot_size);
        find_info = FindInfo { offset, probe_length: 0 };
        // Single group tables have all slots full on resize. So we can transfer
        // all slots without checking the control bytes.
        let target = next_slot(new_slots, slot_size, 1);
        rt::known((*policy).transfer_n)(common as *mut rt::c_void, target, old_slots, old_size);
    } else {
        total_probe_length = grow_to_next_capacity_dispatch(common, policy, old_ctrl, old_slots, new_capacity);
        find_info = find_first_non_full(new_capacity, new_ctrl, new_hash);
        set_ctrl_u8(*common, new_capacity, new_ctrl, find_info.offset, new_h2, slot_size);
    }
    // Reload `has_infoz` to avoid spilling across the indirect call.
    let has_infoz = (*common).has_infoz();
    if has_infoz {
        report_growth_to_infoz(common, old_ctrl, new_hash, total_probe_length, find_info.probe_length);
    }
    // Deallocate after `report_growth_to_infoz`, because it reads infoz from
    // old_ctrl.
    dealloc_backing_array_impl_with_capacity(
        common,
        alloc_policy,
        old_capacity,
        old_ctrl,
        slot_size,
        has_infoz,
        old_blocked_element_count,
    );
    slot_address(new_slots, find_info.offset, slot_size)
}

impl RawHashSetLayout {
    /// Creates a layout for a small non-SOO table growing from capacity
    /// 0 -> 1 (`size == 0`) or 1 -> 3 (`size == 1`).
    pub unsafe fn create_for_small_non_soo_growth(
        size: usize,
        slot_size: usize,
        slot_align_mask: usize,
        has_infoz: bool,
    ) -> Self {
        // Since `growth_info_size_for_capacity` is 0 for capacities 1 and 3, compute
        // `metadata_size` directly without `metadata_before_control_size` to avoid its
        // `ABSL_PREDICT_FALSE(has_infoz)` branch and allow a branchless shift.
        let metadata_size: usize =
            (if has_infoz { size_of::<HashtablezInfoHandle>() + size_of::<usize>() } else { 0usize })
                .wrapping_add(num_generation_bytes());
        let num_control_bytes = size.wrapping_mul(self::num_control_bytes(3));
        let new_capacity = next_capacity(size);
        let slots_size = new_capacity.wrapping_mul(slot_size);
        let mut layout = Self::new(uninitialized_tag_t { _empty: 0 });
        layout.slot_offset = align_up_to_mask(metadata_size.wrapping_add(num_control_bytes), slot_align_mask);
        layout.control_offset = layout.slot_offset.wrapping_sub(num_control_bytes);
        layout.generation_offset = layout.control_offset.wrapping_sub(num_generation_bytes());
        layout.alloc_size = layout.slot_offset.wrapping_add(slots_size);
        layout
    }
}

/// PrepareInsert for small tables (is_small()==true).
/// Returns the new slot.
/// Hash is only computed if the table is sampled or grew to large size
/// (is_small()==false).
pub unsafe fn prepare_insert_small_non_soo(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    hasher: *mut rt::c_void,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
) -> *mut rt::c_void {
    let is_empty = (*common).empty_when_small();
    if (*common).capacity() == 1 && is_empty {
        increment_small_size_non_soo(common, (*policy).alloc_policy);
        // Compute before `RecordInsertMissCold` to avoid reloading `control`.
        let res = (*common).single_non_soo_slot();
        // Call NOINLINE function to move infoz instructions out of line.
        if (*common).has_infoz() {
            report_insert_miss_to_infoz_and_compute_hash(common, /* probe_length= */ 0, hasher, get_hash);
        }
        return res;
    }
    let size = if is_empty { 0i32 } else { 1i32 } as usize;
    let slot_size = (*policy).slot_size as usize;
    let alloc_policy = (*policy).alloc_policy;
    let slot_align_mask = (*alloc_policy).base.slot_align_mask as usize;
    let has_infoz: bool = if is_empty {
        (*alloc_policy).base.is_hashtablez_enabled() && should_sample_next_table()
    } else {
        (*common).has_infoz()
    };
    let new_slots = alloc_backing_array(
        common,
        alloc_policy,
        &RawHashSetLayout::create_for_small_non_soo_growth(size, slot_size, slot_align_mask, has_infoz),
    )
    .slots;
    if is_empty {
        // Growing from 0 to 1 capacity.
        let new_capacity: usize = 1;
        CommonFields::set_capacity_usize(common, new_capacity);
        CommonFields::set_control(common, new_slots as *mut ctrl_t);
        prepare_insert_common(common);
        if has_infoz {
            report_single_element_table_growth_to_infoz_and_force_sample(common, alloc_policy, hasher, get_hash);
        }
        return new_slots;
    }
    grow1_to3_and_prepare_insert(common, policy, hasher, get_hash, has_infoz, new_slots)
}

#[inline(never)]
#[cold]
pub unsafe fn rehash_or_grow_to_next_capacity_and_prepare_insert(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    new_hash: usize,
    cap: usize,
) -> *mut rt::c_void {
    // Do these calculations in 64-bit to avoid overflow.
    if (*common).size().wrapping_mul(32) <= cap.wrapping_sub(MAX_BLOCKED_ELEMENTS_FOR_LARGE_TABLES).wrapping_mul(25) {
        // Squash DELETED without growing if there is enough capacity.
        //
        // Rehash in place if the current size is <= 25/32 of capacity.
        // Rationale for such a high factor: 1) DropDeletesWithoutResize() is
        // faster than resize, and 2) it takes quite a bit of work to add
        // tombstones.  In the worst case, seems to take approximately 4
        // insert/erase pairs to create a single tombstone and so if we are
        // rehashing because of tombstones, we can afford to rehash-in-place as
        // long as we are reclaiming at least 1/8 the capacity without doing more
        // than 2X the work.  (Where "work" is defined to be size() for rehashing
        // or rehashing in place, and 1 for an insert or erase.)  But rehashing in
        // place is faster per operation than inserting or even doubling the size
        // of the table, so we actually afford to reclaim even less space from a
        // resize-in-place.  The decision is to rehash in place if we can reclaim
        // at about 1/8th of the usable capacity (specifically 3/28 of the
        // capacity) which means that the total cost of rehashing will be a small
        // fraction of the total work.
        //
        // Here is output of an experiment using the BM_CacheInSteadyState
        // benchmark running the old case (where we rehash-in-place only if we can
        // reclaim at least 7/16*capacity) vs. this code (which rehashes in place
        // if we can recover 3/32*capacity).
        //
        // Note that although in the worst-case number of rehashes jumped up from
        // 15 to 190, but the number of operations per second is almost the same.
        //
        // Abridged output of running BM_CacheInSteadyState benchmark from
        // raw_hash_set_benchmark.   N is the number of insert/erase operations.
        //
        //      | OLD (recover >= 7/16        | NEW (recover >= 3/32)
        // size |    N/s LoadFactor NRehashes |    N/s LoadFactor NRehashes
        //  448 | 145284       0.44        18 | 140118       0.44        19
        //  493 | 152546       0.24        11 | 151417       0.48        28
        //  538 | 151439       0.26        11 | 151152       0.53        38
        //  583 | 151765       0.28        11 | 150572       0.57        50
        //  628 | 150241       0.31        11 | 150853       0.61        66
        //  672 | 149602       0.33        12 | 150110       0.66        90
        //  717 | 149998       0.35        12 | 149531       0.70       129
        //  762 | 149836       0.37        13 | 148559       0.74       190
        //  807 | 149736       0.39        14 | 151107       0.39        14
        //  852 | 150204       0.42        15 | 151019       0.42        15
        drop_deletes_without_resize_and_prepare_insert(common, policy, new_hash, cap)
    } else {
        // Otherwise grow the container.
        grow_to_next_capacity_and_prepare_insert(common, policy, new_hash, cap)
    }
}

/// Slow path for prepare_insert_large that is called when the table has deleted
/// slots or need to be resized or rehashed.
#[inline(never)]
pub unsafe fn prepare_insert_large_slow(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    hash: usize,
) -> *mut rt::c_void {
    let cap = (*common).capacity();
    let growth_info_lower_bound = CommonFields::rebalance_growth_left_lower_bound(common, cap);
    if growth_info_lower_bound.has_no_growth_left_and_no_deleted() {
        // Table without deleted slots (>95% cases) that needs to be resized.
        return grow_to_next_capacity_and_prepare_insert(common, policy, hash, cap);
    }
    if growth_info_lower_bound.has_no_growth_left_and_have_deleted() {
        // Table with deleted slots that needs to be rehashed or resized.
        return rehash_or_grow_to_next_capacity_and_prepare_insert(common, policy, hash, cap);
    }
    // Covers two cases:
    // 1. Table with deleted slots that has space for the inserting element.
    // 2. Table without deleted slots that has space and GrowthInfoView was
    //    rebalanced.
    let slot_size = (*policy).slot_size as usize;
    let ctrl = (*common).control();
    let target = find_first_non_full(cap, ctrl, hash);
    // Read `ctrl` before `prepare_insert_common` so `common` updates coalesce.
    CommonFields::overwrite_control_as_full(common, *ctrl.add(target.offset));
    prepare_insert_common(common);
    // Compute before `set_ctrl*` to avoid reloading `control`.
    let res = slot_address((*common).slot_array(cap), target.offset, slot_size);
    set_ctrl_u8(*common, cap, ctrl, target.offset, h2(hash), slot_size);
    if (*common).has_infoz() {
        report_insert_miss_to_infoz(common, target.probe_length, hash);
    }
    res
}

/// Resizes empty non-allocated SOO table to next_capacity(soo_capacity()),
/// forces the table to be sampled and prepares the insert.
/// SOO tables need to switch from SOO to heap in order to store the infoz.
/// Requires:
///   1. `c.capacity() == SooCapacity()`.
///   2. `c.empty()`.
#[inline(never)]
pub unsafe fn grow_empty_soo_table_to_next_capacity_force_sampling_and_prepare_insert(
    common: *mut CommonFields,
    policy: *const AllocPolicy,
    hasher: *mut rt::c_void,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
) -> *mut rt::c_void {
    let new_capacity: usize = 3;
    resize_empty_non_allocated_table_impl(
        common,
        policy,
        new_capacity,
        /* blocked_element_count= */ 0,
        /* force_infoz= */ true,
    );
    prepare_insert_common(common);
    CommonFields::overwrite_empty_as_full(common);
    let new_hash: usize = rt::known(get_hash)(hasher, (*common).seed().seed());
    let slot_size = (*policy).base.slot_size as usize;
    // Compute before `set_ctrl*` to avoid reloading `control`.
    let res = slot_address((*common).slot_array(new_capacity), soo_slot_index(), slot_size);
    set_ctrl_in_single_group_table_u8(
        *common,
        new_capacity,
        (*common).control(),
        soo_slot_index(),
        h2(new_hash),
        slot_size,
    );
    if (*common).has_infoz() {
        report_insert_miss_to_infoz(common, /* probe_length= */ 0, new_hash);
    }
    res
}

/// Returns the number of elements to block for the given capacity and reserved
/// size.
pub unsafe fn blocked_element_count_for_reserved_table(capacity: usize, reserved_size: usize) -> usize {
    if !is_capacity_valid_for_blocked_elements(capacity) {
        return 0;
    }
    let blocked_elements = capacity_to_growth(capacity).wrapping_sub(reserved_size);
    if is_single_group(capacity) {
        // Single group tables never probes, so we can block all the slots.
        return blocked_elements;
    }
    blocked_elements.min(MAX_BLOCKED_ELEMENTS_FOR_LARGE_TABLES)
}

/// Resizes empty non-allocated table to the capacity to fit new_size elements.
/// Requires:
///   1. `c.capacity() == policy.soo_capacity()`.
///   2. `c.empty()`.
///   3. `new_size > policy.soo_capacity()`.
/// The table will be attempted to be sampled.
pub unsafe fn reserve_empty_non_allocated_table_to_fit_new_size(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    new_size: usize,
) {
    let new_capacity = size_to_capacity(new_size);
    resize_empty_non_allocated_table_impl(
        common,
        (*policy).alloc_policy,
        new_capacity,
        blocked_element_count_for_reserved_table(new_capacity, new_size),
        /* force_infoz= */ false,
    );
    // This is after resize, to ensure that we have completed the allocation
    // and have potentially sampled the hashtable.
    HashtablezInfoHandle::record_reservation(&mut CommonFields::infoz(common), new_size);
}

/// Type erased version of raw_hash_set::reserve for tables that have an
/// allocated backing array.
///
/// Requires:
///   1. `c.capacity() > policy.soo_capacity()` OR `!c.empty()`.
/// Reserving already allocated tables is considered to be a rare case.
#[inline(never)]
pub unsafe fn reserve_allocated_table(common: *mut CommonFields, policy: *const PolicyFunctions, new_size: usize) {
    let new_capacity = size_to_capacity(new_size);
    // TODO(b/382423690): consider using grow_to_next_capacity, when applicable.
    resize_table_with_seed_change_impl(common, policy, new_capacity, /* force_sample_soo= */ false);
    HashtablezInfoHandle::record_reservation(&mut CommonFields::infoz(common), new_size);
}

/// Grows a full SOO table to the next capacity and forces it to be sampled. SOO
/// tables need to switch from SOO to heap in order to store the infoz. No-op if
/// sampling is disabled or not possible.
pub unsafe fn grow_full_soo_table_to_next_capacity_force_sampling(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
) {
    resize_table_with_seed_change_impl(
        common,
        policy,
        next_capacity(soo_capacity()),
        /* force_sample_soo= */ true,
    );
}

/// Resizes table with allocated slots and change the table seed.
/// Tables with SOO enabled must have capacity > policy.soo_capacity.
/// No sampling will be performed since table is already allocated.
pub unsafe fn resize_allocated_table_with_seed_change(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    new_capacity: usize,
) {
    resize_table_with_seed_change_impl(common, policy, new_capacity, /* force_sample_soo= */ false);
}

/// Resizes SOO table to the next_capacity(soo_capacity()) and prepares insert for
/// the given new_hash. Returns the new slot.
/// All possible template combinations are defined in cc file to improve
/// compilation time.
/// Resizes a full SOO table to the next_capacity(soo_capacity()).
pub unsafe fn grow_soo_table_to_next_capacity_and_prepare_insert_0(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    hasher: *mut rt::c_void,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
    force_sampling: bool,
) -> *mut rt::c_void {
    if force_sampling {
        // The table is empty, it is only used for forced sampling of SOO tables.
        return grow_empty_soo_table_to_next_capacity_force_sampling_and_prepare_insert(
            common,
            (*policy).alloc_policy,
            hasher,
            get_hash,
        );
    }
    // Generate the seed and compute hashes before `alloc_backing_array` so
    // `hasher`, `get_hash`, and `new_ctrl`/`new_slots` do not need to be spilled
    // across calls.
    CommonFields::generate_new_seed(common, /* has_infoz= */ false);
    let new_hash: usize = rt::known(get_hash)(hasher, (*common).seed().seed());
    let soo_slot_h2 = h2(rt::known((*policy).hash_slot)(
        PolicyFunctions::hash_fn(policy, common),
        CommonFields::soo_data_mut(common),
        (*common).seed().seed(),
    ));
    // Since the table is not empty, it will not be sampled.
    // The decision to sample was already made during the first insertion.
    //
    // We do not set control and slots in CommonFields yet to avoid overriding
    // SOO data.
    let alloc_policy = (*policy).alloc_policy;
    let slot_size = (*policy).slot_size as usize;
    let BackingArrayPtrs { ctrl: new_ctrl, slots: new_slots } = alloc_backing_array_usize(
        common,
        alloc_policy,
        GROW_SOO_TABLE_TO_NEXT_CAPACITY_AND_PREPARE_INSERT_NEW_CAPACITY,
        slot_size,
        /* has_infoz= */ false,
        /* blocked_element_count= */ 0,
    );
    // Group `common` updates together after `alloc_backing_array` so `inline_data`
    // is modified in a single load-store sequence.
    CommonFields::set_capacity_usize(common, GROW_SOO_TABLE_TO_NEXT_CAPACITY_AND_PREPARE_INSERT_NEW_CAPACITY);
    CommonFields::init_growth_left_no_deleted(
        common,
        GROW_SOO_TABLE_TO_NEXT_CAPACITY_AND_PREPARE_INSERT_NEW_CAPACITY - 2,
        GROW_SOO_TABLE_TO_NEXT_CAPACITY_AND_PREPARE_INSERT_NEW_CAPACITY,
    );
    prepare_insert_common(common);
    let offset = resize1_to3_new_offset(new_hash);
    initialize_three_elements_control_bytes(soo_slot_h2, h2(new_hash), offset, new_ctrl);
    let target_slot = slot_address(new_slots, soo_slot_index(), slot_size);
    let new_slot = slot_address(new_slots, offset, slot_size);
    rt::known((*policy).transfer_n)(common as *mut rt::c_void, target_slot, CommonFields::soo_data_mut(common), 1);
    CommonFields::set_control(common, new_ctrl);
    // Full SOO table couldn't be sampled. If SOO table is sampled, it would
    // have been resized to the next capacity.
    new_slot
}

pub unsafe fn grow_soo_table_to_next_capacity_and_prepare_insert<const SOO_SLOT_MEMCPY_SIZE: usize>(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    hasher: *mut rt::c_void,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
    force_sampling: bool,
) -> *mut rt::c_void {
    if force_sampling {
        // The table is empty, it is only used for forced sampling of SOO tables.
        return grow_empty_soo_table_to_next_capacity_force_sampling_and_prepare_insert(
            common,
            (*policy).alloc_policy,
            hasher,
            get_hash,
        );
    }
    // Generate the seed and compute hashes before `alloc_backing_array` so
    // `hasher`, `get_hash`, and `new_ctrl`/`new_slots` do not need to be spilled
    // across calls.
    CommonFields::generate_new_seed(common, /* has_infoz= */ false);
    let new_hash: usize = rt::known(get_hash)(hasher, (*common).seed().seed());
    let soo_slot_h2 = h2(rt::known((*policy).hash_slot)(
        PolicyFunctions::hash_fn(policy, common),
        CommonFields::soo_data_mut(common),
        (*common).seed().seed(),
    ));
    // Since the table is not empty, it will not be sampled.
    // The decision to sample was already made during the first insertion.
    //
    // We do not set control and slots in CommonFields yet to avoid overriding
    // SOO data.
    let alloc_policy = (*policy).alloc_policy;
    let slot_size = (*policy).slot_size as usize;
    let BackingArrayPtrs { ctrl: new_ctrl, slots: new_slots } = alloc_backing_array_usize(
        common,
        alloc_policy,
        GROW_SOO_TABLE_TO_NEXT_CAPACITY_AND_PREPARE_INSERT_NEW_CAPACITY,
        slot_size,
        /* has_infoz= */ false,
        /* blocked_element_count= */ 0,
    );
    // Group `common` updates together after `alloc_backing_array` so `inline_data`
    // is modified in a single load-store sequence.
    CommonFields::set_capacity_usize(common, GROW_SOO_TABLE_TO_NEXT_CAPACITY_AND_PREPARE_INSERT_NEW_CAPACITY);
    CommonFields::init_growth_left_no_deleted(
        common,
        GROW_SOO_TABLE_TO_NEXT_CAPACITY_AND_PREPARE_INSERT_NEW_CAPACITY - 2,
        GROW_SOO_TABLE_TO_NEXT_CAPACITY_AND_PREPARE_INSERT_NEW_CAPACITY,
    );
    prepare_insert_common(common);
    let offset = resize1_to3_new_offset(new_hash);
    initialize_three_elements_control_bytes(soo_slot_h2, h2(new_hash), offset, new_ctrl);
    let target_slot = slot_address(new_slots, soo_slot_index(), slot_size);
    let new_slot = slot_address(new_slots, offset, slot_size);
    // Target slot is placed at index 1, but capacity is at
    // minimum 3. So we are allowed to copy at least twice as much
    // memory.
    rt::memcpy_inline(target_slot, CommonFields::soo_data_mut(common), SOO_SLOT_MEMCPY_SIZE);
    CommonFields::set_control(common, new_ctrl);
    // Full SOO table couldn't be sampled. If SOO table is sampled, it would
    // have been resized to the next capacity.
    new_slot
}

pub const GROW_SOO_TABLE_TO_NEXT_CAPACITY_AND_PREPARE_INSERT_NEW_CAPACITY: usize = 3;

/// Type erased version of raw_hash_set::rehash.
/// Requires: `n <= MaxValidCapacity()`.
pub unsafe fn rehash(common: *mut CommonFields, policy: *const PolicyFunctions, n: usize) {
    let cap = (*common).capacity();
    // `alloc_policy` is read at each use (rather than once at the top) so that
    // `policy` stays in its argument register for the calls that need it.
    let clear_backing_array = RehashClosure { common, policy };
    let slot_size = (*policy).slot_size as usize;
    let soo_capacity = (*(*policy).alloc_policy).base.soo_capacity() as usize;
    if n == 0 {
        if cap <= soo_capacity {
            return;
        }
        if (*common).empty() {
            RehashClosure::call(&raw const clear_backing_array);
            return;
        }
        if (*common).size() <= soo_capacity {
            // When the table is already sampled, we keep it sampled.
            if (*common).has_infoz() {
                if cap > INITIAL_SAMPLED_CAPACITY {
                    resize_allocated_table_with_seed_change(common, policy, INITIAL_SAMPLED_CAPACITY);
                }
                // This asserts that we didn't lose sampling coverage in `resize`.
                return;
            }
            // Reducing from large capacity to SOO.
            let mut tmp_slot = rt::room!(HeapOrSoo);
            let begin_offset = find_first_full_slot(0, cap, (*common).control());
            rt::known((*policy).transfer_n)(
                common as *mut rt::c_void,
                &raw mut tmp_slot as *mut rt::c_void,
                slot_address((*common).slot_array(cap), begin_offset, slot_size),
                1,
            );
            RehashClosure::call(&raw const clear_backing_array);
            rt::known((*policy).transfer_n)(
                common as *mut rt::c_void,
                CommonFields::soo_data_mut(common),
                &raw mut tmp_slot as *mut rt::c_void,
                1,
            );
            CommonFields::set_full_soo(common);
            return;
        }
    }
    // bitor is a faster way of doing `max` here. We will round up to the next
    // power-of-2-minus-1, so bitor is good enough.
    let new_capacity = normalize_capacity(n | size_to_capacity((*common).size()));
    // n == 0 unconditionally rehashes as per the standard.
    if n == 0 || new_capacity > cap {
        if cap == soo_capacity && (*common).empty() {
            resize_empty_non_allocated_table_impl(
                common,
                (*policy).alloc_policy,
                new_capacity,
                /* blocked_element_count= */ 0,
                /* force_infoz= */ false,
            );
        } else {
            resize_table_with_seed_change_impl(common, policy, new_capacity, /* force_sample_soo= */ false);
        }
        // This is after resize, to ensure that we have completed the allocation
        // and have potentially sampled the hashtable.
        HashtablezInfoHandle::record_reservation(&mut CommonFields::infoz(common), n);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RehashClosure {
    pub common: *mut CommonFields,
    pub policy: *const PolicyFunctions,
}

impl RehashClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        clear_backing_array_no_reuse((*this).common, (*(*this).policy).alloc_policy);
    }
}

pub const INITIAL_SAMPLED_CAPACITY: usize = 3;

/// Type erased version of copy constructor.
pub unsafe fn copy(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    other: *const CommonFields,
    mut copy_fn: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, *const rt::c_void)>,
) {
    let size = (*other).size();
    if size == 0 {
        return;
    }
    let alloc_policy = (*policy).alloc_policy;
    let soo_capacity = (*alloc_policy).base.soo_capacity() as usize;
    let slot_size = (*policy).slot_size as usize;
    let soo_enabled = (*alloc_policy).base.soo_enabled;
    if size == 1 {
        if soo_enabled {
            CommonFields::set_full_soo(common);
        } else {
            reserve_empty_non_allocated_table_to_fit_new_size(common, policy, 1);
            increment_small_size_non_soo(common, alloc_policy);
        }
        let other_capacity = (*other).capacity();
        let other_slot: *const rt::c_void = if other_capacity <= soo_capacity {
            CommonFields::soo_data(other)
        } else {
            if is_small_capacity(other_capacity) {
                (*other).single_non_soo_slot()
            } else {
                slot_address(
                    (*other).slot_array(other_capacity),
                    find_first_full_slot(0, other_capacity, (*other).control()),
                    slot_size,
                )
            }
        };
        // kSooEnabled=
        rt::known(copy_fn)(
            common as *mut rt::c_void,
            if soo_enabled { CommonFields::soo_data_mut(common) } else { single_slot_address_no_soo_enabled(common) },
            other_slot,
        );
        if soo_enabled {
            if (*alloc_policy).base.is_hashtablez_enabled() && should_sample_next_table() {
                grow_full_soo_table_to_next_capacity_force_sampling(common, policy);
            }
        } else {
            HashtablezInfoHandle::record_storage_changed(&mut CommonFields::infoz(common), 1, 1);
        }
        return;
    }
    reserve_table_to_fit_new_size(common, policy, size);
    let blocked_element_count = (*common).blocked_element_count();
    let mut infoz = CommonFields::infoz(common);
    let cap = (*common).capacity();
    let mut offset = cap;
    let mut hash_fn = PolicyFunctions::hash_fn(policy, common);
    let mut hasher = (*policy).hash_slot;
    let seed = (*common).seed().seed();
    let mut target_slot_array = (*common).slot_array(cap);
    iterate_over_full_slots_impl::<CopyClosure>(
        *other,
        slot_size,
        CopyClosure {
            hasher: &raw mut hasher,
            hash_fn: &raw mut hash_fn,
            seed: &raw const seed,
            common,
            cap: &raw const cap,
            offset: &raw mut offset,
            slot_size: &raw const slot_size,
            infoz: &raw mut infoz,
            copy_fn: &raw mut copy_fn,
            target_slot_array: &raw mut target_slot_array,
        },
    );
    CommonFields::increment_size_with_n(common, size);
    reset_growth_left(cap, size.wrapping_add(blocked_element_count), common);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyClosure {
    pub hasher: *mut Option<unsafe fn(*const rt::c_void, *mut rt::c_void, usize) -> usize>,
    pub hash_fn: *mut *const rt::c_void,
    pub seed: *const usize,
    pub common: *mut CommonFields,
    pub cap: *const usize,
    pub offset: *mut usize,
    pub slot_size: *const usize,
    pub infoz: *mut HashtablezInfoHandle,
    pub copy_fn: *mut Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, *const rt::c_void)>,
    pub target_slot_array: *mut *mut rt::c_void,
}

impl CopyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const ctrl_t, that_slot: *mut rt::c_void) {
        // The table is guaranteed to be empty, so we can do faster than
        // a full `insert`.
        let hash: usize = rt::known(*(*this).hasher)(*(*this).hash_fn, that_slot, *(*this).seed);
        let ctrl = (*(*this).common).control();
        let target = find_first_non_full(*(*this).cap, ctrl, hash);
        *(*this).offset = target.offset;
        set_ctrl_u8(*(*this).common, *(*this).cap, ctrl, *(*this).offset, h2(hash), *(*this).slot_size);
        rt::known(*(*this).copy_fn)(
            (*this).common as *mut rt::c_void,
            slot_address(*(*this).target_slot_array, *(*this).offset, *(*this).slot_size),
            that_slot,
        );
    }
}

impl Call_3 for CopyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *const ctrl_t, that_slot: *mut rt::c_void) {
        CopyClosure::call(this, p1, that_slot)
    }
}

/// Type erased version of raw_hash_set::reserve. Requires:
///   1. `new_size > policy.soo_capacity`.
///   2. `new_size <= kMaxValidSize`.
pub unsafe fn reserve_table_to_fit_new_size(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    mut new_size: usize,
) {
    let alloc_policy = (*policy).alloc_policy;
    new_size = new_size.min(max_valid_size((*alloc_policy).base.key_size as usize, (*policy).slot_size as usize));
    let cap = (*common).capacity();
    if (*common).empty() && cap <= (*alloc_policy).base.soo_capacity() as usize {
        reserve_empty_non_allocated_table_to_fit_new_size(common, policy, new_size);
        return;
    }
    let max_size_before_growth: usize = if is_small_capacity(cap) {
        cap
    } else {
        (*common).size().wrapping_add(CommonFields::get_growth_left_total_slow(common, cap))
    };
    if new_size <= max_size_before_growth {
        return;
    }
    reserve_allocated_table(common, policy, new_size);
}

pub unsafe fn prepare_insert_large_impl(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    hash: usize,
    mask_empty: NonIterableBitMask<u32, 16>,
    mut target_group_offset: usize,
) -> *mut rt::c_void {
    // When there are no deleted slots in the table
    // and growth_left is positive, we can insert at the first
    // empty slot in the probe sequence (target).
    if !(*common).get_growth_info_lower_bound().has_no_deleted_and_growth_left() {
        return prepare_insert_large_slow(common, policy, hash);
    }
    prepare_insert_common(common);
    CommonFields::overwrite_empty_as_full(common);
    let cap = (*common).capacity();
    target_group_offset = target_group_offset.wrapping_add(mask_empty.lowest_bit_set() as usize);
    target_group_offset &= cap;
    let slot_size = (*policy).slot_size as usize;
    // Compute before `set_ctrl` to avoid reloading `control`.
    let res = slot_address((*common).slot_array(cap), target_group_offset, slot_size);
    set_ctrl_u8(*common, cap, (*common).control(), target_group_offset, h2(hash), slot_size);
    // Call NOINLINE function to move infoz instructions out of line.
    if (*common).has_infoz() {
        return report_insert_miss_to_infoz_and_get_slot(common, slot_size, hash, target_group_offset);
    }
    res
}

/// Given the hash of a value not currently in the table and the first group with
/// an empty slot in the probe sequence, finds a viable slot to insert it at.
///
/// In case there's no space left, the table can be resized or rehashed
/// (for tables with deleted slots, see FindInsertPositionWithGrowthOrRehash).
///
/// In the case of absence of deleted slots and positive growth_left, the element
/// can be inserted in one of the empty slots in the provided `target_group`.
///
/// When the table has deleted slots (according to GrowthInfo), the target
/// position will be searched one more time using `find_first_non_full`.
///
/// REQUIRES: `!common.is_small()`.
/// REQUIRES: At least one non-full slot available.
/// REQUIRES: `mask_empty` is a mask containing empty slots for the
///           `target_group`.
/// REQUIRES: `target_group` is a starting position for the group that has
///            at least one empty slot.
pub unsafe fn prepare_insert_large(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    hash: usize,
    mask_empty: NonIterableBitMask<u32, 16>,
    target_group_offset: usize,
) -> *mut rt::c_void {
    // NOLINTNEXTLINE(misc-static-assert)
    prepare_insert_large_impl(common, policy, hash, mask_empty, target_group_offset)
}

/// Same as above, but with generations enabled, we may end up changing the seed,
/// which means we need to be able to recompute the hash.
pub unsafe fn prepare_insert_large_generations_enabled(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    mut hash: usize,
    mut mask_empty: NonIterableBitMask<u32, 16>,
    mut target_group_offset: usize,
    recompute_hash: FunctionRef_4,
) -> *mut rt::c_void {
    // NOLINTNEXTLINE(misc-static-assert)
    let cap = (*common).capacity();
    let growth_left = CommonFields::get_growth_left_total_slow(common, cap);
    // As an optimization, we avoid calling should_rehash_for_bug_detection if we
    // will end up rehashing anyways.
    if growth_left > 0 && (*common).should_rehash_for_bug_detection_on_insert() {
        // Move to a different heap allocation in order to detect bugs.
        resize_allocated_table_with_seed_change(common, policy, cap);
        hash = recompute_hash.call_3((*common).seed().seed());
        let t = find_first_non_full_group(*common, hash);
        let target_group = t.first;
        mask_empty = t.second;
        target_group_offset = target_group.offset;
    }
    prepare_insert_large_impl(common, policy, hash, mask_empty, target_group_offset)
}
