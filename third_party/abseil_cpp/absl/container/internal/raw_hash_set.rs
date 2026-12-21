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

use crate::imports::{raw_log, raw_log_3};
use crate::lib::{memory, utility};
use crate::lib::absl::base::internal::endian::{load64, store64};
use crate::lib::absl::base::internal::unaligned_access::{unaligned_load64, unaligned_store64};
use crate::lib::absl::base::log_severity::log_severity;
use crate::lib::absl::base::macros::hardening_abort;
use crate::lib::absl::base::prefetch::prefetch_to_local_cache;
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::bit::countl_zero;
use crate::lib::functional::{Eq, equal_to};
use crate::lib::iterator::{__wrap_iter, distance, eq_wrap_iter};
use crate::lib::memory::{
    ConstructAtChunkSourceChunk, ConstructWithU1, DestroyAt, allocator, allocator_traits, default_delete, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{pair, piecewise_construct_t, swap_mut};
use crate::lib::vector::vector;
use crate::src::base::iterator;
use crate::src::base::hashing::hash;
use crate::src::base::small_vector::SmallVector;
use crate::src::common::globals::WasmCodePointer;
use crate::src::maglev::maglev_kna_map;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    ConstructAllocateOp, DestroyWithAlloc, FlatHashMapPolicy, FlatHashMapPolicyBase,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, NewMove};
use crate::third_party::abseil_cpp::absl::container::internal::{container_memory, raw_hash_map};
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{Element, common_policy_traits};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    AlignedType, Allocate, Call, CallAstRawString, CallWithArgs, CallWithHeapObjectHeader, CallWithValue, EqualElement,
    HashElement, HashKey, HashKeyI32I32, HashKeyU32, HashKeyUsize, HashtableTypeInfo, allocate, deallocate,
    hashtable_soo_capacity, map_slot_policy, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::hash_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::{
    GroupPortableImpl, GroupSse2Impl, NonIterableBitMask, ctrl_t, ctrl_t_, is_deleted, is_empty, is_empty_or_deleted,
    is_full, ne_u32, ne_usize, trailing_zeros,
};
use crate::third_party::abseil_cpp::absl::container::internal::hashtablez_sampler::{
    HashtablezInfoHandle, forced_try_sample, should_sample_next_table,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::UncheckedDeref;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set_resize_impl::{
    ProbedItem16Bytes, ProbedItem4Bytes, ProbedItem8Bytes,
};
use crate::third_party::abseil_cpp::absl::hash::hash::hash_of;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashWithSeed_2};
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    GET_POLICY_FUNCTIONS_VALUE_BINDING_2, GET_POLICY_FUNCTIONS_VALUE_NODE_FLAT_HASH_MAP_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_NODE_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_SCOPE,
    GET_POLICY_FUNCTIONS_VALUE_STRING_VIEW_FLAT_HASH_MAP_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_STRING_VIEW_FLAT_HASH_SET_POLICY, R_P,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{Identifier, Node};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{Binding, Scope};
#[cfg(feature = "redline")]
use crate::lib::x86_64_linux_gnu::bits::string_fortified::memset;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetStringView;
#[cfg(feature = "torque_base")]
use crate::lib::set::SetItem;
#[cfg(feature = "torque_base")]
use crate::lib::utility::{PairRawHashSetIteratorBool_17, PairUsizePairPtr};
#[cfg(feature = "torque_base")]
use crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    GET_POLICY_FUNCTIONS_VALUE_ITEM, R_P_ITEM, R_P_USIZE,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::{Item, Symbol};
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::internal::node_slot_policy::{DeleteElement, node_slot_policy};
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::node_hash_map::NodeHashMapPolicy;
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::node_hash_set::NodeHashSetPolicy;
#[cfg(feature = "unittests")]
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::lib::utility::{
    PairFastTypeIdType, PairI32VectorDictionaryEntryBool, PairU16DictionaryEntryBool, PairU8VectorDictionaryEntryBool,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    GET_POLICY_FUNCTIONS_VALUE_DFA_STATE_FLAT_HASH_MAP_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_DFA_STATE_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_FAST_TYPE_ID_TYPE,
    GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_2, GET_POLICY_FUNCTIONS_VALUE_I32_VECTOR,
    GET_POLICY_FUNCTIONS_VALUE_PREFILTER, GET_POLICY_FUNCTIONS_VALUE_REGEXP,
    GET_POLICY_FUNCTIONS_VALUE_SNAPSHOT_SCOPE_ID, GET_POLICY_FUNCTIONS_VALUE_STRING_DICTIONARY_ENTRY,
    GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_MAP_POLICY, GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_MAP_POLICY_2,
    GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_U16_FLAT_HASH_SET_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_U16_VECTOR, GET_POLICY_FUNCTIONS_VALUE_U32,
    GET_POLICY_FUNCTIONS_VALUE_U8_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_U8_VECTOR,
    GET_POLICY_FUNCTIONS_VALUE_USIZE, R_P_I32_FLAT_HASH_MAP_POLICY, R_P_I32_VECTOR, R_P_INSTRUCTION,
    R_P_STRING_DICTIONARY_ENTRY, R_P_STRING_FLAT_HASH_MAP_POLICY, R_P_STRING_FLAT_HASH_SET_POLICY, R_P_U16, R_P_U8,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicyASTNode, FlatHashMapPolicyMoveOnlyAny,
};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicyI32, FlatHashSetPolicyU16, FlatHashSetPolicyU8,
};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKeyStringBasicString, MapSlotTypeASTNode,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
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
use crate::lib::optional::OptionalVariable;
#[cfg(feature = "v8")]
use crate::lib::utility::{
    PairBasicBlock, PairDeoptFrame, PairHeapObject, PairI32MapSlotType, PairNodeBase, PairOpIndexMapSlotType,
    PairOpIndexPair, PairPhiPair, PairStringV, PairValueNodePairConst,
};
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position::SourcePosition;
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::Instruction;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_selector::InstructionSelectorSum;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    BaseData, MapMaskAndOr, MemoryAddress, OffsetListTraits,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::AllocateOp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    Key, MaybeSnapshot, NoKeyData, SnapshotTableKey, SnapshotTableKeyOpIndex, SnapshotTableKeyStoreObservability,
    SnapshotTableSnapshot,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducerDeduplicator;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
#[cfg(feature = "v8")]
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    GET_POLICY_FUNCTIONS_VALUE_ALLOCATE_OP, GET_POLICY_FUNCTIONS_VALUE_ALLOCATE_OP_2,
    GET_POLICY_FUNCTIONS_VALUE_AST_RAW_STRING_FLAT_HASH_MAP_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_AST_RAW_STRING_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_BASE_PAGE,
    GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_2,
    GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_3,
    GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_4,
    GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_BLOCK,
    GET_POLICY_FUNCTIONS_VALUE_BLOCK_INDEX, GET_POLICY_FUNCTIONS_VALUE_DEOPT_FRAME_FLAT_HASH_MAP_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_DEOPT_FRAME_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT,
    GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_FLAT_HASH_MAP_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_FLAT_HASH_MAP_POLICY_2,
    GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_FLAT_HASH_MAP_POLICY_3,
    GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_FLAT_HASH_SET_POLICY_2,
    GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY, GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_3,
    GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_4, GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_I32,
    GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_SET_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_INLINED_ALLOCATION_FLAT_HASH_MAP_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_INLINED_ALLOCATION_FLAT_HASH_MAP_POLICY_2,
    GET_POLICY_FUNCTIONS_VALUE_INLINED_ALLOCATION_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_INSTRUCTION,
    GET_POLICY_FUNCTIONS_VALUE_ISOLATE_FLAT_HASH_MAP_POLICY, GET_POLICY_FUNCTIONS_VALUE_ISOLATE_FLAT_HASH_MAP_POLICY_2,
    GET_POLICY_FUNCTIONS_VALUE_ISOLATE_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_JS_OBJECT,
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
    GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_8, GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_PAIR,
    GET_POLICY_FUNCTIONS_VALUE_PACK_NODE, GET_POLICY_FUNCTIONS_VALUE_PHI_FLAT_HASH_MAP_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_PHI_FLAT_HASH_MAP_POLICY_2,
    GET_POLICY_FUNCTIONS_VALUE_PHI_FLAT_HASH_MAP_POLICY_HASH_EQ_HASH,
    GET_POLICY_FUNCTIONS_VALUE_PHI_FLAT_HASH_MAP_POLICY_HASH_EQ_HASH_2,
    GET_POLICY_FUNCTIONS_VALUE_PHI_FLAT_HASH_SET_POLICY, GET_POLICY_FUNCTIONS_VALUE_PHI_PAIR,
    GET_POLICY_FUNCTIONS_VALUE_STRING, GET_POLICY_FUNCTIONS_VALUE_STRING_TAGGED, GET_POLICY_FUNCTIONS_VALUE_STRING_V,
    GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY, GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY_2,
    GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY_U32, GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_SET_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_FLAT_HASH_MAP_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_FLAT_HASH_MAP_POLICY_2,
    GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_FLAT_HASH_MAP_POLICY_3,
    GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_FLAT_HASH_SET_POLICY,
    GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_FLAT_HASH_SET_POLICY_HASH_EQ_HASH,
    GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_PAIR, GET_POLICY_FUNCTIONS_VALUE_VIRTUAL_OBJECT,
    GET_POLICY_FUNCTIONS_VALUE_WASM_CODE_POINTER, P_16_8_STATIC, P_24_16_STATIC, P_32_8_STATIC, P_40_8_STATIC,
    P_8_STATIC, R_P_ALLOCATE_OP, R_P_ALLOCATE_OP_2, R_P_AST_RAW_STRING, R_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_2,
    R_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_3, R_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_4,
    R_P_BASIC_BLOCK_FLAT_HASH_SET_POLICY, R_P_BLOCK, R_P_BLOCK_INDEX, R_P_HEAP_OBJECT, R_P_I32, R_P_I32_2, R_P_I32_3,
    R_P_I32_4, R_P_INLINED_ALLOCATION, R_P_INLINED_ALLOCATION_2, R_P_ISOLATE, R_P_ISOLATE_2, R_P_LOAD_TAGGED_FIELD,
    R_P_MEMORY_ADDRESS, R_P_MUTABLE_PAGE, R_P_NODE_BASE, R_P_NONE, R_P_OBJECT_FIELD, R_P_OP_INDEX_FLAT_HASH_MAP_POLICY,
    R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_2, R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_3, R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_4,
    R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_5, R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_6, R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_7,
    R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_8, R_P_OP_INDEX_PAIR, R_P_PHI_FLAT_HASH_MAP_POLICY,
    R_P_PHI_FLAT_HASH_MAP_POLICY_2, R_P_PHI_FLAT_HASH_SET_POLICY, R_P_STRING, R_P_STRING_2, R_P_U32,
    R_P_VALUE_NODE_FLAT_HASH_MAP_POLICY, R_P_VALUE_NODE_FLAT_HASH_MAP_POLICY_2, R_P_VALUE_NODE_FLAT_HASH_MAP_POLICY_3,
    R_P_VALUE_NODE_FLAT_HASH_SET_POLICY, R_P_VALUE_NODE_PAIR, R_P_VIRTUAL_OBJECT, copy_alloc,
    deallocate_backing_array_plain_4_allocator, deallocate_backing_array_plain_4_zone_allocator,
    deallocate_backing_array_plain_8,
};
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle_2;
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
use crate::src::heap::slot_set::TypedSlots;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_register;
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
use crate::src::objects::union::UnionCppGCManagedBase;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface::BlockPhis;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{
    ZoneAllocator, ZoneAllocatorBasicBlock, ZoneAllocatorDeoptFrame, ZoneAllocatorI32OpIndex, ZoneAllocatorNodeBase,
    ZoneAllocatorOpIndexBool, ZoneAllocatorOpIndexMapMaskAndOr, ZoneAllocatorOpIndexPair,
    ZoneAllocatorOpIndexValueType, ZoneAllocatorPhi,
};
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVector;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicyBasicBlock, FlatHashMapPolicyElidedStringPart, FlatHashMapPolicyPhi, FlatHashMapPolicyPooledPage,
    FlatHashMapPolicyPooledVirtualMemory, FlatHashMapPolicyTypedSlots,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::common::{CommonAccess, node_handle};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKeyAllocateOp, HashKeyBasicBlock, HashKeyHeapObjectHeader, HashKeyInlinedAllocation, HashKeyIsolate,
    HashKeyOpIndex, HashKeyPhi, HashKeyValueNode, MapSlotTypeBasicBlock, MapSlotTypeElidedStringPart, MapSlotTypePhi,
    MapSlotTypeTypedSlots,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::BitMask;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashWithSeedWithValue, MixingHashState};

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
pub unsafe fn default_iter_slot() -> Ptr<rt::c_void> { DEFAULT_ITER_SLOT.p().cast() }

/// Returns a pointer to a full byte followed by a sentinel byte.
#[inline]
pub unsafe fn soo_control() -> Ptr<ctrl_t> {
    // Const must be cast away here; no uses of this function will actually write
    // to it because it is only used for SOO iterators.
    SOO_CONTROL.p().cast()
}

/// Whether ctrl is from the soo_control array.
#[inline]
pub unsafe fn is_soo_control(ctrl: Ptr<ctrl_t>) -> bool { ctrl == soo_control() }

/// Returns a pointer to a full byte followed by a sentinel byte.
#[inline]
pub unsafe fn insert_iterator_control() -> Ptr<ctrl_t> {
    // Const must be cast away here; no uses of this function will actually write
    // to it because it is only used for iterators returned by `insert` and
    // similar.
    INSERT_ITERATOR_CONTROL.p().cast()
}

/// Whether ctrl is special value for iterators returned by `insert` and similar.
#[inline]
pub unsafe fn is_insert_iterator_control(ctrl: Ptr<ctrl_t>) -> bool { ctrl == insert_iterator_control() }

/// Returns whether `generation` is a generation for an empty hashtable that
/// could be returned by empty_generation().
#[inline]
pub unsafe fn is_empty_generation(generation: Ptr<u8>) -> bool { *generation == sentinel_empty_generation() }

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
    if n != 0 { (!0usize).wrapping_shr(countl_zero(n) as u32) } else { 1 }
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
    let mut leading_zeros = countl_zero(size.wrapping_add((size >= GroupSse2Impl::WIDTH / 2) as usize));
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
        Self { capacity_data: trailing_zeros(capacity.wrapping_add(1)) as u8 }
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
    pub unsafe fn set_capacity(&self, c: HashtableCapacity) {
        self.m().data = (self.data & !Self::CAPACITY_MASK) | Self::capacity_bits(c);
    }

    /// Returns actual size of the table.
    #[inline]
    pub unsafe fn size(self) -> usize { self.data >> Self::SIZE_SHIFT }

    #[inline]
    pub unsafe fn increment_size(&self) { self.m().data = self.data.wrapping_add(Self::SIZE_ONE_NO_METADATA); }

    #[inline]
    pub unsafe fn increment_size_with_size(&self, size: usize) {
        self.m().data = self.data.wrapping_add(size << Self::SIZE_SHIFT);
    }

    #[inline]
    pub unsafe fn decrement_size(&self) { self.m().data = self.data.wrapping_sub(Self::SIZE_ONE_NO_METADATA); }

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
    pub unsafe fn set_size(&self, size: usize) {
        self.m().data = (self.data & Self::METADATA_MASK) | (size << Self::SIZE_SHIFT);
    }

    #[inline]
    pub unsafe fn seed(self) -> PerTableSeed { PerTableSeed::new(self.data & Self::SEED_MASK) }

    #[inline]
    pub unsafe fn generate_new_seed(&self) { self.set_seed(next_hash_table_seed()); }

    /// We need to use a constant seed when the table is sampled so that sampled
    /// hashes use the same seed and can e.g. identify stuck bits accurately.
    #[inline]
    pub unsafe fn set_sampled_seed(&self) { self.set_seed(Self::SAMPLED_SEED); }

    /// Returns true if the table has infoz.
    #[inline]
    pub unsafe fn has_infoz(self) -> bool { (self.data & Self::HAS_INFOZ_MASK) != 0 }

    /// Sets the has_infoz bit.
    #[inline]
    pub unsafe fn set_has_infoz(&self) { self.m().data |= Self::HAS_INFOZ_MASK; }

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
    pub unsafe fn init_blocked_element_count(&self, count: usize) {
        self.m().data |= count << Self::BLOCKED_ELEMENTS_SHIFT;
    }

    #[inline]
    pub unsafe fn set_blocked_element_count_to_zero(&self) { self.m().data &= !Self::BLOCKED_ELEMENT_MASK; }

    #[inline]
    pub unsafe fn growth_info_lower_bound(self) -> GrowthInfoLowerBound {
        GrowthInfoLowerBound::new(
            ((self.data & Self::GROWTH_INFO_LOWER_BOUND_MASK) >> Self::GROWTH_INFO_LOWER_BOUND_SHIFT) as u8,
        )
    }

    #[inline]
    pub unsafe fn set_growth_info_lower_bound(&self, growth_info_lower_bound: GrowthInfoLowerBound) {
        self.m().data = (self.data & !Self::GROWTH_INFO_LOWER_BOUND_MASK)
            | ((growth_info_lower_bound.to_raw_data() as usize) << Self::GROWTH_INFO_LOWER_BOUND_SHIFT);
    }

    /// Overwrites single empty slot with a full slot.
    /// Must be called when growth left lower bound is positive.
    #[inline]
    pub unsafe fn overwrite_empty_as_full(&self) {
        self.m().data = self.data.wrapping_sub(Self::GROWTH_INFO_LOWER_BOUND_ONE);
    }

    /// Overwrites single full slot with an empty slot.
    /// Must be called when growth left lower bound is less than
    /// MAX_GROWTH_LEFT_LOWER_BOUND.
    #[inline]
    pub unsafe fn overwrite_full_as_empty_in_lower_bound(&self) { self.increment_growth_info_lower_bound(1); }

    /// Increments the growth left lower bound by the given increment.
    /// Must be called when the growth left lower bound + increment does not exceed
    /// MAX_GROWTH_LEFT_LOWER_BOUND.
    #[inline]
    pub unsafe fn increment_growth_info_lower_bound(&self, increment: usize) {
        self.m().data = self.data.wrapping_add(increment << Self::GROWTH_INFO_LOWER_BOUND_SHIFT);
    }

    /// Overwrites specified control element with full slot.
    /// Must be called when growth left lower bound is >= is_empty(ctrl).
    #[inline]
    pub unsafe fn overwrite_control_as_full(&self, ctrl: ctrl_t) {
        self.m().data = self.data.wrapping_sub((is_empty(ctrl) as usize) << Self::GROWTH_INFO_LOWER_BOUND_SHIFT);
    }

    /// Overwrites single full slot with a deleted slot.
    #[inline]
    pub unsafe fn overwrite_full_as_deleted(&self) {
        self.m().data |= ((GrowthInfoLowerBound::DELETED_BIT as i32) << Self::GROWTH_INFO_LOWER_BOUND_SHIFT) as usize;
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
    pub unsafe fn set_seed(&self, seed: u8) {
        self.m().data = (self.data & !Self::SEED_MASK) | (((seed as usize) << Self::SEED_SHIFT) & Self::SEED_MASK);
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
    pub generation: Ptr<u8>,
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
    pub unsafe fn generation_ptr(self) -> Ptr<u8> { Ptr::null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSetIteratorGenerationInfoDisabled {
    pub _empty: u8,
}

impl HashSetIteratorGenerationInfoDisabled {
    #[inline]
    pub unsafe fn new(p1: Ptr<u8>) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn generation(self) -> u8 { 0 }

    #[inline]
    pub unsafe fn generation_ptr(self) -> Ptr<u8> { Ptr::null() }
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
    pub unsafe fn control_offset(&self) -> usize { self.control_offset }

    /// Given the capacity of a table, computes the offset (from the start of the
    /// backing allocation) at which the slots begin.
    #[inline]
    pub unsafe fn slot_offset(&self) -> usize { self.slot_offset }

    /// Given the capacity of a table, computes the total size of the backing
    /// array.
    #[inline]
    pub unsafe fn alloc_size(&self) -> usize { self.alloc_size }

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
    pub p: Ptr<ctrl_t>,
}

impl MaybeInitializedPtr {
    #[inline]
    pub unsafe fn get(self) -> Ptr<ctrl_t> { return self.p; }

    #[inline]
    pub unsafe fn set(&self, ptr: Ptr<ctrl_t>) { self.m().p = ptr; }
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
    pub unsafe fn soo_data(&self) -> Ptr<[u8; 8]> { Ptr::new(&raw const self.heap as *mut [u8; 8]) }
}

impl HeapOrSoo {
    #[inline]
    pub unsafe fn control_mut(&self) -> Ptr<MaybeInitializedPtr> { return self.heap.control.p(); }

    #[inline]
    pub unsafe fn control(self) -> MaybeInitializedPtr { return self.heap.control; }

    #[inline]
    pub unsafe fn get_soo_data_mut(&self) -> Ptr<rt::c_void> { return self.soo_data().cast(); }

    #[inline]
    pub unsafe fn get_soo_data(&self) -> Ptr<rt::c_void> { return self.soo_data().cast(); }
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
    pub unsafe fn soo_data(&self) -> Ptr<rt::c_void> { self.heap_or_soo.get_soo_data() }

    #[inline]
    pub unsafe fn soo_data_mut(&self) -> Ptr<rt::c_void> { self.heap_or_soo.get_soo_data_mut() }

    #[inline]
    pub unsafe fn control(self) -> Ptr<ctrl_t> { return self.heap_or_soo.control().get(); }

    #[inline]
    pub unsafe fn set_control(&self, c: Ptr<ctrl_t>) { self.heap_or_soo.control_mut().set(c); }

    /// Returns pointer to the slots of a table with explicit capacity that must be
    /// equal to the actual capacity of the table.
    /// Table must be large.
    /// Note: we can't use `slots()` because Qt defines `slots` as a macro.
    /// Note: we take `ctrl` as a parameter so that raw_hash_set can benefit from
    /// the separate storage assumption.
    #[inline]
    pub unsafe fn slot_array_ctrl_t(self, ctrl: Ptr<ctrl_t>, capacity: usize) -> Ptr<rt::c_void> {
        ctrl.add(num_control_bytes_for_large_table(capacity)).cast()
    }

    #[inline]
    pub unsafe fn slot_array(self, cap: usize) -> Ptr<rt::c_void> { self.slot_array_ctrl_t(self.control(), cap) }

    /// Returns pointer to the single slot of a table with capacity 1.
    #[inline]
    pub unsafe fn single_non_soo_slot(self) -> Ptr<rt::c_void> { self.control().cast() }

    /// The number of filled slots.
    #[inline]
    pub unsafe fn size(self) -> usize { self.inline_data.size() }

    /// Sets the size to zero, but keeps hashinfoz bit and seed.
    #[inline]
    pub unsafe fn set_size_to_zero(&self) { self.inline_data.set_size(0); }

    #[inline]
    pub unsafe fn set_empty_soo(&self) { self.inline_data.set_size(0); }

    #[inline]
    pub unsafe fn set_full_soo(&self) { self.inline_data.set_size(1); }

    #[inline]
    pub unsafe fn increment_size(&self) { self.inline_data.increment_size(); }

    #[inline]
    pub unsafe fn increment_size_with_n(&self, n: usize) { self.inline_data.increment_size_with_size(n); }

    #[inline]
    pub unsafe fn decrement_size(&self) { self.inline_data.decrement_size(); }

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
    pub unsafe fn generate_new_seed(&self, has_infoz: bool) {
        // Note: we can't use has_infoz() here because we set has_infoz later than
        // we generate the seed.
        if has_infoz {
            self.inline_data.set_sampled_seed();
            return;
        }
        self.inline_data.generate_new_seed();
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
    pub unsafe fn set_capacity(&self, c: HashtableCapacity) { self.inline_data.set_capacity(c); }

    #[inline]
    pub unsafe fn set_capacity_usize(&self, c: usize) { self.set_capacity(HashtableCapacity::from_usize(c)); }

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
    pub unsafe fn overwrite_full_as_deleted(&self) { self.inline_data.overwrite_full_as_deleted(); }

    /// Modifies the GrowthInfo to mark empty element as full.
    /// Requires: get_growth_left_lower_bound() > 0.
    #[inline]
    pub unsafe fn overwrite_empty_as_full(&self) { self.inline_data.overwrite_empty_as_full(); }

    /// Modifies the control byte to mark the element as full.
    /// Requires: get_growth_left_lower_bound() > is_empty(ctrl).
    #[inline]
    pub unsafe fn overwrite_control_as_full(&self, ctrl: ctrl_t) { self.inline_data.overwrite_control_as_full(ctrl); }

    #[inline]
    pub unsafe fn has_infoz(self) -> bool { self.inline_data.has_infoz() }

    #[inline]
    pub unsafe fn set_has_infoz(&self) { self.inline_data.set_has_infoz(); }

    #[inline]
    pub unsafe fn infoz(&self) -> HashtablezInfoHandle {
        if self.has_infoz() { self.infoz_ptr() } else { rt::zeroed!(HashtablezInfoHandle) }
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
    pub unsafe fn init_blocked_element_count(&self, count: usize) {
        self.inline_data.init_blocked_element_count(count);
    }

    #[inline]
    pub unsafe fn set_blocked_element_count_to_zero(&self) { self.inline_data.set_blocked_element_count_to_zero(); }

    /// Move fields other than heap_or_soo.
    #[inline]
    pub unsafe fn move_non_heap_or_soo_fields(&self, that: Ptr<Self>) { self.m().inline_data = that.inline_data; }

    #[inline]
    pub unsafe fn growth_info_overflow_address(self) -> Ptr<rt::c_void> {
        // growth_info_overflow_size=
        Ptr::new((self.control().raw() as usize).wrapping_sub(size_of::<usize>()).wrapping_sub(num_generation_bytes())
            as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn get_overflow_growth_left(self) -> usize { unaligned_load64(self.growth_info_overflow_address()) }

    #[inline]
    pub unsafe fn set_growth_info_overflow(&self, overflow: usize) {
        unaligned_store64(self.growth_info_overflow_address(), overflow);
    }
}

rt::derives!(CommonFields as CommonFieldsGenerationInfoDisabled);

#[cfg(feature = "v8")]
rt::forward!(CommonFields as CreateDefault<false>: create_default() -> Self = Self::create_default_no_soo_enabled);
rt::forward!(CommonFields as CreateDefault<true>: create_default() -> Self = Self::create_default_soo_enabled);

pub unsafe fn select_reservation_size_for_iter_range<T: Copy>(
    first: __wrap_iter<Ptr<T>>,
    last: __wrap_iter<Ptr<T>>,
    reservation_size: usize,
) -> usize {
    if reservation_size != 0 {
        return reservation_size;
    }
    if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
        return distance(first, last) as usize;
    }
    0
}

/// Dereferences `ptr`. The function is named in order to provide a helpful error
/// message when users see crashing stack traces. Note that this function is not
/// guaranteed to crash when `ptr` is invalid if sanitizer mode is not enabled.
pub unsafe fn crash_if_iterator_is_invalid<T: Copy>(ptr: Ptr<T>) -> T {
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
    ctrl: Ptr<Ptr<ctrl_t>>,
    slot: Ptr<rt::c_void>,
    generation: u8,
    generation_ptr: Ptr<u8>,
    operation: Ptr<i8>,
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
        let absl_raw_log_internal_basename =
            c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".p().add(53);
        raw_log_3(
            log_severity::FATAL,
            absl_raw_log_internal_basename.raw(),
            1720,
            c"%s called on end() iterator.".as_ptr(),
            operation.raw(),
        );
        rt::trap();
    }
    if slot == default_iter_slot() {
        let absl_raw_log_internal_basename =
            c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".p().add(53);
        raw_log_3(
            log_severity::FATAL,
            absl_raw_log_internal_basename.raw(),
            1724,
            c"%s called on default-constructed iterator.".as_ptr(),
            operation.raw(),
        );
        rt::trap();
    }
    if swisstable_generations_enabled() {
        if generation != crash_if_iterator_is_invalid(generation_ptr) {
            let absl_raw_log_internal_basename =
                c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".p().add(53);
            raw_log_3(log_severity::FATAL, absl_raw_log_internal_basename.raw(), 1732, c"%s called on invalid iterator. The table could have rehashed or moved since this iterator was initialized.".as_ptr(), operation.raw());
            rt::trap();
        }
        if !is_full(crash_if_iterator_is_invalid(*ctrl)) {
            let absl_raw_log_internal_basename =
                c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".p().add(53);
            raw_log_3(
                log_severity::FATAL,
                absl_raw_log_internal_basename.raw(),
                1738,
                c"%s called on invalid iterator. The element was likely erased.".as_ptr(),
                operation.raw(),
            );
            rt::trap();
        }
    } else if !is_full(crash_if_iterator_is_invalid(*ctrl)) {
        let absl_raw_log_internal_basename =
            c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".p().add(53);
        raw_log_3(log_severity::FATAL, absl_raw_log_internal_basename.raw(), 1747, c"%s called on invalid iterator. The element might have been erased or the table might have rehashed. Consider running with --config=asan to diagnose rehashing issues.".as_ptr(), operation.raw());
        rt::trap();
    }
}

/// Note that for comparisons, null/end iterators are valid.
#[inline]
pub unsafe fn assert_is_valid_for_comparison(
    ctrl: Ptr<Ptr<ctrl_t>>,
    slot: Ptr<rt::c_void>,
    generation: u8,
    generation_ptr: Ptr<u8>,
) {
    if !swisstable_debug_enabled() {
        return;
    }
    let ctrl_is_valid_for_comparison =
        slot.is_null() || slot == default_iter_slot() || is_full(crash_if_iterator_is_invalid(*ctrl));
    if swisstable_generations_enabled() {
        if generation != crash_if_iterator_is_invalid(generation_ptr) {
            // Note: in the case of a rehash, we would expect to see a sanitizer crash
            // in crash_if_iterator_is_invalid so this assertion will only catch moved
            // table cases, unless we're using a custom allocator that does not
            // deallocate the old backing array (e.g. an arena allocator).
            let absl_raw_log_internal_basename = c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".p().add(53);
            raw_log(log_severity::FATAL, absl_raw_log_internal_basename.raw(), 1772, c"Invalid iterator comparison. The table was likely moved (or possibly rehashed) since this iterator was initialized.".as_ptr());
            rt::trap();
        }
        if !ctrl_is_valid_for_comparison {
            let absl_raw_log_internal_basename = c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".p().add(53);
            raw_log(log_severity::FATAL, absl_raw_log_internal_basename.raw(), 1776, c"Invalid iterator comparison. The element was likely erased.".as_ptr());
            rt::trap();
        }
    } else if !(ctrl_is_valid_for_comparison && !c"Invalid iterator comparison. The element might have been erased or the table might have rehashed. Consider running with --config=asan to diagnose rehashing issues.".p().is_null()) {
        hardening_abort();
    }
}

/// If the two iterators come from the same container, then their pointers will
/// interleave such that ctrl_a <= ctrl_b < slot_a <= slot_b or vice/versa.
#[inline]
pub unsafe fn are_iters_from_same_container(
    ctrl_a: Ptr<Ptr<ctrl_t>>,
    ctrl_b: Ptr<Ptr<ctrl_t>>,
    mut slot_a: Ptr<rt::c_void>,
    mut slot_b: Ptr<rt::c_void>,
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
    let mut low_ctrl = (*ctrl_a).cast::<rt::c_void>();
    let mut hi_ctrl = (*ctrl_b).cast::<rt::c_void>();
    if *ctrl_a > *ctrl_b {
        swap_mut(low_ctrl.p(), hi_ctrl.p());
        swap_mut(slot_a.p(), slot_b.p());
    }
    hi_ctrl < slot_a && slot_a <= slot_b
}

/// Asserts that two iterators come from the same container.
/// Note: we take slots by reference so that it's not UB if they're uninitialized
/// as long as we don't read them (when ctrl is null).
#[inline]
pub unsafe fn assert_same_container(
    ctrl_a: Ptr<Ptr<ctrl_t>>,
    ctrl_b: Ptr<Ptr<ctrl_t>>,
    slot_a: Ptr<rt::c_void>,
    slot_b: Ptr<rt::c_void>,
    generation_ptr_a: Ptr<u8>,
    generation_ptr_b: Ptr<u8>,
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
    let a_is_default = slot_a == default_iter_slot();
    let b_is_default = slot_b == default_iter_slot();
    if a_is_default && b_is_default {
        return;
    }
    fail_if.call(
        a_is_default != b_is_default,
        c"Comparing default-constructed hashtable iterator with a non-default-constructed hashtable iterator.".p(),
    );
    if swisstable_generations_enabled() {
        if generation_ptr_a == generation_ptr_b {
            return;
        }
        let a_is_empty: bool = is_empty_generation(generation_ptr_a);
        let b_is_empty: bool = is_empty_generation(generation_ptr_b);
        fail_if.call(a_is_empty != b_is_empty, c"Comparing an iterator from an empty hashtable with an iterator from a non-empty hashtable.".p());
        fail_if.call(a_is_empty && b_is_empty, c"Comparing iterators from different empty hashtables.".p());
        let a_is_end = slot_a.is_null();
        let b_is_end = slot_b.is_null();
        fail_if.call(a_is_end || b_is_end, c"Comparing iterator with an end() iterator from a different hashtable.".p());
        fail_if.call(true, c"Comparing non-end() iterators from different hashtables.".p());
    } else if !(are_iters_from_same_container(ctrl_a, ctrl_b, slot_a, slot_b) && !c"Invalid iterator comparison. The iterators may be from different containers or the container might have rehashed or moved. Consider running with --config=asan to diagnose issues.".p().is_null()) {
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
    pub unsafe fn call(&self, is_invalid: bool, message: Ptr<i8>) {
        if is_invalid {
            let absl_raw_log_internal_basename =
                c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".p().add(53);
            raw_log_3(
                log_severity::FATAL,
                absl_raw_log_internal_basename.raw(),
                1832,
                c"Invalid iterator comparison. %s".as_ptr(),
                message.raw(),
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
    pub unsafe fn offset(&self) -> usize { self.offset }

    #[inline]
    pub unsafe fn offset_with_usize(&self, i: usize) -> usize { self.offset.wrapping_add(i) & self.capacity }

    #[inline]
    pub unsafe fn next(&self) {
        self.m().offset = self.offset.wrapping_add(self.next_index);
        self.m().offset &= self.capacity;
        self.m().next_index = self.next_index.wrapping_add(16);
    }

    /// 0-based probe index, a multiple of `Width`.
    #[inline]
    pub unsafe fn index(&self) -> usize { self.next_index.wrapping_sub(16) }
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
pub unsafe fn allocate_backing_array<Alloc: Copy, T: Copy, U: Copy>(
    alloc_: Ptr<rt::c_void>,
    n: usize,
) -> Ptr<rt::c_void>
where
    T: container_memory::New<Alloc, i8>,
    allocator_traits<T>: Allocate<T, U>,
{
    allocate::<Alloc, T, i8, U>(alloc_.cast(), n)
}

pub unsafe fn deallocate_backing_array<T: Copy>(alloc_: Ptr<rt::c_void>, backing_array: Ptr<rt::c_void>, n: usize) {
    deallocate::<i8, T>(alloc_.cast(), backing_array, n);
}

pub unsafe fn deallocate_backing_array_i8(alloc_: Ptr<rt::c_void>, backing_array: Ptr<rt::c_void>, n: usize) {}

pub unsafe fn deallocate_backing_array_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: usize) {
    deallocate_backing_array::<AlignedType<8>>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub static STANDARD_DEALLOC_BACKING_ARRAY_FN: rt::Const<Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>> =
    rt::Const::new(Some(deallocate_backing_array_plain));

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

rt::derives!(AllocPolicy, base: HashtableTypeInfo);

impl AllocPolicy {
    /// TODO(b/382423690): Consider removing `value_size` from hashtablez
    /// sampling. It would shrink this struct by 4 bytes and reduce the number of
    /// shared instances (`kValueSize` would no longer be a template parameter).
    #[inline]
    pub unsafe fn get_normal_ref<const SLOT_SIZE: u32, const KEY_SIZE: u32>() -> Ptr<Self>
    where
        AllocPolicyP<SLOT_SIZE, KEY_SIZE, SLOT_SIZE>: POf_2,
    {
        <AllocPolicyP<SLOT_SIZE, KEY_SIZE, SLOT_SIZE> as POf_2>::value().p()
    }
}

pub trait POf_2: Sized {
    unsafe fn value() -> &'static rt::Const<AllocPolicy>;
}

#[cfg(feature = "v8")]
rt::forward!(AllocPolicy as GetRef<RawHashSetBasicBlockZoneVector>: get_ref() -> Ptr<AllocPolicy> = Self::get_ref_value_node_pair);
#[cfg(feature = "v8")]
rt::forward!(AllocPolicy as GetRef<RawHashSetRegister>: get_ref() -> Ptr<AllocPolicy> = Self::get_ref_deopt_frame_flat_hash_map_policy);
#[cfg(feature = "v8")]
rt::forward!(AllocPolicy as GetRef<RawHashSetU32U32FlatHashSetPolicy>: get_ref() -> Ptr<AllocPolicy> = Self::get_ref_u32);
#[cfg(feature = "v8")]
rt::forward!(AllocPolicy as GetRef<RawHashSetDeoptFrame>: get_ref() -> Ptr<AllocPolicy> = Self::get_ref_deopt_frame_flat_hash_set_policy);
#[cfg(feature = "v8")]
rt::forward!(AllocPolicy as GetRef<RawHashSetValueNodeValueNodeFlatHashSetPolicy>: get_ref() -> Ptr<AllocPolicy> = Self::get_ref_value_node_flat_hash_set_policy);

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

rt::derives!(CustomAllocPolicy, base: AllocPolicy);

impl CustomAllocPolicy {
    /// Returns the pointer to the CharAlloc stored in the set.
    #[inline]
    pub unsafe fn get_char_alloc(&self, common: Ptr<CommonFields>) -> Ptr<rt::c_void> {
        common.cast::<i8>().offset(self.alloc_offset as isize).cast()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocPolicyP<const SLOT_SIZE: u32, const KEY_SIZE: u32, const VALUE_SIZE: u32> {
    pub _empty: u8,
}

#[cfg(feature = "v8")]
rt::forward!(AllocPolicyP<16, 8, 16> as POf_2: value() -> &'static rt::Const<AllocPolicy> = &P_16_8_STATIC);
#[cfg(feature = "v8")]
rt::forward!(AllocPolicyP<24, 16, 24> as POf_2: value() -> &'static rt::Const<AllocPolicy> = &P_24_16_STATIC);
#[cfg(feature = "v8")]
rt::forward!(AllocPolicyP<32, 8, 32> as POf_2: value() -> &'static rt::Const<AllocPolicy> = &P_32_8_STATIC);
#[cfg(feature = "v8")]
rt::forward!(AllocPolicyP<40, 8, 40> as POf_2: value() -> &'static rt::Const<AllocPolicy> = &P_40_8_STATIC);
#[cfg(feature = "v8")]
rt::forward!(AllocPolicyP<8, 8, 8> as POf_2: value() -> &'static rt::Const<AllocPolicy> = &P_8_STATIC);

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
    pub alloc_policy: Ptr<AllocPolicy>,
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
    pub unsafe fn hash_fn(&self, common: Ptr<CommonFields>) -> Ptr<rt::c_void> {
        common.cast::<i8>().offset(self.hasher_offset as isize).cast()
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
    pub unsafe fn get_trivial_destruct_ref<const SLOT_SIZE: u32, const SLOT_ALIGN: u16>() -> Ptr<Self>
    where
        Self: ROf<SLOT_SIZE, SLOT_ALIGN>,
    {
        <Self as ROf<SLOT_SIZE, SLOT_ALIGN>>::r()
    }

    #[inline]
    pub unsafe fn get_ref<SetType: Copy>() -> Ptr<Self>
    where
        SetType: POf,
    {
        Self::r_raw_hash_set::<SetType>()
    }

    #[inline]
    pub unsafe fn r_raw_hash_set<SetType: Copy>() -> Ptr<Self>
    where
        SetType: POf,
    {
        <SetType as POf>::value().p()
    }
}

pub trait ROf<const SLOT_SIZE: u32, const SLOT_ALIGN: u16>: Sized {
    unsafe fn r() -> Ptr<DtorPolicy>;
}

#[cfg(feature = "v8")]
rt::forward!(DtorPolicy as ROf<16, 8>: r() -> Ptr<DtorPolicy> = Self::r_16);
#[cfg(feature = "unittests")]
rt::forward!(DtorPolicy as ROf<1, 1>: r() -> Ptr<DtorPolicy> = Self::r_1);
#[cfg(feature = "v8")]
rt::forward!(DtorPolicy as ROf<24, 8>: r() -> Ptr<DtorPolicy> = Self::r_24);
#[cfg(feature = "unittests")]
rt::forward!(DtorPolicy as ROf<2, 2>: r() -> Ptr<DtorPolicy> = Self::r_2);
#[cfg(feature = "v8")]
rt::forward!(DtorPolicy as ROf<32, 8>: r() -> Ptr<DtorPolicy> = Self::r_32);
#[cfg(feature = "v8")]
rt::forward!(DtorPolicy as ROf<40, 8>: r() -> Ptr<DtorPolicy> = Self::r_40);
#[cfg(feature = "v8")]
rt::forward!(DtorPolicy as ROf<48, 8>: r() -> Ptr<DtorPolicy> = Self::r_48);
#[cfg(feature = "v8")]
rt::forward!(DtorPolicy as ROf<4, 4>: r() -> Ptr<DtorPolicy> = Self::r_4);
#[cfg(feature = "v8")]
rt::forward!(DtorPolicy as ROf<8, 4>: r() -> Ptr<DtorPolicy> = Self::r_12_);
#[cfg(feature = "v8")]
rt::forward!(DtorPolicy as ROf<8, 8>: r() -> Ptr<DtorPolicy> = Self::r_16_);

pub trait POf: Sized {
    unsafe fn value() -> &'static rt::Const<DtorPolicy>;
}

#[cfg(feature = "v8")]
rt::forward!(RawHashSetBasicBlockZoneVector as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_VALUE_NODE_PAIR);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetNone as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_NONE);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetValueNodeSnapshotTableKey as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_PHI_FLAT_HASH_MAP_POLICY_2);
#[cfg(feature = "redline")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<Ptr<Scope>, FlatHashSetStringView>> as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetHash<FlatHashMapPolicyTypedSlots, HashMutablePage> as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_MUTABLE_PAGE);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetInstructionSelectorSum as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_4);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<string, Ptr<HeapEntry>>> as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_STRING_2);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBlockIndex as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_2);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetValueNodeValueNodeFlatHashMapPolicy as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_VALUE_NODE_FLAT_HASH_MAP_POLICY_2);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetHeapObject as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_HEAP_OBJECT);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetPhiPair as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_4);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_NODE_BASE);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBool as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_5);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBasicBlockBasicBlockFlatHashMapPolicy as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_2);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicyPooledPage> as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_ISOLATE);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargets<XMMRegister>>> as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_I32_3);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetOpIndexSnapshotTableKey as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_MEMORY_ADDRESS);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetCandidateStatus as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_INLINED_ALLOCATION_2);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetOpIndexZoneVector as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_3);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetElidedStringPart as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_STRING);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicyPooledVirtualMemory> as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_ISOLATE_2);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetStringEscapeAnalysisReducerDeduplicator as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_8);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetOpIndexDoublyThreadedList as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_I32_4);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicyU8> as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_U8);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetU32AllocateOp as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_ALLOCATE_OP);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicyASTNode> as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_I32_FLAT_HASH_MAP_POLICY);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetStoreObservability as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_OP_INDEX_PAIR);
#[cfg(feature = "unittests")]
rt::forward!(RawHashSetSourcePosition as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_INSTRUCTION);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetIsize as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_VALUE_NODE_FLAT_HASH_MAP_POLICY);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargetsRegister>> as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_I32_2);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBaseData as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_OP_INDEX_FLAT_HASH_MAP_POLICY);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetI32 as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_AST_RAW_STRING);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBasicBlockValueNode as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_VALUE_NODE_FLAT_HASH_MAP_POLICY_3);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetU32U32FlatHashMapPolicy as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_U32);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicyI32> as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_I32_VECTOR);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<string>> as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_STRING_FLAT_HASH_SET_POLICY);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBasicBlockInlinedAllocation as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_INLINED_ALLOCATION);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetMaybeSnapshot as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_3);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetMapMaskAndOr as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_6);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargets<Register>>> as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_I32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBlockPhis as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_BLOCK);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetAllocateOp as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_ALLOCATE_OP_2);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetPhiFlatHashMapPolicy as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_PHI_FLAT_HASH_MAP_POLICY);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetKey as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_OBJECT_FIELD);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicyU16> as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_U16);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<string>>> as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_STRING_DICTIONARY_ENTRY);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetVariable as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_BLOCK_INDEX);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetValueType as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_OP_INDEX_FLAT_HASH_MAP_POLICY_7);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetValueNodeLoadTaggedField as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_LOAD_TAGGED_FIELD);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicyMoveOnlyAny> as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_STRING_FLAT_HASH_MAP_POLICY);
#[cfg(feature = "torque_base")]
rt::forward!(RawHashSetUsize as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_USIZE);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetPhiFlatHashSetPolicy as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_PHI_FLAT_HASH_SET_POLICY);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBasicBlockBasicBlockFlatHashSetPolicy as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_BASIC_BLOCK_FLAT_HASH_SET_POLICY);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetValueNodeValueNodeFlatHashSetPolicy as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_VALUE_NODE_FLAT_HASH_SET_POLICY);
#[cfg(feature = "torque_base")]
rt::forward!(RawHashSetHash<NodeHashSetPolicy, hash<Item>> as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_ITEM);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetVirtualObject as POf: value() -> &'static rt::Const<DtorPolicy> = &R_P_VIRTUAL_OBJECT);
#[cfg(feature = "unittests")]
rt::forward!(RawHashSetU32U32FlatHashSetPolicy as POf: value() -> &'static rt::Const<DtorPolicy> = &crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::R_P_U32);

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
        return 1usize.wrapping_shl(8usize.wrapping_mul(key_size) as u32);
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
pub unsafe fn transfer_n_relocatable<const SIZE_OF_SLOT: usize>(
    p1: Ptr<rt::c_void>,
    dst: Ptr<rt::c_void>,
    src: Ptr<rt::c_void>,
    count: usize,
) {
    // TODO(b/382423690): Experiment with making specialization for power of 2 and
    // non power of 2. This would require passing the size of the slot.
    rt::memcpy(dst, src, SIZE_OF_SLOT.wrapping_mul(count));
}

pub unsafe fn transfer_n_relocatable_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
    transfer_n_relocatable::<8>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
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
pub struct raw_hash_set_2<Policy> {
    /// `common` must be the first member: type erased functions cast
    /// `CommonFields*` to `raw_hash_set*`.
    pub common: CommonFields,
    pub _of: PhantomData<Policy>,
}

#[cfg(feature = "unittests")]
pub type RawHashSetFastTypeIdType = raw_hash_set_2<
    FlatHashMapPolicy<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
>;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set<Policy, Params0, Params1, Params2> {
    /// `common` must be the first member: type erased functions cast
    /// `CommonFields*` to `raw_hash_set*`.
    pub common: CommonFields,
    pub alloc_: ZoneAllocator<i8>,
    pub _of: PhantomData<(Policy, Params0, Params1, Params2)>,
}

#[cfg(feature = "v8")]
pub type RawHashSetI32 = raw_hash_set<
    FlatHashMapPolicy<Ptr<AstRawString>, i32>,
    HashEqHash<Ptr<AstRawString>>,
    HashEqEq<Ptr<AstRawString>>,
    ZoneAllocator<pair<Ptr<AstRawString>, i32>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetSourcePosition = raw_hash_set<
    FlatHashMapPolicy<Ptr<Instruction>, SourcePosition>,
    HashEqHash<Ptr<Instruction>>,
    HashEqEq<Ptr<Instruction>>,
    ZoneAllocator<pair<Ptr<Instruction>, SourcePosition>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetAllocateOp = raw_hash_set<
    FlatHashMapPolicy<Ptr<AllocateOp>, Ptr<AllocateOp>>,
    HashEqHash<Ptr<AllocateOp>>,
    HashEqEq<Ptr<AllocateOp>>,
    ZoneAllocator<pair<Ptr<AllocateOp>, Ptr<AllocateOp>>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetU32AllocateOp = raw_hash_set<
    FlatHashMapPolicy<Ptr<AllocateOp>, u32>,
    HashEqHash<Ptr<AllocateOp>>,
    HashEqEq<Ptr<AllocateOp>>,
    ZoneAllocator<pair<Ptr<AllocateOp>, u32>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetBasicBlockBasicBlockFlatHashMapPolicy = raw_hash_set<
    FlatHashMapPolicy<Ptr<BasicBlock>, Ptr<BasicBlock>>,
    HashEqHash<Ptr<BasicBlock>>,
    HashEqEq<Ptr<BasicBlock>>,
    ZoneAllocator<pair<Ptr<BasicBlock>, Ptr<BasicBlock>>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawHashSetHash<Policy, Params0> {
    /// `common` must be the first member: type erased functions cast
    /// `CommonFields*` to `raw_hash_set*`.
    pub common: CommonFields,
    pub _of: PhantomData<(Policy, Params0)>,
}

#[cfg(feature = "v8")]
pub type RawHashSetBasePage = RawHashSetHash<FlatHashMapPolicy<Ptr<BasePage>, isize>, hash<Ptr<BasePage>>>;

#[cfg(feature = "v8")]
pub type RawHashSetOpIndexDoublyThreadedList = raw_hash_set<
    FlatHashMapPolicy<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
    Hash<i32>,
    equal_to<i32>,
    ZoneAllocatorI32OpIndex,
>;

#[cfg(feature = "v8")]
pub type RawHashSetStoreObservability = raw_hash_set<
    FlatHashMapPolicy<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>,
    Hash<pair<OpIndex, i32>>,
    equal_to<pair<OpIndex, i32>>,
    ZoneAllocatorOpIndexPair,
>;

#[cfg(feature = "v8")]
pub type RawHashSetPhi = raw_hash_set_2<FlatHashMapPolicy<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>>;

#[cfg(feature = "v8")]
pub type RawHashSetBasicBlockZoneVector = raw_hash_set<
    FlatHashMapPolicyBasicBlock,
    Hash<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
    equal_to<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
    ZoneAllocator<PairValueNodePairConst>,
>;

#[cfg(not(feature = "libv8.so"))]
pub type RawHashSetI8 = raw_hash_set_2<FlatHashMapPolicy<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>>;

#[cfg(feature = "v8")]
pub type RawHashSetU32U32FlatHashMapPolicy =
    raw_hash_set<FlatHashMapPolicy<u32, u32>, Hash<u32>, equal_to<u32>, ZoneAllocator<pair<u32, u32>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_2_2<Policy, Params0, Params1> {
    /// `common` must be the first member: type erased functions cast
    /// `CommonFields*` to `raw_hash_set*`.
    pub common: CommonFields,
    pub _of: PhantomData<(Policy, Params0, Params1)>,
}

#[cfg(feature = "v8")]
pub type RawHashSetHeapObject =
    raw_hash_set_2_2<FlatHashMapPolicy<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>, ObjectHasher, KeyEqualSafe>;

#[cfg(feature = "v8")]
pub type RawHashSetBlockPhis = raw_hash_set<
    FlatHashMapPolicy<Ptr<Block>, BlockPhis>,
    HashEqHash<Ptr<Block>>,
    HashEqEq<Ptr<Block>>,
    ZoneAllocator<pair<Ptr<Block>, BlockPhis>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetVariable = raw_hash_set<
    FlatHashMapPolicy<BlockIndex, OptionalVariable>,
    Hash<BlockIndex>,
    equal_to<BlockIndex>,
    ZoneAllocator<pair<BlockIndex, OptionalVariable>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetOpIndexSnapshotTableKey = raw_hash_set<
    FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyOpIndex>,
    Hash<MemoryAddress>,
    equal_to<MemoryAddress>,
    ZoneAllocator<pair<MemoryAddress, SnapshotTableKeyOpIndex>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetOpIndexZoneVector = raw_hash_set<
    FlatHashMapPolicy<OpIndex, ZoneVector<OpIndex>>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<pair<OpIndex, ZoneVector<OpIndex>>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetInstructionSelectorSum = raw_hash_set<
    FlatHashMapPolicy<OpIndex, InstructionSelectorSum>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<pair<OpIndex, InstructionSelectorSum>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetBaseData = raw_hash_set<
    FlatHashMapPolicy<OpIndex, BaseData>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<pair<OpIndex, BaseData>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetBlockIndex = raw_hash_set<
    FlatHashMapPolicy<OpIndex, BlockIndex>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<pair<OpIndex, BlockIndex>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetBool = raw_hash_set<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey<bool, NoKeyData>>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexBool,
>;

#[cfg(feature = "v8")]
pub type RawHashSetMapMaskAndOr = raw_hash_set<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexMapMaskAndOr,
>;

#[cfg(feature = "v8")]
pub type RawHashSetValueType = raw_hash_set<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexValueType,
>;

#[cfg(feature = "v8")]
pub type RawHashSetStringEscapeAnalysisReducerDeduplicator = raw_hash_set<
    FlatHashMapPolicy<OpIndex, Ptr<StringEscapeAnalysisReducerDeduplicator>>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<pair<OpIndex, Ptr<StringEscapeAnalysisReducerDeduplicator>>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetElidedStringPart =
    raw_hash_set<FlatHashMapPolicyElidedStringPart, Hash<V<String>>, equal_to<V<String>>, ZoneAllocator<PairStringV>>;

#[cfg(feature = "v8")]
pub type RawHashSetPhiPair = raw_hash_set<
    FlatHashMapPolicyPhi,
    HashEqHash<Ptr<BasicBlock>>,
    HashEqEq<Ptr<BasicBlock>>,
    ZoneAllocator<PairBasicBlock>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetMaybeSnapshot = raw_hash_set<
    FlatHashMapPolicy<Ptr<BasicBlock>, MaybeSnapshot<Ptr<ValueNode>, ObjectField>>,
    HashEqHash<Ptr<BasicBlock>>,
    HashEqEq<Ptr<BasicBlock>>,
    ZoneAllocatorBasicBlock,
>;

#[cfg(feature = "v8")]
pub type RawHashSetRegister = raw_hash_set<
    FlatHashMapPolicy<Ptr<DeoptFrame>, pair<bytecode_register::Register, i32>>,
    HashEqHash<Ptr<DeoptFrame>>,
    HashEqEq<Ptr<DeoptFrame>>,
    ZoneAllocatorDeoptFrame,
>;

#[cfg(feature = "v8")]
pub type RawHashSetBasicBlockInlinedAllocation = raw_hash_set<
    FlatHashMapPolicy<Ptr<InlinedAllocation>, Ptr<BasicBlock>>,
    HashEqHash<Ptr<InlinedAllocation>>,
    HashEqEq<Ptr<InlinedAllocation>>,
    ZoneAllocator<pair<Ptr<InlinedAllocation>, Ptr<BasicBlock>>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetCandidateStatus = raw_hash_set<
    FlatHashMapPolicy<Ptr<InlinedAllocation>, CandidateStatus>,
    HashEqHash<Ptr<InlinedAllocation>>,
    HashEqEq<Ptr<InlinedAllocation>>,
    ZoneAllocator<pair<Ptr<InlinedAllocation>, CandidateStatus>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetValueNodeLoadTaggedField = raw_hash_set<
    FlatHashMapPolicy<Ptr<LoadTaggedField>, Ptr<ValueNode>>,
    HashEqHash<Ptr<LoadTaggedField>>,
    HashEqEq<Ptr<LoadTaggedField>>,
    ZoneAllocator<pair<Ptr<LoadTaggedField>, Ptr<ValueNode>>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetSnapshotTableSnapshot = raw_hash_set<
    FlatHashMapPolicy<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
    HashEqHash<Ptr<NodeBase>>,
    HashEqEq<Ptr<NodeBase>>,
    ZoneAllocatorNodeBase,
>;

#[cfg(feature = "v8")]
pub type RawHashSetKey = raw_hash_set<
    FlatHashMapPolicy<ObjectField, Key>,
    Hash<ObjectField>,
    equal_to<ObjectField>,
    ZoneAllocator<pair<ObjectField, Key>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetValueNodeSnapshotTableKey = raw_hash_set<
    FlatHashMapPolicy<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>,
    HashEqHash<Ptr<Phi>>,
    HashEqEq<Ptr<Phi>>,
    ZoneAllocatorPhi,
>;

#[cfg(feature = "v8")]
pub type RawHashSetPhiFlatHashMapPolicy = raw_hash_set<
    FlatHashMapPolicy<Ptr<Phi>, Ptr<Phi>>,
    HashEqHash<Ptr<Phi>>,
    HashEqEq<Ptr<Phi>>,
    ZoneAllocator<pair<Ptr<Phi>, Ptr<Phi>>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIsize = raw_hash_set<
    FlatHashMapPolicy<Ptr<ValueNode>, isize>,
    HashEqHash<Ptr<ValueNode>>,
    HashEqEq<Ptr<ValueNode>>,
    ZoneAllocator<pair<Ptr<ValueNode>, isize>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetBasicBlockValueNode = raw_hash_set<
    FlatHashMapPolicy<Ptr<ValueNode>, Ptr<BasicBlock>>,
    HashEqHash<Ptr<ValueNode>>,
    HashEqEq<Ptr<ValueNode>>,
    ZoneAllocator<pair<Ptr<ValueNode>, Ptr<BasicBlock>>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetValueNodeValueNodeFlatHashMapPolicy = raw_hash_set<
    FlatHashMapPolicy<Ptr<ValueNode>, Ptr<ValueNode>>,
    HashEqHash<Ptr<ValueNode>>,
    HashEqEq<Ptr<ValueNode>>,
    ZoneAllocator<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetU32U32FlatHashSetPolicy =
    raw_hash_set<FlatHashSetPolicy<u32>, Hash<u32>, equal_to<u32>, ZoneAllocator<u32>>;

#[cfg(feature = "v8")]
pub type RawHashSetObjectHasher = raw_hash_set_2_2<FlatHashSetPolicy<Tagged<String>>, ObjectHasher, KeyEqualSafe>;

#[cfg(feature = "v8")]
pub type RawHashSetJSObject =
    raw_hash_set_2_2<FlatHashSetPolicy<TaggedUnion<UnionCppGCManagedBase>>, ObjectHasher, KeyEqualSafe>;

#[cfg(feature = "v8")]
pub type RawHashSetNone =
    raw_hash_set<FlatHashSetPolicy<V<None_>>, Hash<V<None_>>, equal_to<V<None_>>, ZoneAllocator<V<None_>>>;

#[cfg(feature = "v8")]
pub type RawHashSetBasicBlockBasicBlockFlatHashSetPolicy = raw_hash_set<
    FlatHashSetPolicy<Ptr<BasicBlock>>,
    HashEqHash<Ptr<BasicBlock>>,
    HashEqEq<Ptr<BasicBlock>>,
    ZoneAllocator<Ptr<BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetDeoptFrame = raw_hash_set<
    FlatHashSetPolicy<Ptr<DeoptFrame>>,
    HashEqHash<Ptr<DeoptFrame>>,
    HashEqEq<Ptr<DeoptFrame>>,
    ZoneAllocator<Ptr<DeoptFrame>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetPhiFlatHashSetPolicy =
    raw_hash_set<FlatHashSetPolicy<Ptr<Phi>>, HashEqHash<Ptr<Phi>>, HashEqEq<Ptr<Phi>>, ZoneAllocator<Ptr<Phi>>>;

#[cfg(feature = "v8")]
pub type RawHashSetValueNodeValueNodeFlatHashSetPolicy = raw_hash_set<
    FlatHashSetPolicy<Ptr<ValueNode>>,
    HashEqHash<Ptr<ValueNode>>,
    HashEqEq<Ptr<ValueNode>>,
    ZoneAllocator<Ptr<ValueNode>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetVirtualObject = raw_hash_set<
    FlatHashSetPolicy<Ptr<VirtualObject>>,
    HashEqHash<Ptr<VirtualObject>>,
    HashEqEq<Ptr<VirtualObject>>,
    ZoneAllocator<Ptr<VirtualObject>>,
>;

#[cfg(feature = "torque_base")]
pub type RawHashSetUsize = RawHashSetHash<NodeHashMapPolicy, hash<pair<usize, Ptr<Symbol>>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_iterator<Policy, T> {
    pub ctrl: Ptr<ctrl_t>,
    pub slot: Ptr<T>,
    pub _of: PhantomData<Policy>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, Params2, T> {
    pub ctrl: Ptr<ctrl_t>,
    pub slot: Ptr<T>,
    pub _of: PhantomData<(Policy, Params0, Params1, Params2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawHashSetIteratorHash<Policy, Params0, T> {
    pub ctrl: Ptr<ctrl_t>,
    pub slot: Ptr<T>,
    pub _of: PhantomData<(Policy, Params0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_iterator_2<Policy, Params0, Params1, T> {
    pub ctrl: Ptr<ctrl_t>,
    pub slot: Ptr<T>,
    pub _of: PhantomData<(Policy, Params0, Params1)>,
}

impl<Policy: Copy, T: Copy> raw_hash_set_iterator<Policy, T> {
    /// PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn deref<U: Copy>(&self) -> Ptr<U>
    where
        Policy: Element<T, U>,
    {
        self.assert_is_full(c"operator*()".p());
        self.unchecked_deref::<U>()
    }

    /// PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.assert_is_full(c"operator++".p());
        self.m().ctrl = self.ctrl.add(1);
        self.m().slot = self.slot.add(1);
        self.skip_empty_or_deleted();
        if *self.ctrl == ctrl_t_::SENTINEL {
            self.m().slot = Ptr::null();
        }
        self.p()
    }

    #[inline]
    pub unsafe fn with_ctrl(ctrl: Ptr<ctrl_t>, slot: Ptr<T>, generation_ptr: Ptr<u8>) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        let this = Self { ctrl, slot, _of: PhantomData };
        // This assumption helps the compiler know that any non-end iterator is
        // not equal to any end iterator.
        this
    }

    /// For end() iterators.
    #[inline]
    pub unsafe fn new(generation_ptr: Ptr<u8>) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl: Ptr::null(), slot: Ptr::null(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn assert_is_full(&self, operation: Ptr<i8>) {
        assert_is_full(
            self.ctrl.p(),
            self.slot.cast(),
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
            operation,
        );
    }

    /// Fixes up `ctrl` to point to a full or sentinel by advancing `ctrl` and
    /// `slot` until they reach one.
    #[inline]
    pub unsafe fn skip_empty_or_deleted(&self) {
        while is_empty_or_deleted(*self.ctrl) {
            self.m().ctrl = self.ctrl.add(1);
            self.m().slot = self.slot.add(1);
        }
    }

    /// An equality check which skips ABSL Hardening iterator invalidation
    /// checks.
    /// Should be used when the lifetimes of the iterators are well-enough
    /// understood to prove that they cannot be invalid.
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot == b.slot() }

    /// Dereferences the iterator without ABSL Hardening iterator invalidation
    /// checks.
    #[inline]
    pub unsafe fn unchecked_deref<U: Copy>(self) -> Ptr<U>
    where
        Policy: Element<T, U>,
    {
        common_policy_traits::<Policy>::element::<_, U, Policy>(self.slot)
    }

    #[inline]
    pub unsafe fn slot(self) -> Ptr<T> { self.slot }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy, U: Copy>
    RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
{
    #[inline]
    pub unsafe fn deref(&self) -> Ptr<T>
    where
        Policy: Element<U, T>,
    {
        self.assert_is_full(c"operator*()".p());
        self.unchecked_deref()
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.assert_is_full(c"operator++".p());
        self.m().ctrl = self.ctrl.add(1);
        self.m().slot = self.slot.add(1);
        self.skip_empty_or_deleted();
        if *self.ctrl == ctrl_t_::SENTINEL {
            self.m().slot = Ptr::null();
        }
        self.p()
    }

    #[inline]
    pub unsafe fn with_ctrl(ctrl: Ptr<ctrl_t>, slot: Ptr<U>, generation_ptr: Ptr<u8>) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        let this = Self { ctrl, slot, _of: PhantomData };
        // This assumption helps the compiler know that any non-end iterator is
        // not equal to any end iterator.
        this
    }

    #[inline]
    pub unsafe fn new(generation_ptr: Ptr<u8>) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl: Ptr::null(), slot: Ptr::null(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn assert_is_full(&self, operation: Ptr<i8>) {
        assert_is_full(
            self.ctrl.p(),
            self.slot.cast(),
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
            operation,
        );
    }

    #[inline]
    pub unsafe fn skip_empty_or_deleted(&self) {
        while is_empty_or_deleted(*self.ctrl) {
            self.m().ctrl = self.ctrl.add(1);
            self.m().slot = self.slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot == b.slot() }

    #[inline]
    pub unsafe fn unchecked_deref(self) -> Ptr<T>
    where
        Policy: Element<U, T>,
    {
        common_policy_traits::<Policy>::element::<_, T, Policy>(self.slot)
    }

    #[inline]
    pub unsafe fn slot(self) -> Ptr<U> { self.slot }
}

impl<Policy: Copy, Params0: Copy, T: Copy> RawHashSetIteratorHash<Policy, Params0, T> {
    #[inline]
    pub unsafe fn deref<U: Copy, V: Copy>(&self) -> Ptr<U>
    where
        V: Element<T, U>,
    {
        self.assert_is_full(c"operator*()".p());
        self.unchecked_deref::<U, V>()
    }

    /// PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn arrow<U: Copy, V: Copy>(&self) -> Ptr<U>
    where
        V: Element<T, U>,
    {
        self.assert_is_full(c"operator->".p());
        self.deref::<U, V>()
    }

    #[inline]
    pub unsafe fn with_ctrl(ctrl: Ptr<ctrl_t>, slot: Ptr<T>, generation_ptr: Ptr<u8>) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        let this = Self { ctrl, slot, _of: PhantomData };
        // This assumption helps the compiler know that any non-end iterator is
        // not equal to any end iterator.
        this
    }

    #[inline]
    pub unsafe fn new(generation_ptr: Ptr<u8>) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl: Ptr::null(), slot: Ptr::null(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn assert_is_full(&self, operation: Ptr<i8>) {
        assert_is_full(
            self.ctrl.p(),
            self.slot.cast(),
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
            operation,
        );
    }

    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot == b.slot() }

    #[inline]
    pub unsafe fn unchecked_deref<U: Copy, V: Copy>(self) -> Ptr<U>
    where
        V: Element<T, U>,
    {
        common_policy_traits::<Policy>::element::<_, U, V>(self.slot)
    }

    #[inline]
    pub unsafe fn slot(self) -> Ptr<T> { self.slot }
}

impl<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy> raw_hash_set_iterator_2<Policy, Params0, Params1, T> {
    #[inline]
    pub unsafe fn deref<U: Copy>(&self) -> Ptr<U>
    where
        Policy: Element<T, U>,
    {
        self.assert_is_full(c"operator*()".p());
        self.unchecked_deref::<U>()
    }

    #[inline]
    pub unsafe fn with_ctrl(ctrl: Ptr<ctrl_t>, slot: Ptr<T>, generation_ptr: Ptr<u8>) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        let this = Self { ctrl, slot, _of: PhantomData };
        // This assumption helps the compiler know that any non-end iterator is
        // not equal to any end iterator.
        this
    }

    #[inline]
    pub unsafe fn new(generation_ptr: Ptr<u8>) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl: Ptr::null(), slot: Ptr::null(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn assert_is_full(&self, operation: Ptr<i8>) {
        assert_is_full(
            self.ctrl.p(),
            self.slot.cast(),
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
            operation,
        );
    }

    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot == b.slot() }

    #[inline]
    pub unsafe fn unchecked_deref<U: Copy>(self) -> Ptr<U>
    where
        Policy: Element<T, U>,
    {
        common_policy_traits::<Policy>::element::<_, U, Policy>(self.slot)
    }

    #[inline]
    pub unsafe fn slot(self) -> Ptr<T> { self.slot }
}

impl<T: Copy, U: Copy> raw_hash_set_iterator<FlatHashMapPolicy<T, U>, map_slot_type<T, U>> {
    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<pair<T, U>> {
        self.assert_is_full(c"operator->".p());
        self.deref::<pair<T, U>>()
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
    pub unsafe fn arrow(&self) -> Ptr<pair<T, U>> {
        self.assert_is_full(c"operator->".p());
        self.deref()
    }
}

impl<T: Copy, U: Copy, Params0: Copy>
    RawHashSetIteratorHash<FlatHashMapPolicy<Ptr<T>, U>, Params0, map_slot_type<Ptr<T>, U>>
{
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.assert_is_full(c"operator++".p());
        self.m().ctrl = self.ctrl.add(1);
        self.m().slot = self.slot.add(1);
        self.skip_empty_or_deleted();
        if *self.ctrl == ctrl_t_::SENTINEL {
            self.m().slot = Ptr::null();
        }
        self.p()
    }

    #[inline]
    pub unsafe fn skip_empty_or_deleted(&self) {
        while is_empty_or_deleted(*self.ctrl) {
            self.m().ctrl = self.ctrl.add(1);
            self.m().slot = self.slot.add(1);
        }
    }
}

impl<T: Copy, Params0: Copy, Params1: Copy> raw_hash_set_iterator_2<FlatHashSetPolicy<T>, Params0, Params1, T> {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.assert_is_full(c"operator++".p());
        self.m().ctrl = self.ctrl.add(1);
        self.m().slot = self.slot.add(1);
        self.skip_empty_or_deleted();
        if *self.ctrl == ctrl_t_::SENTINEL {
            self.m().slot = Ptr::null();
        }
        self.p()
    }

    #[inline]
    pub unsafe fn skip_empty_or_deleted(&self) {
        while is_empty_or_deleted(*self.ctrl) {
            self.m().ctrl = self.ctrl.add(1);
            self.m().slot = self.slot.add(1);
        }
    }
}

#[inline]
pub unsafe fn eq_3<Policy: Copy, Params0: Copy, T: Copy>(
    a: Ptr<RawHashSetIteratorHash<Policy, Params0, T>>,
    b: Ptr<RawHashSetIteratorHash<Policy, Params0, T>>,
) -> bool {
    assert_is_valid_for_comparison(
        a.ctrl.p(),
        a.slot.cast(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    assert_is_valid_for_comparison(
        b.ctrl.p(),
        b.slot.cast(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    assert_same_container(
        a.ctrl.p(),
        b.ctrl.p(),
        a.slot.cast(),
        b.slot.cast(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    a.unchecked_equals(*b)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn eq<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy, U: Copy>(
    a: Ptr<RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>>,
    b: Ptr<RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>>,
) -> bool {
    assert_is_valid_for_comparison(
        a.ctrl.p(),
        a.slot.cast(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    assert_is_valid_for_comparison(
        b.ctrl.p(),
        b.slot.cast(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    assert_same_container(
        a.ctrl.p(),
        b.ctrl.p(),
        a.slot.cast(),
        b.slot.cast(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    a.unchecked_equals(*b)
}

#[inline]
pub unsafe fn eq_2<Policy: Copy, T: Copy>(
    a: Ptr<raw_hash_set_iterator<Policy, T>>,
    b: Ptr<raw_hash_set_iterator<Policy, T>>,
) -> bool {
    assert_is_valid_for_comparison(
        a.ctrl.p(),
        a.slot.cast(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    assert_is_valid_for_comparison(
        b.ctrl.p(),
        b.slot.cast(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    assert_same_container(
        a.ctrl.p(),
        b.ctrl.p(),
        a.slot.cast(),
        b.slot.cast(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    a.unchecked_equals(*b)
}

#[inline]
pub unsafe fn eq_4<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy>(
    a: Ptr<raw_hash_set_iterator_2<Policy, Params0, Params1, T>>,
    b: Ptr<raw_hash_set_iterator_2<Policy, Params0, Params1, T>>,
) -> bool {
    assert_is_valid_for_comparison(
        a.ctrl.p(),
        a.slot.cast(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    assert_is_valid_for_comparison(
        b.ctrl.p(),
        b.slot.cast(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    assert_same_container(
        a.ctrl.p(),
        b.ctrl.p(),
        a.slot.cast(),
        b.slot.cast(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    a.unchecked_equals(*b)
}

#[inline]
pub unsafe fn ne_3<Policy: Copy, Params0: Copy, T: Copy>(
    a: Ptr<RawHashSetIteratorHash<Policy, Params0, T>>,
    b: Ptr<RawHashSetIteratorHash<Policy, Params0, T>>,
) -> bool {
    !eq_3(a, b)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn ne<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy, U: Copy>(
    a: Ptr<RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>>,
    b: Ptr<RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>>,
) -> bool {
    !eq(a, b)
}

#[inline]
pub unsafe fn ne_2<Policy: Copy, T: Copy>(
    a: Ptr<raw_hash_set_iterator<Policy, T>>,
    b: Ptr<raw_hash_set_iterator<Policy, T>>,
) -> bool {
    !eq_2(a, b)
}

#[inline]
pub unsafe fn ne_4<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy>(
    a: Ptr<raw_hash_set_iterator_2<Policy, Params0, Params1, T>>,
    b: Ptr<raw_hash_set_iterator_2<Policy, Params0, Params1, T>>,
) -> bool {
    !eq_4(a, b)
}

rt::leads!([T: Copy, U: Copy] raw_hash_set_iterator<FlatHashMapPolicy<T, U>, map_slot_type<T, U>> => pair<T, U>, |this| this.arrow());

#[cfg(feature = "v8")]
rt::leads!([Params0: Copy, Params1: Copy, T: Copy, U: Copy] RawHashSetIteratorZoneAllocator<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>, map_slot_type<T, U>> => pair<T, U>, |this| this.arrow());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_const_iterator<Policy, T> {
    pub inner: raw_hash_set_iterator<Policy, T>,
    pub _of: PhantomData<Policy>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawHashSetConstIteratorZoneAllocator<Policy, Params0, Params1, Params2, T> {
    pub inner: RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, Params2, T>,
    pub _of: PhantomData<(Policy, Params0, Params1, Params2)>,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_const_iterator_2<Policy, Params0, Params1, T = Tagged<String, TaggedHeapObject>> {
    pub inner: raw_hash_set_iterator_2<Policy, Params0, Params1, T>,
    pub _of: PhantomData<(Policy, Params0, Params1)>,
}

impl<Policy: Copy, T: Copy> raw_hash_set_const_iterator<Policy, T> {
    /// Implicit construction from iterator.
    /// NOLINT
    #[inline]
    pub unsafe fn new(i: raw_hash_set_iterator<Policy, T>) -> Self { Self { inner: i, _of: PhantomData } }

    #[inline]
    pub unsafe fn deref<U: Copy>(&self) -> Ptr<U>
    where
        Policy: Element<T, U>,
    {
        self.inner.deref::<U>()
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.inner.inc();
        self.p()
    }

    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.inner.unchecked_equals(b.inner) }

    #[inline]
    pub unsafe fn slot(self) -> Ptr<T> { self.inner.slot() }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy, U: Copy>
    RawHashSetConstIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
{
    #[inline]
    pub unsafe fn new(i: RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>) -> Self {
        Self { inner: i, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.inner.unchecked_equals(b.inner) }

    #[inline]
    pub unsafe fn slot(self) -> Ptr<U> { self.inner.slot() }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy> raw_hash_set_const_iterator_2<Policy, Params0, Params1, T> {
    #[inline]
    pub unsafe fn new(i: raw_hash_set_iterator_2<Policy, Params0, Params1, T>) -> Self {
        Self { inner: i, _of: PhantomData }
    }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, T: Copy, U: Copy, V: Copy>
    RawHashSetConstIteratorZoneAllocator<Policy, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>, ZoneAllocator<U>, V>
{
    #[inline]
    pub unsafe fn deref(&self) -> Ptr<U>
    where
        Policy: Element<V, U>,
    {
        self.inner.deref()
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.inner.inc();
        self.p()
    }
}

impl<T: Copy, U: Copy> raw_hash_set_const_iterator<FlatHashMapPolicy<T, U>, map_slot_type<T, U>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<pair<T, U>> { self.inner.arrow() }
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
    pub unsafe fn arrow(&self) -> Ptr<pair<T, U>> { self.inner.arrow() }
}

#[inline]
pub unsafe fn eq_const_iterator_2<Policy: Copy, T: Copy>(
    a: Ptr<raw_hash_set_const_iterator<Policy, T>>,
    b: Ptr<raw_hash_set_const_iterator<Policy, T>>,
) -> bool {
    eq_2(a.inner.p(), b.inner.p())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn eq_const_iterator<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy, U: Copy>(
    a: Ptr<RawHashSetConstIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>>,
    b: Ptr<RawHashSetConstIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>>,
) -> bool {
    eq(a.inner.p(), b.inner.p())
}

#[inline]
pub unsafe fn ne_const_iterator_2<Policy: Copy, T: Copy>(
    a: Ptr<raw_hash_set_const_iterator<Policy, T>>,
    b: Ptr<raw_hash_set_const_iterator<Policy, T>>,
) -> bool {
    !eq_const_iterator_2(a, b)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn ne_const_iterator<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy, U: Copy>(
    a: Ptr<RawHashSetConstIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>>,
    b: Ptr<RawHashSetConstIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>>,
) -> bool {
    !eq_const_iterator(a, b)
}

#[cfg(feature = "v8")]
rt::leads!([T: Copy, U: Copy] raw_hash_set_const_iterator<FlatHashMapPolicy<T, U>, map_slot_type<T, U>> => pair<T, U>, |this| this.arrow());

#[cfg(feature = "v8")]
rt::leads!([Params0: Copy, Params1: Copy, T: Copy, U: Copy] RawHashSetConstIteratorZoneAllocator<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>, map_slot_type<T, U>> => pair<T, U>, |this| this.arrow());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmplaceDecomposable<T> {
    pub s: Ptr<T>,
}

impl<K: Copy, T: Copy> EmplaceDecomposable<raw_hash_set_2<FlatHashMapPolicy<K, T>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call<Args0: Copy, Args1: Copy, U: Copy, V: Copy>(
        &self,
        key: Ptr<K>,
        args: Ptr<K>,
        args_2: Ptr<U>,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<K, T>, map_slot_type<K, T>>, bool>
    where
        raw_hash_set_2<FlatHashMapPolicy<K, T>>:
            FindOrPrepareInsertSmallI32<K, map_slot_type<K, T>> + EqualTo<K, map_slot_type<K, T>, K>,
        pair<K, T>: iterator::New<K, U, Args0, Args1> + iterator::New<K, U, Args0, Args1>,
        HashElement<V, true, 0>: Call<K, K>,
        FlatHashMapPolicy<K, T>: Value,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<V, K, true, 0>, HashKey<V, K, true, 0>>,
    {
        let res = self.s.find_or_prepare_insert::<K, map_slot_type<K, T>, V>(key);
        if res.second {
            self.s.emplace_at::<Args0, Args1, U>(res.first, args, args_2);
        }
        pair::with_u1(self.s.non_iterable_iterator_at_slot(res.first), res.second)
    }
}

impl<T: Copy, U: Copy> EmplaceDecomposable<raw_hash_set_2<FlatHashMapPolicy<Ptr<T>, U>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_2<Args1: Copy>(
        &self,
        key: Ptr<Ptr<T>>,
        args: Ptr<Ptr<T>>,
        args_2: Ptr<U>,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<Ptr<T>, U>, map_slot_type<Ptr<T>, U>>, bool>
    where
        raw_hash_set_2<FlatHashMapPolicy<Ptr<T>, U>>: FindOrPrepareInsertSmallI32<Ptr<T>, map_slot_type<Ptr<T>, U>>
            + EqualTo<Ptr<T>, map_slot_type<Ptr<T>, U>, Ptr<T>>,
        HashEqHash<Ptr<T>>: HashWithSeed_2<T, Ptr<T>>,
        FlatHashMapPolicy<Ptr<T>, U>: Value,
        FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<
                HashKey<HashEqHash<Ptr<T>>, Ptr<T>, true, 0>,
                HashKey<HashEqHash<Ptr<T>>, Ptr<T>, true, 0>,
            >,
        pair<Ptr<T>, U>:
            iterator::New<Ptr<T>, Ptr<U>, Ptr<Ptr<T>>, Args1> + iterator::New<Ptr<T>, Ptr<U>, Ptr<Ptr<T>>, Args1>,
    {
        let res = self.s.find_or_prepare_insert::<Ptr<T>, map_slot_type<Ptr<T>, U>, HashEqHash<Ptr<T>>>(key);
        if res.second {
            self.s.emplace_at_2::<Ptr<Ptr<T>>, Args1, Ptr<T>, U>(res.first, args, args_2);
        }
        pair::with_u1(self.s.non_iterable_iterator_at_slot(res.first), res.second)
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, T: Copy, Params0: Copy, Params1: Copy>
    EmplaceDecomposable<raw_hash_set<FlatHashMapPolicy<K, T>, Params0, Params1, ZoneAllocator<pair<K, T>>>>
{
    #[inline]
    pub unsafe fn call_2<Args0: Copy, Args1: Copy, U: Copy>(
        &self,
        key: Ptr<K>,
        args: Ptr<K>,
        args_2: Ptr<T>,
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
        raw_hash_set<FlatHashMapPolicy<K, T>, Params0, Params1, ZoneAllocator<pair<K, T>>>:
            FindOrPrepareInsertSmall<K, map_slot_type<K, T>> + ToSlot<map_slot_type<K, T>>,
        HashElement<Params0, true, 0>: Call<K, K>,
        FlatHashMapPolicy<K, T>: Value_2<Params0, Params1, ZoneAllocator<pair<K, T>>>,
        pair<K, T>: iterator::New<K, T, Args0, Args1> + iterator::New<K, T, Args0, Args1>,
        hash_policy_traits<FlatHashMapPolicy<K, T>>:
            Apply<Ptr<EqualElement<K, Params1>>, pair<K, T>, bool, EqualElement<K, Params1>, Ptr<pair<K, T>>, U>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<Params0, K, true, 0>, HashKey<Params0, K, true, 0>>,
    {
        let res = self.s.find_or_prepare_insert::<K, map_slot_type<K, T>, U>(key);
        if res.second {
            self.s.emplace_at::<Args0, Args1, K, T>(res.first, args, args_2);
        }
        pair::with_u1(self.s.non_iterable_iterator_at_slot(res.first), res.second)
    }
}

impl<T: Copy, Args1: Copy, Params0: Copy>
    EmplaceDecomposable<RawHashSetHash<FlatHashMapPolicy<Ptr<T>, Args1>, Params0>>
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call(
        &self,
        key: Ptr<Ptr<T>>,
        args: Ptr<Ptr<T>>,
        args_2: Ptr<Args1>,
    ) -> pair<RawHashSetIteratorHash<FlatHashMapPolicy<Ptr<T>, Args1>, Params0, map_slot_type<Ptr<T>, Args1>>, bool>
    where
        RawHashSetHash<FlatHashMapPolicy<Ptr<T>, Args1>, Params0>:
            FindOrPrepareInsertSmallUsize<Ptr<T>, map_slot_type<Ptr<T>, Args1>> + Construct<T, Args1, Ptr<Ptr<T>>>,
        HashElement<Params0, false, 8>: Call<Ptr<T>, Ptr<T>>,
        FlatHashMapPolicy<Ptr<T>, Args1>: Value_4<Params0>,
        HashEqEq<Ptr<T>>: CallWithValue<T, T, Ptr<T>>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<Params0, Ptr<T>, false, 8>, HashKey<Params0, Ptr<T>, false, 8>>,
    {
        let res = self.s.find_or_prepare_insert::<Ptr<T>, map_slot_type<Ptr<T>, Args1>>(key);
        if res.second {
            self.s.emplace_at(res.first, args, args_2);
        }
        pair::with_u1(self.s.non_iterable_iterator_at_slot(res.first), res.second)
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, Args1: Copy, Params0: Copy, Params1: Copy>
    EmplaceDecomposable<raw_hash_set<FlatHashMapPolicy<K, Args1>, Params0, Params1, ZoneAllocator<pair<K, Args1>>>>
{
    #[inline]
    pub unsafe fn call<Args0: Copy>(
        &self,
        key: Ptr<K>,
        args: Ptr<K>,
        args_2: Ptr<Args1>,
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
        raw_hash_set<FlatHashMapPolicy<K, Args1>, Params0, Params1, ZoneAllocator<pair<K, Args1>>>:
            FindOrPrepareInsertSmall<K, map_slot_type<K, Args1>> + ToSlot<map_slot_type<K, Args1>>,
        HashElement<Params0, true, 0>: Call<K, K>,
        FlatHashMapPolicy<K, Args1>: Value_2<Params0, Params1, ZoneAllocator<pair<K, Args1>>>,
        pair<K, Args1>: ConstructWithU1<K, Args1, Args0, Args1> + ConstructWithU1<K, Args1, Args0, Args1>,
        hash_policy_traits<FlatHashMapPolicy<K, Args1>>: Apply<
                Ptr<EqualElement<K, Params1>>,
                pair<K, Args1>,
                bool,
                EqualElement<K, Params1>,
                Ptr<pair<K, Args1>>,
                (),
            >,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<Params0, K, true, 0>, HashKey<Params0, K, true, 0>>,
    {
        let res = self.s.find_or_prepare_insert::<K, map_slot_type<K, Args1>, ()>(key);
        if res.second {
            self.s.emplace_at_move::<Args0>(res.first, args, args_2);
        }
        pair::with_u1(self.s.non_iterable_iterator_at_slot(res.first), res.second)
    }
}

impl<T: Copy> EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<T>>> {
    #[inline]
    pub unsafe fn call<K: Copy, Args0: Copy, U: Copy>(
        &self,
        key: Ptr<K>,
        args: Ptr<K>,
    ) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<T>, T>, bool>
    where
        raw_hash_set_2<FlatHashSetPolicy<T>>: FindOrPrepareInsertSmallI32<K, T> + EqualTo<K, T, K>,
        Ptr<T>: ConstructAtChunkSourceChunk<K, Args0, 0, 0, false>,
        HashElement<U, true, 0>: Call<K, K>,
        FlatHashSetPolicy<T>: Value,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<U, K, true, 0>, HashKey<U, K, true, 0>>,
    {
        let res = self.s.find_or_prepare_insert::<K, T, U>(key);
        if res.second {
            self.s.emplace_at::<Args0, K>(res.first, *args);
        }
        pair::with_u1(self.s.non_iterable_iterator_at_slot(res.first), res.second)
    }
}

impl<K: Copy> EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<K>>> {
    #[inline]
    pub unsafe fn call_2<T: Copy>(
        &self,
        key: Ptr<K>,
        args: Ptr<K>,
    ) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<K>, K>, bool>
    where
        raw_hash_set_2<FlatHashSetPolicy<K>>: FindOrPrepareInsert<K, K, T>,
        Ptr<K>: ConstructAtChunkSourceChunk<Ptr<K>, Ptr<K>, 0, 0, false>,
    {
        let res = <raw_hash_set_2<FlatHashSetPolicy<K>> as FindOrPrepareInsert<K, K, T>>::find_or_prepare_insert(
            &self.s, key,
        );
        if res.second {
            self.s.emplace_at::<Ptr<K>, Ptr<K>>(res.first, args);
        }
        pair::with_u1(self.s.non_iterable_iterator_at_slot(res.first), res.second)
    }
}

impl<T: Copy, Params0: Copy, Params1: Copy>
    EmplaceDecomposable<raw_hash_set_2_2<FlatHashSetPolicy<T>, Params0, Params1>>
{
    #[inline]
    pub unsafe fn call<K: Copy, Args0: Copy>(
        &self,
        key: Ptr<K>,
        args: Ptr<K>,
    ) -> pair<raw_hash_set_iterator_2<FlatHashSetPolicy<T>, Params0, Params1, T>, bool>
    where
        raw_hash_set_2_2<FlatHashSetPolicy<T>, Params0, Params1>: FindOrPrepareInsertSooDfaState<K, T>,
        HashElement<Params0, false, 8>: Call<K, K>,
        hash_policy_traits<FlatHashSetPolicy<T>>:
            Apply<EqualElement<K, Params1>, T, bool, EqualElement<K, Params1>, Ptr<T>, ()>,
        FlatHashSetPolicy<T>: Value_3<Params0, Params1>,
        Ptr<T>: ConstructAtChunkSourceChunk<K, Args0, 0, 0, false>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<Params0, K, false, 8>, HashKey<Params0, K, false, 8>>,
    {
        let res = self.s.find_or_prepare_insert::<K, T, T>(key);
        if res.second {
            self.s.emplace_at::<Args0, K>(res.first, *args);
        }
        pair::with_u1(self.s.non_iterable_iterator_at_slot(res.first), res.second)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, Params0: Copy, Params1: Copy>
    EmplaceDecomposable<raw_hash_set<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>>>
{
    #[inline]
    pub unsafe fn call<K: Copy, Args0: Copy>(
        &self,
        key: Ptr<K>,
        args: Ptr<K>,
    ) -> pair<RawHashSetIteratorZoneAllocator<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>, T>, bool>
    where
        raw_hash_set<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>>:
            raw_hash_map::FindOrPrepareInsert<K, T, ()>,
        Ptr<T>: ConstructAtChunkSourceChunk<K, Args0, 0, 0, false>,
    {
        let res = <raw_hash_set<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>> as raw_hash_map::FindOrPrepareInsert<K, T, ()>>::find_or_prepare_insert(&self.s, key);
        if res.second {
            self.s.emplace_at::<Args0, K>(res.first, *args);
        }
        pair::with_u1(self.s.non_iterable_iterator_at_slot(res.first), res.second)
    }
}

impl<Policy: Copy> raw_hash_set_2<Policy> {
    #[inline]
    pub unsafe fn soo_enabled<T: Copy>() -> bool { fits_in_soo_slot(size_of::<T>(), align_of::<T>()) }

    #[inline]
    pub unsafe fn default_capacity<T: Copy>() -> usize { if Self::soo_enabled::<T>() { soo_capacity() } else { 0 } }

    /// Whether this table is in SOO mode or non-SOO mode.
    #[inline]
    pub unsafe fn is_soo<T: Copy>(&self) -> bool {
        Self::soo_enabled::<T>() && self.maybe_invalid_capacity().is_small()
    }

    #[inline]
    pub unsafe fn is_full_soo<T: Copy>(&self) -> bool { self.is_soo::<T>() && !self.empty_when_small() }

    #[inline]
    pub unsafe fn is_small(&self) -> bool { self.common().is_small() }

    #[inline]
    pub unsafe fn empty_when_small(&self) -> bool { self.common().empty_when_small() }

    /// Note: can't use `= default` due to non-default noexcept (causes
    /// problems for some compilers). NOLINTNEXTLINE
    #[inline]
    pub unsafe fn new<const N: bool>() -> Self
    where
        CommonFields: CreateDefault<N>,
    {
        Self { common: <CommonFields as CreateDefault<N>>::create_default(), _of: PhantomData }
    }

    #[inline(never)]
    pub unsafe fn new_move<const N: bool, T: Copy, U: Copy, V: Copy, const M: bool>(that: Ptr<Self>) -> Self
    where
        CommonFields: CreateDefault<M>,
    {
        let this = Self {
            common: if common_policy_traits::<Policy>::transfer_uses_memcpy::<N>() || !that.is_full_soo::<T>() {
                *that.common_mut()
            } else {
                CommonFields::new_full_soo_tag_t(
                    full_soo_tag_t { _empty: 0 },
                    that.common_mut().soo_has_tried_sampling(),
                )
            },
            _of: PhantomData,
        };
        _ = *that.hash_ref_mut::<U>();
        _ = *that.eq_ref_mut::<V>();
        _ = *that.char_alloc_ref_mut();
        *that.common_mut().m() = <CommonFields as CreateDefault<M>>::create_default();
        this
    }

    #[inline]
    pub unsafe fn assign_move(&self, that: Ptr<Self>) -> Ptr<Self>
    where
        Self: AssignImpl,
    {
        // TODO(sbenza): We should only use the operations from the noexcept clause
        // to make sure we actually adhere to that contract.
        // NOLINTNEXTLINE: not returning *this for performance.
        self.move_assign(that, rt::zeroed!(false_type))
    }

    #[inline]
    pub unsafe fn destroy<const N: u32>(&self)
    where
        DtorPolicy: ROf<N, 8>,
    {
        self.destructor_impl_3::<N>();
    }

    #[inline]
    pub unsafe fn destroy_3<const N: u32, const M: u16>(&self)
    where
        DtorPolicy: ROf<N, M>,
        Self: GetDeallocBackingArrayFn,
    {
        self.destructor_impl_4::<N, M>();
    }

    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        Self: POf,
    {
        self.destructor_impl();
    }

    #[inline]
    pub unsafe fn begin_mut<T: Copy>(&self) -> raw_hash_set_iterator<Policy, T> {
        if self.empty() {
            return self.end_mut::<T>();
        }
        if self.is_small() {
            return self.single_iterator::<T>();
        }
        let it = raw_hash_set_iterator::<Policy, T>::with_ctrl(
            self.control(),
            self.slot_array::<T>(self.capacity()),
            self.common_mut().generation_ptr(),
        );
        it.skip_empty_or_deleted();
        it
    }

    #[inline]
    pub unsafe fn end_mut<T: Copy>(&self) -> raw_hash_set_iterator<Policy, T> {
        raw_hash_set_iterator::new(self.common_mut().generation_ptr())
    }

    #[inline]
    pub unsafe fn begin<T: Copy>(&self) -> raw_hash_set_const_iterator<Policy, T> {
        raw_hash_set_const_iterator::new(self.begin_mut::<T>())
    }

    #[inline]
    pub unsafe fn end<T: Copy>(&self) -> raw_hash_set_const_iterator<Policy, T> {
        raw_hash_set_const_iterator::new(self.end_mut::<T>())
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.size() == 0 }

    #[inline]
    pub unsafe fn size(&self) -> usize {
        let size = self.common().size();
        size
    }

    #[inline]
    pub unsafe fn capacity(&self) -> usize {
        let cap = self.common().capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        cap
    }

    #[inline]
    pub unsafe fn clear<const N: bool, const M: u32, const K: u32>(&self)
    where
        Ptr<CommonFields>: SingleSlotAddress<N> + DecrementSmallSize<N>,
        AllocPolicyP<M, K, M>: POf_2,
        Self: GetDestroySlotFn,
    {
        clear::<N>(
            self.common_mut(),
            Self::get_alloc_policy::<M, K>(),
            <Self as GetDestroySlotFn>::get_destroy_slot_fn(),
        );
    }

    /// This overload kicks in when the argument is an rvalue of init_type. Its
    /// purpose is to handle brace-init-list arguments.
    ///
    ///   flat_hash_map<std::string, int> s;
    ///   s.insert({"abc", 42});
    #[inline]
    pub unsafe fn insert<T: Copy, U: Copy, V: Copy>(&self, mut value: T) -> pair<raw_hash_set_iterator<Policy, U>, bool>
    where
        hash_policy_traits<Policy>: Apply<
                Ptr<EmplaceDecomposable<Self>>,
                T,
                pair<raw_hash_set_iterator<Policy, U>, bool>,
                EmplaceDecomposable<Self>,
                T,
                V,
            >,
    {
        self.emplace_2::<T, T, U, V>(value.p())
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
    pub unsafe fn emplace_2<Args0: Copy, T: Copy, U: Copy, V: Copy>(
        &self,
        args: Ptr<T>,
    ) -> pair<raw_hash_set_iterator<Policy, U>, bool>
    where
        hash_policy_traits<Policy>: Apply<
                Ptr<EmplaceDecomposable<Self>>,
                T,
                pair<raw_hash_set_iterator<Policy, U>, bool>,
                EmplaceDecomposable<Self>,
                Args0,
                V,
            >,
    {
        <hash_policy_traits<Policy> as Apply<
            Ptr<EmplaceDecomposable<Self>>,
            T,
            pair<raw_hash_set_iterator<Policy, U>, bool>,
            EmplaceDecomposable<Self>,
            Args0,
            V,
        >>::apply(Ptr::to(&mut EmplaceDecomposable::<raw_hash_set_2<Policy>> { s: self.p() }), args)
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
    pub unsafe fn erase<K: Copy, T: Copy, U: Copy>(&self, key: Ptr<K>) -> usize
    where
        Self: EqualTo<K, T, K> + Erase<Policy, T>,
        HashElement<U, true, 0>: Call<K, K>,
    {
        let it = self.find_mut::<K, T, U>(key);
        if it.unchecked_equals(self.end_mut::<T>()) {
            return 0;
        }
        <Self as Erase<Policy, T>>::erase(self, it);
        1
    }

    /// This overload is necessary because otherwise erase<K>(const K&) would be
    /// a better match if non-const iterator is passed as an argument.
    #[inline]
    pub unsafe fn erase_raw_hash_set_iterator<T: Copy>(&self, it: raw_hash_set_iterator<Policy, T>) {
        it.assert_is_full(c"erase()".p());
        self.erase_meta_only(raw_hash_set_const_iterator::new(it));
    }

    /// The API of find() has one extension: the type of the key argument doesn't
    /// have to be key_type. This is so called heterogeneous key support.
    #[inline]
    pub unsafe fn find_mut<K: Copy, T: Copy, U: Copy>(&self, key: Ptr<K>) -> raw_hash_set_iterator<Policy, T>
    where
        Self: EqualTo<K, T, K>,
        HashElement<U, true, 0>: Call<K, K>,
    {
        if self.is_small() {
            return self.find_small_2::<K, T>(key);
        }
        self.find_large::<K, T, U>(*key)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find_mut_string<T: Copy>(&self, key: Ptr<string>) -> raw_hash_set_iterator<Policy, T>
    where
        Self: EqualTo<Ptr<string>, T, string> + EqualTo<string_view, T, string_view>,
    {
        if self.is_small() {
            return self.find_small::<string, T>(key);
        }
        self.find_large::<string_view, T, StringHash>(key.to_basic_string_view())
    }

    #[inline]
    pub unsafe fn find<K: Copy, T: Copy, U: Copy>(&self, key: Ptr<K>) -> raw_hash_set_const_iterator<Policy, T>
    where
        Self: EqualTo<K, T, K>,
        HashElement<U, true, 0>: Call<K, K>,
    {
        raw_hash_set_const_iterator::new(self.find_mut::<K, T, U>(key))
    }

    #[inline]
    pub unsafe fn contains<K: Copy, T: Copy, U: Copy>(&self, key: Ptr<K>) -> bool
    where
        Self: Find<K, Policy, T, U>,
    {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !<Self as Find<K, Policy, T, U>>::find(self, key).unchecked_equals(self.end::<T>())
    }

    #[inline]
    pub unsafe fn destroy_with_slot<T: Copy, U: Copy>(&self, slot: Ptr<T>)
    where
        Policy: DestroyWithAlloc<allocator<U>, T>,
    {
        let mut alloc_ = allocator::<U>::new(*self.char_alloc_ref_mut());
        common_policy_traits::<Policy>::destroy::<allocator<U>, T>(alloc_.p(), slot);
    }

    #[inline]
    pub unsafe fn transfer<T: Copy, U: Copy>(&self, to: Ptr<T>, from: Ptr<T>)
    where
        common_policy_traits<Policy>: Transfer<allocator<U>, T, false>,
    {
        let mut alloc_ = allocator::<U>::new(*self.char_alloc_ref_mut());
        <common_policy_traits<Policy> as Transfer<allocator<U>, T, false>>::transfer(alloc_.p(), to, from);
    }

    /// TODO(b/289225379): consider having a helper class that has the impls for
    /// SOO functionality.
    #[inline(always)]
    pub unsafe fn find_small_2<K: Copy, T: Copy>(&self, key: Ptr<K>) -> raw_hash_set_iterator<Policy, T>
    where
        Self: EqualTo<K, T, K>,
    {
        if self.empty_when_small()
            || !{
                let a = self.single_slot::<T>();
                <Self as EqualTo<K, T, K>>::equal_to(self, *key, a)
            }
        {
            self.end_mut::<T>()
        } else {
            self.single_iterator::<T>()
        }
    }

    #[inline(always)]
    pub unsafe fn find_small<K: Copy, T: Copy>(&self, key: Ptr<K>) -> raw_hash_set_iterator<Policy, T>
    where
        Self: EqualTo<Ptr<K>, T, K>,
    {
        if self.empty_when_small() || !<Self as EqualTo<Ptr<K>, T, K>>::equal_to(self, key, self.single_slot::<T>()) {
            self.end_mut::<T>()
        } else {
            self.single_iterator::<T>()
        }
    }

    #[inline]
    pub unsafe fn find_large<K: Copy, T: Copy, U: Copy>(&self, key: K) -> raw_hash_set_iterator<Policy, T>
    where
        HashElement<U, true, 0>: Call<K, K>,
        Self: EqualTo<K, T, K>,
    {
        self.prefetch_heap_block();
        let hash = self.hash_of::<K, _, U>(key);
        let cap = self.common_mut().capacity();
        let seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = self.control();
        let slot_array = self.slot_array::<T>(cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(seq.offset()));
            prefetch_to_local_cache(slot_array.add(seq.offset()).cast());
            // Predict one iteration (common case for find-hit).
            let match_ = g.match_(h2);
            if match_.to_bool() {
                loop {
                    let offset = seq.offset_with_usize(match_.deref() as usize);
                    if <Self as EqualTo<K, T, K>>::equal_to(self, key, slot_array.add(offset)) {
                        return self.iterator_at_ptr::<T>(ctrl.add(offset), slot_array.add(offset).cast());
                    }
                    if !match_.inc().to_bool() {
                        break;
                    }
                }
            }
            if g.mask_empty().to_bool() {
                return self.end_mut::<T>();
            }
            seq.next();
        }
    }

    /// Returns true if the table needs to be sampled. This keeps track of whether
    /// sampling has already been evaluated and ensures that it can only return
    /// true on its first evaluation. All subsequent calls will return false.
    ///
    /// This should be called on insertion into an empty SOO table and in copy
    /// construction when the size can fit in SOO capacity.
    #[inline]
    pub unsafe fn should_sample_soo(&self) -> bool { false }

    #[inline]
    pub unsafe fn destructor_impl_3<const N: u32>(&self)
    where
        DtorPolicy: ROf<N, 8>,
    {
        if swisstable_generations_enabled() && self.maybe_invalid_capacity().is_moved_from() {
            return;
        }
        if self.capacity() == 0 {
            return;
        }
        destruct::<false>(self.common_mut(), Self::get_dtor_policy::<N, 8>());
    }

    #[inline]
    pub unsafe fn destructor_impl_4<const N: u32, const M: u16>(&self)
    where
        DtorPolicy: ROf<N, M>,
        Self: GetDeallocBackingArrayFn,
    {
        if swisstable_generations_enabled() && self.maybe_invalid_capacity().is_moved_from() {
            return;
        }
        if self.is_small()
            && (common_policy_traits::<Policy>::destroy_is_trivial_allocator() || self.empty_when_small())
        {
            return;
        }
        destruct_with_dealloc::<true>(
            self.common_mut(),
            Self::get_dtor_policy::<N, M>(),
            <Self as GetDeallocBackingArrayFn>::get_dealloc_backing_array_fn(),
        );
    }

    #[inline]
    pub unsafe fn destructor_impl(&self)
    where
        Self: POf,
    {
        if swisstable_generations_enabled() && self.maybe_invalid_capacity().is_moved_from() {
            return;
        }
        if self.capacity() == 0 {
            return;
        }
        destruct::<false>(self.common_mut(), Self::get_dtor_policy_2());
    }

    /// Erases, but does not destroy, the value pointed to by `it`.
    ///
    /// This merely updates the pertinent control byte. This can be used in
    /// conjunction with Policy::transfer to move the object to another place.
    #[inline]
    pub unsafe fn erase_meta_only<T: Copy>(&self, it: raw_hash_set_const_iterator<Policy, T>) {
        if self.is_small() {
            self.erase_meta_only_small::<T>();
            return;
        }
        self.erase_meta_only_large(it);
    }

    #[inline]
    pub unsafe fn erase_meta_only_small<T: Copy>(&self) {
        erase_meta_only_small(self.common_mut(), Self::soo_enabled::<T>(), size_of::<T>());
    }

    #[inline]
    pub unsafe fn erase_meta_only_large<T: Copy>(&self, it: raw_hash_set_const_iterator<Policy, T>) {
        // `it` can be non-iterable iterator, so we can't use
        // it.control().
        erase_meta_only_large(
            self.common_mut(),
            rt::ptr_diff(it.slot(), self.slot_array::<T>(self.capacity())) as usize,
            size_of::<T>(),
        );
    }

    #[inline(always)]
    pub unsafe fn equal_to<K: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(&self, key: T, slot: Ptr<U>) -> bool
    where
        hash_policy_traits<Policy>: Apply<Ptr<EqualElement<K, V, T>>, W, bool, EqualElement<K, V, T>, Ptr<W>, X>,
        Policy: Element<U, W>,
    {
        <hash_policy_traits<Policy> as Apply<Ptr<EqualElement<K, V, T>>, W, bool, EqualElement<K, V, T>, Ptr<W>, X>>::apply(Ptr::to(&mut {
            let mut v = rt::room::<EqualElement<K, V, T>>();
            v.rhs = key;
            _ = *self.eq_ref::<V>();
            v
        }), common_policy_traits::<Policy>::element::<_, W, Policy>(slot))
    }

    #[inline(always)]
    pub unsafe fn equal_to_2<K: Copy, T: Copy, U: Copy, V: Copy>(&self, key: K, slot: Ptr<T>) -> bool
    where
        hash_policy_traits<Policy>: Apply<EqualElement<K, U>, V, bool, EqualElement<K, U>, Ptr<V>, ()>,
        Policy: Element<T, V>,
    {
        <hash_policy_traits<Policy> as Apply<EqualElement<K, U>, V, bool, EqualElement<K, U>, Ptr<V>, ()>>::apply(
            {
                let mut v = rt::room::<EqualElement<K, U>>();
                v.rhs = key;
                _ = *self.eq_ref::<U>();
                v
            },
            common_policy_traits::<Policy>::element::<_, V, Policy>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of<K: Copy, T: Copy, U: Copy>(&self, key: T) -> usize
    where
        HashElement<U, true, 0>: Call<T, K>,
    {
        <HashElement<U, true, 0> as Call<T, K>>::call(
            &HashElement::<U, true, 0>::new(*self.hash_ref::<U>(), self.common().seed().seed()),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr<T: Copy, U: Copy, V: Copy, W: Copy>(&self, slot: Ptr<T>) -> usize
    where
        hash_policy_traits<Policy>: Apply<Ptr<HashElement<U, true, 0>>, V, usize, HashElement<U, true, 0>, Ptr<V>, W>,
        Policy: Element<T, V>,
    {
        <hash_policy_traits<Policy> as Apply<
            Ptr<HashElement<U, true, 0>>,
            V,
            usize,
            HashElement<U, true, 0>,
            Ptr<V>,
            W,
        >>::apply(
            Ptr::to(&mut HashElement::<U, true, 0>::new(*self.hash_ref::<U>(), self.common().seed().seed())),
            common_policy_traits::<Policy>::element::<_, V, Policy>(slot),
        )
    }

    /// Casting directly from e.g. char* to slot_type* can cause compilation errors
    /// on objective-C. This function converts to void* first, avoiding the issue.
    #[inline(always)]
    pub unsafe fn to_slot<T: Copy>(buf: Ptr<rt::c_void>) -> Ptr<T> { buf.cast() }

    /// Requires that lhs does not have a full SOO slot.
    #[inline]
    pub unsafe fn move_common<const N: bool, T: Copy>(
        rhs_is_full_soo: bool,
        rhs_alloc: Ptr<allocator<i8>>,
        lhs: Ptr<CommonFields>,
        rhs: Ptr<CommonFields>,
    ) where
        common_policy_traits<Policy>: Transfer<allocator<i8>, T, false>,
    {
        if common_policy_traits::<Policy>::transfer_uses_memcpy::<N>() || !rhs_is_full_soo {
            *lhs.m() = *rhs;
        } else {
            lhs.move_non_heap_or_soo_fields(rhs);
            <common_policy_traits<Policy> as Transfer<allocator<i8>, T, false>>::transfer(
                rhs_alloc,
                Self::to_slot::<T>(lhs.soo_data_mut()),
                Self::to_slot::<T>(rhs.soo_data_mut()),
            );
        }
    }

    #[inline]
    pub unsafe fn move_assign(&self, that: Ptr<Self>, p2: false_type) -> Ptr<Self>
    where
        Self: AssignImpl,
    {
        <Self as AssignImpl>::assign_impl(self, that)
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo<T: Copy, U: Copy>(&self, key: Ptr<i32>) -> pair<Ptr<T>, bool>
    where
        Policy: Value + Element<T, U>,
        hash_policy_traits<Policy>:
            Apply<Ptr<EqualElement<i32, equal_to<i32>>>, U, bool, EqualElement<i32, equal_to<i32>>, Ptr<U>, ()>,
    {
        let mut slot = self.single_slot::<T>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<i32, i32, T, equal_to<i32>, U, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyI32I32 = {
            let mut v = rt::room!(HashKeyI32I32);
            _ = *self.hash_ref_mut::<Hash<i32>>();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<T>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyI32I32::get_hash_plain_i32),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small<K: Copy, T: Copy>(&self, key: Ptr<K>) -> pair<Ptr<T>, bool>
    where
        Self: FindOrPrepareInsertSoo<K, T>,
    {
        <Self as FindOrPrepareInsertSoo<K, T>>::find_or_prepare_insert_soo(self, key)
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string<T: Copy, U: Copy>(&self, key: Ptr<string>) -> pair<Ptr<T>, bool>
    where
        hash_policy_traits<Policy>: Apply<
                Ptr<EqualElement<string, StringEq, Ptr<string>>>,
                U,
                bool,
                EqualElement<string, StringEq, Ptr<string>>,
                Ptr<U>,
                (),
            >,
        Policy: Element<T, U> + Value,
    {
        if !self.empty_when_small() {
            if self.equal_to::<string, Ptr<string>, T, StringEq, U, ()>(key, self.single_slot::<T>()) {
                return pair::with_u1(self.single_slot::<T>(), false);
            }
        }
        let mut hash_key: HashKeyStringBasicString = {
            let mut v = rt::room!(HashKeyStringBasicString);
            _ = *self.hash_ref_mut::<StringHash>();
            v.key = key;
            v
        };
        pair::with_u1(
            Self::to_slot::<T>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStringBasicString::get_hash_plain_string_basic_string),
            )),
            true,
        )
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_view<T: Copy, U: Copy>(
        &self,
        key: Ptr<string_view>,
    ) -> pair<Ptr<T>, bool>
    where
        hash_policy_traits<Policy>:
            Apply<EqualElement<string_view, StringEq>, U, bool, EqualElement<string_view, StringEq>, Ptr<U>, ()>,
        Policy: Element<T, U> + Value,
    {
        if !self.empty_when_small() {
            let a = self.single_slot::<T>();
            if self.equal_to_2::<string_view, T, StringEq, U>(*key, a) {
                return pair::with_u1(self.single_slot::<T>(), false);
            }
        }
        let mut hash_key: HashKey<StringHash, string_view, true, 0> = {
            let mut v = rt::room!(HashKey<StringHash, string_view, true, 0>);
            _ = *self.hash_ref_mut::<StringHash>();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<T>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(<HashKey<StringHash, string_view, true, 0>>::get_hash_plain_string_view),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large<K: Copy, T: Copy, U: Copy, V: Copy>(&self, key: K) -> pair<Ptr<T>, bool>
    where
        HashElement<U, true, 0>: Call<K, V>,
        Self: EqualTo<K, T, V>,
        Policy: Value,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<U, V, true, 0, K>, HashKey<U, V, true, 0, K>>,
    {
        self.prefetch_heap_block();
        let hash = self.hash_of::<V, _, U>(key);
        let cap = self.capacity();
        let seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = self.control();
        let slot_array = self.slot_array::<T>(cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(seq.offset()));
            prefetch_to_local_cache(slot_array.add(seq.offset()).cast());
            // Predict one iteration (common case for insert-hit).
            let match_ = g.match_(h2);
            if match_.to_bool() {
                loop {
                    let slot = slot_array.add(seq.offset_with_usize(match_.deref() as usize));
                    if <Self as EqualTo<K, T, V>>::equal_to(self, key, slot) {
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
                        FunctionRef::<unsafe fn(usize, usize) -> usize>::new::<
                            HashKey<U, V, true, 0, K>,
                            HashKey<U, V, true, 0, K>,
                        >(Ptr::to(&mut {
                            let mut v = rt::room::<HashKey<U, V, true, 0, K>>();
                            _ = *self.hash_ref_mut::<U>();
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
                return pair::with_u1(Self::to_slot::<T>(slot), true);
            }
            seq.next();
        }
    }

    /// Attempts to find `key` in the table; if it isn't found, returns an iterator
    /// where the value can be inserted into, with the control byte already set to
    /// `key`'s H2. Returns a bool indicating whether an insertion can take place.
    #[inline]
    pub unsafe fn find_or_prepare_insert<K: Copy, T: Copy, U: Copy>(&self, key: Ptr<K>) -> pair<Ptr<T>, bool>
    where
        Self: FindOrPrepareInsertSmallI32<K, T> + EqualTo<K, T, K>,
        HashElement<U, true, 0>: Call<K, K>,
        Policy: Value,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<U, K, true, 0>, HashKey<U, K, true, 0>>,
    {
        if self.is_small() {
            <Self as FindOrPrepareInsertSmallI32<K, T>>::find_or_prepare_insert_small(self, key)
        } else {
            self.find_or_prepare_insert_large::<K, T, U, K>(*key)
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn find_or_prepare_insert_string<T: Copy, U: Copy>(&self, key: Ptr<string>) -> pair<Ptr<T>, bool>
    where
        hash_policy_traits<Policy>: Apply<
                Ptr<EqualElement<string, StringEq, Ptr<string>>>,
                U,
                bool,
                EqualElement<string, StringEq, Ptr<string>>,
                Ptr<U>,
                (),
            >,
        Policy: Element<T, U> + Value,
        Self: EqualTo<string_view, T, string_view>,
    {
        if self.is_small() {
            self.find_or_prepare_insert_small_string::<T, U>(key)
        } else {
            self.find_or_prepare_insert_large::<string_view, T, StringHash, string_view>(key.to_basic_string_view())
        }
    }

    /// Special iterator that can be returned by insert/emplace functions.
    /// It is non-iterable, meaning that std::next(it) always points to end().
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot<T: Copy>(&self, slot: Ptr<T>) -> raw_hash_set_iterator<Policy, T> {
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
        raw_hash_set_iterator::with_ctrl(insert_iterator_control(), slot, self.common_mut().generation_ptr())
    }

    #[inline]
    pub unsafe fn iterator_at_ptr<T: Copy>(
        &self,
        ctrl: Ptr<ctrl_t>,
        slot: Ptr<rt::c_void>,
    ) -> raw_hash_set_iterator<Policy, T> {
        raw_hash_set_iterator::with_ctrl(ctrl, Self::to_slot::<T>(slot), self.common_mut().generation_ptr())
    }

    /// Prefetch the heap-allocated memory region to resolve potential TLB and
    /// cache misses. This is intended to overlap with execution of calculating the
    /// hash for a key.
    #[inline]
    pub unsafe fn prefetch_heap_block(&self) { self.control(); }

    #[inline]
    pub unsafe fn common_mut(&self) -> Ptr<CommonFields> { self.common.p() }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonFields> { self.common.p() }

    /// For use when the capacity is potentially invalid we return
    /// HashtableCapacity directly.
    #[inline]
    pub unsafe fn maybe_invalid_capacity(&self) -> HashtableCapacity { self.common().maybe_invalid_capacity() }

    #[inline]
    pub unsafe fn control(&self) -> Ptr<ctrl_t> {
        let ctrl = self.common().control();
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
    pub unsafe fn slot_array<T: Copy>(&self, capacity: usize) -> Ptr<T> {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let object = self.common();
        let a = self.control();
        object.slot_array_ctrl_t(a, capacity).cast()
    }

    #[inline]
    pub unsafe fn soo_slot<T: Copy>(&self) -> Ptr<T> { return self.common_mut().soo_data_mut().cast(); }

    #[inline]
    pub unsafe fn single_slot<T: Copy>(&self) -> Ptr<T> {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::soo_enabled::<T>() { self.soo_slot::<T>() } else { Self::to_slot::<T>(self.control().cast()) }
    }

    #[inline]
    pub unsafe fn single_iterator<T: Copy>(&self) -> raw_hash_set_iterator<Policy, T> {
        raw_hash_set_iterator::with_ctrl(soo_control(), self.single_slot::<T>(), self.common_mut().generation_ptr())
    }

    #[inline]
    pub unsafe fn hash_ref_mut<T: Copy>(&self) -> Ptr<T> { self.common.p().cast() }

    #[inline]
    pub unsafe fn hash_ref<T: Copy>(&self) -> Ptr<T> { self.common.p().cast() }

    #[inline]
    pub unsafe fn eq_ref_mut<T: Copy>(&self) -> Ptr<T> { self.common.p().cast() }

    #[inline]
    pub unsafe fn eq_ref<T: Copy>(&self) -> Ptr<T> { self.common.p().cast() }

    #[inline]
    pub unsafe fn char_alloc_ref_mut(&self) -> Ptr<allocator<i8>> { self.common.p().cast() }

    #[inline]
    pub unsafe fn transfer_n_slots_fn<T: Copy, U: Copy>(
        set: Ptr<rt::c_void>,
        dst: Ptr<rt::c_void>,
        src: Ptr<rt::c_void>,
        mut count: usize,
    ) where
        common_policy_traits<Policy>: Transfer<allocator<U>, T, false>,
    {
        let mut src_slot = Self::to_slot::<T>(src);
        let mut dst_slot = Self::to_slot::<T>(dst);
        let h = set.cast::<Self>();
        while count > 0 {
            h.transfer::<T, U>(dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl<T: Copy, U: Copy>(set: Ptr<rt::c_void>, slot: Ptr<rt::c_void>)
    where
        Policy: DestroyWithAlloc<allocator<U>, T>,
    {
        let h = set.cast::<Self>();
        h.destroy_with_slot::<T, U>(Self::to_slot::<T>(slot));
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl_2(set: Ptr<rt::c_void>, slot: Ptr<rt::c_void>) {}

    /// TODO(b/382423690): Try to type erase entire function or at least type erase
    /// by GetKey + Hash for memcpyable types.
    /// TODO(b/382423690): Try to type erase for big slots: sizeof(slot_type) > 16.
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn<T: Copy, U: Copy, V: Copy, W: Copy>(
        common: Ptr<CommonFields>,
        old_ctrl: Ptr<ctrl_t>,
        probed_storage: Ptr<rt::c_void>,
        old_slots: Ptr<rt::c_void>,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) where
        hash_policy_traits<Policy>: Apply<Ptr<HashElement<U, true, 0>>, V, usize, HashElement<U, true, 0>, Ptr<V>, W>,
        Policy: Element<T, V>,
        common_policy_traits<Policy>: Transfer<allocator<V>, T, false>,
    {
        let new_capacity = next_capacity(old_capacity);
        let set = common.cast::<Self>();
        let old_slots_ptr = Self::to_slot::<T>(old_slots);
        let new_ctrl = common.control();
        let new_slots = set.slot_array::<T>(new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index).cast::<rt::c_void>(),
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1).cast::<rt::c_void>(),
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = set.hash_of_ptr::<T, U, V, W>(old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage.raw(), hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index).m() = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    set.transfer::<T, V>(new_slot, old_slot);
                }
                begin.inc();
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_2<T: Copy, U: Copy, V: Copy>(
        common: Ptr<CommonFields>,
        old_ctrl: Ptr<ctrl_t>,
        probed_storage: Ptr<rt::c_void>,
        old_slots: Ptr<rt::c_void>,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) where
        hash_policy_traits<Policy>: Apply<Ptr<HashElement<U, true, 0>>, V, usize, HashElement<U, true, 0>, Ptr<V>, ()>,
        Policy: Element<T, V>,
        common_policy_traits<Policy>: Transfer<allocator<V>, T, false>,
    {
        let new_capacity = next_capacity(old_capacity);
        let set = common.cast::<Self>();
        let old_slots_ptr = Self::to_slot::<T>(old_slots);
        let new_ctrl = common.control();
        let new_slots = set.slot_array::<T>(new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            memset(new_ctrl.add(group_index).raw() as *mut rt::c_void, ctrl_t_::EMPTY as i32, GroupSse2Impl::WIDTH);
            memset(
                new_ctrl.add(group_index).add(old_capacity).add(1).raw() as *mut rt::c_void,
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = set.hash_of_ptr::<T, U, V, ()>(old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage.raw(), hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index).m() = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    set.transfer::<T, V>(new_slot, old_slot);
                }
                begin.inc();
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(deallocate_backing_array_plain_4_allocator)
    }

    #[inline]
    pub unsafe fn get_dtor_policy<const N: u32, const M: u16>() -> Ptr<DtorPolicy>
    where
        DtorPolicy: ROf<N, M>,
    {
        DtorPolicy::get_trivial_destruct_ref::<N, M>()
    }

    #[inline]
    pub unsafe fn get_dtor_policy_2() -> Ptr<DtorPolicy>
    where
        Self: POf,
    {
        DtorPolicy::get_ref::<raw_hash_set_2<Policy>>()
    }

    #[inline]
    pub unsafe fn get_alloc_policy<const N: u32, const M: u32>() -> Ptr<AllocPolicy>
    where
        AllocPolicyP<N, M, N>: POf_2,
    {
        AllocPolicy::get_normal_ref::<N, M>()
    }

    #[inline]
    pub unsafe fn get_policy_functions() -> Ptr<PolicyFunctions>
    where
        Policy: Value,
    {
        <Policy as Value>::value().p()
    }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy> raw_hash_set<Policy, Params0, Params1, ZoneAllocator<T>> {
    #[inline]
    pub unsafe fn soo_enabled<U: Copy>() -> bool { fits_in_soo_slot(size_of::<U>(), align_of::<U>()) }

    #[inline]
    pub unsafe fn default_capacity<U: Copy>() -> usize { if Self::soo_enabled::<U>() { soo_capacity() } else { 0 } }

    #[inline]
    pub unsafe fn is_soo<U: Copy>(&self) -> bool {
        Self::soo_enabled::<U>() && self.maybe_invalid_capacity().is_small()
    }

    #[inline]
    pub unsafe fn is_full_soo<U: Copy>(&self) -> bool { self.is_soo::<U>() && !self.empty_when_small() }

    #[inline]
    pub unsafe fn is_small(&self) -> bool { self.common().is_small() }

    #[inline]
    pub unsafe fn empty_when_small(&self) -> bool { self.common().empty_when_small() }

    #[inline]
    pub unsafe fn construct_with_reservation_size<const N: bool, U: Copy>(
        &self,
        reservation_size: usize,
        hash: Params0,
        eq: Params1,
        alloc_: ZoneAllocator<T>,
    ) where
        CommonFields: CreateDefault<N>,
        Policy: Value_2<Params0, Params1, ZoneAllocator<T>>,
    {
        self.m().common = <CommonFields as CreateDefault<N>>::create_default();
        self.m().alloc_ = ZoneAllocator::<i8>::from_other(alloc_);
        if reservation_size > Self::default_capacity::<U>() {
            reserve_table_to_fit_new_size(self.common_mut(), Self::get_policy_functions(), reservation_size);
        }
    }

    #[inline(never)]
    pub unsafe fn new_move<U: Copy>(that: Ptr<Self>) -> Self {
        let mut this = Self {
            common: if common_policy_traits::<Policy>::transfer_uses_memcpy::<true>() || !that.is_full_soo::<U>() {
                *that.common_mut()
            } else {
                CommonFields::new_full_soo_tag_t(
                    full_soo_tag_t { _empty: 0 },
                    that.common_mut().soo_has_tried_sampling(),
                )
            },
            alloc_: rt::room!(ZoneAllocator<i8>),
            _of: PhantomData,
        };
        _ = *that.hash_ref_mut();
        _ = *that.eq_ref_mut();
        this.alloc_ = *that.char_alloc_ref_mut();
        *that.common_mut().m() = CommonFields::create_default_soo_enabled();
        this
    }

    #[inline]
    pub unsafe fn begin_mut<U: Copy>(
        &self,
    ) -> RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
    where
        Self: ToSlot<U>,
    {
        if self.empty() {
            return self.end_mut::<U>();
        }
        if self.is_small() {
            return self.single_iterator::<U>();
        }
        let it = RawHashSetIteratorZoneAllocator::<Policy, Params0, Params1, ZoneAllocator<T>, U>::with_ctrl(
            self.control(),
            self.slot_array::<U>(self.capacity()),
            self.common_mut().generation_ptr(),
        );
        it.skip_empty_or_deleted();
        it
    }

    #[inline]
    pub unsafe fn end_mut<U: Copy>(
        &self,
    ) -> RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U> {
        RawHashSetIteratorZoneAllocator::new(self.common_mut().generation_ptr())
    }

    #[inline]
    pub unsafe fn end<U: Copy>(
        &self,
    ) -> RawHashSetConstIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U> {
        RawHashSetConstIteratorZoneAllocator::new(self.end_mut::<U>())
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.size() == 0 }

    #[inline]
    pub unsafe fn size(&self) -> usize {
        let size = self.common().size();
        size
    }

    #[inline]
    pub unsafe fn capacity(&self) -> usize {
        let cap = self.common().capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        cap
    }

    #[inline]
    pub unsafe fn insert_move<U: Copy>(
        &self,
        value: Ptr<T>,
    ) -> pair<RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>, bool>
    where
        hash_policy_traits<Policy>: Apply<
                Ptr<EmplaceDecomposable<Self>>,
                T,
                pair<RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>, bool>,
                EmplaceDecomposable<Self>,
                T,
                (),
            >,
    {
        self.emplace_2::<T, T, U>(value)
    }

    #[inline]
    pub unsafe fn emplace_2<Args0: Copy, U: Copy, V: Copy>(
        &self,
        args: Ptr<U>,
    ) -> pair<RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, V>, bool>
    where
        hash_policy_traits<Policy>: Apply<
                Ptr<EmplaceDecomposable<Self>>,
                U,
                pair<RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, V>, bool>,
                EmplaceDecomposable<Self>,
                Args0,
                (),
            >,
    {
        <hash_policy_traits<Policy> as Apply<
            Ptr<EmplaceDecomposable<Self>>,
            U,
            pair<RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, V>, bool>,
            EmplaceDecomposable<Self>,
            Args0,
            (),
        >>::apply(
            Ptr::to(&mut EmplaceDecomposable::<raw_hash_set<Policy, Params0, Params1, ZoneAllocator<T>>> {
                s: self.p(),
            }),
            args,
        )
    }

    #[inline]
    pub unsafe fn erase<K: Copy, U: Copy>(&self, key: Ptr<K>) -> usize
    where
        hash_policy_traits<Policy>: Apply<Ptr<EqualElement<K, Params1>>, T, bool, EqualElement<K, Params1>, Ptr<T>, ()>,
        Policy: Element<U, T>,
        Self: ToSlot<U>,
        HashElement<Params0, true, 0>: Call<K, K>,
    {
        let it = self.find_mut::<K, U, ()>(key);
        if it.unchecked_equals(self.end_mut::<U>()) {
            return 0;
        }
        self.erase_raw_hash_set_iterator(it);
        1
    }

    #[inline]
    pub unsafe fn erase_raw_hash_set_iterator<U: Copy>(
        &self,
        it: RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>,
    ) {
        it.assert_is_full(c"erase()".p());
        self.erase_meta_only(RawHashSetConstIteratorZoneAllocator::new(it));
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
    pub unsafe fn count<K: Copy, U: Copy>(&self, key: Ptr<K>) -> usize
    where
        hash_policy_traits<Policy>: Apply<Ptr<EqualElement<K, Params1>>, T, bool, EqualElement<K, Params1>, Ptr<T>, ()>,
        Policy: Element<U, T>,
        Self: ToSlot<U>,
        HashElement<Params0, true, 0>: Call<K, K>,
    {
        (if self.contains::<K, U>(key) { 1i32 } else { 0i32 }) as usize
    }

    #[inline]
    pub unsafe fn find_mut<K: Copy, U: Copy, V: Copy>(
        &self,
        key: Ptr<K>,
    ) -> RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
    where
        hash_policy_traits<Policy>: Apply<Ptr<EqualElement<K, Params1>>, T, bool, EqualElement<K, Params1>, Ptr<T>, V>,
        Policy: Element<U, T>,
        Self: ToSlot<U>,
        HashElement<Params0, true, 0>: Call<K, K>,
    {
        if self.is_small() {
            return self.find_small::<K, U, V>(key);
        }
        self.find_large::<K, U, K, V>(*key)
    }

    #[inline]
    pub unsafe fn find<K: Copy, U: Copy>(
        &self,
        key: Ptr<K>,
    ) -> RawHashSetConstIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
    where
        hash_policy_traits<Policy>: Apply<Ptr<EqualElement<K, Params1>>, T, bool, EqualElement<K, Params1>, Ptr<T>, ()>,
        Policy: Element<U, T>,
        Self: ToSlot<U>,
        HashElement<Params0, true, 0>: Call<K, K>,
    {
        RawHashSetConstIteratorZoneAllocator::new(self.find_mut::<K, U, ()>(key))
    }

    #[inline]
    pub unsafe fn contains<K: Copy, U: Copy>(&self, key: Ptr<K>) -> bool
    where
        hash_policy_traits<Policy>: Apply<Ptr<EqualElement<K, Params1>>, T, bool, EqualElement<K, Params1>, Ptr<T>, ()>,
        Policy: Element<U, T>,
        Self: ToSlot<U>,
        HashElement<Params0, true, 0>: Call<K, K>,
    {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !self.find::<K, U>(key).unchecked_equals(self.end::<U>())
    }

    #[inline]
    pub unsafe fn transfer<U: Copy, const N: bool>(&self, to: Ptr<U>, from: Ptr<U>)
    where
        common_policy_traits<Policy>: Transfer<ZoneAllocator<T>, U, N>,
    {
        let mut alloc_ = ZoneAllocator::<T>::from_other(*self.char_alloc_ref_mut());
        <common_policy_traits<Policy> as Transfer<ZoneAllocator<T>, U, N>>::transfer(alloc_.p(), to, from);
    }

    #[inline(always)]
    pub unsafe fn find_small<K: Copy, U: Copy, V: Copy>(
        &self,
        key: Ptr<K>,
    ) -> RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
    where
        hash_policy_traits<Policy>: Apply<Ptr<EqualElement<K, Params1>>, T, bool, EqualElement<K, Params1>, Ptr<T>, V>,
        Policy: Element<U, T>,
        Self: ToSlot<U>,
    {
        if self.empty_when_small() || !self.equal_to::<K, K, U, V>(*key, self.single_slot::<U>()) {
            self.end_mut::<U>()
        } else {
            self.single_iterator::<U>()
        }
    }

    #[inline]
    pub unsafe fn find_large<K: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        key: K,
    ) -> RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
    where
        HashElement<Params0, true, 0>: Call<K, V>,
        hash_policy_traits<Policy>:
            Apply<Ptr<EqualElement<V, Params1, K>>, T, bool, EqualElement<V, Params1, K>, Ptr<T>, W>,
        Policy: Element<U, T>,
        Self: ToSlot<U>,
    {
        self.prefetch_heap_block();
        let hash = self.hash_of::<V, K>(key);
        let cap = self.common_mut().capacity();
        let seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = self.control();
        let slot_array = self.slot_array::<U>(cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(seq.offset()));
            prefetch_to_local_cache(slot_array.add(seq.offset()).cast());
            // Predict one iteration (common case for find-hit).
            let match_ = g.match_(h2);
            if match_.to_bool() {
                loop {
                    let offset = seq.offset_with_usize(match_.deref() as usize);
                    if self.equal_to::<V, K, U, W>(key, slot_array.add(offset)) {
                        return self.iterator_at_ptr::<U>(ctrl.add(offset), slot_array.add(offset).cast());
                    }
                    if !match_.inc().to_bool() {
                        break;
                    }
                }
            }
            if g.mask_empty().to_bool() {
                return self.end_mut::<U>();
            }
            seq.next();
        }
    }

    #[inline]
    pub unsafe fn should_sample_soo(&self) -> bool { false }

    #[inline]
    pub unsafe fn erase_meta_only<U: Copy>(
        &self,
        it: RawHashSetConstIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>,
    ) {
        if self.is_small() {
            self.erase_meta_only_small::<U>();
            return;
        }
        self.erase_meta_only_large(it);
    }

    #[inline]
    pub unsafe fn erase_meta_only_small<U: Copy>(&self) {
        erase_meta_only_small(self.common_mut(), Self::soo_enabled::<U>(), size_of::<U>());
    }

    #[inline]
    pub unsafe fn erase_meta_only_large<U: Copy>(
        &self,
        it: RawHashSetConstIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>,
    ) {
        // `it` can be non-iterable iterator, so we can't use
        // it.control().
        erase_meta_only_large(
            self.common_mut(),
            rt::ptr_diff(it.slot(), self.slot_array::<U>(self.capacity())) as usize,
            size_of::<U>(),
        );
    }

    #[inline(always)]
    pub unsafe fn equal_to<K: Copy, U: Copy, V: Copy, W: Copy>(&self, key: U, slot: Ptr<V>) -> bool
    where
        hash_policy_traits<Policy>:
            Apply<Ptr<EqualElement<K, Params1, U>>, T, bool, EqualElement<K, Params1, U>, Ptr<T>, W>,
        Policy: Element<V, T>,
    {
        <hash_policy_traits<Policy> as Apply<
            Ptr<EqualElement<K, Params1, U>>,
            T,
            bool,
            EqualElement<K, Params1, U>,
            Ptr<T>,
            W,
        >>::apply(
            Ptr::to(&mut {
                let mut v = rt::room::<EqualElement<K, Params1, U>>();
                v.rhs = key;
                _ = *self.eq_ref();
                v
            }),
            common_policy_traits::<Policy>::element::<_, T, Policy>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of<K: Copy, U: Copy>(&self, key: U) -> usize
    where
        HashElement<Params0, true, 0>: Call<U, K>,
    {
        <HashElement<Params0, true, 0> as Call<U, K>>::call(
            &HashElement::<Params0, true, 0>::new(*self.hash_ref(), self.common().seed().seed()),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr<U: Copy, V: Copy>(&self, slot: Ptr<U>) -> usize
    where
        hash_policy_traits<Policy>:
            Apply<Ptr<HashElement<Params0, true, 0>>, T, usize, HashElement<Params0, true, 0>, Ptr<T>, V>,
        Policy: Element<U, T>,
    {
        <hash_policy_traits<Policy> as Apply<
            Ptr<HashElement<Params0, true, 0>>,
            T,
            usize,
            HashElement<Params0, true, 0>,
            Ptr<T>,
            V,
        >>::apply(
            Ptr::to(&mut HashElement::<Params0, true, 0>::new(*self.hash_ref(), self.common().seed().seed())),
            common_policy_traits::<Policy>::element::<_, T, Policy>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small<K: Copy, U: Copy>(&self, key: Ptr<K>) -> pair<Ptr<U>, bool>
    where
        Self: FindOrPrepareInsertSooU32<K, U>,
    {
        <Self as FindOrPrepareInsertSooU32<K, U>>::find_or_prepare_insert_soo(self, key)
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large<K: Copy, U: Copy, V: Copy, W: Copy>(&self, key: K) -> pair<Ptr<U>, bool>
    where
        HashElement<Params0, true, 0>: Call<K, V>,
        Policy: Value_2<Params0, Params1, ZoneAllocator<T>> + Element<U, T>,
        Self: ToSlot<U>,
        hash_policy_traits<Policy>:
            Apply<Ptr<EqualElement<V, Params1, K>>, T, bool, EqualElement<V, Params1, K>, Ptr<T>, W>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<Params0, V, true, 0, K>, HashKey<Params0, V, true, 0, K>>,
    {
        self.prefetch_heap_block();
        let hash = self.hash_of::<V, K>(key);
        let cap = self.capacity();
        let seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = self.control();
        let slot_array = self.slot_array::<U>(cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(seq.offset()));
            prefetch_to_local_cache(slot_array.add(seq.offset()).cast());
            // Predict one iteration (common case for insert-hit).
            let match_ = g.match_(h2);
            if match_.to_bool() {
                loop {
                    let slot = slot_array.add(seq.offset_with_usize(match_.deref() as usize));
                    if self.equal_to::<V, K, U, W>(key, slot) {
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
                        FunctionRef::<unsafe fn(usize, usize) -> usize>::new::<
                            HashKey<Params0, V, true, 0, K>,
                            HashKey<Params0, V, true, 0, K>,
                        >(Ptr::to(&mut {
                            let mut v = rt::room::<HashKey<Params0, V, true, 0, K>>();
                            _ = *self.hash_ref_mut();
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
                return pair::with_u1(<Self as ToSlot<U>>::to_slot(slot), true);
            }
            seq.next();
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert<K: Copy, U: Copy, V: Copy>(&self, key: Ptr<K>) -> pair<Ptr<U>, bool>
    where
        Self: FindOrPrepareInsertSmall<K, U> + ToSlot<U>,
        HashElement<Params0, true, 0>: Call<K, K>,
        Policy: Value_2<Params0, Params1, ZoneAllocator<T>> + Element<U, T>,
        hash_policy_traits<Policy>: Apply<Ptr<EqualElement<K, Params1>>, T, bool, EqualElement<K, Params1>, Ptr<T>, V>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<Params0, K, true, 0>, HashKey<Params0, K, true, 0>>,
    {
        if self.is_small() {
            <Self as FindOrPrepareInsertSmall<K, U>>::find_or_prepare_insert_small(self, key)
        } else {
            self.find_or_prepare_insert_large::<K, U, K, V>(*key)
        }
    }

    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot<U: Copy>(
        &self,
        slot: Ptr<U>,
    ) -> RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U> {
        RawHashSetIteratorZoneAllocator::with_ctrl(insert_iterator_control(), slot, self.common_mut().generation_ptr())
    }

    #[inline]
    pub unsafe fn iterator_at_ptr<U: Copy>(
        &self,
        ctrl: Ptr<ctrl_t>,
        slot: Ptr<rt::c_void>,
    ) -> RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
    where
        Self: ToSlot<U>,
    {
        RawHashSetIteratorZoneAllocator::with_ctrl(
            ctrl,
            <Self as ToSlot<U>>::to_slot(slot),
            self.common_mut().generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn prefetch_heap_block(&self) {}

    #[inline]
    pub unsafe fn common_mut(&self) -> Ptr<CommonFields> { self.common.p() }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonFields> { self.common.p() }

    #[inline]
    pub unsafe fn maybe_invalid_capacity(&self) -> HashtableCapacity { self.common().maybe_invalid_capacity() }

    #[inline]
    pub unsafe fn control(&self) -> Ptr<ctrl_t> {
        let ctrl = self.common().control();
        ctrl
    }

    #[inline]
    pub unsafe fn slot_array<U: Copy>(&self, capacity: usize) -> Ptr<U> {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        self.common().slot_array_ctrl_t(self.control(), capacity).cast()
    }

    #[inline]
    pub unsafe fn soo_slot<U: Copy>(&self) -> Ptr<U> { return self.common_mut().soo_data_mut().cast(); }

    #[inline]
    pub unsafe fn single_slot<U: Copy>(&self) -> Ptr<U>
    where
        Self: ToSlot<U>,
    {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::soo_enabled::<U>() {
            self.soo_slot::<U>()
        } else {
            <Self as ToSlot<U>>::to_slot(self.control().cast())
        }
    }

    #[inline]
    pub unsafe fn single_iterator<U: Copy>(
        &self,
    ) -> RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
    where
        Self: ToSlot<U>,
    {
        RawHashSetIteratorZoneAllocator::with_ctrl(
            soo_control(),
            self.single_slot::<U>(),
            self.common_mut().generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn hash_ref_mut(&self) -> Ptr<Params0> { self.common.p().cast() }

    #[inline]
    pub unsafe fn hash_ref(&self) -> Ptr<Params0> { self.common.p().cast() }

    #[inline]
    pub unsafe fn eq_ref_mut(&self) -> Ptr<Params1> { self.common.p().cast() }

    #[inline]
    pub unsafe fn eq_ref(&self) -> Ptr<Params1> { self.common.p().cast() }

    #[inline]
    pub unsafe fn char_alloc_ref_mut(&self) -> Ptr<ZoneAllocator<i8>> { self.alloc_.p() }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: Ptr<rt::c_void>, slot: Ptr<rt::c_void>) {}

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn<U: Copy, V: Copy, const N: bool>(
        common: Ptr<CommonFields>,
        old_ctrl: Ptr<ctrl_t>,
        probed_storage: Ptr<rt::c_void>,
        old_slots: Ptr<rt::c_void>,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) where
        Self: ToSlot<U>,
        hash_policy_traits<Policy>:
            Apply<Ptr<HashElement<Params0, true, 0>>, T, usize, HashElement<Params0, true, 0>, Ptr<T>, V>,
        Policy: Element<U, T>,
        common_policy_traits<Policy>: Transfer<ZoneAllocator<T>, U, N>,
    {
        let new_capacity = next_capacity(old_capacity);
        let set = common.cast::<Self>();
        let old_slots_ptr = <Self as ToSlot<U>>::to_slot(old_slots);
        let new_ctrl = common.control();
        let new_slots = set.slot_array::<U>(new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index).cast::<rt::c_void>(),
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1).cast::<rt::c_void>(),
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = set.hash_of_ptr::<U, V>(old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage.raw(), hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index).m() = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    set.transfer::<U, N>(new_slot, old_slot);
                }
                begin.inc();
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }

    #[inline]
    pub unsafe fn get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(deallocate_backing_array_plain_8)
    }

    #[inline]
    pub unsafe fn get_dtor_policy() -> Ptr<DtorPolicy>
    where
        Self: POf,
    {
        DtorPolicy::get_ref::<raw_hash_set<Policy, Params0, Params1, ZoneAllocator<T>>>()
    }

    #[inline]
    pub unsafe fn get_alloc_policy() -> Ptr<AllocPolicy>
    where
        AllocPolicy: GetRef<Self>,
    {
        <AllocPolicy as GetRef<Self>>::get_ref()
    }

    #[inline]
    pub unsafe fn get_policy_functions() -> Ptr<PolicyFunctions>
    where
        Policy: Value_2<Params0, Params1, ZoneAllocator<T>>,
    {
        <Policy as Value_2<Params0, Params1, ZoneAllocator<T>>>::value().p()
    }
}

impl<Policy: Copy, Params0: Copy> RawHashSetHash<Policy, Params0> {
    #[inline]
    pub unsafe fn soo_enabled<T: Copy>() -> bool { fits_in_soo_slot(size_of::<T>(), align_of::<T>()) }

    #[inline]
    pub unsafe fn is_small(&self) -> bool { self.common().is_small() }

    #[inline]
    pub unsafe fn empty_when_small(&self) -> bool { self.common().empty_when_small() }

    #[inline]
    pub unsafe fn new<const N: bool>() -> Self
    where
        CommonFields: CreateDefault<N>,
    {
        Self { common: <CommonFields as CreateDefault<N>>::create_default(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        Self: DestructorImpl,
    {
        <Self as DestructorImpl>::destructor_impl(self);
    }

    #[inline]
    pub unsafe fn end<T: Copy>(&self) -> RawHashSetIteratorHash<Policy, Params0, T> {
        RawHashSetIteratorHash::new(self.common_mut().generation_ptr())
    }

    #[inline(always)]
    pub unsafe fn equal_to<K: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        &self,
        key: T,
        slot: Ptr<U>,
    ) -> bool
    where
        X: Element<U, W>,
        Y: crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::Apply<
                Ptr<EqualElement<K, V, T>>,
                W,
                bool,
                EqualElement<K, V, T>,
                Ptr<W>,
                (),
            >,
    {
        hash_policy_traits::<Policy>::apply::<EqualElement<K, V, T>, Ptr<W>, Ptr<EqualElement<K, V, T>>, W, bool, Y, ()>(
            Ptr::to(&mut {
                let mut v = rt::room::<EqualElement<K, V, T>>();
                v.rhs = key;
                _ = *self.eq_ref::<V>();
                v
            }),
            common_policy_traits::<Policy>::element::<_, W, X>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of<K: Copy, T: Copy>(&self, key: Ptr<T>) -> usize
    where
        HashElement<Params0, false, 8>: Call<Ptr<T>, K>,
    {
        <HashElement<Params0, false, 8> as Call<Ptr<T>, K>>::call(
            &HashElement::<Params0, false, 8>::new(*self.hash_ref(), self.common().seed().seed()),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn to_slot<T: Copy>(buf: Ptr<rt::c_void>) -> Ptr<T> { buf.cast() }

    #[inline]
    pub unsafe fn find_or_prepare_insert<K: Copy, T: Copy>(&self, key: Ptr<K>) -> pair<Ptr<T>, bool>
    where
        Self: FindOrPrepareInsertSmallUsize<K, T> + FindOrPrepareInsertLarge<K, T>,
    {
        if self.is_small() {
            <Self as FindOrPrepareInsertSmallUsize<K, T>>::find_or_prepare_insert_small(self, key)
        } else {
            <Self as FindOrPrepareInsertLarge<K, T>>::find_or_prepare_insert_large(self, *key)
        }
    }

    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot<T: Copy>(
        &self,
        slot: Ptr<T>,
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
        RawHashSetIteratorHash::with_ctrl(insert_iterator_control(), slot, self.common_mut().generation_ptr())
    }

    #[inline]
    pub unsafe fn iterator_at_ptr<T: Copy>(
        &self,
        ctrl: Ptr<ctrl_t>,
        slot: Ptr<rt::c_void>,
    ) -> RawHashSetIteratorHash<Policy, Params0, T> {
        RawHashSetIteratorHash::with_ctrl(ctrl, Self::to_slot::<T>(slot), self.common_mut().generation_ptr())
    }

    #[inline]
    pub unsafe fn prefetch_heap_block(&self)
    where
        Self: Control,
    {
        <Self as Control>::control(self);
    }

    #[inline]
    pub unsafe fn common_mut(&self) -> Ptr<CommonFields> { self.common.p() }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonFields> { self.common.p() }

    #[inline]
    pub unsafe fn maybe_invalid_capacity(&self) -> HashtableCapacity { self.common().maybe_invalid_capacity() }

    #[inline]
    pub unsafe fn slot_array<T: Copy>(&self, capacity: usize) -> Ptr<T>
    where
        Self: Control,
    {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let object = self.common();
        let a = <Self as Control>::control(self);
        object.slot_array_ctrl_t(a, capacity).cast()
    }

    #[inline]
    pub unsafe fn soo_slot<T: Copy>(&self) -> Ptr<T> { return self.common_mut().soo_data_mut().cast(); }

    #[inline]
    pub unsafe fn single_slot<T: Copy>(&self) -> Ptr<T>
    where
        Self: Control,
    {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::soo_enabled::<T>() {
            self.soo_slot::<T>()
        } else {
            Self::to_slot::<T>(<Self as Control>::control(self).cast())
        }
    }

    #[inline]
    pub unsafe fn single_iterator<T: Copy>(&self) -> RawHashSetIteratorHash<Policy, Params0, T>
    where
        Self: Control,
    {
        RawHashSetIteratorHash::with_ctrl(soo_control(), self.single_slot::<T>(), self.common_mut().generation_ptr())
    }

    #[inline]
    pub unsafe fn hash_ref_mut(&self) -> Ptr<Params0> { self.common.p().cast() }

    #[inline]
    pub unsafe fn hash_ref(&self) -> Ptr<Params0> { self.common.p().cast() }

    #[inline]
    pub unsafe fn eq_ref<T: Copy>(&self) -> Ptr<T> { self.common.p().cast() }

    #[inline]
    pub unsafe fn char_alloc_ref(&self) -> Ptr<allocator<i8>> { self.common.p().cast() }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl<T: Copy>(set: Ptr<rt::c_void>, slot: Ptr<rt::c_void>)
    where
        Self: Destroy<T>,
    {
        let h = set.cast::<Self>();
        <Self as Destroy<T>>::destroy(&h, Self::to_slot::<T>(slot));
    }

    #[inline]
    pub unsafe fn get_dtor_policy() -> Ptr<DtorPolicy>
    where
        Self: POf,
    {
        DtorPolicy::get_ref::<RawHashSetHash<Policy, Params0>>()
    }

    #[inline]
    pub unsafe fn get_policy_functions() -> Ptr<PolicyFunctions>
    where
        Policy: Value_4<Params0>,
    {
        <Policy as Value_4<Params0>>::value().p()
    }
}

impl<Policy: Copy, Params0: Copy, Params1: Copy> raw_hash_set_2_2<Policy, Params0, Params1> {
    #[inline]
    pub unsafe fn soo_enabled<T: Copy>() -> bool { fits_in_soo_slot(size_of::<T>(), align_of::<T>()) }

    #[inline]
    pub unsafe fn is_small(&self) -> bool { self.common().is_small() }

    #[inline]
    pub unsafe fn empty_when_small(&self) -> bool { self.common().empty_when_small() }

    #[inline]
    pub unsafe fn new<const N: bool>() -> Self
    where
        CommonFields: CreateDefault<N>,
    {
        Self { common: <CommonFields as CreateDefault<N>>::create_default(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        Self: DestructorImpl_2,
    {
        <Self as DestructorImpl_2>::destructor_impl(self);
    }

    #[inline]
    pub unsafe fn end_mut<T: Copy>(&self) -> raw_hash_set_iterator_2<Policy, Params0, Params1, T> {
        raw_hash_set_iterator_2::new(self.common_mut().generation_ptr())
    }

    #[inline]
    pub unsafe fn capacity(&self) -> usize {
        let cap = self.common().capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        cap
    }

    #[inline]
    pub unsafe fn clear<const N: bool, const M: u32>(&self)
    where
        Ptr<CommonFields>: SingleSlotAddress<N> + DecrementSmallSize<N>,
        AllocPolicyP<M, 8, M>: POf_2,
        Self: GetDestroySlotFn_5,
    {
        clear::<N>(
            self.common_mut(),
            Self::get_alloc_policy::<M>(),
            <Self as GetDestroySlotFn_5>::get_destroy_slot_fn(),
        );
    }

    #[inline]
    pub unsafe fn find<K: Copy, T: Copy, U: Copy>(
        &self,
        key: Ptr<K>,
    ) -> raw_hash_set_iterator_2<Policy, Params0, Params1, T>
    where
        hash_policy_traits<Policy>: Apply<EqualElement<K, Params1>, U, bool, EqualElement<K, Params1>, Ptr<U>, ()>,
        Policy: Element<T, U>,
        HashElement<Params0, false, 8>: Call<K, K>,
    {
        if self.is_small() {
            return self.find_small::<K, T, U>(key);
        }
        self.find_large::<K, T, U>(*key)
    }

    #[inline]
    pub unsafe fn transfer<T: Copy, U: Copy>(&self, to: Ptr<T>, from: Ptr<T>)
    where
        common_policy_traits<Policy>: Transfer<allocator<U>, T, false>,
    {
        let mut alloc_ = allocator::<U>::new(*self.char_alloc_ref());
        <common_policy_traits<Policy> as Transfer<allocator<U>, T, false>>::transfer(alloc_.p(), to, from);
    }

    #[inline(always)]
    pub unsafe fn find_small<K: Copy, T: Copy, U: Copy>(
        &self,
        key: Ptr<K>,
    ) -> raw_hash_set_iterator_2<Policy, Params0, Params1, T>
    where
        hash_policy_traits<Policy>: Apply<EqualElement<K, Params1>, U, bool, EqualElement<K, Params1>, Ptr<U>, ()>,
        Policy: Element<T, U>,
    {
        if self.empty_when_small()
            || !{
                let a = self.single_slot::<T>();
                self.equal_to::<K, T, U>(*key, a)
            }
        {
            self.end_mut::<T>()
        } else {
            self.single_iterator::<T>()
        }
    }

    #[inline]
    pub unsafe fn find_large<K: Copy, T: Copy, U: Copy>(
        &self,
        key: K,
    ) -> raw_hash_set_iterator_2<Policy, Params0, Params1, T>
    where
        HashElement<Params0, false, 8>: Call<K, K>,
        hash_policy_traits<Policy>: Apply<EqualElement<K, Params1>, U, bool, EqualElement<K, Params1>, Ptr<U>, ()>,
        Policy: Element<T, U>,
    {
        self.prefetch_heap_block();
        let hash = self.hash_of::<K>(key);
        let cap = self.common_mut().capacity();
        let seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = self.control();
        let slot_array = self.slot_array::<T>(cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(seq.offset()));
            prefetch_to_local_cache(slot_array.add(seq.offset()).cast());
            // Predict one iteration (common case for find-hit).
            let match_ = g.match_(h2);
            if match_.to_bool() {
                loop {
                    let offset = seq.offset_with_usize(match_.deref() as usize);
                    if self.equal_to::<K, T, U>(key, slot_array.add(offset)) {
                        return self.iterator_at_ptr::<T>(ctrl.add(offset), slot_array.add(offset).cast());
                    }
                    if !match_.inc().to_bool() {
                        break;
                    }
                }
            }
            if g.mask_empty().to_bool() {
                return self.end_mut::<T>();
            }
            seq.next();
        }
    }

    #[inline(always)]
    pub unsafe fn equal_to<K: Copy, T: Copy, U: Copy>(&self, key: K, slot: Ptr<T>) -> bool
    where
        hash_policy_traits<Policy>: Apply<EqualElement<K, Params1>, U, bool, EqualElement<K, Params1>, Ptr<U>, ()>,
        Policy: Element<T, U>,
    {
        <hash_policy_traits<Policy> as Apply<EqualElement<K, Params1>, U, bool, EqualElement<K, Params1>, Ptr<U>, ()>>::apply({
            let mut v = rt::room::<EqualElement<K, Params1>>();
            v.rhs = key;
            _ = *self.eq_ref();
            v
        }, common_policy_traits::<Policy>::element::<_, U, Policy>(slot))
    }

    #[inline(always)]
    pub unsafe fn hash_of<K: Copy>(&self, key: K) -> usize
    where
        HashElement<Params0, false, 8>: Call<K, K>,
    {
        <HashElement<Params0, false, 8> as Call<K, K>>::call(
            &HashElement::<Params0, false, 8>::new(*self.hash_ref(), self.common().seed().seed()),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn to_slot<T: Copy>(buf: Ptr<rt::c_void>) -> Ptr<T> { buf.cast() }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large<K: Copy, T: Copy, U: Copy>(&self, key: K) -> pair<Ptr<T>, bool>
    where
        HashElement<Params0, false, 8>: Call<K, K>,
        hash_policy_traits<Policy>: Apply<EqualElement<K, Params1>, U, bool, EqualElement<K, Params1>, Ptr<U>, ()>,
        Policy: Element<T, U> + Value_3<Params0, Params1>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<Params0, K, false, 8>, HashKey<Params0, K, false, 8>>,
    {
        self.prefetch_heap_block();
        let hash = self.hash_of::<K>(key);
        let cap = self.capacity();
        let seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = self.control();
        let slot_array = self.slot_array::<T>(cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(seq.offset()));
            prefetch_to_local_cache(slot_array.add(seq.offset()).cast());
            // Predict one iteration (common case for insert-hit).
            let match_ = g.match_(h2);
            if match_.to_bool() {
                loop {
                    let slot = slot_array.add(seq.offset_with_usize(match_.deref() as usize));
                    if self.equal_to::<K, T, U>(key, slot) {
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
                        FunctionRef::<unsafe fn(usize, usize) -> usize>::new::<
                            HashKey<Params0, K, false, 8>,
                            HashKey<Params0, K, false, 8>,
                        >(Ptr::to(&mut {
                            let mut v = rt::room::<HashKey<Params0, K, false, 8>>();
                            _ = *self.hash_ref_mut();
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
                return pair::with_u1(Self::to_slot::<T>(slot), true);
            }
            seq.next();
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert<K: Copy, T: Copy, U: Copy>(&self, key: Ptr<K>) -> pair<Ptr<T>, bool>
    where
        Self: FindOrPrepareInsertSmallDfaState<K, T>,
        HashElement<Params0, false, 8>: Call<K, K>,
        hash_policy_traits<Policy>: Apply<EqualElement<K, Params1>, U, bool, EqualElement<K, Params1>, Ptr<U>, ()>,
        Policy: Element<T, U> + Value_3<Params0, Params1>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<Params0, K, false, 8>, HashKey<Params0, K, false, 8>>,
    {
        if self.is_small() {
            <Self as FindOrPrepareInsertSmallDfaState<K, T>>::find_or_prepare_insert_small(self, key)
        } else {
            self.find_or_prepare_insert_large::<K, T, U>(*key)
        }
    }

    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot<T: Copy>(
        &self,
        slot: Ptr<T>,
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
        raw_hash_set_iterator_2::with_ctrl(insert_iterator_control(), slot, self.common_mut().generation_ptr())
    }

    #[inline]
    pub unsafe fn iterator_at_ptr<T: Copy>(
        &self,
        ctrl: Ptr<ctrl_t>,
        slot: Ptr<rt::c_void>,
    ) -> raw_hash_set_iterator_2<Policy, Params0, Params1, T> {
        raw_hash_set_iterator_2::with_ctrl(ctrl, Self::to_slot::<T>(slot), self.common_mut().generation_ptr())
    }

    #[inline]
    pub unsafe fn prefetch_heap_block(&self) { self.control(); }

    #[inline]
    pub unsafe fn common_mut(&self) -> Ptr<CommonFields> { self.common.p() }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonFields> { self.common.p() }

    #[inline]
    pub unsafe fn maybe_invalid_capacity(&self) -> HashtableCapacity { self.common().maybe_invalid_capacity() }

    #[inline]
    pub unsafe fn control(&self) -> Ptr<ctrl_t> {
        let ctrl = self.common().control();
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
    pub unsafe fn slot_array<T: Copy>(&self, capacity: usize) -> Ptr<T> {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let object = self.common();
        let a = self.control();
        object.slot_array_ctrl_t(a, capacity).cast()
    }

    #[inline]
    pub unsafe fn soo_slot<T: Copy>(&self) -> Ptr<T> { return self.common_mut().soo_data_mut().cast(); }

    #[inline]
    pub unsafe fn single_slot<T: Copy>(&self) -> Ptr<T> {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::soo_enabled::<T>() { self.soo_slot::<T>() } else { Self::to_slot::<T>(self.control().cast()) }
    }

    #[inline]
    pub unsafe fn single_iterator<T: Copy>(&self) -> raw_hash_set_iterator_2<Policy, Params0, Params1, T> {
        raw_hash_set_iterator_2::with_ctrl(soo_control(), self.single_slot::<T>(), self.common_mut().generation_ptr())
    }

    #[inline]
    pub unsafe fn hash_ref_mut(&self) -> Ptr<Params0> { self.common.p().cast() }

    #[inline]
    pub unsafe fn hash_ref(&self) -> Ptr<Params0> { self.common.p().cast() }

    #[inline]
    pub unsafe fn eq_ref(&self) -> Ptr<Params1> { self.common.p().cast() }

    #[inline]
    pub unsafe fn char_alloc_ref(&self) -> Ptr<allocator<i8>> { self.common.p().cast() }

    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn<T: Copy, U: Copy, V: Copy, W: Copy>(
        common: Ptr<CommonFields>,
        old_ctrl: Ptr<ctrl_t>,
        probed_storage: Ptr<rt::c_void>,
        old_slots: Ptr<rt::c_void>,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) where
        Self: HashOf<T, U, V>,
        common_policy_traits<Policy>: Transfer<allocator<W>, T, false>,
    {
        let new_capacity = next_capacity(old_capacity);
        let set = common.cast::<Self>();
        let old_slots_ptr = Self::to_slot::<T>(old_slots);
        let new_ctrl = common.control();
        let new_slots = set.slot_array::<T>(new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index).cast::<rt::c_void>(),
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1).cast::<rt::c_void>(),
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = <Self as HashOf<T, U, V>>::hash_of(&set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage.raw(), hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index).m() = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    set.transfer::<T, W>(new_slot, old_slot);
                }
                begin.inc();
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }

    #[inline]
    pub unsafe fn get_alloc_policy<const N: u32>() -> Ptr<AllocPolicy>
    where
        AllocPolicyP<N, 8, N>: POf_2,
    {
        AllocPolicy::get_normal_ref::<N, 8>()
    }

    #[inline]
    pub unsafe fn get_policy_functions() -> Ptr<PolicyFunctions>
    where
        Policy: Value_3<Params0, Params1>,
    {
        <Policy as Value_3<Params0, Params1>>::value().p()
    }
}

impl<T: Copy> raw_hash_set_2<FlatHashSetPolicy<T>> {
    #[inline]
    pub unsafe fn construct_with_reservation_size<U: Copy, V: Copy, const N: bool>(
        &self,
        reservation_size: usize,
        hash: U,
        eq: V,
        alloc_: allocator<T>,
    ) where
        CommonFields: CreateDefault<N>,
        FlatHashSetPolicy<T>: Value,
    {
        self.m().common = <CommonFields as CreateDefault<N>>::create_default();
        _ = allocator::<i8>::new(alloc_);
        if reservation_size > Self::default_capacity::<T>() {
            reserve_table_to_fit_new_size(self.common_mut(), Self::get_policy_functions(), reservation_size);
        }
    }

    #[inline]
    pub unsafe fn construct_with_first<U: Copy, V: Copy, const N: bool>(
        &self,
        first: __wrap_iter<Ptr<T>>,
        last: __wrap_iter<Ptr<T>>,
        reservation_size: usize,
        hash: U,
        eq: V,
        alloc_: allocator<T>,
    ) where
        CommonFields: CreateDefault<N>,
        FlatHashSetPolicy<T>: Value,
        hash_policy_traits<FlatHashSetPolicy<T>>: Apply<
                Ptr<EmplaceDecomposable<Self>>,
                T,
                pair<raw_hash_set_iterator<FlatHashSetPolicy<T>, T>, bool>,
                EmplaceDecomposable<Self>,
                Ptr<T>,
                (),
            >,
    {
        self.construct_with_reservation_size::<U, V, N>(
            select_reservation_size_for_iter_range(first, last, reservation_size),
            hash,
            eq,
            alloc_,
        );
        self.insert_with_last(first, last);
    }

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
    pub unsafe fn insert_0<T_2: Copy, U: Copy>(
        &self,
        value: Ptr<T_2>,
    ) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<T>, T>, bool>
    where
        hash_policy_traits<FlatHashSetPolicy<T>>: Apply<
                Ptr<EmplaceDecomposable<Self>>,
                T_2,
                pair<raw_hash_set_iterator<FlatHashSetPolicy<T>, T>, bool>,
                EmplaceDecomposable<Self>,
                Ptr<T_2>,
                U,
            >,
    {
        self.emplace_2::<Ptr<T_2>, T_2, T, U>(value)
    }

    #[inline]
    pub unsafe fn insert_with_last<InputIt: Copy>(&self, first: InputIt, last: InputIt)
    where
        Self: InsertRange<InputIt>,
    {
        <Self as InsertRange<InputIt>>::insert_range(self, first, last);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find_string(&self, key: Ptr<string>) -> raw_hash_set_const_iterator<FlatHashSetPolicy<T>, T>
    where
        Self: EqualTo<Ptr<string>, T, string> + EqualTo<string_view, T, string_view>,
    {
        raw_hash_set_const_iterator::new(self.find_mut_string::<T>(key))
    }

    #[inline]
    pub unsafe fn construct_ptr<Args0: Copy, U: Copy>(&self, slot: Ptr<T>, args: U)
    where
        Ptr<T>: ConstructAtChunkSourceChunk<U, Args0, 0, 0, false>,
    {
        let mut alloc_ = allocator::<T>::new(*self.char_alloc_ref_mut());
        common_policy_traits::<FlatHashSetPolicy<T>>::construct::<_, Args0, _, _, FlatHashSetPolicy<T>>(
            alloc_.p(),
            slot,
            args,
        );
    }

    #[inline]
    pub unsafe fn insert_range(&self, first: __wrap_iter<Ptr<T>>, last: __wrap_iter<Ptr<T>>)
    where
        hash_policy_traits<FlatHashSetPolicy<T>>: Apply<
                Ptr<EmplaceDecomposable<Self>>,
                T,
                pair<raw_hash_set_iterator<FlatHashSetPolicy<T>, T>, bool>,
                EmplaceDecomposable<Self>,
                Ptr<T>,
                (),
            >,
    {
        while !eq_wrap_iter(first, last) {
            self.emplace_2::<Ptr<T>, T, T, ()>(first.deref());
            first.inc();
        }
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
    pub unsafe fn emplace_at<Args0: Copy, U: Copy>(&self, slot: Ptr<T>, args: U)
    where
        Ptr<T>: ConstructAtChunkSourceChunk<U, Args0, 0, 0, false>,
    {
        self.construct_ptr::<Args0, U>(slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Params0: Copy, Params1: Copy>
    raw_hash_set<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>
{
    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        Self: POf,
    {
        self.destructor_impl_2();
    }

    #[inline]
    pub unsafe fn clear(&self)
    where
        AllocPolicy: GetRef<Self>,
        Self: GetDestroySlotFn_4,
    {
        clear::<false>(
            self.common_mut(),
            Self::get_alloc_policy(),
            <Self as GetDestroySlotFn_4>::get_destroy_slot_fn(),
        );
    }

    #[inline]
    pub unsafe fn emplace<Args1: Copy, V: Copy>(
        &self,
        args: Ptr<T>,
        args_2: Ptr<U>,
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
        Self: FindOrPrepareInsertSmall<T, map_slot_type<T, U>> + ToSlot<map_slot_type<T, U>>,
        HashElement<Params0, true, 0>: Call<T, T>,
        FlatHashMapPolicy<T, U>: Value_2<Params0, Params1, ZoneAllocator<pair<T, U>>>,
        pair<T, U>: iterator::New<T, U, Ptr<T>, Args1> + iterator::New<T, U, Ptr<T>, Args1>,
        hash_policy_traits<FlatHashMapPolicy<T, U>>:
            Apply<Ptr<EqualElement<T, Params1>>, pair<T, U>, bool, EqualElement<T, Params1>, Ptr<pair<T, U>>, V>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<Params0, T, true, 0>, HashKey<Params0, T, true, 0>>,
    {
        hash_policy_traits::<FlatHashMapPolicy<T, U>>::apply_flat_hash_map_policy::<Ptr<T>, Args1, _, _, _, V>(
            Ptr::to(&mut EmplaceDecomposable::<
                raw_hash_set<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>,
            > {
                s: self.p(),
            }),
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn construct_ptr<Args0: Copy, Args1: Copy, V: Copy, W: Copy>(
        &self,
        slot: Ptr<map_slot_type<T, U>>,
        args: Ptr<V>,
        args_2: Ptr<W>,
    ) where
        pair<T, U>: iterator::New<V, W, Args0, Args1> + iterator::New<V, W, Args0, Args1>,
    {
        let mut alloc_ = ZoneAllocator::<pair<T, U>>::from_other(*self.char_alloc_ref_mut());
        common_policy_traits::construct_3::<_, Args0, Args1, _, _>(alloc_.p(), slot, args, args_2);
    }

    #[inline]
    pub unsafe fn construct_ptr_tuple<V: Copy>(
        &self,
        slot: Ptr<map_slot_type<T, U>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<V>>>,
        args_3: Ptr<tuple_0>,
    ) where
        pair<T, U>: maglev_kna_map::New<V, Ptr<V>> + maglev_kna_map::New<V, Ptr<V>>,
    {
        let mut alloc_ = ZoneAllocator::<pair<T, U>>::from_other(*self.char_alloc_ref_mut());
        common_policy_traits::<FlatHashMapPolicy<T, U>>::construct_2::<
            _,
            tuple_0,
            _,
            _,
            _,
            _,
            FlatHashMapPolicy<T, U>,
            _,
        >(alloc_.p(), slot, args, args_2, args_3);
    }

    #[inline]
    pub unsafe fn destructor_impl_2(&self)
    where
        Self: POf,
    {
        if swisstable_generations_enabled() && self.maybe_invalid_capacity().is_moved_from() {
            return;
        }
        if self.capacity() == 0 {
            return;
        }
        destruct_with_dealloc_and_alloc_no_soo_enabled(
            self.common_mut(),
            Self::get_dtor_policy(),
            Self::get_dealloc_backing_array_fn(),
            self.char_alloc_ref_mut().cast(),
        );
    }

    #[inline]
    pub unsafe fn emplace_at<Args0: Copy, Args1: Copy, V: Copy, W: Copy>(
        &self,
        slot: Ptr<map_slot_type<T, U>>,
        args: Ptr<V>,
        args_2: Ptr<W>,
    ) where
        pair<T, U>: iterator::New<V, W, Args0, Args1> + iterator::New<V, W, Args0, Args1>,
    {
        self.construct_ptr::<Args0, Args1, V, W>(slot, args, args_2);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn emplace_at_piecewise_construct_t<V: Copy>(
        &self,
        slot: Ptr<map_slot_type<T, U>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<V>>>,
        args_3: Ptr<tuple_0>,
    ) where
        pair<T, U>: maglev_kna_map::New<V, Ptr<V>> + maglev_kna_map::New<V, Ptr<V>>,
    {
        self.construct_ptr_tuple::<V>(slot, args, args_2, args_3);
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
    ) -> Ptr<pair<T, U>> {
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

    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: Ptr<rt::c_void>,
        dst: Ptr<rt::c_void>,
        src: Ptr<rt::c_void>,
        mut count: usize,
    ) where
        Self: ToSlot<map_slot_type<T, U>>,
        common_policy_traits<FlatHashMapPolicy<T, U>>: Transfer<ZoneAllocator<pair<T, U>>, map_slot_type<T, U>, false>,
    {
        let mut src_slot = <Self as ToSlot<map_slot_type<T, U>>>::to_slot(src);
        let mut dst_slot = <Self as ToSlot<map_slot_type<T, U>>>::to_slot(dst);
        let h = set.cast::<Self>();
        while count > 0 {
            h.transfer::<map_slot_type<T, U>, false>(dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, T: Copy, U: Copy> raw_hash_set<Policy, Hash<T>, equal_to<T>, ZoneAllocator<U>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        Self: POf,
    {
        self.destructor_impl();
    }

    #[inline]
    pub unsafe fn destructor_impl(&self)
    where
        Self: POf,
    {
        if swisstable_generations_enabled() && self.maybe_invalid_capacity().is_moved_from() {
            return;
        }
        if self.is_small() && (common_policy_traits::<Policy>::destroy_is_trivial() || self.empty_when_small()) {
            return;
        }
        destruct_with_dealloc_and_alloc_soo_enabled(
            self.common_mut(),
            Self::get_dtor_policy(),
            Self::get_dealloc_backing_array_fn_2(),
            self.char_alloc_ref_mut().cast(),
        );
    }

    #[inline]
    pub unsafe fn get_dealloc_backing_array_fn_2() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(deallocate_backing_array_plain_4_zone_allocator)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> raw_hash_set<FlatHashMapPolicy<T, U>, Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>> {
    #[inline]
    pub unsafe fn destroy_3(&self)
    where
        Self: POf,
    {
        self.destructor_impl_3();
    }

    #[inline]
    pub unsafe fn destructor_impl_3(&self)
    where
        Self: POf,
    {
        if swisstable_generations_enabled() && self.maybe_invalid_capacity().is_moved_from() {
            return;
        }
        if self.capacity() == 0 {
            return;
        }
        destruct_with_dealloc_and_alloc_no_soo_enabled(
            self.common_mut(),
            Self::get_dtor_policy(),
            Self::get_dealloc_backing_array_fn_2(),
            self.char_alloc_ref_mut().cast(),
        );
    }
}

impl<T: Copy> raw_hash_set_2<FlatHashSetPolicy<Ptr<T>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_4(&self) { self.destructor_impl_2(); }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destructor_impl_2(&self) {
        if swisstable_generations_enabled() && self.maybe_invalid_capacity().is_moved_from() {
            return;
        }
        if self.is_small()
            && (common_policy_traits::<FlatHashSetPolicy<Ptr<T>>>::destroy_is_trivial_allocator()
                || self.empty_when_small())
        {
            return;
        }
        destruct::<true>(self.common_mut(), Self::get_dtor_policy::<8, 8>());
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> raw_hash_set<FlatHashSetPolicy<Ptr<T>>, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>, ZoneAllocator<Ptr<T>>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        Self: POf,
    {
        self.destructor_impl();
    }

    #[inline]
    pub unsafe fn destructor_impl(&self)
    where
        Self: POf,
    {
        if swisstable_generations_enabled() && self.maybe_invalid_capacity().is_moved_from() {
            return;
        }
        if self.is_small()
            && (common_policy_traits::<FlatHashSetPolicy<Ptr<T>>>::destroy_is_trivial() || self.empty_when_small())
        {
            return;
        }
        destruct_with_dealloc_and_alloc_soo_enabled(
            self.common_mut(),
            Self::get_dtor_policy(),
            Self::get_dealloc_backing_array_fn(),
            self.char_alloc_ref_mut().cast(),
        );
    }
}

impl<T: Copy, U: Copy, Params0: Copy> RawHashSetHash<FlatHashMapPolicy<Ptr<T>, U>, Params0> {
    #[inline]
    pub unsafe fn begin(
        &self,
    ) -> RawHashSetIteratorHash<FlatHashMapPolicy<Ptr<T>, U>, Params0, map_slot_type<Ptr<T>, U>> {
        if self.empty() {
            return self.end::<map_slot_type<Ptr<T>, U>>();
        }
        if self.is_small() {
            return self.single_iterator::<map_slot_type<Ptr<T>, U>>();
        }
        let it = RawHashSetIteratorHash::<FlatHashMapPolicy<Ptr<T>, U>, Params0, map_slot_type<Ptr<T>, U>>::with_ctrl(
            self.control_2(),
            self.slot_array::<map_slot_type<Ptr<T>, U>>(self.capacity()),
            self.common_mut().generation_ptr(),
        );
        it.skip_empty_or_deleted();
        it
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.size() == 0 }

    #[inline]
    pub unsafe fn size(&self) -> usize {
        let size = self.common().size();
        size
    }

    #[inline]
    pub unsafe fn capacity(&self) -> usize {
        let cap = self.common().capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        cap
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn clear(&self)
    where
        Self: GetDestroySlotFn_3,
    {
        clear::<false>(
            self.common_mut(),
            Self::get_alloc_policy(),
            <Self as GetDestroySlotFn_3>::get_destroy_slot_fn(),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find(
        &self,
        key: Ptr<Ptr<T>>,
    ) -> RawHashSetIteratorHash<FlatHashMapPolicy<Ptr<T>, U>, Params0, map_slot_type<Ptr<T>, U>>
    where
        HashEqEq<Ptr<T>>: CallWithValue<T, T, Ptr<T>>,
        HashElement<Params0, false, 8>: Call<Ptr<T>, Ptr<T>>,
    {
        if self.is_small() {
            return self.find_small(key);
        }
        self.find_large(*key)
    }

    #[inline]
    pub unsafe fn transfer(&self, to: Ptr<map_slot_type<Ptr<T>, U>>, from: Ptr<map_slot_type<Ptr<T>, U>>)
    where
        common_policy_traits<FlatHashMapPolicy<Ptr<T>, U>>:
            Transfer<allocator<pair<Ptr<T>, U>>, map_slot_type<Ptr<T>, U>, false>,
    {
        let mut alloc_ = allocator::<pair<Ptr<T>, U>>::new(*self.char_alloc_ref());
        <common_policy_traits<FlatHashMapPolicy<Ptr<T>, U>> as Transfer<
            allocator<pair<Ptr<T>, U>>,
            map_slot_type<Ptr<T>, U>,
            false,
        >>::transfer(alloc_.p(), to, from);
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn find_small(
        &self,
        key: Ptr<Ptr<T>>,
    ) -> RawHashSetIteratorHash<FlatHashMapPolicy<Ptr<T>, U>, Params0, map_slot_type<Ptr<T>, U>>
    where
        HashEqEq<Ptr<T>>: CallWithValue<T, T, Ptr<T>>,
    {
        if self.empty_when_small()
            || !{
                let a = self.single_slot::<map_slot_type<Ptr<T>, U>>();
                self.equal_to::<Ptr<T>, _, _, HashEqEq<Ptr<T>>, pair<Ptr<T>, U>, FlatHashMapPolicy<Ptr<T>, U>, FlatHashMapPolicyBase>(*key, a)
            }
        {
            self.end::<map_slot_type<Ptr<T>, U>>()
        } else {
            self.single_iterator::<map_slot_type<Ptr<T>, U>>()
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find_large(
        &self,
        key: Ptr<T>,
    ) -> RawHashSetIteratorHash<FlatHashMapPolicy<Ptr<T>, U>, Params0, map_slot_type<Ptr<T>, U>>
    where
        HashElement<Params0, false, 8>: Call<Ptr<T>, Ptr<T>>,
        HashEqEq<Ptr<T>>: CallWithValue<T, T, Ptr<T>>,
    {
        self.prefetch_heap_block();
        let hash = self.hash_of::<Ptr<T>, T>(key);
        let cap = self.common_mut().capacity();
        let seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = self.control_2();
        let slot_array = self.slot_array::<map_slot_type<Ptr<T>, U>>(cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(seq.offset()));
            prefetch_to_local_cache(slot_array.add(seq.offset()).cast());
            // Predict one iteration (common case for find-hit).
            let match_ = g.match_(h2);
            if match_.to_bool() {
                loop {
                    let offset = seq.offset_with_usize(match_.deref() as usize);
                    if self.equal_to::<Ptr<T>, _, _, HashEqEq<Ptr<T>>, pair<Ptr<T>, U>, FlatHashMapPolicy<Ptr<T>, U>, FlatHashMapPolicyBase>(key, slot_array.add(offset)) {
                        return self.iterator_at_ptr::<map_slot_type<Ptr<T>, U>>(ctrl.add(offset), slot_array.add(offset).cast());
                    }
                    if !match_.inc().to_bool() {
                        break;
                    }
                }
            }
            if g.mask_empty().to_bool() {
                return self.end::<map_slot_type<Ptr<T>, U>>();
            }
            seq.next();
        }
    }

    #[inline]
    pub unsafe fn destructor_impl_2(&self)
    where
        Self: GetDtorPolicy,
    {
        if swisstable_generations_enabled() && self.maybe_invalid_capacity().is_moved_from() {
            return;
        }
        if self.capacity() == 0 {
            return;
        }
        destruct::<false>(self.common_mut(), <Self as GetDtorPolicy>::get_dtor_policy());
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find_or_prepare_insert_large(&self, key: Ptr<T>) -> pair<Ptr<map_slot_type<Ptr<T>, U>>, bool>
    where
        HashElement<Params0, false, 8>: Call<Ptr<T>, Ptr<T>>,
        FlatHashMapPolicy<Ptr<T>, U>: Value_4<Params0>,
        HashEqEq<Ptr<T>>: CallWithValue<T, T, Ptr<T>>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<Params0, Ptr<T>, false, 8>, HashKey<Params0, Ptr<T>, false, 8>>,
    {
        self.prefetch_heap_block();
        let hash = self.hash_of::<Ptr<T>, T>(key);
        let cap = self.capacity();
        let seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = self.control_2();
        let slot_array = self.slot_array::<map_slot_type<Ptr<T>, U>>(cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(seq.offset()));
            prefetch_to_local_cache(slot_array.add(seq.offset()).cast());
            // Predict one iteration (common case for insert-hit).
            let match_ = g.match_(h2);
            if match_.to_bool() {
                loop {
                    let slot = slot_array.add(seq.offset_with_usize(match_.deref() as usize));
                    if self.equal_to::<Ptr<T>, _, _, HashEqEq<Ptr<T>>, pair<Ptr<T>, U>, FlatHashMapPolicy<Ptr<T>, U>, FlatHashMapPolicyBase>(key, slot) {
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
                        FunctionRef::<unsafe fn(usize, usize) -> usize>::new::<
                            HashKey<Params0, Ptr<T>, false, 8>,
                            HashKey<Params0, Ptr<T>, false, 8>,
                        >(Ptr::to(&mut {
                            let mut v = rt::room::<HashKey<Params0, Ptr<T>, false, 8>>();
                            _ = *self.hash_ref_mut();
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
                return pair::with_u1(Self::to_slot::<map_slot_type<Ptr<T>, U>>(slot), true);
            }
            seq.next();
        }
    }

    #[inline]
    pub unsafe fn control_2(&self) -> Ptr<ctrl_t> {
        let ctrl = self.common().control();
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
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn<V: Copy, W: Copy, X: Copy>(
        common: Ptr<CommonFields>,
        old_ctrl: Ptr<ctrl_t>,
        probed_storage: Ptr<rt::c_void>,
        old_slots: Ptr<rt::c_void>,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) where
        Self: HashOfBasePage<map_slot_type<Ptr<T>, U>, V, W, X>,
        common_policy_traits<FlatHashMapPolicy<Ptr<T>, U>>:
            Transfer<allocator<pair<Ptr<T>, U>>, map_slot_type<Ptr<T>, U>, false>,
    {
        let new_capacity = next_capacity(old_capacity);
        let set = common.cast::<Self>();
        let old_slots_ptr = Self::to_slot::<map_slot_type<Ptr<T>, U>>(old_slots);
        let new_ctrl = common.control();
        let new_slots = set.slot_array::<map_slot_type<Ptr<T>, U>>(new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index).cast::<rt::c_void>(),
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1).cast::<rt::c_void>(),
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range = old_g.mask_full();
            let begin = range.begin();
            let end = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = <Self as HashOfBasePage<map_slot_type<Ptr<T>, U>, V, W, X>>::hash_of(&set, old_slot);
                    let new_index = try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage.raw(), hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index).m() = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    set.transfer(new_slot, old_slot);
                }
                begin.inc();
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn get_alloc_policy() -> Ptr<AllocPolicy> { AllocPolicy::get_normal_ref::<16, 8>() }
}

impl<T: Copy, Params0: Copy, Params1: Copy> raw_hash_set_2_2<FlatHashSetPolicy<T>, Params0, Params1> {
    #[inline]
    pub unsafe fn begin(&self) -> raw_hash_set_iterator_2<FlatHashSetPolicy<T>, Params0, Params1, T> {
        if self.empty() {
            return self.end_mut::<T>();
        }
        if self.is_small() {
            return self.single_iterator::<T>();
        }
        let it = raw_hash_set_iterator_2::<FlatHashSetPolicy<T>, Params0, Params1, T>::with_ctrl(
            self.control(),
            self.slot_array::<T>(self.capacity()),
            self.common_mut().generation_ptr(),
        );
        it.skip_empty_or_deleted();
        it
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.size() == 0 }

    #[inline]
    pub unsafe fn size(&self) -> usize {
        let size = self.common().size();
        size
    }

    #[inline]
    pub unsafe fn insert_value(
        &self,
        mut value: T,
    ) -> pair<raw_hash_set_iterator_2<FlatHashSetPolicy<T>, Params0, Params1, T>, bool>
    where
        Self: FindOrPrepareInsertSooDfaState<T, T>,
        HashElement<Params0, false, 8>: Call<T, T>,
        hash_policy_traits<FlatHashSetPolicy<T>>:
            Apply<EqualElement<T, Params1>, T, bool, EqualElement<T, Params1>, Ptr<T>, ()>,
        FlatHashSetPolicy<T>: Value_3<Params0, Params1>,
        Ptr<T>: ConstructAtChunkSourceChunk<T, T, 0, 0, false>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<Params0, T, false, 8>, HashKey<Params0, T, false, 8>>,
    {
        self.emplace::<T, T>(value.p())
    }

    #[inline]
    pub unsafe fn emplace<Args0: Copy, U: Copy>(
        &self,
        args: Ptr<U>,
    ) -> pair<raw_hash_set_iterator_2<FlatHashSetPolicy<T>, Params0, Params1, T>, bool>
    where
        Self: FindOrPrepareInsertSooDfaState<U, T>,
        HashElement<Params0, false, 8>: Call<U, U>,
        hash_policy_traits<FlatHashSetPolicy<T>>:
            Apply<EqualElement<U, Params1>, T, bool, EqualElement<U, Params1>, Ptr<T>, ()>,
        FlatHashSetPolicy<T>: Value_3<Params0, Params1>,
        Ptr<T>: ConstructAtChunkSourceChunk<U, Args0, 0, 0, false>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<Params0, U, false, 8>, HashKey<Params0, U, false, 8>>,
    {
        hash_policy_traits::<FlatHashSetPolicy<T>>::apply::<
            EmplaceDecomposable<raw_hash_set_2_2<FlatHashSetPolicy<T>, Params0, Params1>>,
            Args0,
            Ptr<EmplaceDecomposable<raw_hash_set_2_2<FlatHashSetPolicy<T>, Params0, Params1>>>,
            _,
            _,
            FlatHashSetPolicy<T>,
            (),
        >(
            Ptr::to(&mut EmplaceDecomposable::<raw_hash_set_2_2<FlatHashSetPolicy<T>, Params0, Params1>> {
                s: self.p(),
            }),
            args,
        )
    }

    #[inline]
    pub unsafe fn construct<Args0: Copy, U: Copy>(&self, slot: Ptr<T>, args: U)
    where
        Ptr<T>: ConstructAtChunkSourceChunk<U, Args0, 0, 0, false>,
    {
        let mut alloc_ = allocator::<T>::new(*self.char_alloc_ref());
        common_policy_traits::<FlatHashSetPolicy<T>>::construct::<_, Args0, _, _, FlatHashSetPolicy<T>>(
            alloc_.p(),
            slot,
            args,
        );
    }

    #[inline]
    pub unsafe fn should_sample_soo(&self) -> bool { false }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destructor_impl(&self) {
        if swisstable_generations_enabled() && self.maybe_invalid_capacity().is_moved_from() {
            return;
        }
        if self.is_small()
            && (common_policy_traits::<FlatHashSetPolicy<T>>::destroy_is_trivial_allocator() || self.empty_when_small())
        {
            return;
        }
        destruct::<true>(self.common_mut(), Self::get_dtor_policy());
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small<K: Copy>(&self, key: Ptr<K>) -> pair<Ptr<T>, bool>
    where
        Self: FindOrPrepareInsertSooDfaState<K, T>,
    {
        <Self as FindOrPrepareInsertSooDfaState<K, T>>::find_or_prepare_insert_soo(self, key)
    }

    #[inline]
    pub unsafe fn emplace_at<Args0: Copy, U: Copy>(&self, slot: Ptr<T>, args: U)
    where
        Ptr<T>: ConstructAtChunkSourceChunk<U, Args0, 0, 0, false>,
    {
        self.construct::<Args0, U>(slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn get_dtor_policy() -> Ptr<DtorPolicy> { DtorPolicy::get_trivial_destruct_ref::<8, 8>() }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, T: Copy, U: Copy> raw_hash_set<Policy, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>, ZoneAllocator<U>> {
    #[inline]
    pub unsafe fn begin<V: Copy>(
        &self,
    ) -> RawHashSetConstIteratorZoneAllocator<Policy, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>, ZoneAllocator<U>, V>
    where
        Self: ToSlot<V>,
    {
        RawHashSetConstIteratorZoneAllocator::new(self.begin_mut::<V>())
    }
}

impl<Policy: Copy, T: Copy> RawHashSetHash<Policy, hash<T>> {
    #[inline]
    pub unsafe fn capacity_2(&self) -> usize {
        let cap: usize = self.common().capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        cap
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn destroy_with_slot<U: Copy>(&self, slot: Ptr<Ptr<U>>)
    where
        Policy: DeleteElement<U, allocator<U>>,
    {
        let mut alloc_: allocator<U> = allocator::<U>::new(*self.char_alloc_ref());
        common_policy_traits::<Policy>::destroy_allocator::<U>(alloc_.p(), slot);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn transfer_ptr_ptr<U: Copy>(&self, to: Ptr<Ptr<U>>, from: Ptr<Ptr<U>>) {
        let mut alloc_: allocator<U> = allocator::<U>::new(*self.char_alloc_ref());
        common_policy_traits::<Policy>::transfer::<_, _, node_slot_policy<Ptr<U>, Policy>, _>(alloc_.p(), to, from);
    }

    #[inline]
    pub unsafe fn should_sample_soo(&self) -> bool { false }

    #[inline]
    pub unsafe fn destructor_impl(&self)
    where
        Self: POf,
    {
        if swisstable_generations_enabled() && self.maybe_invalid_capacity().is_moved_from() {
            return;
        }
        if self.is_small() && (common_policy_traits::<Policy>::destroy_is_trivial() || self.empty_when_small()) {
            return;
        }
        destruct::<true>(self.common_mut(), Self::get_dtor_policy());
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr<U: Copy, V: Copy, W: Copy, X: Copy>(&self, slot: Ptr<U>) -> usize
    where
        W: crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::Apply<
                Ptr<HashElement<hash<T>, false, 8>>,
                V,
                usize,
                HashElement<hash<T>, false, 8>,
                Ptr<V>,
                (),
            >,
        X: Element<U, V>,
    {
        hash_policy_traits::<Policy>::apply::<
            HashElement<hash<T>, false, 8>,
            Ptr<V>,
            Ptr<HashElement<hash<T>, false, 8>>,
            V,
            _,
            W,
            (),
        >(
            Ptr::to(&mut HashElement::<hash<T>, false, 8>::new(*self.hash_ref(), self.common().seed().seed())),
            common_policy_traits::<Policy>::element::<_, V, X>(slot),
        )
    }

    #[inline]
    pub unsafe fn control(&self) -> Ptr<ctrl_t> {
        let ctrl: Ptr<ctrl_t> = self.common().control();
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

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_2<U: Copy>(
        common: Ptr<CommonFields>,
        old_ctrl: Ptr<ctrl_t>,
        probed_storage: Ptr<rt::c_void>,
        old_slots: Ptr<rt::c_void>,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) where
        Self: Control,
        Policy: crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::Apply<
                Ptr<HashElement<hash<T>, false, 8>>,
                U,
                usize,
                HashElement<hash<T>, false, 8>,
                Ptr<U>,
                (),
            >,
    {
        let new_capacity: usize = next_capacity(old_capacity);
        let set = common.cast::<Self>();
        let old_slots_ptr: Ptr<Ptr<U>> = Self::to_slot::<Ptr<U>>(old_slots);
        let new_ctrl: Ptr<ctrl_t> = common.control();
        let new_slots: Ptr<Ptr<U>> = set.slot_array::<Ptr<U>>(new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g: GroupSse2Impl = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index).cast::<rt::c_void>(),
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1).cast::<rt::c_void>(),
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range: BitMask<u32, 16> = old_g.mask_full();
            let begin: BitMask<u32, 16> = range.begin();
            let end: BitMask<u32, 16> = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index: u32 = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash: usize = set.hash_of_ptr::<Ptr<U>, U, Policy, node_slot_policy<Ptr<U>, Policy>>(old_slot);
                    let new_index: usize =
                        try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage.raw(), hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index).m() = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    set.transfer_ptr_ptr(new_slot, old_slot);
                }
                begin.inc();
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, Params0: Copy, Params1: Copy> raw_hash_set<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>> {
    #[inline]
    pub unsafe fn clear(&self)
    where
        AllocPolicy: GetRef<Self>,
        Self: GetDestroySlotFn_2,
    {
        clear::<true>(self.common_mut(), Self::get_alloc_policy(), <Self as GetDestroySlotFn_2>::get_destroy_slot_fn());
    }

    #[inline]
    pub unsafe fn insert_value(
        &self,
        value: Ptr<T>,
    ) -> pair<RawHashSetIteratorZoneAllocator<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>, T>, bool>
    where
        hash_policy_traits<FlatHashSetPolicy<T>>: Apply<
                Ptr<EmplaceDecomposable<Self>>,
                T,
                pair<
                    RawHashSetIteratorZoneAllocator<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>, T>,
                    bool,
                >,
                EmplaceDecomposable<Self>,
                Ptr<T>,
                (),
            >,
    {
        self.emplace_2::<Ptr<T>, T, T>(value)
    }

    #[inline]
    pub unsafe fn construct_ptr<Args0: Copy, U: Copy>(&self, slot: Ptr<T>, args: U)
    where
        Ptr<T>: ConstructAtChunkSourceChunk<U, Args0, 0, 0, false>,
    {
        let mut alloc_ = ZoneAllocator::<T>::from_other(*self.char_alloc_ref_mut());
        common_policy_traits::<FlatHashSetPolicy<T>>::construct::<_, Args0, _, _, FlatHashSetPolicy<T>>(
            alloc_.p(),
            slot,
            args,
        );
    }

    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<T> { buf.cast() }

    #[inline]
    pub unsafe fn emplace_at<Args0: Copy, U: Copy>(&self, slot: Ptr<T>, args: U)
    where
        Ptr<T>: ConstructAtChunkSourceChunk<U, Args0, 0, 0, false>,
    {
        self.construct_ptr::<Args0, U>(slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

#[cfg(feature = "v8")]
impl RawHashSetJSObject {
    #[inline]
    pub unsafe fn insert<T: Copy>(&self, value: Ptr<Tagged<T>>) -> pair<RawHashSetIteratorJSObject, bool>
    where
        Self: FindOrPrepareInsertSooDfaState<Tagged<T>, TaggedUnion<UnionCppGCManagedBase>>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<ObjectHasher, Tagged<T>, false, 8>, HashKey<ObjectHasher, Tagged<T>, false, 8>>,
    {
        self.emplace::<Ptr<Tagged<T>>, Tagged<T>>(value)
    }
}

impl<T: Copy, U: Copy> raw_hash_set_2<FlatHashMapPolicy<T, U>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace<Args0: Copy, Args1: Copy, V: Copy, W: Copy>(
        &self,
        args: Ptr<T>,
        args_2: Ptr<V>,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<T, U>, map_slot_type<T, U>>, bool>
    where
        Self: FindOrPrepareInsertSmallI32<T, map_slot_type<T, U>> + EqualTo<T, map_slot_type<T, U>, T>,
        pair<T, U>: iterator::New<T, V, Args0, Args1> + iterator::New<T, V, Args0, Args1>,
        HashElement<W, true, 0>: Call<T, T>,
        FlatHashMapPolicy<T, U>: Value,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<W, T, true, 0>, HashKey<W, T, true, 0>>,
    {
        hash_policy_traits::<FlatHashMapPolicy<T, U>>::apply_flat_hash_map_policy::<Args0, Args1, _, _, _, W>(
            Ptr::to(&mut EmplaceDecomposable::<raw_hash_set_2<FlatHashMapPolicy<T, U>>> { s: self.p() }),
            args,
            args_2,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr<Args0: Copy, Args1: Copy, V: Copy>(
        &self,
        slot: Ptr<map_slot_type<T, U>>,
        args: Ptr<T>,
        args_2: Ptr<V>,
    ) where
        pair<T, U>: iterator::New<T, V, Args0, Args1> + iterator::New<T, V, Args0, Args1>,
    {
        let mut alloc_ = allocator::<pair<T, U>>::new(*self.char_alloc_ref_mut());
        common_policy_traits::construct_3::<_, Args0, Args1, _, _>(alloc_.p(), slot, args, args_2);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_2<Args0: Copy, Args1: Copy, V: Copy, W: Copy>(
        &self,
        slot: Ptr<map_slot_type<T, U>>,
        args: Ptr<V>,
        args_2: Ptr<W>,
    ) where
        pair<T, U>: iterator::New<V, Ptr<W>, Args0, Args1> + iterator::New<V, Ptr<W>, Args0, Args1>,
    {
        let mut alloc_ = allocator::<pair<T, U>>::new(*self.char_alloc_ref_mut());
        common_policy_traits::<FlatHashMapPolicy<T, U>>::construct_allocator::<Args0, Args1, V, W>(
            alloc_.p(),
            slot,
            args,
            args_2,
        );
    }

    #[inline]
    pub unsafe fn construct_ptr_tuple<Args2: Copy, V: Copy>(
        &self,
        slot: Ptr<map_slot_type<T, U>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<V>>>,
        args_3: Ptr<Args2>,
    ) where
        map_slot_policy<T, U>: ConstructAllocateOp<allocator<pair<T, U>>, T, U, V, Args2, tuple_1<Ptr<V>>>,
    {
        let mut alloc_ = allocator::<pair<T, U>>::new(*self.char_alloc_ref_mut());
        common_policy_traits::<FlatHashMapPolicy<T, U>>::construct_2::<_, Args2, _, _, _, _, FlatHashMapPolicy<T, U>, _>(
            alloc_.p(),
            slot,
            args,
            args_2,
            args_3,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_at<Args0: Copy, Args1: Copy, V: Copy>(
        &self,
        slot: Ptr<map_slot_type<T, U>>,
        args: Ptr<T>,
        args_2: Ptr<V>,
    ) where
        pair<T, U>: iterator::New<T, V, Args0, Args1> + iterator::New<T, V, Args0, Args1>,
    {
        self.construct_ptr::<Args0, Args1, V>(slot, args, args_2);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_at_2<Args0: Copy, Args1: Copy, V: Copy, W: Copy>(
        &self,
        slot: Ptr<map_slot_type<T, U>>,
        args: Ptr<V>,
        args_2: Ptr<W>,
    ) where
        pair<T, U>: iterator::New<V, Ptr<W>, Args0, Args1> + iterator::New<V, Ptr<W>, Args0, Args1>,
    {
        self.construct_ptr_2::<Args0, Args1, V, W>(slot, args, args_2);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn emplace_at_tuple<Args2: Copy, V: Copy>(
        &self,
        slot: Ptr<map_slot_type<T, U>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<V>>>,
        args_3: Ptr<Args2>,
    ) where
        Self: ConstructNodeBase<T, U, V, Args2, tuple_1<Ptr<V>>>,
    {
        <Self as ConstructNodeBase<T, U, V, Args2, tuple_1<Ptr<V>>>>::construct(self, slot, args, args_2, args_3);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn unchecked_deref(
        it: raw_hash_set_iterator<FlatHashMapPolicy<T, U>, map_slot_type<T, U>>,
    ) -> Ptr<pair<T, U>> {
        it.unchecked_deref::<pair<T, U>>()
    }
}

impl<T: Copy, Args1: Copy> raw_hash_set_2<FlatHashMapPolicy<Ptr<T>, Args1>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_move(
        &self,
        args: Ptr<Ptr<T>>,
        args_2: Ptr<Args1>,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<Ptr<T>, Args1>, map_slot_type<Ptr<T>, Args1>>, bool>
    where
        Self: FindOrPrepareInsertSmallI32<Ptr<T>, map_slot_type<Ptr<T>, Args1>>
            + EqualTo<Ptr<T>, map_slot_type<Ptr<T>, Args1>, Ptr<T>>,
        HashEqHash<Ptr<T>>: HashWithSeed_2<T, Ptr<T>>,
        FlatHashMapPolicy<Ptr<T>, Args1>: Value,
        FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<
                HashKey<HashEqHash<Ptr<T>>, Ptr<T>, true, 0>,
                HashKey<HashEqHash<Ptr<T>>, Ptr<T>, true, 0>,
            >,
        pair<Ptr<T>, Args1>: iterator::New<Ptr<T>, Ptr<Args1>, Ptr<Ptr<T>>, Args1>
            + iterator::New<Ptr<T>, Ptr<Args1>, Ptr<Ptr<T>>, Args1>,
    {
        hash_policy_traits::<FlatHashMapPolicy<Ptr<T>, Args1>>::apply_ptr::<Args1>(
            Ptr::to(&mut EmplaceDecomposable::<raw_hash_set_2<FlatHashMapPolicy<Ptr<T>, Args1>>> { s: self.p() }),
            args,
            args_2,
        )
    }
}

impl<T: Copy, Args1: Copy, Params0: Copy> RawHashSetHash<FlatHashMapPolicy<Ptr<T>, Args1>, Params0> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace(
        &self,
        args: Ptr<Ptr<T>>,
        args_2: Ptr<Args1>,
    ) -> pair<RawHashSetIteratorHash<FlatHashMapPolicy<Ptr<T>, Args1>, Params0, map_slot_type<Ptr<T>, Args1>>, bool>
    where
        Self: FindOrPrepareInsertSmallUsize<Ptr<T>, map_slot_type<Ptr<T>, Args1>> + Construct<T, Args1, Ptr<Ptr<T>>>,
        HashElement<Params0, false, 8>: Call<Ptr<T>, Ptr<T>>,
        FlatHashMapPolicy<Ptr<T>, Args1>: Value_4<Params0>,
        HashEqEq<Ptr<T>>: CallWithValue<T, T, Ptr<T>>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<Params0, Ptr<T>, false, 8>, HashKey<Params0, Ptr<T>, false, 8>>,
    {
        hash_policy_traits::<FlatHashMapPolicy<Ptr<T>, Args1>>::apply_flat_hash_map_policy::<
            Ptr<Ptr<T>>,
            Args1,
            _,
            _,
            _,
            (),
        >(
            Ptr::to(&mut EmplaceDecomposable::<RawHashSetHash<FlatHashMapPolicy<Ptr<T>, Args1>, Params0>> {
                s: self.p(),
            }),
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn emplace_at(&self, slot: Ptr<map_slot_type<Ptr<T>, Args1>>, args: Ptr<Ptr<T>>, args_2: Ptr<Args1>)
    where
        Self: Construct<T, Args1, Ptr<Ptr<T>>>,
    {
        <Self as Construct<T, Args1, Ptr<Ptr<T>>>>::construct(self, slot, args, args_2);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn erase_ptrrtcvoid(&self, key: Ptr<Ptr<rt::c_void>>) -> usize
    where
        Ptr<T>: DestroyAt<()>,
    {
        let it = self.find_mut_ptrrtcvoid(key);
        if it.unchecked_equals(self.end_mut::<map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>>()) {
            return 0;
        }
        self.erase_raw_hash_set_iterator_2(it);
        1
    }

    #[inline]
    pub unsafe fn erase_raw_hash_set_iterator_2(
        &self,
        it: raw_hash_set_iterator<
            FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>,
            map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>,
        >,
    ) where
        Ptr<T>: DestroyAt<()>,
    {
        it.assert_is_full(c"erase()".p());
        self.destroy_with_slot::<_, pair<Ptr<Isolate>, vector<T, allocator<T>>>>(it.slot());
        self.erase_meta_only(raw_hash_set_const_iterator::new(it));
    }

    #[inline]
    pub unsafe fn find_mut_ptrrtcvoid(
        &self,
        key: Ptr<Ptr<rt::c_void>>,
    ) -> raw_hash_set_iterator<
        FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>,
        map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>,
    > {
        if self.is_small() {
            return self.find_small::<_, map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>>(key);
        }
        self.find_large_ptrrtcvoid(Ptr::null())
    }

    #[inline]
    pub unsafe fn find_large_ptrrtcvoid(
        &self,
        key: Ptr<rt::c_void>,
    ) -> raw_hash_set_iterator<
        FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>,
        map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>,
    > {
        self.prefetch_heap_block();
        let hash = self.hash_of::<Ptr<rt::c_void>, _, HashEqHash<Ptr<Isolate>>>(key.p());
        let cap = self.common_mut().capacity();
        let seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = self.control();
        let slot_array = self.slot_array::<map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>>(cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(seq.offset()));
            prefetch_to_local_cache(slot_array.add(seq.offset()).cast());
            // Predict one iteration (common case for find-hit).
            let match_ = g.match_(h2);
            if match_.to_bool() {
                loop {
                    let offset = seq.offset_with_usize(match_.deref() as usize);
                    if self.equal_to_ptrrtcvoid(key.p(), slot_array.add(offset)) {
                        return self.iterator_at_ptr::<map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>>(
                            ctrl.add(offset),
                            slot_array.add(offset).cast(),
                        );
                    }
                    if !match_.inc().to_bool() {
                        break;
                    }
                }
            }
            if g.mask_empty().to_bool() {
                return self.end_mut::<map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>>();
            }
            seq.next();
        }
    }

    #[inline(always)]
    pub unsafe fn equal_to_ptrrtcvoid(
        &self,
        key: Ptr<Ptr<rt::c_void>>,
        slot: Ptr<map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>>,
    ) -> bool {
        hash_policy_traits::apply_ptrrtcvoid(
            Ptr::to(&mut {
                let mut v = rt::room!(EqualElement<Ptr<rt::c_void>, HashEqEq<Ptr<Isolate>>>);
                v.rhs = Ptr::null();
                _ = *self.eq_ref::<HashEqEq<Ptr<Isolate>>>();
                v
            }),
            common_policy_traits::<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>::element::<
                _,
                pair<Ptr<Isolate>, vector<T, allocator<T>>>,
                FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>,
            >(slot),
        )
    }

    #[inline]
    pub unsafe fn assign_impl(&self, that: Ptr<Self>) -> Ptr<Self>
    where
        Self: POf,
        Ptr<T>: DestroyAt<()>,
    {
        // We don't bother checking for this/that aliasing. We just need to avoid
        // breaking the invariants in that case.
        self.destructor_impl();
        Self::move_common::<false, map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>>(
            that.is_full_soo::<map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>>(),
            that.char_alloc_ref_mut(),
            self.common_mut(),
            that.common_mut(),
        );
        copy_alloc(self.char_alloc_ref_mut(), that.char_alloc_ref_mut(), rt::zeroed!(false_type));
        *that.common_mut().m() = CommonFields::create_default_no_soo_enabled();
        self.p()
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_isolate(
        &self,
        key: Ptr<Ptr<Isolate>>,
    ) -> pair<Ptr<map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>>, bool>
    where
        FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>: Value,
    {
        if !self.empty_when_small() {
            let a = self.single_slot::<map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>>();
            if self.equal_to::<Ptr<Isolate>, _, _, HashEqEq<Ptr<Isolate>>, pair<Ptr<Isolate>, vector<T, allocator<T>>>, ()>(*key, a) {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>>(), false);
            }
        }
        let mut hash_key: HashKeyIsolate = {
            let mut v = rt::room!(HashKeyIsolate);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<Isolate>>>();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyIsolate::get_hash_plain_isolate),
            )),
            true,
        )
    }
}

impl<T: Copy> raw_hash_set_2<FlatHashMapPolicy<i32, T>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn extract(
        &self,
        ret: Ptr<node_handle<T>>,
        position: raw_hash_set_const_iterator<FlatHashMapPolicy<i32, T>, map_slot_type<i32, T>>,
    ) where
        node_handle<T>: rt::Destroy,
        Ptr<pair<i32, T>>: ConstructAtChunkSourceChunk<Ptr<pair<i32, T>>, pair<i32, T>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<pair<i32, T>>, pair<i32, T>, 0, 0, false>,
        pair<i32, T>: memory::Destroy + memory::Destroy,
    {
        position.inner.assert_is_full(c"extract()".p());
        let alloc_ = allocator::<pair<i32, T>>::new(*self.char_alloc_ref_mut());
        CommonAccess::transfer::<T>(ret, alloc_, position.slot());
        let _node = rt::guard(ret);
        self.erase_meta_only(position);
        core::mem::forget(_node);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn extract_i32(&self, ret: Ptr<node_handle<T>>, key: Ptr<i32>)
    where
        node_handle<T>: rt::Destroy,
        Ptr<pair<i32, T>>: ConstructAtChunkSourceChunk<Ptr<pair<i32, T>>, pair<i32, T>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<pair<i32, T>>, pair<i32, T>, 0, 0, false>,
        pair<i32, T>: memory::Destroy + memory::Destroy,
    {
        let it = self.find_mut::<_, map_slot_type<i32, T>, Hash<i32>>(key);
        if it.unchecked_equals(self.end_mut::<map_slot_type<i32, T>>()) {
            *ret.m() = node_handle::new();
        } else {
            self.extract(ret, raw_hash_set_const_iterator::new(it));
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_i32(
        &self,
        slot: Ptr<map_slot_type<i32, T>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<i32>>>,
        args_3: Ptr<tuple_0>,
    ) where
        pair<i32, T>: utility::Construct<i32, Ptr<i32>> + utility::Construct<i32, Ptr<i32>>,
    {
        let mut alloc_ = allocator::<pair<i32, T>>::new(*self.char_alloc_ref_mut());
        common_policy_traits::<FlatHashMapPolicy<i32, T>>::construct_tuple(alloc_.p(), slot, args, args_2, args_3);
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_i32(&self, key: Ptr<i32>) -> pair<Ptr<map_slot_type<i32, T>>, bool>
    where
        FlatHashMapPolicy<i32, T>: Value,
    {
        if !self.empty_when_small() {
            let a = self.single_slot::<map_slot_type<i32, T>>();
            if self.equal_to::<i32, _, _, equal_to<i32>, pair<i32, T>, ()>(*key, a) {
                return pair::with_u1(self.single_slot::<map_slot_type<i32, T>>(), false);
            }
        }
        let mut hash_key: HashKeyI32I32 = {
            let mut v = rt::room!(HashKeyI32I32);
            _ = *self.hash_ref_mut::<Hash<i32>>();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<i32, T>>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyI32I32::get_hash_plain_i32),
            )),
            true,
        )
    }
}

#[cfg(feature = "redline")]
impl raw_hash_set_2<FlatHashSetPolicy<Ptr<Binding>>> {
    #[inline]
    pub unsafe fn count(&self, key: Ptr<Ptr<Binding>>) -> usize {
        (if self.contains::<_, Ptr<Binding>, Binding>(key) { 1i32 } else { 0i32 }) as usize
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, Args1: Copy, Params0: Copy, Params1: Copy>
    raw_hash_set<FlatHashMapPolicy<T, Args1>, Params0, Params1, ZoneAllocator<pair<T, Args1>>>
{
    #[inline]
    pub unsafe fn construct_ptr_2<Args0: Copy>(
        &self,
        slot: Ptr<map_slot_type<T, Args1>>,
        args: Ptr<T>,
        args_2: Ptr<Args1>,
    ) where
        pair<T, Args1>: ConstructWithU1<T, Args1, Args0, Args1> + ConstructWithU1<T, Args1, Args0, Args1>,
    {
        let mut alloc_ = ZoneAllocator::<pair<T, Args1>>::from_other(*self.char_alloc_ref_mut());
        common_policy_traits::<FlatHashMapPolicy<T, Args1>>::construct_zone_allocator::<Args0>(
            alloc_.p(),
            slot,
            args,
            args_2,
        );
    }

    #[inline]
    pub unsafe fn emplace_at_move<Args0: Copy>(
        &self,
        slot: Ptr<map_slot_type<T, Args1>>,
        args: Ptr<T>,
        args_2: Ptr<Args1>,
    ) where
        pair<T, Args1>: ConstructWithU1<T, Args1, Args0, Args1> + ConstructWithU1<T, Args1, Args0, Args1>,
    {
        self.construct_ptr_2::<Args0>(slot, args, args_2);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

#[cfg(feature = "v8")]
impl<Policy: Copy> raw_hash_set_2_2<Policy, ObjectHasher, KeyEqualSafe> {
    #[inline(always)]
    pub unsafe fn hash_of_ptr_ptr<T: Copy, U: Copy, V: Copy>(&self, slot: Ptr<T>) -> usize
    where
        V: crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::Apply<
                HashElement<ObjectHasher, false, 8>,
                U,
                usize,
                HashElement<ObjectHasher, false, 8>,
                Ptr<U>,
                (),
            >,
        Policy: Element<T, U>,
    {
        hash_policy_traits::<Policy>::apply::<HashElement<ObjectHasher, false, 8>, Ptr<U>, _, _, _, V, ()>(
            HashElement::<ObjectHasher, false, 8>::new(*self.hash_ref(), self.common().seed().seed()),
            common_policy_traits::<Policy>::element::<_, U, Policy>(slot),
        )
    }
}

impl<T: Copy, Params0: Copy, Params1: Copy> raw_hash_set_2_2<FlatHashSetPolicy<Ptr<T>>, Params0, Params1> {
    #[inline(always)]
    pub unsafe fn hash_of_ptr(&self, slot: Ptr<Ptr<T>>) -> usize
    where
        HashElement<Params0, false, 8>: CallWithHeapObjectHeader<Ptr<T>, Ptr<T>, Ptr<Ptr<T>>>,
    {
        hash_policy_traits::<FlatHashSetPolicy<Ptr<T>>>::apply::<
            HashElement<Params0, false, 8>,
            Ptr<Ptr<T>>,
            Ptr<HashElement<Params0, false, 8>>,
            _,
            _,
            FlatHashSetPolicy<Ptr<T>>,
            (),
        >(
            Ptr::to(&mut HashElement::<Params0, false, 8>::new(*self.hash_ref(), self.common().seed().seed())),
            common_policy_traits::<FlatHashSetPolicy<Ptr<T>>>::element::<_, Ptr<T>, FlatHashSetPolicy<Ptr<T>>>(slot),
        )
    }
}

#[cfg(feature = "v8")]
impl RawHashSetBasicBlockBasicBlockFlatHashMapPolicy {
    #[inline(always)]
    pub unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>> { buf.cast() }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, T: Copy> raw_hash_set<Policy, Hash<u32>, equal_to<u32>, ZoneAllocator<T>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo<U: Copy>(&self, key: Ptr<u32>) -> pair<Ptr<U>, bool>
    where
        Self: ToSlot<U>,
        Policy: Value_2<Hash<u32>, equal_to<u32>, ZoneAllocator<T>> + Element<U, T>,
        hash_policy_traits<Policy>:
            Apply<Ptr<EqualElement<u32, equal_to<u32>>>, T, bool, EqualElement<u32, equal_to<u32>>, Ptr<T>, ()>,
    {
        let mut slot = self.single_slot::<U>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<u32, u32, U, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyU32 = {
            let mut v = rt::room!(HashKeyU32);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        slot = <Self as ToSlot<U>>::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyU32::get_hash_plain_u32),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> raw_hash_set_2<FlatHashMapPolicy<Ptr<HeapObjectHeader>, T>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_heap_object_header(
        &self,
        key: Ptr<Ptr<HeapObjectHeader>>,
    ) -> pair<Ptr<map_slot_type<Ptr<HeapObjectHeader>, T>>, bool>
    where
        FlatHashMapPolicy<Ptr<HeapObjectHeader>, T>: Value,
    {
        if !self.empty_when_small() {
            let a = self.single_slot::<map_slot_type<Ptr<HeapObjectHeader>, T>>();
            if self.equal_to::<Ptr<HeapObjectHeader>, _, _, HashEqEq<Ptr<HeapObjectHeader>>, pair<Ptr<HeapObjectHeader>, T>, ()>(*key, a) {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<HeapObjectHeader>, T>>(), false);
            }
        }
        let mut hash_key: HashKeyHeapObjectHeader = {
            let mut v = rt::room!(HashKeyHeapObjectHeader);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<HeapObjectHeader>>>();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<Ptr<HeapObjectHeader>, T>>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyHeapObjectHeader::get_hash_plain_heap_object_header),
            )),
            true,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    raw_hash_set<
        FlatHashMapPolicy<Ptr<AllocateOp>, T>,
        HashEqHash<Ptr<AllocateOp>>,
        HashEqEq<Ptr<AllocateOp>>,
        ZoneAllocator<pair<Ptr<AllocateOp>, T>>,
    >
{
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_allocate_op(
        &self,
        key: Ptr<Ptr<AllocateOp>>,
    ) -> pair<Ptr<map_slot_type<Ptr<AllocateOp>, T>>, bool>
    where
        Self: ToSlot<map_slot_type<Ptr<AllocateOp>, T>>,
        FlatHashMapPolicy<Ptr<AllocateOp>, T>:
            Value_2<HashEqHash<Ptr<AllocateOp>>, HashEqEq<Ptr<AllocateOp>>, ZoneAllocator<pair<Ptr<AllocateOp>, T>>>,
    {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<AllocateOp>, _, _, ()>(*key, self.single_slot::<map_slot_type<Ptr<AllocateOp>, T>>())
            {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<AllocateOp>, T>>(), false);
            }
        }
        let mut hash_key: HashKeyAllocateOp = {
            let mut v = rt::room!(HashKeyAllocateOp);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        pair::with_u1(
            <Self as ToSlot<map_slot_type<Ptr<AllocateOp>, T>>>::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyAllocateOp::get_hash_plain_allocate_op),
            )),
            true,
        )
    }
}

impl<T: Copy> raw_hash_set_2<FlatHashMapPolicy<u32, T>> {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_u32(&self, key: Ptr<u32>) -> pair<Ptr<map_slot_type<u32, T>>, bool>
    where
        FlatHashMapPolicy<u32, T>: Value,
    {
        if !self.empty_when_small() {
            let a = self.single_slot::<map_slot_type<u32, T>>();
            if self.equal_to::<u32, _, _, equal_to<u32>, pair<u32, T>, ()>(*key, a) {
                return pair::with_u1(self.single_slot::<map_slot_type<u32, T>>(), false);
            }
        }
        let mut hash_key: HashKeyU32 = {
            let mut v = rt::room!(HashKeyU32);
            _ = *self.hash_ref_mut::<Hash<u32>>();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<u32, T>>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyU32::get_hash_plain_u32),
            )),
            true,
        )
    }
}

impl<T: Copy> raw_hash_set_2<FlatHashMapPolicy<usize, T>> {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_usize(&self, key: Ptr<usize>) -> pair<Ptr<map_slot_type<usize, T>>, bool>
    where
        FlatHashMapPolicy<usize, T>: Value,
    {
        if !self.empty_when_small() {
            let a = self.single_slot::<map_slot_type<usize, T>>();
            if self.equal_to::<usize, _, _, equal_to<usize>, pair<usize, T>, ()>(*key, a) {
                return pair::with_u1(self.single_slot::<map_slot_type<usize, T>>(), false);
            }
        }
        let mut hash_key: HashKeyUsize = {
            let mut v = rt::room!(HashKeyUsize);
            _ = *self.hash_ref_mut::<Hash<usize>>();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<usize, T>>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyUsize::get_hash_plain_usize),
            )),
            true,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    raw_hash_set<FlatHashMapPolicy<OpIndex, T>, Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, T>>>
{
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_op_index(
        &self,
        key: Ptr<OpIndex>,
    ) -> pair<Ptr<map_slot_type<OpIndex, T>>, bool>
    where
        Self: ToSlot<map_slot_type<OpIndex, T>>,
        FlatHashMapPolicy<OpIndex, T>: Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, T>>>,
    {
        if !self.empty_when_small() {
            if self.equal_to::<OpIndex, _, _, ()>(*key, self.single_slot::<map_slot_type<OpIndex, T>>()) {
                return pair::with_u1(self.single_slot::<map_slot_type<OpIndex, T>>(), false);
            }
        }
        let mut hash_key: HashKeyOpIndex = {
            let mut v = rt::room!(HashKeyOpIndex);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        pair::with_u1(
            <Self as ToSlot<map_slot_type<OpIndex, T>>>::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyOpIndex::get_hash_plain_op_index),
            )),
            true,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    raw_hash_set<
        FlatHashMapPolicy<Ptr<BasicBlock>, T>,
        HashEqHash<Ptr<BasicBlock>>,
        HashEqEq<Ptr<BasicBlock>>,
        ZoneAllocator<pair<Ptr<BasicBlock>, T>>,
    >
{
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_basic_block(
        &self,
        key: Ptr<Ptr<BasicBlock>>,
    ) -> pair<Ptr<map_slot_type<Ptr<BasicBlock>, T>>, bool>
    where
        Self: ToSlot<map_slot_type<Ptr<BasicBlock>, T>>,
        FlatHashMapPolicy<Ptr<BasicBlock>, T>:
            Value_2<HashEqHash<Ptr<BasicBlock>>, HashEqEq<Ptr<BasicBlock>>, ZoneAllocator<pair<Ptr<BasicBlock>, T>>>,
    {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<BasicBlock>, _, _, ()>(*key, self.single_slot::<map_slot_type<Ptr<BasicBlock>, T>>())
            {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<BasicBlock>, T>>(), false);
            }
        }
        let mut hash_key: HashKeyBasicBlock = {
            let mut v = rt::room!(HashKeyBasicBlock);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        pair::with_u1(
            <Self as ToSlot<map_slot_type<Ptr<BasicBlock>, T>>>::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyBasicBlock::get_hash_plain_basic_block_2),
            )),
            true,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    raw_hash_set<
        FlatHashMapPolicy<Ptr<InlinedAllocation>, T>,
        HashEqHash<Ptr<InlinedAllocation>>,
        HashEqEq<Ptr<InlinedAllocation>>,
        ZoneAllocator<pair<Ptr<InlinedAllocation>, T>>,
    >
{
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_inlined_allocation(
        &self,
        key: Ptr<Ptr<InlinedAllocation>>,
    ) -> pair<Ptr<map_slot_type<Ptr<InlinedAllocation>, T>>, bool>
    where
        Self: ToSlot<map_slot_type<Ptr<InlinedAllocation>, T>>,
        FlatHashMapPolicy<Ptr<InlinedAllocation>, T>: Value_2<
                HashEqHash<Ptr<InlinedAllocation>>,
                HashEqEq<Ptr<InlinedAllocation>>,
                ZoneAllocator<pair<Ptr<InlinedAllocation>, T>>,
            >,
    {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<InlinedAllocation>, _, _, ()>(
                *key,
                self.single_slot::<map_slot_type<Ptr<InlinedAllocation>, T>>(),
            ) {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<InlinedAllocation>, T>>(), false);
            }
        }
        let mut hash_key: HashKeyInlinedAllocation = {
            let mut v = rt::room!(HashKeyInlinedAllocation);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        pair::with_u1(
            <Self as ToSlot<map_slot_type<Ptr<InlinedAllocation>, T>>>::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyInlinedAllocation::get_hash_plain_inlined_allocation),
            )),
            true,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> raw_hash_set_2<FlatHashMapPolicy<Ptr<Phi>, T>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_phi(
        &self,
        key: Ptr<Ptr<Phi>>,
    ) -> pair<Ptr<map_slot_type<Ptr<Phi>, T>>, bool>
    where
        FlatHashMapPolicy<Ptr<Phi>, T>: Value,
    {
        if !self.empty_when_small() {
            let a = self.single_slot::<map_slot_type<Ptr<Phi>, T>>();
            if self.equal_to::<Ptr<Phi>, _, _, HashEqEq<Ptr<Phi>>, pair<Ptr<Phi>, T>, ()>(*key, a) {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<Phi>, T>>(), false);
            }
        }
        let mut hash_key: HashKeyPhi = {
            let mut v = rt::room!(HashKeyPhi);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<Phi>>>();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<Ptr<Phi>, T>>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyPhi::get_hash_plain_phi),
            )),
            true,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    raw_hash_set<
        FlatHashMapPolicy<Ptr<Phi>, T>,
        HashEqHash<Ptr<Phi>>,
        HashEqEq<Ptr<Phi>>,
        ZoneAllocator<pair<Ptr<Phi>, T>>,
    >
{
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_phi(
        &self,
        key: Ptr<Ptr<Phi>>,
    ) -> pair<Ptr<map_slot_type<Ptr<Phi>, T>>, bool>
    where
        Self: ToSlot<map_slot_type<Ptr<Phi>, T>>,
        FlatHashMapPolicy<Ptr<Phi>, T>:
            Value_2<HashEqHash<Ptr<Phi>>, HashEqEq<Ptr<Phi>>, ZoneAllocator<pair<Ptr<Phi>, T>>>,
    {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<Phi>, _, _, ()>(*key, self.single_slot::<map_slot_type<Ptr<Phi>, T>>()) {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<Phi>, T>>(), false);
            }
        }
        let mut hash_key: HashKeyPhi = {
            let mut v = rt::room!(HashKeyPhi);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        pair::with_u1(
            <Self as ToSlot<map_slot_type<Ptr<Phi>, T>>>::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyPhi::get_hash_plain_phi),
            )),
            true,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    raw_hash_set<
        FlatHashMapPolicy<Ptr<ValueNode>, T>,
        HashEqHash<Ptr<ValueNode>>,
        HashEqEq<Ptr<ValueNode>>,
        ZoneAllocator<pair<Ptr<ValueNode>, T>>,
    >
{
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_value_node(
        &self,
        key: Ptr<Ptr<ValueNode>>,
    ) -> pair<Ptr<map_slot_type<Ptr<ValueNode>, T>>, bool>
    where
        Self: ToSlot<map_slot_type<Ptr<ValueNode>, T>>,
        FlatHashMapPolicy<Ptr<ValueNode>, T>:
            Value_2<HashEqHash<Ptr<ValueNode>>, HashEqEq<Ptr<ValueNode>>, ZoneAllocator<pair<Ptr<ValueNode>, T>>>,
    {
        if !self.empty_when_small() {
            if self.equal_to::<Ptr<ValueNode>, _, _, ()>(*key, self.single_slot::<map_slot_type<Ptr<ValueNode>, T>>()) {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<ValueNode>, T>>(), false);
            }
        }
        let mut hash_key: HashKeyValueNode = {
            let mut v = rt::room!(HashKeyValueNode);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        pair::with_u1(
            <Self as ToSlot<map_slot_type<Ptr<ValueNode>, T>>>::to_slot(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyValueNode::get_hash_plain_value_node),
            )),
            true,
        )
    }
}

impl<Policy: Copy, K: Copy> RawHashSetHash<Policy, hash<K>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small<T: Copy>(&self, key: Ptr<K>) -> pair<Ptr<Ptr<T>>, bool>
    where
        Self: FindOrPrepareInsertSooUsize<K, T>,
    {
        <Self as FindOrPrepareInsertSooUsize<K, T>>::find_or_prepare_insert_soo(self, key)
    }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, T: Copy>
    raw_hash_set<Policy, HashEqHash<Ptr<BasicBlock>>, HashEqEq<Ptr<BasicBlock>>, ZoneAllocator<T>>
{
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_2<U: Copy>(&self, key: Ptr<BasicBlock>) -> pair<Ptr<U>, bool>
    where
        Policy: Value_2<HashEqHash<Ptr<BasicBlock>>, HashEqEq<Ptr<BasicBlock>>, ZoneAllocator<T>> + Element<U, T>,
        Self: ToSlot<U>,
        hash_policy_traits<Policy>: Apply<
                Ptr<EqualElement<Ptr<BasicBlock>, HashEqEq<Ptr<BasicBlock>>>>,
                T,
                bool,
                EqualElement<Ptr<BasicBlock>, HashEqEq<Ptr<BasicBlock>>>,
                Ptr<T>,
                (),
            >,
    {
        self.prefetch_heap_block();
        let hash = self.hash_of::<Ptr<BasicBlock>, _>(key);
        let cap = self.capacity();
        let seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = self.control();
        let slot_array = self.slot_array::<U>(cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(seq.offset()));
            prefetch_to_local_cache(slot_array.add(seq.offset()).cast());
            // Predict one iteration (common case for insert-hit).
            let match_ = g.match_(h2);
            if match_.to_bool() {
                loop {
                    let slot = slot_array.add(seq.offset_with_usize(match_.deref() as usize));
                    if self.equal_to::<Ptr<BasicBlock>, Ptr<BasicBlock>, U, ()>(key, slot) {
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
                        Self::get_policy_functions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::with_u1(<Self as ToSlot<U>>::to_slot(slot), true);
            }
            seq.next();
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_basic_block<U: Copy>(&self, key: Ptr<Ptr<BasicBlock>>) -> pair<Ptr<U>, bool>
    where
        Self: FindOrPrepareInsertSmall<Ptr<BasicBlock>, U> + ToSlot<U>,
        Policy: Value_2<HashEqHash<Ptr<BasicBlock>>, HashEqEq<Ptr<BasicBlock>>, ZoneAllocator<T>> + Element<U, T>,
        hash_policy_traits<Policy>: Apply<
                Ptr<EqualElement<Ptr<BasicBlock>, HashEqEq<Ptr<BasicBlock>>>>,
                T,
                bool,
                EqualElement<Ptr<BasicBlock>, HashEqEq<Ptr<BasicBlock>>>,
                Ptr<T>,
                (),
            >,
    {
        if self.is_small() {
            <Self as FindOrPrepareInsertSmall<Ptr<BasicBlock>, U>>::find_or_prepare_insert_small(self, key)
        } else {
            self.find_or_prepare_insert_large_2::<U>(*key)
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>> {
    #[inline]
    pub unsafe fn find_or_prepare_insert_dictionary_entry(
        &self,
        key: Ptr<DictionaryEntry<T>>,
    ) -> pair<Ptr<DictionaryEntry<T>>, bool>
    where
        Self: FindOrPrepareInsertSmallString<T>,
        MixingHashState: HashWithSeedWithValue<Ptr<DictionaryEntry<T>>, DictionaryEntry<T>>,
        FlatHashSetPolicy<DictionaryEntry<T>>: Value,
        Ptr<DictionaryEntry<T>>: Eq<T>,
        FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<
                HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, Ptr<DictionaryEntry<T>>>,
                HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, Ptr<DictionaryEntry<T>>>,
            >,
    {
        if self.is_small() {
            <Self as FindOrPrepareInsertSmallString<T>>::find_or_prepare_insert_small(self, key)
        } else {
            self.find_or_prepare_insert_large::<Ptr<DictionaryEntry<T>>, DictionaryEntry<T>, Hash<DictionaryEntry<T>>, DictionaryEntry<T>>(key)
        }
    }
}

impl<Policy: Copy, T: Copy> rt::Destroy for RawHashSetHash<Policy, hash<T>>
where
    RawHashSetHash<Policy, hash<T>>: DestructorImpl,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut RawHashSetHash<Policy, hash<T>>) { RawHashSetHash::<Policy, hash<T>>::destroy(&*this) }
}

#[cfg(feature = "unittests")]
pub type RawHashSetIteratorFastTypeIdType = raw_hash_set_iterator<
    FlatHashMapPolicy<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
    map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorHeapObjectHeaderTraceDescriptor = raw_hash_set_iterator<
    FlatHashMapPolicy<Ptr<HeapObjectHeader>, TraceDescriptor>,
    map_slot_type<Ptr<HeapObjectHeader>, TraceDescriptor>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorHeapObjectHeaderWrapperInfo = raw_hash_set_iterator<
    FlatHashMapPolicy<Ptr<HeapObjectHeader>, WrapperInfo>,
    map_slot_type<Ptr<HeapObjectHeader>, WrapperInfo>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorHeapObjectHeaderHeapEntry = raw_hash_set_iterator<
    FlatHashMapPolicy<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>,
    map_slot_type<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>,
>;

#[cfg(feature = "redline")]
pub type RawHashSetIteratorNode =
    raw_hash_set_iterator<FlatHashMapPolicy<Ptr<Node>, Ptr<Node>>, map_slot_type<Ptr<Node>, Ptr<Node>>>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorAstRawString = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<AstRawString>, i32>,
    HashEqHash<Ptr<AstRawString>>,
    HashEqEq<Ptr<AstRawString>>,
    ZoneAllocator<pair<Ptr<AstRawString>, i32>>,
    map_slot_type<Ptr<AstRawString>, i32>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorInstruction = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<Instruction>, SourcePosition>,
    HashEqHash<Ptr<Instruction>>,
    HashEqEq<Ptr<Instruction>>,
    ZoneAllocator<pair<Ptr<Instruction>, SourcePosition>>,
    map_slot_type<Ptr<Instruction>, SourcePosition>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorAllocateOpAllocateOp = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<AllocateOp>, Ptr<AllocateOp>>,
    HashEqHash<Ptr<AllocateOp>>,
    HashEqEq<Ptr<AllocateOp>>,
    ZoneAllocator<pair<Ptr<AllocateOp>, Ptr<AllocateOp>>>,
    map_slot_type<Ptr<AllocateOp>, Ptr<AllocateOp>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorAllocateOpU32 = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<AllocateOp>, u32>,
    HashEqHash<Ptr<AllocateOp>>,
    HashEqEq<Ptr<AllocateOp>>,
    ZoneAllocator<pair<Ptr<AllocateOp>, u32>>,
    map_slot_type<Ptr<AllocateOp>, u32>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<BasicBlock>, Ptr<BasicBlock>>,
    HashEqHash<Ptr<BasicBlock>>,
    HashEqEq<Ptr<BasicBlock>>,
    ZoneAllocator<pair<Ptr<BasicBlock>, Ptr<BasicBlock>>>,
    map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorNodeBaseNodeBase = raw_hash_set_iterator<
    FlatHashMapPolicy<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>,
    map_slot_type<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorBasePage = RawHashSetIteratorHash<
    FlatHashMapPolicy<Ptr<BasePage>, isize>,
    hash<Ptr<BasePage>>,
    map_slot_type<Ptr<BasePage>, isize>,
>;

pub type RawHashSetIteratorI32FlatHashMapPolicyI32 =
    raw_hash_set_iterator<FlatHashMapPolicy<i32, i32>, map_slot_type<i32, i32>>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorI32FlatHashMapPolicyI32EqualTo = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
    Hash<i32>,
    equal_to<i32>,
    ZoneAllocatorI32OpIndex,
    map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorI32FlatHashMapPolicyHeapEntry =
    raw_hash_set_iterator<FlatHashMapPolicy<i32, Ptr<HeapEntry>>, map_slot_type<i32, Ptr<HeapEntry>>>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorI32FlatHashMapPolicyGapMoveTargets = raw_hash_set_iterator<
    FlatHashMapPolicy<i32, GapMoveTargets<Register>>,
    map_slot_type<i32, GapMoveTargets<Register>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorI32FlatHashMapPolicyGapMoveTargets_2 =
    raw_hash_set_iterator<FlatHashMapPolicy<i32, GapMoveTargetsRegister>, map_slot_type<i32, GapMoveTargetsRegister>>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorI32FlatHashMapPolicyGapMoveTargets_3 = raw_hash_set_iterator<
    FlatHashMapPolicy<i32, GapMoveTargets<XMMRegister>>,
    map_slot_type<i32, GapMoveTargets<XMMRegister>>,
>;

#[cfg(feature = "unittests")]
pub type RawHashSetIteratorDFAStateFlatHashMapPolicy =
    raw_hash_set_iterator<FlatHashMapPolicy<Ptr<DFAState>, i32>, map_slot_type<Ptr<DFAState>, i32>>;

#[cfg(feature = "unittests")]
pub type RawHashSetIteratorRegexp =
    raw_hash_set_iterator<FlatHashMapPolicy<Ptr<Regexp>, i32>, map_slot_type<Ptr<Regexp>, i32>>;

#[cfg(feature = "redline")]
pub type RawHashSetIteratorScope = raw_hash_set_iterator<
    FlatHashMapPolicy<Ptr<Scope>, FlatHashSetStringView>,
    map_slot_type<Ptr<Scope>, FlatHashSetStringView>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorOpIndexPair = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>,
    Hash<pair<OpIndex, i32>>,
    equal_to<pair<OpIndex, i32>>,
    ZoneAllocatorOpIndexPair,
    map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorPhiPair = raw_hash_set_iterator<
    FlatHashMapPolicy<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>,
    map_slot_type<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorValueNodePair = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicyBasicBlock,
    Hash<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
    equal_to<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
    ZoneAllocator<PairValueNodePairConst>,
    MapSlotTypeBasicBlock,
>;

#[cfg(not(feature = "libv8.so"))]
pub type RawHashSetIteratorStringFlatHashMapPolicyFn = raw_hash_set_iterator<
    FlatHashMapPolicy<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>,
    map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>,
>;

pub type RawHashSetIteratorStringFlatHashMapPolicyString =
    raw_hash_set_iterator<FlatHashMapPolicy<string, string>, map_slot_type<string, string>>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorStringFlatHashMapPolicyHeapEntry =
    raw_hash_set_iterator<FlatHashMapPolicy<string, Ptr<HeapEntry>>, map_slot_type<string, Ptr<HeapEntry>>>;

#[cfg(feature = "redline")]
pub type RawHashSetIteratorStringView =
    raw_hash_set_iterator<FlatHashMapPolicy<string_view, Ptr<Binding>>, map_slot_type<string_view, Ptr<Binding>>>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorU32FlatHashMapPolicyU32 = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<u32, u32>,
    Hash<u32>,
    equal_to<u32>,
    ZoneAllocator<pair<u32, u32>>,
    map_slot_type<u32, u32>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorU32FlatHashMapPolicyHeapEntry =
    raw_hash_set_iterator<FlatHashMapPolicy<u32, Ptr<HeapEntry>>, map_slot_type<u32, Ptr<HeapEntry>>>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorU32FlatHashMapPolicyRegallocLoopInfo =
    raw_hash_set_iterator<FlatHashMapPolicy<u32, RegallocLoopInfo>, map_slot_type<u32, RegallocLoopInfo>>;

pub type RawHashSetIteratorUsizeFlatHashMapPolicyI32 =
    raw_hash_set_iterator<FlatHashMapPolicy<usize, i32>, map_slot_type<usize, i32>>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorUsizeFlatHashMapPolicyHeapNumber =
    raw_hash_set_iterator<FlatHashMapPolicy<usize, Handle_2<HeapNumber>>, map_slot_type<usize, Handle_2<HeapNumber>>>;

#[cfg(feature = "unittests")]
pub type RawHashSetIteratorSnapshotScopeId = raw_hash_set_iterator<
    FlatHashMapPolicy<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>,
    map_slot_type<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorHeapObject = raw_hash_set_iterator_2<
    FlatHashMapPolicy<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
    ObjectHasher,
    KeyEqualSafe,
    map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
>;

pub type RawHashSetIteratorWasmCodePointer =
    raw_hash_set_iterator<FlatHashMapPolicy<WasmCodePointer, u32>, map_slot_type<WasmCodePointer, u32>>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorBlock = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<Block>, BlockPhis>,
    HashEqHash<Ptr<Block>>,
    HashEqEq<Ptr<Block>>,
    ZoneAllocator<pair<Ptr<Block>, BlockPhis>>,
    map_slot_type<Ptr<Block>, BlockPhis>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorBlockIndex = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<BlockIndex, OptionalVariable>,
    Hash<BlockIndex>,
    equal_to<BlockIndex>,
    ZoneAllocator<pair<BlockIndex, OptionalVariable>>,
    map_slot_type<BlockIndex, OptionalVariable>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorMemoryAddress = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyOpIndex>,
    Hash<MemoryAddress>,
    equal_to<MemoryAddress>,
    ZoneAllocator<pair<MemoryAddress, SnapshotTableKeyOpIndex>>,
    map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorOpIndexFlatHashMapPolicyOpIndex = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<OpIndex, ZoneVector<OpIndex>>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<pair<OpIndex, ZoneVector<OpIndex>>>,
    map_slot_type<OpIndex, ZoneVector<OpIndex>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorOpIndexFlatHashMapPolicyInstructionSelectorSum = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<OpIndex, InstructionSelectorSum>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<pair<OpIndex, InstructionSelectorSum>>,
    map_slot_type<OpIndex, InstructionSelectorSum>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorOpIndexFlatHashMapPolicyBaseData = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<OpIndex, BaseData>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<pair<OpIndex, BaseData>>,
    map_slot_type<OpIndex, BaseData>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorOpIndexFlatHashMapPolicyBlockIndex = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<OpIndex, BlockIndex>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<pair<OpIndex, BlockIndex>>,
    map_slot_type<OpIndex, BlockIndex>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorOpIndexFlatHashMapPolicyBool = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey<bool, NoKeyData>>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexBool,
    map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorOpIndexFlatHashMapPolicyMapMaskAndOr = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexMapMaskAndOr,
    map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorOpIndexFlatHashMapPolicyValueType = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexValueType,
    map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorOpIndexFlatHashMapPolicyStringEscapeAnalysisReducerDeduplicator =
    RawHashSetIteratorZoneAllocator<
        FlatHashMapPolicy<OpIndex, Ptr<StringEscapeAnalysisReducerDeduplicator>>,
        Hash<OpIndex>,
        equal_to<OpIndex>,
        ZoneAllocator<pair<OpIndex, Ptr<StringEscapeAnalysisReducerDeduplicator>>>,
        map_slot_type<OpIndex, Ptr<StringEscapeAnalysisReducerDeduplicator>>,
    >;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorStringV = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicyElidedStringPart,
    Hash<V<String>>,
    equal_to<V<String>>,
    ZoneAllocator<PairStringV>,
    MapSlotTypeElidedStringPart,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorBasicBlockFlatHashMapPolicyPhi = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicyPhi,
    HashEqHash<Ptr<BasicBlock>>,
    HashEqEq<Ptr<BasicBlock>>,
    ZoneAllocator<PairBasicBlock>,
    MapSlotTypePhi,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorBasicBlockFlatHashMapPolicyMaybeSnapshot = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<BasicBlock>, MaybeSnapshot<Ptr<ValueNode>, ObjectField>>,
    HashEqHash<Ptr<BasicBlock>>,
    HashEqEq<Ptr<BasicBlock>>,
    ZoneAllocatorBasicBlock,
    map_slot_type<Ptr<BasicBlock>, MaybeSnapshot<Ptr<ValueNode>, ObjectField>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorDeoptFrameFlatHashMapPolicy = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<DeoptFrame>, pair<bytecode_register::Register, i32>>,
    HashEqHash<Ptr<DeoptFrame>>,
    HashEqEq<Ptr<DeoptFrame>>,
    ZoneAllocatorDeoptFrame,
    map_slot_type<Ptr<DeoptFrame>, pair<bytecode_register::Register, i32>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorInlinedAllocationBasicBlock = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<InlinedAllocation>, Ptr<BasicBlock>>,
    HashEqHash<Ptr<InlinedAllocation>>,
    HashEqEq<Ptr<InlinedAllocation>>,
    ZoneAllocator<pair<Ptr<InlinedAllocation>, Ptr<BasicBlock>>>,
    map_slot_type<Ptr<InlinedAllocation>, Ptr<BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorInlinedAllocationCandidateStatus = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<InlinedAllocation>, CandidateStatus>,
    HashEqHash<Ptr<InlinedAllocation>>,
    HashEqEq<Ptr<InlinedAllocation>>,
    ZoneAllocator<pair<Ptr<InlinedAllocation>, CandidateStatus>>,
    map_slot_type<Ptr<InlinedAllocation>, CandidateStatus>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorLoadTaggedField = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<LoadTaggedField>, Ptr<ValueNode>>,
    HashEqHash<Ptr<LoadTaggedField>>,
    HashEqEq<Ptr<LoadTaggedField>>,
    ZoneAllocator<pair<Ptr<LoadTaggedField>, Ptr<ValueNode>>>,
    map_slot_type<Ptr<LoadTaggedField>, Ptr<ValueNode>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorNodeBaseHashEqHash = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
    HashEqHash<Ptr<NodeBase>>,
    HashEqEq<Ptr<NodeBase>>,
    ZoneAllocatorNodeBase,
    map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorObjectField = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<ObjectField, Key>,
    Hash<ObjectField>,
    equal_to<ObjectField>,
    ZoneAllocator<pair<ObjectField, Key>>,
    map_slot_type<ObjectField, Key>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorPhiFlatHashMapPolicyI32 =
    raw_hash_set_iterator<FlatHashMapPolicy<Ptr<Phi>, i32>, map_slot_type<Ptr<Phi>, i32>>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorPhiFlatHashMapPolicyHashEqEqValueNode = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>,
    HashEqHash<Ptr<Phi>>,
    HashEqEq<Ptr<Phi>>,
    ZoneAllocatorPhi,
    map_slot_type<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorPhiFlatHashMapPolicyHashEqEqPhi = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<Phi>, Ptr<Phi>>,
    HashEqHash<Ptr<Phi>>,
    HashEqEq<Ptr<Phi>>,
    ZoneAllocator<pair<Ptr<Phi>, Ptr<Phi>>>,
    map_slot_type<Ptr<Phi>, Ptr<Phi>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorPhiFlatHashMapPolicyValueNode =
    raw_hash_set_iterator<FlatHashMapPolicy<Ptr<Phi>, Ptr<ValueNode>>, map_slot_type<Ptr<Phi>, Ptr<ValueNode>>>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorValueNodeFlatHashMapPolicyIsize = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<ValueNode>, isize>,
    HashEqHash<Ptr<ValueNode>>,
    HashEqEq<Ptr<ValueNode>>,
    ZoneAllocator<pair<Ptr<ValueNode>, isize>>,
    map_slot_type<Ptr<ValueNode>, isize>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorValueNodeFlatHashMapPolicyBasicBlock = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<ValueNode>, Ptr<BasicBlock>>,
    HashEqHash<Ptr<ValueNode>>,
    HashEqEq<Ptr<ValueNode>>,
    ZoneAllocator<pair<Ptr<ValueNode>, Ptr<BasicBlock>>>,
    map_slot_type<Ptr<ValueNode>, Ptr<BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorValueNodeFlatHashMapPolicyValueNode = RawHashSetIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<ValueNode>, Ptr<ValueNode>>,
    HashEqHash<Ptr<ValueNode>>,
    HashEqEq<Ptr<ValueNode>>,
    ZoneAllocator<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
    map_slot_type<Ptr<ValueNode>, Ptr<ValueNode>>,
>;

#[cfg(feature = "unittests")]
pub type RawHashSetIteratorStringDictionaryEntry =
    raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<string>>, DictionaryEntry<string>>;

#[cfg(feature = "unittests")]
pub type RawHashSetIteratorI32Vector =
    raw_hash_set_iterator<FlatHashSetPolicyI32, DictionaryEntry<vector<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type RawHashSetIteratorU8 = raw_hash_set_iterator<FlatHashSetPolicyU8, DictionaryEntry<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type RawHashSetIteratorU16 =
    raw_hash_set_iterator<FlatHashSetPolicyU16, DictionaryEntry<vector<u16, allocator<u16>>>>;

#[cfg(feature = "unittests")]
pub type RawHashSetIteratorDFAStateFlatHashSetPolicy =
    raw_hash_set_iterator_2<FlatHashSetPolicy<Ptr<DFAState>>, StateHash, StateEqual, Ptr<DFAState>>;

#[cfg(feature = "unittests")]
pub type RawHashSetIteratorPrefilter =
    raw_hash_set_iterator_2<FlatHashSetPolicy<Ptr<Prefilter>>, PrefilterHash, PrefilterEqual, Ptr<Prefilter>>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorU32FlatHashSetPolicy =
    RawHashSetIteratorZoneAllocator<FlatHashSetPolicy<u32>, Hash<u32>, equal_to<u32>, ZoneAllocator<u32>, u32>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorStringTagged =
    raw_hash_set_iterator_2<FlatHashSetPolicy<Tagged<String>>, ObjectHasher, KeyEqualSafe, Tagged<String>>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorJSObject = raw_hash_set_iterator_2<
    FlatHashSetPolicy<TaggedUnion<UnionCppGCManagedBase>>,
    ObjectHasher,
    KeyEqualSafe,
    TaggedUnion<UnionCppGCManagedBase>,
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
pub type RawHashSetIteratorBasicBlockFlatHashSetPolicy = RawHashSetIteratorZoneAllocator<
    FlatHashSetPolicy<Ptr<BasicBlock>>,
    HashEqHash<Ptr<BasicBlock>>,
    HashEqEq<Ptr<BasicBlock>>,
    ZoneAllocator<Ptr<BasicBlock>>,
    Ptr<BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorDeoptFrameFlatHashSetPolicy = RawHashSetIteratorZoneAllocator<
    FlatHashSetPolicy<Ptr<DeoptFrame>>,
    HashEqHash<Ptr<DeoptFrame>>,
    HashEqEq<Ptr<DeoptFrame>>,
    ZoneAllocator<Ptr<DeoptFrame>>,
    Ptr<DeoptFrame>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorPhiFlatHashSetPolicy = RawHashSetIteratorZoneAllocator<
    FlatHashSetPolicy<Ptr<Phi>>,
    HashEqHash<Ptr<Phi>>,
    HashEqEq<Ptr<Phi>>,
    ZoneAllocator<Ptr<Phi>>,
    Ptr<Phi>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorValueNodeFlatHashSetPolicy = RawHashSetIteratorZoneAllocator<
    FlatHashSetPolicy<Ptr<ValueNode>>,
    HashEqHash<Ptr<ValueNode>>,
    HashEqEq<Ptr<ValueNode>>,
    ZoneAllocator<Ptr<ValueNode>>,
    Ptr<ValueNode>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetIteratorVirtualObject = RawHashSetIteratorZoneAllocator<
    FlatHashSetPolicy<Ptr<VirtualObject>>,
    HashEqHash<Ptr<VirtualObject>>,
    HashEqEq<Ptr<VirtualObject>>,
    ZoneAllocator<Ptr<VirtualObject>>,
    Ptr<VirtualObject>,
>;

#[cfg(feature = "torque_base")]
pub type RawHashSetIteratorUsizePair = RawHashSetIteratorHash<
    NodeHashMapPolicy,
    hash<pair<usize, Ptr<Symbol>>>,
    Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>>,
>;

#[cfg(feature = "unittests")]
pub type RawHashSetConstIteratorFastTypeIdType = raw_hash_set_const_iterator<
    FlatHashMapPolicy<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
    map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorHeapObjectHeader = raw_hash_set_const_iterator<
    FlatHashMapPolicy<Ptr<HeapObjectHeader>, TraceDescriptor>,
    map_slot_type<Ptr<HeapObjectHeader>, TraceDescriptor>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorInstruction = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<Instruction>, SourcePosition>,
    HashEqHash<Ptr<Instruction>>,
    HashEqEq<Ptr<Instruction>>,
    ZoneAllocator<pair<Ptr<Instruction>, SourcePosition>>,
    map_slot_type<Ptr<Instruction>, SourcePosition>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorAllocateOpAllocateOp = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<AllocateOp>, Ptr<AllocateOp>>,
    HashEqHash<Ptr<AllocateOp>>,
    HashEqEq<Ptr<AllocateOp>>,
    ZoneAllocator<pair<Ptr<AllocateOp>, Ptr<AllocateOp>>>,
    map_slot_type<Ptr<AllocateOp>, Ptr<AllocateOp>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorAllocateOpU32 = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<AllocateOp>, u32>,
    HashEqHash<Ptr<AllocateOp>>,
    HashEqEq<Ptr<AllocateOp>>,
    ZoneAllocator<pair<Ptr<AllocateOp>, u32>>,
    map_slot_type<Ptr<AllocateOp>, u32>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorI32 = raw_hash_set_const_iterator<
    FlatHashMapPolicy<i32, GapMoveTargets<Register>>,
    map_slot_type<i32, GapMoveTargets<Register>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorI32_2 = raw_hash_set_const_iterator<
    FlatHashMapPolicy<i32, GapMoveTargetsRegister>,
    map_slot_type<i32, GapMoveTargetsRegister>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorI32_3 = raw_hash_set_const_iterator<
    FlatHashMapPolicy<i32, GapMoveTargets<XMMRegister>>,
    map_slot_type<i32, GapMoveTargets<XMMRegister>>,
>;

#[cfg(feature = "unittests")]
pub type RawHashSetConstIteratorRegexp =
    raw_hash_set_const_iterator<FlatHashMapPolicy<Ptr<Regexp>, i32>, map_slot_type<Ptr<Regexp>, i32>>;

pub type RawHashSetConstIteratorString =
    raw_hash_set_const_iterator<FlatHashMapPolicy<string, string>, map_slot_type<string, string>>;

#[cfg(feature = "redline")]
pub type RawHashSetConstIteratorStringView =
    raw_hash_set_const_iterator<FlatHashMapPolicy<string_view, Ptr<Binding>>, map_slot_type<string_view, Ptr<Binding>>>;

pub type RawHashSetConstIteratorUsize =
    raw_hash_set_const_iterator<FlatHashMapPolicy<usize, i32>, map_slot_type<usize, i32>>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorHeapObject = raw_hash_set_const_iterator_2<
    FlatHashMapPolicy<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
    ObjectHasher,
    KeyEqualSafe,
    map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
>;

pub type RawHashSetConstIteratorWasmCodePointer =
    raw_hash_set_const_iterator<FlatHashMapPolicy<WasmCodePointer, u32>, map_slot_type<WasmCodePointer, u32>>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorBlock = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<Block>, BlockPhis>,
    HashEqHash<Ptr<Block>>,
    HashEqEq<Ptr<Block>>,
    ZoneAllocator<pair<Ptr<Block>, BlockPhis>>,
    map_slot_type<Ptr<Block>, BlockPhis>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorOpIndexBlockIndex = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<OpIndex, BlockIndex>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<pair<OpIndex, BlockIndex>>,
    map_slot_type<OpIndex, BlockIndex>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorOpIndexBool = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey<bool, NoKeyData>>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexBool,
    map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorOpIndexMapMaskAndOr = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexMapMaskAndOr,
    map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorOpIndexValueType = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexValueType,
    map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorStringV = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicyElidedStringPart,
    Hash<V<String>>,
    equal_to<V<String>>,
    ZoneAllocator<PairStringV>,
    MapSlotTypeElidedStringPart,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorBasicBlockFlatHashMapPolicy = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicyPhi,
    HashEqHash<Ptr<BasicBlock>>,
    HashEqEq<Ptr<BasicBlock>>,
    ZoneAllocator<PairBasicBlock>,
    MapSlotTypePhi,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorDeoptFrameFlatHashMapPolicy = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<DeoptFrame>, pair<bytecode_register::Register, i32>>,
    HashEqHash<Ptr<DeoptFrame>>,
    HashEqEq<Ptr<DeoptFrame>>,
    ZoneAllocatorDeoptFrame,
    map_slot_type<Ptr<DeoptFrame>, pair<bytecode_register::Register, i32>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorInlinedAllocation = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<InlinedAllocation>, CandidateStatus>,
    HashEqHash<Ptr<InlinedAllocation>>,
    HashEqEq<Ptr<InlinedAllocation>>,
    ZoneAllocator<pair<Ptr<InlinedAllocation>, CandidateStatus>>,
    map_slot_type<Ptr<InlinedAllocation>, CandidateStatus>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorNodeBase = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
    HashEqHash<Ptr<NodeBase>>,
    HashEqEq<Ptr<NodeBase>>,
    ZoneAllocatorNodeBase,
    map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorObjectField = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<ObjectField, Key>,
    Hash<ObjectField>,
    equal_to<ObjectField>,
    ZoneAllocator<pair<ObjectField, Key>>,
    map_slot_type<ObjectField, Key>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorPhiFlatHashMapPolicyValueNode = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>,
    HashEqHash<Ptr<Phi>>,
    HashEqEq<Ptr<Phi>>,
    ZoneAllocatorPhi,
    map_slot_type<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorPhiFlatHashMapPolicyPhi = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<Phi>, Ptr<Phi>>,
    HashEqHash<Ptr<Phi>>,
    HashEqEq<Ptr<Phi>>,
    ZoneAllocator<pair<Ptr<Phi>, Ptr<Phi>>>,
    map_slot_type<Ptr<Phi>, Ptr<Phi>>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorValueNodeFlatHashMapPolicyIsize = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<ValueNode>, isize>,
    HashEqHash<Ptr<ValueNode>>,
    HashEqEq<Ptr<ValueNode>>,
    ZoneAllocator<pair<Ptr<ValueNode>, isize>>,
    map_slot_type<Ptr<ValueNode>, isize>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorValueNodeFlatHashMapPolicyValueNode = RawHashSetConstIteratorZoneAllocator<
    FlatHashMapPolicy<Ptr<ValueNode>, Ptr<ValueNode>>,
    HashEqHash<Ptr<ValueNode>>,
    HashEqEq<Ptr<ValueNode>>,
    ZoneAllocator<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
    map_slot_type<Ptr<ValueNode>, Ptr<ValueNode>>,
>;

#[cfg(feature = "unittests")]
pub type RawHashSetConstIteratorPrefilter =
    raw_hash_set_const_iterator_2<FlatHashSetPolicy<Ptr<Prefilter>>, PrefilterHash, PrefilterEqual, Ptr<Prefilter>>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorU32 =
    RawHashSetConstIteratorZoneAllocator<FlatHashSetPolicy<u32>, Hash<u32>, equal_to<u32>, ZoneAllocator<u32>, u32>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorStringTagged =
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
pub type RawHashSetConstIteratorBasicBlockFlatHashSetPolicy = RawHashSetConstIteratorZoneAllocator<
    FlatHashSetPolicy<Ptr<BasicBlock>>,
    HashEqHash<Ptr<BasicBlock>>,
    HashEqEq<Ptr<BasicBlock>>,
    ZoneAllocator<Ptr<BasicBlock>>,
    Ptr<BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorDeoptFrameFlatHashSetPolicy = RawHashSetConstIteratorZoneAllocator<
    FlatHashSetPolicy<Ptr<DeoptFrame>>,
    HashEqHash<Ptr<DeoptFrame>>,
    HashEqEq<Ptr<DeoptFrame>>,
    ZoneAllocator<Ptr<DeoptFrame>>,
    Ptr<DeoptFrame>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorPhiFlatHashSetPolicy = RawHashSetConstIteratorZoneAllocator<
    FlatHashSetPolicy<Ptr<Phi>>,
    HashEqHash<Ptr<Phi>>,
    HashEqEq<Ptr<Phi>>,
    ZoneAllocator<Ptr<Phi>>,
    Ptr<Phi>,
>;

#[cfg(feature = "v8")]
pub type RawHashSetConstIteratorValueNodeFlatHashSetPolicy = RawHashSetConstIteratorZoneAllocator<
    FlatHashSetPolicy<Ptr<ValueNode>>,
    HashEqHash<Ptr<ValueNode>>,
    HashEqEq<Ptr<ValueNode>>,
    ZoneAllocator<Ptr<ValueNode>>,
    Ptr<ValueNode>,
>;

pub trait CreateDefault<const SOO_ENABLED: bool>: Sized {
    unsafe fn create_default() -> CommonFields;
}

impl<Policy: Copy, const N: bool> flat_hash_set::New<N> for raw_hash_set_2<Policy>
where
    CommonFields: CreateDefault<N>,
{
    #[inline(always)]
    unsafe fn new() -> Self { raw_hash_set_2::<Policy>::new::<N>() }
}

impl<Policy: Copy, Params0: Copy, const N: bool> flat_hash_set::New<N> for RawHashSetHash<Policy, Params0>
where
    CommonFields: CreateDefault<N>,
{
    #[inline(always)]
    unsafe fn new() -> Self { RawHashSetHash::<Policy, Params0>::new::<N>() }
}

impl<Policy: Copy, Params0: Copy, Params1: Copy, const N: bool> flat_hash_set::New<N>
    for raw_hash_set_2_2<Policy, Params0, Params1>
where
    CommonFields: CreateDefault<N>,
{
    #[inline(always)]
    unsafe fn new() -> Self { raw_hash_set_2_2::<Policy, Params0, Params1>::new::<N>() }
}

impl<T: Copy, U: Copy, V: Copy, const N: bool> flat_hash_set::Construct<__wrap_iter<Ptr<T>>, U, V, allocator<T>, N>
    for raw_hash_set_2<FlatHashSetPolicy<T>>
where
    CommonFields: CreateDefault<N>,
    FlatHashSetPolicy<T>: Value,
    hash_policy_traits<FlatHashSetPolicy<T>>: Apply<
            Ptr<EmplaceDecomposable<Self>>,
            T,
            pair<raw_hash_set_iterator<FlatHashSetPolicy<T>, T>, bool>,
            EmplaceDecomposable<Self>,
            Ptr<T>,
            (),
        >,
{
    #[inline(always)]
    unsafe fn construct(
        &self,
        first: __wrap_iter<Ptr<T>>,
        last: __wrap_iter<Ptr<T>>,
        reservation_size: usize,
        hash: U,
        eq: V,
        alloc_: allocator<T>,
    ) {
        raw_hash_set_2::<FlatHashSetPolicy<T>>::construct_with_first::<U, V, N>(
            self,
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
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<string_view>> as flat_hash_set::Construct<raw_hash_set_const_iterator<FlatHashSetPolicy<string_view>, string_view>, Ptr<StringHash>, Ptr<StringEq>, Ptr<allocator<string_view>>, false>: construct(&self, first: raw_hash_set_const_iterator<FlatHashSetPolicy<string_view>, string_view>, last: raw_hash_set_const_iterator<FlatHashSetPolicy<string_view>, string_view>, reservation_size: usize, hash: Ptr<StringHash>, eq: Ptr<StringEq>, alloc_: Ptr<allocator<string_view>>) = Self::construct_with_first_const_iterator);

impl<Policy: Copy, const N: bool, T: Copy, U: Copy, V: Copy, const M: bool> NewMove<N, T, U, V, M>
    for raw_hash_set_2<Policy>
where
    CommonFields: CreateDefault<M>,
{
    #[inline(always)]
    unsafe fn new_move(that: Ptr<raw_hash_set_2<Policy>>) -> Self {
        raw_hash_set_2::<Policy>::new_move::<N, T, U, V, M>(that)
    }
}

#[cfg(feature = "v8")]
rt::forward!(RawHashSetBasePage as NewMove<false, (), (), (), false>: new_move(that: Ptr<RawHashSetBasePage>) -> Self = Self::new_move);

#[cfg(feature = "v8")]
impl<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy, U: Copy> NewMove<false, U, (), (), false>
    for raw_hash_set<Policy, Params0, Params1, ZoneAllocator<T>>
{
    #[inline(always)]
    unsafe fn new_move(that: Ptr<raw_hash_set<Policy, Params0, Params1, ZoneAllocator<T>>>) -> Self {
        raw_hash_set::<Policy, Params0, Params1, ZoneAllocator<T>>::new_move::<U>(that)
    }
}

#[cfg(feature = "v8")]
rt::forward!(RawHashSetJSObject as NewMove<false, (), (), (), false>: new_move(that: Ptr<RawHashSetJSObject>) -> Self = Self::new_move);

pub trait DestructorImpl: Sized {
    unsafe fn destructor_impl(&self);
}

pub trait DestructorImpl_2: Sized {
    unsafe fn destructor_impl(&self);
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

pub trait GetDestroySlotFn_5: Sized {
    unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)>;
}

pub trait GetDestroySlotFn_2: Sized {
    unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)>;
}

pub trait InsertRange<InputIt>: Sized {
    unsafe fn insert_range(&self, first: InputIt, last: InputIt);
}

pub trait Apply<T, U, V, F, Ts0, W>: Sized {
    unsafe fn apply(f: T, ts: Ptr<U>) -> V;
}

pub trait Erase<Policy, T>: Sized {
    unsafe fn erase(&self, it: raw_hash_set_iterator<Policy, T>);
}

#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<Ptr<Regexp>, i32>> as Erase<FlatHashMapPolicy<Ptr<Regexp>, i32>, map_slot_type<Ptr<Regexp>, i32>>: erase(&self, it: RawHashSetIteratorRegexp) = Self::erase_raw_hash_set_iterator::<map_slot_type<Ptr<Regexp>, i32>>);
#[cfg(feature = "redline")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<string_view, Ptr<Binding>>> as Erase<FlatHashMapPolicy<string_view, Ptr<Binding>>, map_slot_type<string_view, Ptr<Binding>>>: erase(&self, it: RawHashSetIteratorStringView) = Self::erase_raw_hash_set_iterator::<map_slot_type<string_view, Ptr<Binding>>>);

impl<T: Copy> Erase<FlatHashSetPolicy<T>, T> for raw_hash_set_2<FlatHashSetPolicy<T>> {
    #[inline(always)]
    unsafe fn erase(&self, it: raw_hash_set_iterator<FlatHashSetPolicy<T>, T>) {
        raw_hash_set_2::<FlatHashSetPolicy<T>>::erase_raw_hash_set_iterator::<T>(self, it)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    Erase<
        FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>,
        map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>,
    > for raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>
where
    Ptr<T>: DestroyAt<()>,
{
    #[inline(always)]
    unsafe fn erase(
        &self,
        it: raw_hash_set_iterator<
            FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>,
            map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>,
        >,
    ) {
        raw_hash_set_2::<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>::erase_raw_hash_set_iterator_2(
            self, it,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(RawHashSetFastTypeIdType as Find<FastTypeIdType, FlatHashMapPolicy<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>, map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>, ()>: find(&self, key: Ptr<FastTypeIdType>) -> RawHashSetConstIteratorFastTypeIdType = Self::find::<FastTypeIdType, map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>, Hash<FastTypeIdType>>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> Find<Ptr<T>, U, V, W> for raw_hash_set_2<U>
where
    Self: EqualTo<Ptr<T>, V, Ptr<T>>,
    HashEqHash<Ptr<W>>: HashWithSeed_2<T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn find(&self, key: Ptr<Ptr<T>>) -> raw_hash_set_const_iterator<U, V> {
        raw_hash_set_2::<U>::find::<Ptr<T>, V, HashEqHash<Ptr<W>>>(self, key)
    }
}

#[cfg(feature = "redline")]
impl<T: Copy, U: Copy> Find<string_view, T, U, ()> for raw_hash_set_2<T>
where
    Self: EqualTo<string_view, U, string_view>,
{
    #[inline(always)]
    unsafe fn find(&self, key: Ptr<string_view>) -> raw_hash_set_const_iterator<T, U> {
        raw_hash_set_2::<T>::find::<string_view, U, StringHash>(self, key)
    }
}

#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<WasmCodePointer, u32>> as Find<WasmCodePointer, FlatHashMapPolicy<WasmCodePointer, u32>, map_slot_type<WasmCodePointer, u32>, ()>: find(&self, key: Ptr<WasmCodePointer>) -> RawHashSetConstIteratorWasmCodePointer = Self::find::<WasmCodePointer, map_slot_type<WasmCodePointer, u32>, Hash<WasmCodePointer>>);

#[cfg(feature = "v8")]
impl<T: Copy> Find<string, FlatHashSetPolicy<T>, T, ()> for raw_hash_set_2<FlatHashSetPolicy<T>>
where
    Self: EqualTo<Ptr<string>, T, string> + EqualTo<string_view, T, string_view>,
{
    #[inline(always)]
    unsafe fn find(&self, key: Ptr<string>) -> raw_hash_set_const_iterator<FlatHashSetPolicy<T>, T> {
        raw_hash_set_2::<FlatHashSetPolicy<T>>::find_string(self, key)
    }
}

pub trait Find<K, Policy, T, U>: Sized {
    unsafe fn find(&self, key: Ptr<K>) -> raw_hash_set_const_iterator<Policy, T>;
}

#[cfg(feature = "v8")]
pub type EmplaceDecomposableUsize = EmplaceDecomposable<raw_hash_set_2<FlatHashMapPolicy<usize, Handle_2<HeapNumber>>>>;

#[cfg(feature = "unittests")]
pub type EmplaceDecomposableDFAState =
    EmplaceDecomposable<raw_hash_set_2_2<FlatHashSetPolicy<Ptr<DFAState>>, StateHash, StateEqual>>;

#[cfg(feature = "unittests")]
pub type EmplaceDecomposablePrefilter =
    EmplaceDecomposable<raw_hash_set_2_2<FlatHashSetPolicy<Ptr<Prefilter>>, PrefilterHash, PrefilterEqual>>;

pub trait FindOrPrepareInsert<K, T, U>: Sized {
    unsafe fn find_or_prepare_insert(&self, key: Ptr<K>) -> pair<Ptr<T>, bool>;
}

#[cfg(feature = "v8")]
impl<K: Copy, U: Copy, T: Copy, Args0: Copy, Args1: Copy, V: Copy>
    CallAstRawString<K, U, raw_hash_set_iterator<FlatHashMapPolicy<K, T>, map_slot_type<K, T>>, Args0, Args1, V>
    for EmplaceDecomposable<raw_hash_set_2<FlatHashMapPolicy<K, T>>>
where
    raw_hash_set_2<FlatHashMapPolicy<K, T>>:
        FindOrPrepareInsertSmallI32<K, map_slot_type<K, T>> + EqualTo<K, map_slot_type<K, T>, K>,
    pair<K, T>: iterator::New<K, U, Args0, Args1> + iterator::New<K, U, Args0, Args1>,
    HashElement<V, true, 0>: Call<K, K>,
    FlatHashMapPolicy<K, T>: Value,
    FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<HashKey<V, K, true, 0>, HashKey<V, K, true, 0>>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        key: Ptr<K>,
        args: Ptr<K>,
        args_2: Ptr<U>,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<K, T>, map_slot_type<K, T>>, bool> {
        EmplaceDecomposable::<raw_hash_set_2<FlatHashMapPolicy<K, T>>>::call::<Args0, Args1, U, V>(
            self, key, args, args_2,
        )
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, T: Copy, Params0: Copy, Params1: Copy, Args0: Copy, Args1: Copy, U: Copy>
    CallAstRawString<
        K,
        T,
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<K, T>,
            Params0,
            Params1,
            ZoneAllocator<pair<K, T>>,
            map_slot_type<K, T>,
        >,
        Args0,
        Args1,
        U,
    > for EmplaceDecomposable<raw_hash_set<FlatHashMapPolicy<K, T>, Params0, Params1, ZoneAllocator<pair<K, T>>>>
where
    raw_hash_set<FlatHashMapPolicy<K, T>, Params0, Params1, ZoneAllocator<pair<K, T>>>:
        FindOrPrepareInsertSmall<K, map_slot_type<K, T>> + ToSlot<map_slot_type<K, T>>,
    HashElement<Params0, true, 0>: Call<K, K>,
    FlatHashMapPolicy<K, T>: Value_2<Params0, Params1, ZoneAllocator<pair<K, T>>>,
    pair<K, T>: iterator::New<K, T, Args0, Args1> + iterator::New<K, T, Args0, Args1>,
    hash_policy_traits<FlatHashMapPolicy<K, T>>:
        Apply<Ptr<EqualElement<K, Params1>>, pair<K, T>, bool, EqualElement<K, Params1>, Ptr<pair<K, T>>, U>,
    FunctionRef<unsafe fn(usize, usize) -> usize>:
        function_ref::New<HashKey<Params0, K, true, 0>, HashKey<Params0, K, true, 0>>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        key: Ptr<K>,
        args: Ptr<K>,
        args_2: Ptr<T>,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<K, T>,
            Params0,
            Params1,
            ZoneAllocator<pair<K, T>>,
            map_slot_type<K, T>,
        >,
        bool,
    > {
        EmplaceDecomposable::<raw_hash_set<FlatHashMapPolicy<K, T>, Params0, Params1, ZoneAllocator<pair<K, T>>>>::call_2::<Args0, Args1, U>(self, key, args, args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, Args1: Copy, Params0: Copy>
    CallAstRawString<
        Ptr<T>,
        Args1,
        RawHashSetIteratorHash<FlatHashMapPolicy<Ptr<T>, Args1>, Params0, map_slot_type<Ptr<T>, Args1>>,
        Ptr<Ptr<T>>,
        Args1,
        (),
    > for EmplaceDecomposable<RawHashSetHash<FlatHashMapPolicy<Ptr<T>, Args1>, Params0>>
where
    RawHashSetHash<FlatHashMapPolicy<Ptr<T>, Args1>, Params0>:
        FindOrPrepareInsertSmallUsize<Ptr<T>, map_slot_type<Ptr<T>, Args1>> + Construct<T, Args1, Ptr<Ptr<T>>>,
    HashElement<Params0, false, 8>: Call<Ptr<T>, Ptr<T>>,
    FlatHashMapPolicy<Ptr<T>, Args1>: Value_4<Params0>,
    HashEqEq<Ptr<T>>: CallWithValue<T, T, Ptr<T>>,
    FunctionRef<unsafe fn(usize, usize) -> usize>:
        function_ref::New<HashKey<Params0, Ptr<T>, false, 8>, HashKey<Params0, Ptr<T>, false, 8>>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        key: Ptr<Ptr<T>>,
        args: Ptr<Ptr<T>>,
        args_2: Ptr<Args1>,
    ) -> pair<RawHashSetIteratorHash<FlatHashMapPolicy<Ptr<T>, Args1>, Params0, map_slot_type<Ptr<T>, Args1>>, bool>
    {
        EmplaceDecomposable::<RawHashSetHash<FlatHashMapPolicy<Ptr<T>, Args1>, Params0>>::call(self, key, args, args_2)
    }
}

impl<K: Copy, T: Copy, Args0: Copy, U: Copy> CallWithArgs<K, raw_hash_set_iterator<FlatHashSetPolicy<T>, T>, Args0, U>
    for EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<T>>>
where
    raw_hash_set_2<FlatHashSetPolicy<T>>: FindOrPrepareInsertSmallI32<K, T> + EqualTo<K, T, K>,
    Ptr<T>: ConstructAtChunkSourceChunk<K, Args0, 0, 0, false>,
    HashElement<U, true, 0>: Call<K, K>,
    FlatHashSetPolicy<T>: Value,
    FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<HashKey<U, K, true, 0>, HashKey<U, K, true, 0>>,
{
    #[inline(always)]
    unsafe fn call(&self, key: Ptr<K>, args: Ptr<K>) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<T>, T>, bool> {
        EmplaceDecomposable::<raw_hash_set_2<FlatHashSetPolicy<T>>>::call::<K, Args0, U>(self, key, args)
    }
}

impl<K: Copy, T: Copy, Params0: Copy, Params1: Copy, Args0: Copy>
    CallWithArgs<K, raw_hash_set_iterator_2<FlatHashSetPolicy<T>, Params0, Params1, T>, Args0, ()>
    for EmplaceDecomposable<raw_hash_set_2_2<FlatHashSetPolicy<T>, Params0, Params1>>
where
    raw_hash_set_2_2<FlatHashSetPolicy<T>, Params0, Params1>: FindOrPrepareInsertSooDfaState<K, T>,
    HashElement<Params0, false, 8>: Call<K, K>,
    hash_policy_traits<FlatHashSetPolicy<T>>:
        Apply<EqualElement<K, Params1>, T, bool, EqualElement<K, Params1>, Ptr<T>, ()>,
    FlatHashSetPolicy<T>: Value_3<Params0, Params1>,
    Ptr<T>: ConstructAtChunkSourceChunk<K, Args0, 0, 0, false>,
    FunctionRef<unsafe fn(usize, usize) -> usize>:
        function_ref::New<HashKey<Params0, K, false, 8>, HashKey<Params0, K, false, 8>>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        key: Ptr<K>,
        args: Ptr<K>,
    ) -> pair<raw_hash_set_iterator_2<FlatHashSetPolicy<T>, Params0, Params1, T>, bool> {
        EmplaceDecomposable::<raw_hash_set_2_2<FlatHashSetPolicy<T>, Params0, Params1>>::call::<K, Args0>(
            self, key, args,
        )
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, T: Copy, Params0: Copy, Params1: Copy, Args0: Copy>
    CallWithArgs<
        K,
        RawHashSetIteratorZoneAllocator<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>, T>,
        Args0,
        (),
    > for EmplaceDecomposable<raw_hash_set<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>>>
where
    raw_hash_set<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>>: raw_hash_map::FindOrPrepareInsert<K, T, ()>,
    Ptr<T>: ConstructAtChunkSourceChunk<K, Args0, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        key: Ptr<K>,
        args: Ptr<K>,
    ) -> pair<RawHashSetIteratorZoneAllocator<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>, T>, bool> {
        EmplaceDecomposable::<raw_hash_set<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>>>::call::<K, Args0>(
            self, key, args,
        )
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(EmplaceDecomposable<RawHashSetHash<NodeHashSetPolicy, hash<Item>>> as CallWithArgs<Item, RawHashSetIteratorHash<NodeHashSetPolicy, hash<Item>, Ptr<Item>>, Item, ()>: call(&self, key: Ptr<Item>, args: Ptr<Item>) -> PairRawHashSetIteratorBool_17 = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> ConstructNodeBase<Ptr<T>, U, Ptr<T>, tuple_0, tuple_1<Ptr<Ptr<T>>>>
    for raw_hash_set_2<FlatHashMapPolicy<Ptr<T>, U>>
where
    pair<Ptr<T>, U>: maglev_kna_map::New<Ptr<T>, Ptr<Ptr<T>>> + maglev_kna_map::New<Ptr<T>, Ptr<Ptr<T>>>,
{
    #[inline(always)]
    unsafe fn construct(
        &self,
        slot: Ptr<map_slot_type<Ptr<T>, U>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<Ptr<T>>>>,
        args_3: Ptr<tuple_0>,
    ) {
        raw_hash_set_2::<FlatHashMapPolicy<Ptr<T>, U>>::construct_ptr_tuple::<tuple_0, Ptr<T>>(
            self, slot, args, args_2, args_3,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicyASTNode> as ConstructNodeBase<i32, vector<Ptr<ASTNode>, allocator<Ptr<ASTNode>>>, i32, tuple_0, tuple_1<Ptr<i32>>>: construct(&self, slot: Ptr<MapSlotTypeASTNode>, args: Ptr<piecewise_construct_t>, args_2: Ptr<tuple_1<Ptr<i32>>>, args_3: Ptr<tuple_0>) = Self::construct_ptr_tuple::<tuple_0, i32>);

impl<T: Copy, U: Copy, V: Copy> ConstructNodeBase<string, T, U, V, tuple_1<Ptr<U>>>
    for raw_hash_set_2<FlatHashMapPolicy<string, T>>
where
    map_slot_policy<string, T>: ConstructAllocateOp<allocator<pair<string, T>>, string, T, U, V, tuple_1<Ptr<U>>>,
{
    #[inline(always)]
    unsafe fn construct(
        &self,
        slot: Ptr<map_slot_type<string, T>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<U>>>,
        args_3: Ptr<V>,
    ) {
        raw_hash_set_2::<FlatHashMapPolicy<string, T>>::construct_ptr_tuple::<V, U>(self, slot, args, args_2, args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(RawHashSetBasePage as Construct<BasePage, isize, Ptr<Ptr<BasePage>>>: construct(&self, slot: Ptr<map_slot_type<Ptr<BasePage>, isize>>, args: Ptr<Ptr<BasePage>>, args_2: Ptr<isize>) = Self::construct);

#[cfg(feature = "v8")]
impl<T: Copy> ConstructNodeBase<i32, GapMoveTargets<T>, i32, tuple_0, tuple_1<Ptr<i32>>>
    for raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargets<T>>>
{
    #[inline(always)]
    unsafe fn construct(
        &self,
        slot: Ptr<map_slot_type<i32, GapMoveTargets<T>>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<i32>>>,
        args_3: Ptr<tuple_0>,
    ) {
        raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargets<T>>>::construct_ptr_i32(self, slot, args, args_2, args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargetsRegister>> as ConstructNodeBase<i32, GapMoveTargetsRegister, i32, tuple_0, tuple_1<Ptr<i32>>>: construct(&self, slot: Ptr<map_slot_type<i32, GapMoveTargetsRegister>>, args: Ptr<piecewise_construct_t>, args_2: Ptr<tuple_1<Ptr<i32>>>, args_3: Ptr<tuple_0>) = Self::construct_ptr_i32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetHash<FlatHashMapPolicyTypedSlots, HashMutablePage> as Construct<MutablePage, unique_ptr<TypedSlots, default_delete<TypedSlots>>, Ptr<Ptr<MutablePage>>>: construct(&self, slot: Ptr<MapSlotTypeTypedSlots>, args: Ptr<Ptr<MutablePage>>, args_2: Ptr<unique_ptr<TypedSlots, default_delete<TypedSlots>>>) = Self::construct);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetHash<FlatHashMapPolicyTypedSlots, HashMutablePage> as Destroy<MapSlotTypeTypedSlots>: destroy(&self, slot: Ptr<MapSlotTypeTypedSlots>) = Self::destroy_with_slot);

#[cfg(feature = "torque_base")]
impl<U: Copy, Policy: Copy, T: Copy> Destroy<Ptr<U>> for RawHashSetHash<Policy, hash<T>>
where
    Policy: DeleteElement<U, allocator<U>>,
{
    #[inline(always)]
    unsafe fn destroy(&self, slot: Ptr<Ptr<U>>) {
        RawHashSetHash::<Policy, hash<T>>::destroy_with_slot::<U>(self, slot)
    }
}

pub trait Transfer<Alloc, T, const N: bool>: Sized {
    unsafe fn transfer(alloc_: Ptr<Alloc>, new_slot: Ptr<T>, old_slot: Ptr<T>);
}

pub trait EqualTo<T, U, K>: Sized {
    unsafe fn equal_to(&self, key: T, slot: Ptr<U>) -> bool;
}

pub trait GetDeallocBackingArrayFn: Sized {
    unsafe fn get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>;
}

pub trait GetDtorPolicy: Sized {
    unsafe fn get_dtor_policy() -> Ptr<DtorPolicy>;
}

impl<T: Copy, U: Copy, Params0: Copy> DestructorImpl for RawHashSetHash<FlatHashMapPolicy<Ptr<T>, U>, Params0>
where
    Self: GetDtorPolicy,
{
    #[inline(always)]
    unsafe fn destructor_impl(&self) {
        RawHashSetHash::<FlatHashMapPolicy<Ptr<T>, U>, Params0>::destructor_impl_2(self)
    }
}

#[cfg(feature = "v8")]
rt::forward!(RawHashSetHeapObject as DestructorImpl_2: destructor_impl(&self) = Self::destructor_impl);

#[cfg(feature = "v8")]
impl<T: Copy, Params0: Copy, Params1: Copy> DestructorImpl_2
    for raw_hash_set_2_2<FlatHashSetPolicy<T>, Params0, Params1>
{
    #[inline(always)]
    unsafe fn destructor_impl(&self) {
        raw_hash_set_2_2::<FlatHashSetPolicy<T>, Params0, Params1>::destructor_impl(self)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(RawHashSetUsize as DestructorImpl: destructor_impl(&self) = Self::destructor_impl);
#[cfg(feature = "torque_base")]
rt::forward!(RawHashSetHash<NodeHashSetPolicy, hash<Item>> as DestructorImpl: destructor_impl(&self) = Self::destructor_impl);
#[cfg(feature = "unittests")]
rt::forward!(RawHashSetFastTypeIdType as EqualTo<FastTypeIdType, map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>, FastTypeIdType>: equal_to(&self, key: FastTypeIdType, slot: Ptr<map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>>) -> bool = Self::equal_to::<FastTypeIdType, FastTypeIdType, map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>, equal_to<FastTypeIdType>, pair<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>, ()>);

#[cfg(feature = "v8")]
impl<T: Copy> EqualTo<Ptr<HeapObjectHeader>, map_slot_type<Ptr<HeapObjectHeader>, T>, Ptr<HeapObjectHeader>>
    for raw_hash_set_2<FlatHashMapPolicy<Ptr<HeapObjectHeader>, T>>
{
    #[inline(always)]
    unsafe fn equal_to(&self, key: Ptr<HeapObjectHeader>, slot: Ptr<map_slot_type<Ptr<HeapObjectHeader>, T>>) -> bool {
        raw_hash_set_2::<FlatHashMapPolicy<Ptr<HeapObjectHeader>, T>>::equal_to::<
            Ptr<HeapObjectHeader>,
            Ptr<HeapObjectHeader>,
            map_slot_type<Ptr<HeapObjectHeader>, T>,
            HashEqEq<Ptr<HeapObjectHeader>>,
            pair<Ptr<HeapObjectHeader>, T>,
            (),
        >(self, key, slot)
    }
}

#[cfg(feature = "redline")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<Ptr<Node>, Ptr<Node>>> as EqualTo<Ptr<Identifier>, map_slot_type<Ptr<Node>, Ptr<Node>>, Ptr<Identifier>>: equal_to(&self, key: Ptr<Identifier>, slot: Ptr<map_slot_type<Ptr<Node>, Ptr<Node>>>) -> bool = Self::equal_to::<Ptr<Identifier>, Ptr<Identifier>, map_slot_type<Ptr<Node>, Ptr<Node>>, HashEqEq<Ptr<Node>>, pair<Ptr<Node>, Ptr<Node>>, ()>);
#[cfg(feature = "redline")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<Ptr<Node>, Ptr<Node>>> as EqualTo<Ptr<Node>, map_slot_type<Ptr<Node>, Ptr<Node>>, Ptr<Node>>: equal_to(&self, key: Ptr<Node>, slot: Ptr<map_slot_type<Ptr<Node>, Ptr<Node>>>) -> bool = Self::equal_to::<Ptr<Node>, Ptr<Node>, map_slot_type<Ptr<Node>, Ptr<Node>>, HashEqEq<Ptr<Node>>, pair<Ptr<Node>, Ptr<Node>>, ()>);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>> as EqualTo<Ptr<NodeBase>, map_slot_type<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>, Ptr<NodeBase>>: equal_to(&self, key: Ptr<NodeBase>, slot: Ptr<map_slot_type<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>) -> bool = Self::equal_to::<Ptr<NodeBase>, Ptr<NodeBase>, map_slot_type<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>, HashEqEq<Ptr<NodeBase>>, pair<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>, ()>);

impl<T: Copy> EqualTo<i32, map_slot_type<i32, T>, i32> for raw_hash_set_2<FlatHashMapPolicy<i32, T>> {
    #[inline(always)]
    unsafe fn equal_to(&self, key: i32, slot: Ptr<map_slot_type<i32, T>>) -> bool {
        raw_hash_set_2::<FlatHashMapPolicy<i32, T>>::equal_to::<
            i32,
            i32,
            map_slot_type<i32, T>,
            equal_to<i32>,
            pair<i32, T>,
            (),
        >(self, key, slot)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<Ptr<DFAState>, i32>> as EqualTo<Ptr<DFAState>, map_slot_type<Ptr<DFAState>, i32>, Ptr<DFAState>>: equal_to(&self, key: Ptr<DFAState>, slot: Ptr<map_slot_type<Ptr<DFAState>, i32>>) -> bool = Self::equal_to::<Ptr<DFAState>, Ptr<DFAState>, map_slot_type<Ptr<DFAState>, i32>, HashEqEq<Ptr<DFAState>>, pair<Ptr<DFAState>, i32>, ()>);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<Ptr<Regexp>, i32>> as EqualTo<Ptr<Regexp>, map_slot_type<Ptr<Regexp>, i32>, Ptr<Regexp>>: equal_to(&self, key: Ptr<Regexp>, slot: Ptr<map_slot_type<Ptr<Regexp>, i32>>) -> bool = Self::equal_to::<Ptr<Regexp>, Ptr<Regexp>, map_slot_type<Ptr<Regexp>, i32>, HashEqEq<Ptr<Regexp>>, pair<Ptr<Regexp>, i32>, ()>);
#[cfg(feature = "redline")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<Ptr<Scope>, FlatHashSetStringView>> as EqualTo<Ptr<Scope>, map_slot_type<Ptr<Scope>, FlatHashSetStringView>, Ptr<Scope>>: equal_to(&self, key: Ptr<Scope>, slot: Ptr<map_slot_type<Ptr<Scope>, FlatHashSetStringView>>) -> bool = Self::equal_to::<Ptr<Scope>, Ptr<Scope>, map_slot_type<Ptr<Scope>, FlatHashSetStringView>, HashEqEq<Ptr<Scope>>, pair<Ptr<Scope>, FlatHashSetStringView>, ()>);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetPhi as EqualTo<pair<Ptr<Phi>, Ptr<BasicBlock>>, map_slot_type<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>, pair<Ptr<Phi>, Ptr<BasicBlock>>>: equal_to(&self, key: pair<Ptr<Phi>, Ptr<BasicBlock>>, slot: Ptr<map_slot_type<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>>) -> bool = Self::equal_to::<pair<Ptr<Phi>, Ptr<BasicBlock>>, pair<Ptr<Phi>, Ptr<BasicBlock>>, map_slot_type<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>, equal_to<pair<Ptr<Phi>, Ptr<BasicBlock>>>, pair<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>, FlatHashMapPolicyBase>);
#[cfg(feature = "unittests")]
rt::forward!(RawHashSetI8 as EqualTo<Ptr<string>, map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>, string>: equal_to(&self, key: Ptr<string>, slot: Ptr<map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>>) -> bool = Self::equal_to::<string, Ptr<string>, map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>, StringEq, pair<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>, ()>);

impl<T: Copy> EqualTo<u32, map_slot_type<u32, T>, u32> for raw_hash_set_2<FlatHashMapPolicy<u32, T>> {
    #[inline(always)]
    unsafe fn equal_to(&self, key: u32, slot: Ptr<map_slot_type<u32, T>>) -> bool {
        raw_hash_set_2::<FlatHashMapPolicy<u32, T>>::equal_to::<
            u32,
            u32,
            map_slot_type<u32, T>,
            equal_to<u32>,
            pair<u32, T>,
            (),
        >(self, key, slot)
    }
}

impl<T: Copy> EqualTo<usize, map_slot_type<usize, T>, usize> for raw_hash_set_2<FlatHashMapPolicy<usize, T>> {
    #[inline(always)]
    unsafe fn equal_to(&self, key: usize, slot: Ptr<map_slot_type<usize, T>>) -> bool {
        raw_hash_set_2::<FlatHashMapPolicy<usize, T>>::equal_to::<
            usize,
            usize,
            map_slot_type<usize, T>,
            equal_to<usize>,
            pair<usize, T>,
            (),
        >(self, key, slot)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>> as EqualTo<SnapshotScopeId, map_slot_type<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>, SnapshotScopeId>: equal_to(&self, key: SnapshotScopeId, slot: Ptr<map_slot_type<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>) -> bool = Self::equal_to::<SnapshotScopeId, SnapshotScopeId, map_slot_type<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>, equal_to<SnapshotScopeId>, pair<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>, ()>);

#[cfg(feature = "v8")]
impl<T: Copy> EqualTo<Ptr<Isolate>, map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>, Ptr<Isolate>>
    for raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>
{
    #[inline(always)]
    unsafe fn equal_to(
        &self,
        key: Ptr<Isolate>,
        slot: Ptr<map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>>,
    ) -> bool {
        raw_hash_set_2::<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>::equal_to::<
            Ptr<Isolate>,
            Ptr<Isolate>,
            map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>,
            HashEqEq<Ptr<Isolate>>,
            pair<Ptr<Isolate>, vector<T, allocator<T>>>,
            (),
        >(self, key, slot)
    }
}

#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<WasmCodePointer, u32>> as EqualTo<WasmCodePointer, map_slot_type<WasmCodePointer, u32>, WasmCodePointer>: equal_to(&self, key: WasmCodePointer, slot: Ptr<map_slot_type<WasmCodePointer, u32>>) -> bool = Self::equal_to::<WasmCodePointer, WasmCodePointer, map_slot_type<WasmCodePointer, u32>, equal_to<WasmCodePointer>, pair<WasmCodePointer, u32>, ()>);

#[cfg(feature = "v8")]
impl<T: Copy> EqualTo<Ptr<Phi>, map_slot_type<Ptr<Phi>, T>, Ptr<Phi>>
    for raw_hash_set_2<FlatHashMapPolicy<Ptr<Phi>, T>>
{
    #[inline(always)]
    unsafe fn equal_to(&self, key: Ptr<Phi>, slot: Ptr<map_slot_type<Ptr<Phi>, T>>) -> bool {
        raw_hash_set_2::<FlatHashMapPolicy<Ptr<Phi>, T>>::equal_to::<
            Ptr<Phi>,
            Ptr<Phi>,
            map_slot_type<Ptr<Phi>, T>,
            HashEqEq<Ptr<Phi>>,
            pair<Ptr<Phi>, T>,
            (),
        >(self, key, slot)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> EqualTo<Ptr<T>, Ptr<U>, Ptr<T>> for raw_hash_set_2<FlatHashSetPolicy<Ptr<U>>>
where
    HashEqEq<Ptr<U>>: CallWithValue<U, T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn equal_to(&self, key: Ptr<T>, slot: Ptr<Ptr<U>>) -> bool {
        raw_hash_set_2::<FlatHashSetPolicy<Ptr<U>>>::equal_to::<Ptr<T>, Ptr<T>, Ptr<U>, HashEqEq<Ptr<U>>, Ptr<U>, ()>(
            self, key, slot,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> EqualTo<Ptr<DictionaryEntry<T>>, DictionaryEntry<T>, DictionaryEntry<T>>
    for raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>>
where
    Ptr<DictionaryEntry<T>>: Eq<T>,
{
    #[inline(always)]
    unsafe fn equal_to(&self, key: Ptr<DictionaryEntry<T>>, slot: Ptr<DictionaryEntry<T>>) -> bool {
        raw_hash_set_2::<FlatHashSetPolicy<DictionaryEntry<T>>>::equal_to::<
            DictionaryEntry<T>,
            Ptr<DictionaryEntry<T>>,
            DictionaryEntry<T>,
            equal_to<DictionaryEntry<T>>,
            DictionaryEntry<T>,
            (),
        >(self, key, slot)
    }
}

rt::forward!(raw_hash_set_2<FlatHashSetPolicy<i32>> as EqualTo<i32, i32, i32>: equal_to(&self, key: i32, slot: Ptr<i32>) -> bool = Self::equal_to::<i32, i32, i32, equal_to<i32>, i32, ()>);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<string>> as EqualTo<Ptr<string>, string, string>: equal_to(&self, key: Ptr<string>, slot: Ptr<string>) -> bool = Self::equal_to::<string, Ptr<string>, string, StringEq, string, ()>);
#[cfg(feature = "redline")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<string_view>> as EqualTo<Ptr<string>, string_view, string>: equal_to(&self, key: Ptr<string>, slot: Ptr<string_view>) -> bool = Self::equal_to::<string, Ptr<string>, string_view, StringEq, string_view, ()>);
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<u8>> as EqualTo<u8, u8, u8>: equal_to(&self, key: u8, slot: Ptr<u8>) -> bool = Self::equal_to::<u8, u8, u8, equal_to<u8>, u8, ()>);
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<u32>> as EqualTo<u32, u32, u32>: equal_to(&self, key: u32, slot: Ptr<u32>) -> bool = Self::equal_to::<u32, u32, u32, equal_to<u32>, u32, ()>);
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<u16>> as EqualTo<u16, u16, u16>: equal_to(&self, key: u16, slot: Ptr<u16>) -> bool = Self::equal_to::<u16, u16, u16, equal_to<u16>, u16, ()>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> EqualTo<string_view, map_slot_type<T, U>, string_view>
    for raw_hash_set_2<FlatHashMapPolicy<T, U>>
where
    hash_policy_traits<FlatHashMapPolicy<T, U>>: Apply<
            EqualElement<string_view, StringEq>,
            pair<T, U>,
            bool,
            EqualElement<string_view, StringEq>,
            Ptr<pair<T, U>>,
            (),
        >,
{
    #[inline(always)]
    unsafe fn equal_to(&self, key: string_view, slot: Ptr<map_slot_type<T, U>>) -> bool {
        raw_hash_set_2::<FlatHashMapPolicy<T, U>>::equal_to_2::<string_view, map_slot_type<T, U>, StringEq, pair<T, U>>(
            self, key, slot,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<string, Ptr<HeapEntry>>> as EqualTo<Ptr<i8>, map_slot_type<string, Ptr<HeapEntry>>, Ptr<i8>>: equal_to(&self, key: Ptr<i8>, slot: Ptr<map_slot_type<string, Ptr<HeapEntry>>>) -> bool = Self::equal_to_2::<Ptr<i8>, map_slot_type<string, Ptr<HeapEntry>>, StringEq, pair<string, Ptr<HeapEntry>>>);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<string>> as EqualTo<string_view, string, string_view>: equal_to(&self, key: string_view, slot: Ptr<string>) -> bool = Self::equal_to_2::<string_view, string, StringEq, string>);
#[cfg(feature = "redline")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<string_view>> as EqualTo<string_view, string_view, string_view>: equal_to(&self, key: string_view, slot: Ptr<string_view>) -> bool = Self::equal_to_2::<string_view, string_view, StringEq, string_view>);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<u8>> as EqualTo<i8, u8, i8>: equal_to(&self, key: i8, slot: Ptr<u8>) -> bool = Self::equal_to_2::<i8, u8, equal_to<u8>, u8>);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<u32>> as EqualTo<i32, u32, i32>: equal_to(&self, key: i32, slot: Ptr<u32>) -> bool = Self::equal_to_2::<i32, u32, equal_to<u32>, u32>);

#[cfg(feature = "v8")]
impl<T: Copy> EqualTo<Ptr<Ptr<rt::c_void>>, map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>, Ptr<rt::c_void>>
    for raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>
{
    #[inline(always)]
    unsafe fn equal_to(
        &self,
        key: Ptr<Ptr<rt::c_void>>,
        slot: Ptr<map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>>,
    ) -> bool {
        raw_hash_set_2::<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>::equal_to_ptrrtcvoid(self, key, slot)
    }
}

impl<U: Copy, Policy: Copy, T: Copy, V: Copy, W: Copy, X: Copy> HashOfBasePage<U, V, W, X>
    for RawHashSetHash<Policy, hash<T>>
where
    W: crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::Apply<
            Ptr<HashElement<hash<T>, false, 8>>,
            V,
            usize,
            HashElement<hash<T>, false, 8>,
            Ptr<V>,
            (),
        >,
    X: Element<U, V>,
{
    #[inline(always)]
    unsafe fn hash_of(&self, slot: Ptr<U>) -> usize {
        RawHashSetHash::<Policy, hash<T>>::hash_of_ptr::<U, V, W, X>(self, slot)
    }
}

#[cfg(feature = "v8")]
rt::forward!(RawHashSetHash<FlatHashMapPolicyTypedSlots, HashMutablePage> as HashOfBasePage<MapSlotTypeTypedSlots, (), (), ()>: hash_of(&self, slot: Ptr<MapSlotTypeTypedSlots>) -> usize = Self::hash_of_ptr);

#[cfg(feature = "v8")]
impl<T: Copy, Policy: Copy, U: Copy, V: Copy> HashOf<T, U, V> for raw_hash_set_2_2<Policy, ObjectHasher, KeyEqualSafe>
where
    V: crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::Apply<
            HashElement<ObjectHasher, false, 8>,
            U,
            usize,
            HashElement<ObjectHasher, false, 8>,
            Ptr<U>,
            (),
        >,
    Policy: Element<T, U>,
{
    #[inline(always)]
    unsafe fn hash_of(&self, slot: Ptr<T>) -> usize {
        raw_hash_set_2_2::<Policy, ObjectHasher, KeyEqualSafe>::hash_of_ptr_ptr::<T, U, V>(self, slot)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2_2<FlatHashSetPolicy<Ptr<DFAState>>, StateHash, StateEqual> as HashOf<Ptr<DFAState>, (), ()>: hash_of(&self, slot: Ptr<Ptr<DFAState>>) -> usize = Self::hash_of_ptr);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2_2<FlatHashSetPolicy<Ptr<Prefilter>>, PrefilterHash, PrefilterEqual> as HashOf<Ptr<Prefilter>, (), ()>: hash_of(&self, slot: Ptr<Ptr<Prefilter>>) -> usize = Self::hash_of_ptr);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetI32 as ToSlot<map_slot_type<Ptr<AstRawString>, i32>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<AstRawString>, i32>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSourcePosition as ToSlot<map_slot_type<Ptr<Instruction>, SourcePosition>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<Instruction>, SourcePosition>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetAllocateOp as ToSlot<map_slot_type<Ptr<AllocateOp>, Ptr<AllocateOp>>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<AllocateOp>, Ptr<AllocateOp>>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetU32AllocateOp as ToSlot<map_slot_type<Ptr<AllocateOp>, u32>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<AllocateOp>, u32>> = Self::to_slot);

#[cfg(feature = "v8")]
impl ToSlot<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>> for RawHashSetBasicBlockBasicBlockFlatHashMapPolicy {
    #[inline(always)]
    unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>> {
        RawHashSetBasicBlockBasicBlockFlatHashMapPolicy::to_slot(buf)
    }
}

#[cfg(feature = "v8")]
rt::forward!(RawHashSetOpIndexDoublyThreadedList as ToSlot<map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetStoreObservability as ToSlot<map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBasicBlockZoneVector as ToSlot<MapSlotTypeBasicBlock>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<MapSlotTypeBasicBlock> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetU32U32FlatHashMapPolicy as ToSlot<map_slot_type<u32, u32>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<u32, u32>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBlockPhis as ToSlot<map_slot_type<Ptr<Block>, BlockPhis>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<Block>, BlockPhis>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetVariable as ToSlot<map_slot_type<BlockIndex, OptionalVariable>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<BlockIndex, OptionalVariable>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetOpIndexSnapshotTableKey as ToSlot<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<MemoryAddress, SnapshotTableKeyOpIndex>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetOpIndexZoneVector as ToSlot<map_slot_type<OpIndex, ZoneVector<OpIndex>>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<OpIndex, ZoneVector<OpIndex>>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetInstructionSelectorSum as ToSlot<map_slot_type<OpIndex, InstructionSelectorSum>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<OpIndex, InstructionSelectorSum>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBaseData as ToSlot<map_slot_type<OpIndex, BaseData>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<OpIndex, BaseData>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBlockIndex as ToSlot<map_slot_type<OpIndex, BlockIndex>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<OpIndex, BlockIndex>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBool as ToSlot<map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetMapMaskAndOr as ToSlot<map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetValueType as ToSlot<map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetStringEscapeAnalysisReducerDeduplicator as ToSlot<map_slot_type<OpIndex, Ptr<StringEscapeAnalysisReducerDeduplicator>>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<OpIndex, Ptr<StringEscapeAnalysisReducerDeduplicator>>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetElidedStringPart as ToSlot<MapSlotTypeElidedStringPart>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<MapSlotTypeElidedStringPart> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetPhiPair as ToSlot<MapSlotTypePhi>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<MapSlotTypePhi> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetMaybeSnapshot as ToSlot<map_slot_type<Ptr<BasicBlock>, MaybeSnapshot<Ptr<ValueNode>, ObjectField>>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<BasicBlock>, MaybeSnapshot<Ptr<ValueNode>, ObjectField>>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetRegister as ToSlot<map_slot_type<Ptr<DeoptFrame>, pair<bytecode_register::Register, i32>>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<DeoptFrame>, pair<bytecode_register::Register, i32>>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBasicBlockInlinedAllocation as ToSlot<map_slot_type<Ptr<InlinedAllocation>, Ptr<BasicBlock>>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<InlinedAllocation>, Ptr<BasicBlock>>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetCandidateStatus as ToSlot<map_slot_type<Ptr<InlinedAllocation>, CandidateStatus>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<InlinedAllocation>, CandidateStatus>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetValueNodeLoadTaggedField as ToSlot<map_slot_type<Ptr<LoadTaggedField>, Ptr<ValueNode>>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<LoadTaggedField>, Ptr<ValueNode>>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as ToSlot<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetKey as ToSlot<map_slot_type<ObjectField, Key>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<ObjectField, Key>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetValueNodeSnapshotTableKey as ToSlot<map_slot_type<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetPhiFlatHashMapPolicy as ToSlot<map_slot_type<Ptr<Phi>, Ptr<Phi>>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<Phi>, Ptr<Phi>>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetIsize as ToSlot<map_slot_type<Ptr<ValueNode>, isize>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<ValueNode>, isize>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBasicBlockValueNode as ToSlot<map_slot_type<Ptr<ValueNode>, Ptr<BasicBlock>>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<ValueNode>, Ptr<BasicBlock>>> = Self::to_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetValueNodeValueNodeFlatHashMapPolicy as ToSlot<map_slot_type<Ptr<ValueNode>, Ptr<ValueNode>>>: to_slot(buf: Ptr<rt::c_void>) -> Ptr<map_slot_type<Ptr<ValueNode>, Ptr<ValueNode>>> = Self::to_slot);

#[cfg(feature = "v8")]
impl<T: Copy, Params0: Copy, Params1: Copy> ToSlot<T>
    for raw_hash_set<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>>
{
    #[inline(always)]
    unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<T> {
        raw_hash_set::<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>>::to_slot(buf)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> AssignImpl for raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>
where
    Self: POf,
    Ptr<T>: DestroyAt<()>,
{
    #[inline(always)]
    unsafe fn assign_impl(
        &self,
        that: Ptr<raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>>,
    ) -> Ptr<raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>> {
        raw_hash_set_2::<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>::assign_impl(self, that)
    }
}

#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>> as AssignImpl: assign_impl(&self, that: Ptr<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>>) -> Ptr<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>> = Self::assign_impl);

pub trait AssignImpl: Sized {
    unsafe fn assign_impl(&self, that: Ptr<Self>) -> Ptr<Self>;
}

pub trait ToSlot<T>: Sized {
    unsafe fn to_slot(buf: Ptr<rt::c_void>) -> Ptr<T>;
}

#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<i32, i32>> as FindOrPrepareInsertSoo<i32, map_slot_type<i32, i32>>: find_or_prepare_insert_soo(&self, key: Ptr<i32>) -> pair<Ptr<map_slot_type<i32, i32>>, bool> = Self::find_or_prepare_insert_soo::<map_slot_type<i32, i32>, pair<i32, i32>>);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<i32>> as FindOrPrepareInsertSoo<i32, i32>: find_or_prepare_insert_soo(&self, key: Ptr<i32>) -> pair<Ptr<i32>, bool> = Self::find_or_prepare_insert_soo::<i32, i32>);

#[cfg(feature = "v8")]
impl<U: Copy, Policy: Copy, T: Copy> FindOrPrepareInsertSooU32<u32, U>
    for raw_hash_set<Policy, Hash<u32>, equal_to<u32>, ZoneAllocator<T>>
where
    Self: ToSlot<U>,
    Policy: Value_2<Hash<u32>, equal_to<u32>, ZoneAllocator<T>> + Element<U, T>,
    hash_policy_traits<Policy>:
        Apply<Ptr<EqualElement<u32, equal_to<u32>>>, T, bool, EqualElement<u32, equal_to<u32>>, Ptr<T>, ()>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(&self, key: Ptr<u32>) -> pair<Ptr<U>, bool> {
        raw_hash_set::<Policy, Hash<u32>, equal_to<u32>, ZoneAllocator<T>>::find_or_prepare_insert_soo::<U>(self, key)
    }
}

#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<WasmCodePointer, u32>> as FindOrPrepareInsertSoo<WasmCodePointer, map_slot_type<WasmCodePointer, u32>>: find_or_prepare_insert_soo(&self, key: Ptr<WasmCodePointer>) -> pair<Ptr<map_slot_type<WasmCodePointer, u32>>, bool> = Self::find_or_prepare_insert_soo_wasm_code_pointer);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBlockIndex as FindOrPrepareInsertSooU32<OpIndex, map_slot_type<OpIndex, BlockIndex>>: find_or_prepare_insert_soo(&self, key: Ptr<OpIndex>) -> pair<Ptr<map_slot_type<OpIndex, BlockIndex>>, bool> = Self::find_or_prepare_insert_soo);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>> as FindOrPrepareInsertSoo<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>>: find_or_prepare_insert_soo(&self, key: Ptr<Ptr<HeapObjectHeader>>) -> pair<Ptr<Ptr<HeapObjectHeader>>, bool> = Self::find_or_prepare_insert_soo_heap_object_header);
#[cfg(feature = "redline")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<Ptr<Binding>>> as FindOrPrepareInsertSoo<Ptr<Binding>, Ptr<Binding>>: find_or_prepare_insert_soo(&self, key: Ptr<Ptr<Binding>>) -> pair<Ptr<Ptr<Binding>>, bool> = Self::find_or_prepare_insert_soo_binding);
#[cfg(feature = "redline")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<Ptr<Node>>> as FindOrPrepareInsertSoo<Ptr<Node>, Ptr<Node>>: find_or_prepare_insert_soo(&self, key: Ptr<Ptr<Node>>) -> pair<Ptr<Ptr<Node>>, bool> = Self::find_or_prepare_insert_soo_node);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<Ptr<AstRawString>>> as FindOrPrepareInsertSoo<Ptr<AstRawString>, Ptr<AstRawString>>: find_or_prepare_insert_soo(&self, key: Ptr<Ptr<AstRawString>>) -> pair<Ptr<Ptr<AstRawString>>, bool> = Self::find_or_prepare_insert_soo_ast_raw_string);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<Ptr<PackNode>>> as FindOrPrepareInsertSoo<Ptr<PackNode>, Ptr<PackNode>>: find_or_prepare_insert_soo(&self, key: Ptr<Ptr<PackNode>>) -> pair<Ptr<Ptr<PackNode>>, bool> = Self::find_or_prepare_insert_soo_pack_node);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2_2<FlatHashSetPolicy<Ptr<DFAState>>, StateHash, StateEqual> as FindOrPrepareInsertSooDfaState<Ptr<DFAState>, Ptr<DFAState>>: find_or_prepare_insert_soo(&self, key: Ptr<Ptr<DFAState>>) -> pair<Ptr<Ptr<DFAState>>, bool> = Self::find_or_prepare_insert_soo_dfa_state);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2_2<FlatHashSetPolicy<Ptr<Prefilter>>, PrefilterHash, PrefilterEqual> as FindOrPrepareInsertSooDfaState<Ptr<Prefilter>, Ptr<Prefilter>>: find_or_prepare_insert_soo(&self, key: Ptr<Ptr<Prefilter>>) -> pair<Ptr<Ptr<Prefilter>>, bool> = Self::find_or_prepare_insert_soo_prefilter);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<u8>> as FindOrPrepareInsertSoo<i8, u8>: find_or_prepare_insert_soo(&self, key: Ptr<i8>) -> pair<Ptr<u8>, bool> = Self::find_or_prepare_insert_soo_i8);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<u8>> as FindOrPrepareInsertSoo<u8, u8>: find_or_prepare_insert_soo(&self, key: Ptr<u8>) -> pair<Ptr<u8>, bool> = Self::find_or_prepare_insert_soo_u8);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<u32>> as FindOrPrepareInsertSoo<i32, u32>: find_or_prepare_insert_soo(&self, key: Ptr<i32>) -> pair<Ptr<u32>, bool> = Self::find_or_prepare_insert_soo_i32);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<u32>> as FindOrPrepareInsertSoo<u32, u32>: find_or_prepare_insert_soo(&self, key: Ptr<u32>) -> pair<Ptr<u32>, bool> = Self::find_or_prepare_insert_soo_u32);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<u16>> as FindOrPrepareInsertSoo<u16, u16>: find_or_prepare_insert_soo(&self, key: Ptr<u16>) -> pair<Ptr<u16>, bool> = Self::find_or_prepare_insert_soo_u16);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<Ptr<Isolate>>> as FindOrPrepareInsertSoo<Ptr<Isolate>, Ptr<Isolate>>: find_or_prepare_insert_soo(&self, key: Ptr<Ptr<Isolate>>) -> pair<Ptr<Ptr<Isolate>>, bool> = Self::find_or_prepare_insert_soo_isolate);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<Ptr<NormalPage>>> as FindOrPrepareInsertSoo<Ptr<NormalPage>, Ptr<NormalPage>>: find_or_prepare_insert_soo(&self, key: Ptr<Ptr<NormalPage>>) -> pair<Ptr<Ptr<NormalPage>>, bool> = Self::find_or_prepare_insert_soo_normal_page);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetObjectHasher as FindOrPrepareInsertSooDfaState<Tagged<String>, Tagged<String>>: find_or_prepare_insert_soo(&self, key: Ptr<Tagged<String>>) -> pair<Ptr<Tagged<String>>, bool> = Self::find_or_prepare_insert_soo_string);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetJSObject as FindOrPrepareInsertSooDfaState<Tagged<CppGCManagedBase>, TaggedUnion<UnionCppGCManagedBase>>: find_or_prepare_insert_soo(&self, key: Ptr<Tagged<CppGCManagedBase>>) -> pair<Ptr<TaggedUnion<UnionCppGCManagedBase>>, bool> = Self::find_or_prepare_insert_soo_cpp_gc_managed_base);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetJSObject as FindOrPrepareInsertSooDfaState<Tagged<CppHeapExternalObject>, TaggedUnion<UnionCppGCManagedBase>>: find_or_prepare_insert_soo(&self, key: Ptr<Tagged<CppHeapExternalObject>>) -> pair<Ptr<TaggedUnion<UnionCppGCManagedBase>>, bool> = Self::find_or_prepare_insert_soo_cpp_heap_external_object);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetJSObject as FindOrPrepareInsertSooDfaState<Tagged<ExternalString>, TaggedUnion<UnionCppGCManagedBase>>: find_or_prepare_insert_soo(&self, key: Ptr<Tagged<ExternalString>>) -> pair<Ptr<TaggedUnion<UnionCppGCManagedBase>>, bool> = Self::find_or_prepare_insert_soo_external_string);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetJSObject as FindOrPrepareInsertSooDfaState<Tagged<JSObject>, TaggedUnion<UnionCppGCManagedBase>>: find_or_prepare_insert_soo(&self, key: Ptr<Tagged<JSObject>>) -> pair<Ptr<TaggedUnion<UnionCppGCManagedBase>>, bool> = Self::find_or_prepare_insert_soo_js_object);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetNone as FindOrPrepareInsertSooU32<V<None_>, V<None_>>: find_or_prepare_insert_soo(&self, key: Ptr<V<None_>>) -> pair<Ptr<V<None_>>, bool> = Self::find_or_prepare_insert_soo);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBasicBlockBasicBlockFlatHashSetPolicy as FindOrPrepareInsertSooU32<Ptr<BasicBlock>, Ptr<BasicBlock>>: find_or_prepare_insert_soo(&self, key: Ptr<Ptr<BasicBlock>>) -> pair<Ptr<Ptr<BasicBlock>>, bool> = Self::find_or_prepare_insert_soo);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetDeoptFrame as FindOrPrepareInsertSooU32<Ptr<DeoptFrame>, Ptr<DeoptFrame>>: find_or_prepare_insert_soo(&self, key: Ptr<Ptr<DeoptFrame>>) -> pair<Ptr<Ptr<DeoptFrame>>, bool> = Self::find_or_prepare_insert_soo);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<Ptr<InlinedAllocation>>> as FindOrPrepareInsertSoo<Ptr<InlinedAllocation>, Ptr<InlinedAllocation>>: find_or_prepare_insert_soo(&self, key: Ptr<Ptr<InlinedAllocation>>) -> pair<Ptr<Ptr<InlinedAllocation>>, bool> = Self::find_or_prepare_insert_soo_inlined_allocation);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetPhiFlatHashSetPolicy as FindOrPrepareInsertSooU32<Ptr<Phi>, Ptr<Phi>>: find_or_prepare_insert_soo(&self, key: Ptr<Ptr<Phi>>) -> pair<Ptr<Ptr<Phi>>, bool> = Self::find_or_prepare_insert_soo);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetValueNodeValueNodeFlatHashSetPolicy as FindOrPrepareInsertSooU32<Ptr<Phi>, Ptr<ValueNode>>: find_or_prepare_insert_soo(&self, key: Ptr<Ptr<Phi>>) -> pair<Ptr<Ptr<ValueNode>>, bool> = Self::find_or_prepare_insert_soo);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetValueNodeValueNodeFlatHashSetPolicy as FindOrPrepareInsertSooU32<Ptr<ValueNode>, Ptr<ValueNode>>: find_or_prepare_insert_soo(&self, key: Ptr<Ptr<ValueNode>>) -> pair<Ptr<Ptr<ValueNode>>, bool> = Self::find_or_prepare_insert_soo_value_node);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<Ptr<ValueNode>>> as FindOrPrepareInsertSoo<Ptr<Phi>, Ptr<ValueNode>>: find_or_prepare_insert_soo(&self, key: Ptr<Ptr<Phi>>) -> pair<Ptr<Ptr<ValueNode>>, bool> = Self::find_or_prepare_insert_soo_phi);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<Ptr<ValueNode>>> as FindOrPrepareInsertSoo<Ptr<ValueNode>, Ptr<ValueNode>>: find_or_prepare_insert_soo(&self, key: Ptr<Ptr<ValueNode>>) -> pair<Ptr<Ptr<ValueNode>>, bool> = Self::find_or_prepare_insert_soo_value_node);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetVirtualObject as FindOrPrepareInsertSooU32<Ptr<VirtualObject>, Ptr<VirtualObject>>: find_or_prepare_insert_soo(&self, key: Ptr<Ptr<VirtualObject>>) -> pair<Ptr<Ptr<VirtualObject>>, bool> = Self::find_or_prepare_insert_soo);
#[cfg(feature = "torque_base")]
rt::forward!(RawHashSetUsize as FindOrPrepareInsertSooUsize<pair<usize, Ptr<Symbol>>, pair<pair<usize, Ptr<Symbol>>, SetItem>>: find_or_prepare_insert_soo(&self, key: Ptr<pair<usize, Ptr<Symbol>>>) -> PairUsizePairPtr = Self::find_or_prepare_insert_soo);
#[cfg(feature = "torque_base")]
rt::forward!(RawHashSetHash<NodeHashSetPolicy, hash<Item>> as FindOrPrepareInsertSooUsize<Item, Item>: find_or_prepare_insert_soo(&self, key: Ptr<Item>) -> pair<Ptr<Ptr<Item>>, bool> = Self::find_or_prepare_insert_soo);

pub trait FindOrPrepareInsertSoo<K, T>: Sized {
    unsafe fn find_or_prepare_insert_soo(&self, key: Ptr<K>) -> pair<Ptr<T>, bool>;
}

pub trait FindOrPrepareInsertSooU32<K, T>: Sized {
    unsafe fn find_or_prepare_insert_soo(&self, key: Ptr<K>) -> pair<Ptr<T>, bool>;
}

pub trait FindOrPrepareInsertSooDfaState<K, T>: Sized {
    unsafe fn find_or_prepare_insert_soo(&self, key: Ptr<K>) -> pair<Ptr<T>, bool>;
}

pub trait FindOrPrepareInsertSooUsize<K, T>: Sized {
    unsafe fn find_or_prepare_insert_soo(&self, key: Ptr<K>) -> pair<Ptr<Ptr<T>>, bool>;
}

#[cfg(feature = "unittests")]
rt::forward!(RawHashSetFastTypeIdType as FindOrPrepareInsertSmallI32<FastTypeIdType, map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>>: find_or_prepare_insert_small(&self, key: Ptr<FastTypeIdType>) -> PairFastTypeIdType = Self::find_or_prepare_insert_small_fast_type_id_type);

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsertSmallI32<Ptr<HeapObjectHeader>, map_slot_type<Ptr<HeapObjectHeader>, T>>
    for raw_hash_set_2<FlatHashMapPolicy<Ptr<HeapObjectHeader>, T>>
where
    FlatHashMapPolicy<Ptr<HeapObjectHeader>, T>: Value,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        &self,
        key: Ptr<Ptr<HeapObjectHeader>>,
    ) -> pair<Ptr<map_slot_type<Ptr<HeapObjectHeader>, T>>, bool> {
        raw_hash_set_2::<FlatHashMapPolicy<Ptr<HeapObjectHeader>, T>>::find_or_prepare_insert_small_heap_object_header(
            self, key,
        )
    }
}

#[cfg(feature = "redline")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<Ptr<Node>, Ptr<Node>>> as FindOrPrepareInsertSmallI32<Ptr<Node>, map_slot_type<Ptr<Node>, Ptr<Node>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Node>>) -> pair<Ptr<map_slot_type<Ptr<Node>, Ptr<Node>>>, bool> = Self::find_or_prepare_insert_small_node);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetI32 as FindOrPrepareInsertSmall<Ptr<AstRawString>, map_slot_type<Ptr<AstRawString>, i32>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<AstRawString>>) -> pair<Ptr<map_slot_type<Ptr<AstRawString>, i32>>, bool> = Self::find_or_prepare_insert_small_ast_raw_string);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSourcePosition as FindOrPrepareInsertSmall<Ptr<Instruction>, map_slot_type<Ptr<Instruction>, SourcePosition>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Instruction>>) -> pair<Ptr<map_slot_type<Ptr<Instruction>, SourcePosition>>, bool> = Self::find_or_prepare_insert_small_instruction);

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsertSmall<Ptr<AllocateOp>, map_slot_type<Ptr<AllocateOp>, T>>
    for raw_hash_set<
        FlatHashMapPolicy<Ptr<AllocateOp>, T>,
        HashEqHash<Ptr<AllocateOp>>,
        HashEqEq<Ptr<AllocateOp>>,
        ZoneAllocator<pair<Ptr<AllocateOp>, T>>,
    >
where
    Self: ToSlot<map_slot_type<Ptr<AllocateOp>, T>>,
    FlatHashMapPolicy<Ptr<AllocateOp>, T>:
        Value_2<HashEqHash<Ptr<AllocateOp>>, HashEqEq<Ptr<AllocateOp>>, ZoneAllocator<pair<Ptr<AllocateOp>, T>>>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        &self,
        key: Ptr<Ptr<AllocateOp>>,
    ) -> pair<Ptr<map_slot_type<Ptr<AllocateOp>, T>>, bool> {
        raw_hash_set::<
            FlatHashMapPolicy<Ptr<AllocateOp>, T>,
            HashEqHash<Ptr<AllocateOp>>,
            HashEqEq<Ptr<AllocateOp>>,
            ZoneAllocator<pair<Ptr<AllocateOp>, T>>,
        >::find_or_prepare_insert_small_allocate_op(self, key)
    }
}

#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>> as FindOrPrepareInsertSmallI32<Ptr<NodeBase>, map_slot_type<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<NodeBase>>) -> pair<Ptr<map_slot_type<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>, bool> = Self::find_or_prepare_insert_small_node_base);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBasePage as FindOrPrepareInsertSmallUsize<Ptr<BasePage>, map_slot_type<Ptr<BasePage>, isize>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BasePage>>) -> pair<Ptr<map_slot_type<Ptr<BasePage>, isize>>, bool> = Self::find_or_prepare_insert_small_base_page);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<i32, i32>> as FindOrPrepareInsertSmallI32<i32, map_slot_type<i32, i32>>: find_or_prepare_insert_small(&self, key: Ptr<i32>) -> pair<Ptr<map_slot_type<i32, i32>>, bool> = Self::find_or_prepare_insert_small::<i32, map_slot_type<i32, i32>>);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<WasmCodePointer, u32>> as FindOrPrepareInsertSmallI32<WasmCodePointer, map_slot_type<WasmCodePointer, u32>>: find_or_prepare_insert_small(&self, key: Ptr<WasmCodePointer>) -> pair<Ptr<map_slot_type<WasmCodePointer, u32>>, bool> = Self::find_or_prepare_insert_small::<WasmCodePointer, map_slot_type<WasmCodePointer, u32>>);

impl<T: Copy, U: Copy> FindOrPrepareInsertSmallI32<Ptr<T>, Ptr<U>> for raw_hash_set_2<FlatHashSetPolicy<Ptr<U>>>
where
    Self: FindOrPrepareInsertSoo<Ptr<T>, Ptr<U>>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(&self, key: Ptr<Ptr<T>>) -> pair<Ptr<Ptr<U>>, bool> {
        raw_hash_set_2::<FlatHashSetPolicy<Ptr<U>>>::find_or_prepare_insert_small::<Ptr<T>, Ptr<U>>(self, key)
    }
}

#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<i32>> as FindOrPrepareInsertSmallI32<i32, i32>: find_or_prepare_insert_small(&self, key: Ptr<i32>) -> pair<Ptr<i32>, bool> = Self::find_or_prepare_insert_small::<i32, i32>);

impl<T: Copy> FindOrPrepareInsertSmallI32<T, u8> for raw_hash_set_2<FlatHashSetPolicy<u8>>
where
    Self: FindOrPrepareInsertSoo<T, u8>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(&self, key: Ptr<T>) -> pair<Ptr<u8>, bool> {
        raw_hash_set_2::<FlatHashSetPolicy<u8>>::find_or_prepare_insert_small::<T, u8>(self, key)
    }
}

impl<T: Copy> FindOrPrepareInsertSmallI32<T, u32> for raw_hash_set_2<FlatHashSetPolicy<u32>>
where
    Self: FindOrPrepareInsertSoo<T, u32>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(&self, key: Ptr<T>) -> pair<Ptr<u32>, bool> {
        raw_hash_set_2::<FlatHashSetPolicy<u32>>::find_or_prepare_insert_small::<T, u32>(self, key)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<u16>> as FindOrPrepareInsertSmallI32<u16, u16>: find_or_prepare_insert_small(&self, key: Ptr<u16>) -> pair<Ptr<u16>, bool> = Self::find_or_prepare_insert_small::<u16, u16>);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicyASTNode> as FindOrPrepareInsertSmallI32<i32, MapSlotTypeASTNode>: find_or_prepare_insert_small(&self, key: Ptr<i32>) -> pair<Ptr<MapSlotTypeASTNode>, bool> = Self::find_or_prepare_insert_small_i32);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<i32, Ptr<HeapEntry>>> as FindOrPrepareInsertSmallI32<i32, map_slot_type<i32, Ptr<HeapEntry>>>: find_or_prepare_insert_small(&self, key: Ptr<i32>) -> pair<Ptr<map_slot_type<i32, Ptr<HeapEntry>>>, bool> = Self::find_or_prepare_insert_small_i32);

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsertSmallI32<i32, map_slot_type<i32, GapMoveTargets<T>>>
    for raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargets<T>>>
where
    FlatHashMapPolicy<i32, GapMoveTargets<T>>: Value,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        &self,
        key: Ptr<i32>,
    ) -> pair<Ptr<map_slot_type<i32, GapMoveTargets<T>>>, bool> {
        raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargets<T>>>::find_or_prepare_insert_small_i32(self, key)
    }
}

#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargetsRegister>> as FindOrPrepareInsertSmallI32<i32, map_slot_type<i32, GapMoveTargetsRegister>>: find_or_prepare_insert_small(&self, key: Ptr<i32>) -> pair<Ptr<map_slot_type<i32, GapMoveTargetsRegister>>, bool> = Self::find_or_prepare_insert_small_i32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetOpIndexDoublyThreadedList as FindOrPrepareInsertSmall<i32, map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>>: find_or_prepare_insert_small(&self, key: Ptr<i32>) -> PairI32MapSlotType = Self::find_or_prepare_insert_small_i32);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<Ptr<DFAState>, i32>> as FindOrPrepareInsertSmallI32<Ptr<DFAState>, map_slot_type<Ptr<DFAState>, i32>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<DFAState>>) -> pair<Ptr<map_slot_type<Ptr<DFAState>, i32>>, bool> = Self::find_or_prepare_insert_small_dfa_state);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<Ptr<Regexp>, i32>> as FindOrPrepareInsertSmallI32<Ptr<Regexp>, map_slot_type<Ptr<Regexp>, i32>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Regexp>>) -> pair<Ptr<map_slot_type<Ptr<Regexp>, i32>>, bool> = Self::find_or_prepare_insert_small_regexp);
#[cfg(feature = "redline")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<Ptr<Scope>, FlatHashSetStringView>> as FindOrPrepareInsertSmallI32<Ptr<Scope>, map_slot_type<Ptr<Scope>, FlatHashSetStringView>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Scope>>) -> pair<Ptr<map_slot_type<Ptr<Scope>, FlatHashSetStringView>>, bool> = Self::find_or_prepare_insert_small_scope);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetStoreObservability as FindOrPrepareInsertSmall<pair<OpIndex, i32>, map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>>: find_or_prepare_insert_small(&self, key: Ptr<pair<OpIndex, i32>>) -> PairOpIndexPair = Self::find_or_prepare_insert_small_op_index_pair);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetPhi as FindOrPrepareInsertSmallI32<pair<Ptr<Phi>, Ptr<BasicBlock>>, map_slot_type<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>>: find_or_prepare_insert_small(&self, key: Ptr<pair<Ptr<Phi>, Ptr<BasicBlock>>>) -> PairPhiPair = Self::find_or_prepare_insert_small_phi_pair);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBasicBlockZoneVector as FindOrPrepareInsertSmall<pair<Ptr<ValueNode>, Ptr<ValueNode>>, MapSlotTypeBasicBlock>: find_or_prepare_insert_small(&self, key: Ptr<pair<Ptr<ValueNode>, Ptr<ValueNode>>>) -> pair<Ptr<MapSlotTypeBasicBlock>, bool> = Self::find_or_prepare_insert_small_value_node_pair);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> FindOrPrepareInsertSmallI32<string_view, map_slot_type<T, U>>
    for raw_hash_set_2<FlatHashMapPolicy<T, U>>
where
    hash_policy_traits<FlatHashMapPolicy<T, U>>: Apply<
            EqualElement<string_view, StringEq>,
            pair<T, U>,
            bool,
            EqualElement<string_view, StringEq>,
            Ptr<pair<T, U>>,
            (),
        >,
    FlatHashMapPolicy<T, U>: Value,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(&self, key: Ptr<string_view>) -> pair<Ptr<map_slot_type<T, U>>, bool> {
        raw_hash_set_2::<FlatHashMapPolicy<T, U>>::find_or_prepare_insert_small_string_view::<
            map_slot_type<T, U>,
            pair<T, U>,
        >(self, key)
    }
}

#[cfg(feature = "redline")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<string_view>> as FindOrPrepareInsertSmallI32<string_view, string_view>: find_or_prepare_insert_small(&self, key: Ptr<string_view>) -> pair<Ptr<string_view>, bool> = Self::find_or_prepare_insert_small_string_view::<string_view, string_view>);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetU32U32FlatHashMapPolicy as FindOrPrepareInsertSmall<u32, map_slot_type<u32, u32>>: find_or_prepare_insert_small(&self, key: Ptr<u32>) -> pair<Ptr<map_slot_type<u32, u32>>, bool> = Self::find_or_prepare_insert_small::<u32, map_slot_type<u32, u32>>);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBlockIndex as FindOrPrepareInsertSmall<OpIndex, map_slot_type<OpIndex, BlockIndex>>: find_or_prepare_insert_small(&self, key: Ptr<OpIndex>) -> pair<Ptr<map_slot_type<OpIndex, BlockIndex>>, bool> = Self::find_or_prepare_insert_small::<OpIndex, map_slot_type<OpIndex, BlockIndex>>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> FindOrPrepareInsertSmall<T, U>
    for raw_hash_set<FlatHashSetPolicy<U>, V, W, ZoneAllocator<U>>
where
    Self: FindOrPrepareInsertSooU32<T, U>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(&self, key: Ptr<T>) -> pair<Ptr<U>, bool> {
        raw_hash_set::<FlatHashSetPolicy<U>, V, W, ZoneAllocator<U>>::find_or_prepare_insert_small::<T, U>(self, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsertSmallI32<u32, map_slot_type<u32, T>> for raw_hash_set_2<FlatHashMapPolicy<u32, T>>
where
    FlatHashMapPolicy<u32, T>: Value,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(&self, key: Ptr<u32>) -> pair<Ptr<map_slot_type<u32, T>>, bool> {
        raw_hash_set_2::<FlatHashMapPolicy<u32, T>>::find_or_prepare_insert_small_u32(self, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsertSmallI32<usize, map_slot_type<usize, T>>
    for raw_hash_set_2<FlatHashMapPolicy<usize, T>>
where
    FlatHashMapPolicy<usize, T>: Value,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(&self, key: Ptr<usize>) -> pair<Ptr<map_slot_type<usize, T>>, bool> {
        raw_hash_set_2::<FlatHashMapPolicy<usize, T>>::find_or_prepare_insert_small_usize(self, key)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>> as FindOrPrepareInsertSmallI32<SnapshotScopeId, map_slot_type<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>: find_or_prepare_insert_small(&self, key: Ptr<SnapshotScopeId>) -> pair<Ptr<map_slot_type<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>, bool> = Self::find_or_prepare_insert_small_snapshot_scope_id);

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsertSmallI32<Ptr<Isolate>, map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>>
    for raw_hash_set_2<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>
where
    FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>: Value,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        &self,
        key: Ptr<Ptr<Isolate>>,
    ) -> pair<Ptr<map_slot_type<Ptr<Isolate>, vector<T, allocator<T>>>>, bool> {
        raw_hash_set_2::<FlatHashMapPolicy<Ptr<Isolate>, vector<T, allocator<T>>>>::find_or_prepare_insert_small_isolate(
            self, key,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(RawHashSetHash<FlatHashMapPolicyTypedSlots, HashMutablePage> as FindOrPrepareInsertSmallUsize<Ptr<MutablePage>, MapSlotTypeTypedSlots>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<MutablePage>>) -> pair<Ptr<MapSlotTypeTypedSlots>, bool> = Self::find_or_prepare_insert_small);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetHeapObject as FindOrPrepareInsertSmallDfaState<TaggedHeapObject, map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>: find_or_prepare_insert_small(&self, key: Ptr<TaggedHeapObject>) -> PairHeapObject = Self::find_or_prepare_insert_small);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBlockPhis as FindOrPrepareInsertSmall<Ptr<Block>, map_slot_type<Ptr<Block>, BlockPhis>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Block>>) -> pair<Ptr<map_slot_type<Ptr<Block>, BlockPhis>>, bool> = Self::find_or_prepare_insert_small_block);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetVariable as FindOrPrepareInsertSmall<BlockIndex, map_slot_type<BlockIndex, OptionalVariable>>: find_or_prepare_insert_small(&self, key: Ptr<BlockIndex>) -> pair<Ptr<map_slot_type<BlockIndex, OptionalVariable>>, bool> = Self::find_or_prepare_insert_small_block_index);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetOpIndexZoneVector as FindOrPrepareInsertSmall<OpIndex, map_slot_type<OpIndex, ZoneVector<OpIndex>>>: find_or_prepare_insert_small(&self, key: Ptr<OpIndex>) -> PairOpIndexMapSlotType = Self::find_or_prepare_insert_small_op_index);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetInstructionSelectorSum as FindOrPrepareInsertSmall<OpIndex, map_slot_type<OpIndex, InstructionSelectorSum>>: find_or_prepare_insert_small(&self, key: Ptr<OpIndex>) -> pair<Ptr<map_slot_type<OpIndex, InstructionSelectorSum>>, bool> = Self::find_or_prepare_insert_small_op_index);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBaseData as FindOrPrepareInsertSmall<OpIndex, map_slot_type<OpIndex, BaseData>>: find_or_prepare_insert_small(&self, key: Ptr<OpIndex>) -> pair<Ptr<map_slot_type<OpIndex, BaseData>>, bool> = Self::find_or_prepare_insert_small_op_index);

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsertSmall<OpIndex, map_slot_type<OpIndex, SnapshotTableKey<T, NoKeyData>>>
    for raw_hash_set<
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
        &self,
        key: Ptr<OpIndex>,
    ) -> pair<Ptr<map_slot_type<OpIndex, SnapshotTableKey<T, NoKeyData>>>, bool> {
        raw_hash_set::<
            FlatHashMapPolicy<OpIndex, SnapshotTableKey<T, NoKeyData>>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            ZoneAllocator<pair<OpIndex, SnapshotTableKey<T, NoKeyData>>>,
        >::find_or_prepare_insert_small_op_index(self, key)
    }
}

#[cfg(feature = "v8")]
rt::forward!(RawHashSetStringEscapeAnalysisReducerDeduplicator as FindOrPrepareInsertSmall<OpIndex, map_slot_type<OpIndex, Ptr<StringEscapeAnalysisReducerDeduplicator>>>: find_or_prepare_insert_small(&self, key: Ptr<OpIndex>) -> pair<Ptr<map_slot_type<OpIndex, Ptr<StringEscapeAnalysisReducerDeduplicator>>>, bool> = Self::find_or_prepare_insert_small_op_index);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetElidedStringPart as FindOrPrepareInsertSmall<V<String>, MapSlotTypeElidedStringPart>: find_or_prepare_insert_small(&self, key: Ptr<V<String>>) -> pair<Ptr<MapSlotTypeElidedStringPart>, bool> = Self::find_or_prepare_insert_small_string);

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsertSmall<Ptr<BasicBlock>, map_slot_type<Ptr<BasicBlock>, T>>
    for raw_hash_set<
        FlatHashMapPolicy<Ptr<BasicBlock>, T>,
        HashEqHash<Ptr<BasicBlock>>,
        HashEqEq<Ptr<BasicBlock>>,
        ZoneAllocator<pair<Ptr<BasicBlock>, T>>,
    >
where
    Self: ToSlot<map_slot_type<Ptr<BasicBlock>, T>>,
    FlatHashMapPolicy<Ptr<BasicBlock>, T>:
        Value_2<HashEqHash<Ptr<BasicBlock>>, HashEqEq<Ptr<BasicBlock>>, ZoneAllocator<pair<Ptr<BasicBlock>, T>>>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        &self,
        key: Ptr<Ptr<BasicBlock>>,
    ) -> pair<Ptr<map_slot_type<Ptr<BasicBlock>, T>>, bool> {
        raw_hash_set::<
            FlatHashMapPolicy<Ptr<BasicBlock>, T>,
            HashEqHash<Ptr<BasicBlock>>,
            HashEqEq<Ptr<BasicBlock>>,
            ZoneAllocator<pair<Ptr<BasicBlock>, T>>,
        >::find_or_prepare_insert_small_basic_block(self, key)
    }
}

#[cfg(feature = "v8")]
rt::forward!(RawHashSetRegister as FindOrPrepareInsertSmall<Ptr<DeoptFrame>, map_slot_type<Ptr<DeoptFrame>, pair<bytecode_register::Register, i32>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<DeoptFrame>>) -> PairDeoptFrame = Self::find_or_prepare_insert_small_deopt_frame);

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsertSmall<Ptr<InlinedAllocation>, map_slot_type<Ptr<InlinedAllocation>, T>>
    for raw_hash_set<
        FlatHashMapPolicy<Ptr<InlinedAllocation>, T>,
        HashEqHash<Ptr<InlinedAllocation>>,
        HashEqEq<Ptr<InlinedAllocation>>,
        ZoneAllocator<pair<Ptr<InlinedAllocation>, T>>,
    >
where
    Self: ToSlot<map_slot_type<Ptr<InlinedAllocation>, T>>,
    FlatHashMapPolicy<Ptr<InlinedAllocation>, T>: Value_2<
            HashEqHash<Ptr<InlinedAllocation>>,
            HashEqEq<Ptr<InlinedAllocation>>,
            ZoneAllocator<pair<Ptr<InlinedAllocation>, T>>,
        >,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        &self,
        key: Ptr<Ptr<InlinedAllocation>>,
    ) -> pair<Ptr<map_slot_type<Ptr<InlinedAllocation>, T>>, bool> {
        raw_hash_set::<
            FlatHashMapPolicy<Ptr<InlinedAllocation>, T>,
            HashEqHash<Ptr<InlinedAllocation>>,
            HashEqEq<Ptr<InlinedAllocation>>,
            ZoneAllocator<pair<Ptr<InlinedAllocation>, T>>,
        >::find_or_prepare_insert_small_inlined_allocation(self, key)
    }
}

#[cfg(feature = "v8")]
rt::forward!(RawHashSetValueNodeLoadTaggedField as FindOrPrepareInsertSmall<Ptr<LoadTaggedField>, map_slot_type<Ptr<LoadTaggedField>, Ptr<ValueNode>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadTaggedField>>) -> pair<Ptr<map_slot_type<Ptr<LoadTaggedField>, Ptr<ValueNode>>>, bool> = Self::find_or_prepare_insert_small_load_tagged_field);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Abort>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Abort>>) -> PairNodeBase = Self::find_or_prepare_insert_small_abort);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<AllocateElementsArray>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<AllocateElementsArray>>) -> PairNodeBase = Self::find_or_prepare_insert_small_allocate_elements_array);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<AllocationBlock>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<AllocationBlock>>) -> PairNodeBase = Self::find_or_prepare_insert_small_allocation_block);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ArgumentsElements>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ArgumentsElements>>) -> PairNodeBase = Self::find_or_prepare_insert_small_arguments_elements);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ArgumentsLength>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ArgumentsLength>>) -> PairNodeBase = Self::find_or_prepare_insert_small_arguments_length);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<AssertInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<AssertInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_assert_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<AssertPeeled>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<AssertPeeled>>) -> PairNodeBase = Self::find_or_prepare_insert_small_assert_peeled);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<AssertRangeFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<AssertRangeFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_assert_range_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<AssertRangeInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<AssertRangeInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_assert_range_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<AssumeMap>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<AssumeMap>>) -> PairNodeBase = Self::find_or_prepare_insert_small_assume_map);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<AssumeType>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<AssumeType>>) -> PairNodeBase = Self::find_or_prepare_insert_small_assume_type);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BigIntBinaryOperation>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BigIntBinaryOperation>>) -> PairNodeBase = Self::find_or_prepare_insert_small_bigint_binary_operation);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BigIntCompare>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BigIntCompare>>) -> PairNodeBase = Self::find_or_prepare_insert_small_bigint_compare);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BigIntNegate>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BigIntNegate>>) -> PairNodeBase = Self::find_or_prepare_insert_small_bigint_negate);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BranchIfFloat64Compare>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BranchIfFloat64Compare>>) -> PairNodeBase = Self::find_or_prepare_insert_small_branch_if_float64_compare);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BranchIfFloat64IsHole>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BranchIfFloat64IsHole>>) -> PairNodeBase = Self::find_or_prepare_insert_small_branch_if_float64_is_hole);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BranchIfFloat64IsUndefinedOrHole>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BranchIfFloat64IsUndefinedOrHole>>) -> PairNodeBase = Self::find_or_prepare_insert_small_branch_if_float64_is_undefined_or_hole);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BranchIfFloat64ToBooleanTrue>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BranchIfFloat64ToBooleanTrue>>) -> PairNodeBase = Self::find_or_prepare_insert_small_branch_if_float64_to_boolean_true);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BranchIfHoleyFloat64ToBooleanTrue>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BranchIfHoleyFloat64ToBooleanTrue>>) -> PairNodeBase = Self::find_or_prepare_insert_small_branch_if_holey_float64_to_boolean_true);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BranchIfInt32BitwiseAndNonZero>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BranchIfInt32BitwiseAndNonZero>>) -> PairNodeBase = Self::find_or_prepare_insert_small_branch_if_int32_bitwise_and_non_zero);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BranchIfInt32Compare>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BranchIfInt32Compare>>) -> PairNodeBase = Self::find_or_prepare_insert_small_branch_if_int32_compare);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BranchIfInt32ToBooleanTrue>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BranchIfInt32ToBooleanTrue>>) -> PairNodeBase = Self::find_or_prepare_insert_small_branch_if_int32_to_boolean_true);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BranchIfIntPtrToBooleanTrue>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BranchIfIntPtrToBooleanTrue>>) -> PairNodeBase = Self::find_or_prepare_insert_small_branch_if_int_ptr_to_boolean_true);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BranchIfJSReceiver>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BranchIfJSReceiver>>) -> PairNodeBase = Self::find_or_prepare_insert_small_branch_if_js_receiver);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BranchIfReferenceEqual>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BranchIfReferenceEqual>>) -> PairNodeBase = Self::find_or_prepare_insert_small_branch_if_reference_equal);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BranchIfRootConstant>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BranchIfRootConstant>>) -> PairNodeBase = Self::find_or_prepare_insert_small_branch_if_root_constant);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BranchIfSmi>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BranchIfSmi>>) -> PairNodeBase = Self::find_or_prepare_insert_small_branch_if_smi);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BranchIfToBooleanTrue>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BranchIfToBooleanTrue>>) -> PairNodeBase = Self::find_or_prepare_insert_small_branch_if_to_boolean_true);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BranchIfTypedArrayBounds>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BranchIfTypedArrayBounds>>) -> PairNodeBase = Self::find_or_prepare_insert_small_branch_if_typed_array_bounds);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BranchIfUint32Compare>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BranchIfUint32Compare>>) -> PairNodeBase = Self::find_or_prepare_insert_small_branch_if_uint32_compare);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BranchIfUndefinedOrNull>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BranchIfUndefinedOrNull>>) -> PairNodeBase = Self::find_or_prepare_insert_small_branch_if_undefined_or_null);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BranchIfUndetectable>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BranchIfUndetectable>>) -> PairNodeBase = Self::find_or_prepare_insert_small_branch_if_undetectable);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BuiltinStringFromCharCode>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BuiltinStringFromCharCode>>) -> PairNodeBase = Self::find_or_prepare_insert_small_builtin_string_from_char_code);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>>) -> PairNodeBase = Self::find_or_prepare_insert_small_builtin_string_prototype_char_code_or_code_point_at);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<maglev_ir::Call>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<maglev_ir::Call>>) -> PairNodeBase = Self::find_or_prepare_insert_small_call);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CallBuiltin>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CallBuiltin>>) -> PairNodeBase = Self::find_or_prepare_insert_small_call_builtin);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CallForwardVarargs>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CallForwardVarargs>>) -> PairNodeBase = Self::find_or_prepare_insert_small_call_forward_varargs);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CallKnownApiFunction>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CallKnownApiFunction>>) -> PairNodeBase = Self::find_or_prepare_insert_small_call_known_api_function);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CallKnownBuiltin>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CallKnownBuiltin>>) -> PairNodeBase = Self::find_or_prepare_insert_small_call_known_builtin);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CallKnownJSFunction>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CallKnownJSFunction>>) -> PairNodeBase = Self::find_or_prepare_insert_small_call_known_js_function);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CallRuntime>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CallRuntime>>) -> PairNodeBase = Self::find_or_prepare_insert_small_call_runtime);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CallSelf>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CallSelf>>) -> PairNodeBase = Self::find_or_prepare_insert_small_call_self);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CallWithArrayLike>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CallWithArrayLike>>) -> PairNodeBase = Self::find_or_prepare_insert_small_call_with_array_like);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CallWithSpread>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CallWithSpread>>) -> PairNodeBase = Self::find_or_prepare_insert_small_call_with_spread);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ChangeFloat64ToHoleyFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ChangeFloat64ToHoleyFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_change_float64_to_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ChangeInt32ToFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ChangeInt32ToFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_change_int32_to_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ChangeInt32ToHoleyFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ChangeInt32ToHoleyFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_change_int32_to_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ChangeIntPtrToFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ChangeIntPtrToFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_change_int_ptr_to_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ChangeUint32ToFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ChangeUint32ToFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_change_uint32_to_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ChangeUint32ToHoleyFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ChangeUint32ToHoleyFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_change_uint32_to_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckCacheIndicesNotCleared>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckCacheIndicesNotCleared>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_cache_indices_not_cleared);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckConstructResult>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckConstructResult>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_construct_result);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckDerivedConstructResult>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckDerivedConstructResult>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_derived_construct_result);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckDetectableCallable>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckDetectableCallable>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_detectable_callable);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckDynamicValue>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckDynamicValue>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_dynamic_value);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckFloat64IsSmi>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckFloat64IsSmi>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_float64_is_smi);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckFloat64SameValue>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckFloat64SameValue>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_float64_same_value);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckHeapObject>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckHeapObject>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_heap_object);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckHoleyFloat64IsSmi>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckHoleyFloat64IsSmi>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_holey_float64_is_smi);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckHoleyFloat64NotHoleOrUndefined>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckHoleyFloat64NotHoleOrUndefined>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_holey_float64_not_hole_or_undefined);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckHomomorphicMap>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckHomomorphicMap>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_homomorphic_map);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckInstanceType>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckInstanceType>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_instance_type);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckInt32Condition>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckInt32Condition>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_int32_condition);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckInt32IsSmi>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckInt32IsSmi>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_int32_is_smi);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckIntPtrIsSmi>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckIntPtrIsSmi>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_int_ptr_is_smi);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckJSDataViewBounds>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckJSDataViewBounds>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_js_data_view_bounds);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckJSReceiverOrNullOrUndefined>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckJSReceiverOrNullOrUndefined>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_js_receiver_or_null_or_undefined);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckMaglevType>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckMaglevType>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_maglev_type);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckMaps>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckMaps>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_maps);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckMapsWithAlreadyLoadedMap>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckMapsWithAlreadyLoadedMap>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_maps_with_already_loaded_map);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckMapsWithMigration>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckMapsWithMigration>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_maps_with_migration);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckMapsWithMigrationAndDeopt>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckMapsWithMigrationAndDeopt>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_maps_with_migration_and_deopt);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckNotHole>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckNotHole>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_not_hole);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckNotUndefined>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckNotUndefined>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_not_undefined);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckNumber>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckNumber>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_number);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckSmi>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckSmi>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_smi);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckString>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckString>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_string);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckStringOrOddball>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckStringOrOddball>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_string_or_oddball);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckStringOrStringWrapper>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckStringOrStringWrapper>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_string_or_string_wrapper);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckSymbol>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckSymbol>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_symbol);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckTypedArrayBounds>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckTypedArrayBounds>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_typed_array_bounds);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckTypedArrayValid>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckTypedArrayValid>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_typed_array_valid);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckUint32IsSmi>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckUint32IsSmi>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_uint32_is_smi);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckValue>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckValue>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_value);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckValueEqualsInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckValueEqualsInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_value_equals_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckValueEqualsString>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckValueEqualsString>>) -> PairNodeBase = Self::find_or_prepare_insert_small_check_value_equals_string);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedFloat64ToInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedFloat64ToInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_float64_to_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedFloat64ToSmiSizedInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedFloat64ToSmiSizedInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_float64_to_smi_sized_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedFloat64ToUint32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedFloat64ToUint32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_float64_to_uint32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedHoleyFloat64ToFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedHoleyFloat64ToFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_holey_float64_to_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedHoleyFloat64ToInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedHoleyFloat64ToInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_holey_float64_to_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedHoleyFloat64ToSmiSizedInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedHoleyFloat64ToSmiSizedInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_holey_float64_to_smi_sized_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedHoleyFloat64ToUint32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedHoleyFloat64ToUint32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_holey_float64_to_uint32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedInt32ToUint32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedInt32ToUint32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_int32_to_uint32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedIntPtrToInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedIntPtrToInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_int_ptr_to_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedIntPtrToUint32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedIntPtrToUint32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_int_ptr_to_uint32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedInternalizedString>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedInternalizedString>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_internalized_string);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedNumberOrOddballToFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedNumberOrOddballToFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_number_or_oddball_to_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedNumberOrOddballToHoleyFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedNumberOrOddballToHoleyFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_number_or_oddball_to_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedNumberOrOddballToUint8Clamped>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedNumberOrOddballToUint8Clamped>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_number_or_oddball_to_uint8_clamped);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedNumberToFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedNumberToFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_number_to_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedNumberToInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedNumberToInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_number_to_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedObjectToIndex>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedObjectToIndex>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_object_to_index);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedSmiDecrement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedSmiDecrement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_smi_decrement);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedSmiIncrement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedSmiIncrement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_smi_increment);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedSmiSizedInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedSmiSizedInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_smi_sized_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedSmiTagFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedSmiTagFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_smi_tag_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedSmiTagHoleyFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedSmiTagHoleyFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_smi_tag_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedSmiTagInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedSmiTagInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_smi_tag_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedSmiTagIntPtr>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedSmiTagIntPtr>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_smi_tag_int_ptr);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedSmiTagUint32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedSmiTagUint32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_smi_tag_uint32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedSmiUntag>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedSmiUntag>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_smi_untag);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckedUint32ToInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckedUint32ToInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checked_uint32_to_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CheckpointedJump>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CheckpointedJump>>) -> PairNodeBase = Self::find_or_prepare_insert_small_checkpointed_jump);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ConsStringMap>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ConsStringMap>>) -> PairNodeBase = Self::find_or_prepare_insert_small_cons_string_map);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ConstantGapMove>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ConstantGapMove>>) -> PairNodeBase = Self::find_or_prepare_insert_small_constant_gap_move);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<maglev_ir::Construct>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<maglev_ir::Construct>>) -> PairNodeBase = Self::find_or_prepare_insert_small_construct);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ConstructForwardVarargs>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ConstructForwardVarargs>>) -> PairNodeBase = Self::find_or_prepare_insert_small_construct_forward_varargs);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ConstructWithSpread>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ConstructWithSpread>>) -> PairNodeBase = Self::find_or_prepare_insert_small_construct_with_spread);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ConvertHoleToUndefined>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ConvertHoleToUndefined>>) -> PairNodeBase = Self::find_or_prepare_insert_small_convert_hole_to_undefined);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ConvertReceiver>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ConvertReceiver>>) -> PairNodeBase = Self::find_or_prepare_insert_small_convert_receiver);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CreateArrayLiteral>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CreateArrayLiteral>>) -> PairNodeBase = Self::find_or_prepare_insert_small_create_array_literal);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CreateClosure>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CreateClosure>>) -> PairNodeBase = Self::find_or_prepare_insert_small_create_closure);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CreateFastArrayElements>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CreateFastArrayElements>>) -> PairNodeBase = Self::find_or_prepare_insert_small_create_fast_array_elements);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CreateFunctionContext>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CreateFunctionContext>>) -> PairNodeBase = Self::find_or_prepare_insert_small_create_function_context);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CreateObjectLiteral>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CreateObjectLiteral>>) -> PairNodeBase = Self::find_or_prepare_insert_small_create_object_literal);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CreateRegExpLiteral>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CreateRegExpLiteral>>) -> PairNodeBase = Self::find_or_prepare_insert_small_create_regexp_literal);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CreateShallowArrayLiteral>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CreateShallowArrayLiteral>>) -> PairNodeBase = Self::find_or_prepare_insert_small_create_shallow_array_literal);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<CreateShallowObjectLiteral>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<CreateShallowObjectLiteral>>) -> PairNodeBase = Self::find_or_prepare_insert_small_create_shallow_object_literal);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Dead>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Dead>>) -> PairNodeBase = Self::find_or_prepare_insert_small_dead);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<DeadValue>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<DeadValue>>) -> PairNodeBase = Self::find_or_prepare_insert_small_dead_value);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<DebugBreak>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<DebugBreak>>) -> PairNodeBase = Self::find_or_prepare_insert_small_debug_break);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<DefineKeyedOwnGeneric>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<DefineKeyedOwnGeneric>>) -> PairNodeBase = Self::find_or_prepare_insert_small_define_keyed_own_generic);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<DefineNamedOwnGeneric>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<DefineNamedOwnGeneric>>) -> PairNodeBase = Self::find_or_prepare_insert_small_define_named_own_generic);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<DeleteProperty>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<DeleteProperty>>) -> PairNodeBase = Self::find_or_prepare_insert_small_delete_property);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Deopt>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Deopt>>) -> PairNodeBase = Self::find_or_prepare_insert_small_deopt);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<EnsureWritableFastElements>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<EnsureWritableFastElements>>) -> PairNodeBase = Self::find_or_prepare_insert_small_ensure_writable_fast_elements);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ExtendPropertiesBackingStore>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ExtendPropertiesBackingStore>>) -> PairNodeBase = Self::find_or_prepare_insert_small_extend_properties_backing_store);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<FastCreateClosure>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<FastCreateClosure>>) -> PairNodeBase = Self::find_or_prepare_insert_small_fast_create_closure);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64Abs>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64Abs>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_abs);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64Add>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64Add>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_add);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64Compare>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64Compare>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_compare);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64Constant>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64Constant>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_constant);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64CountLeadingZeros>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64CountLeadingZeros>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_count_leading_zeros);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64Divide>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64Divide>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_divide);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64Exponentiate>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64Exponentiate>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_exponentiate);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64Ieee754Binary>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64Ieee754Binary>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_ieee754_binary);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64Ieee754Unary>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64Ieee754Unary>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_ieee754_unary);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64Max>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64Max>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_max);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64Min>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64Min>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_min);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64Modulus>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64Modulus>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_modulus);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64Multiply>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64Multiply>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_multiply);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64Negate>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64Negate>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_negate);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64Round>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64Round>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_round);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64RoundToFloat32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64RoundToFloat32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_round_to_float32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64SameValue>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64SameValue>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_same_value);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64SpeculateSafeAdd>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64SpeculateSafeAdd>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_speculate_safe_add);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64Sqrt>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64Sqrt>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_sqrt);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64Subtract>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64Subtract>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_subtract);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64ToBoolean>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64ToBoolean>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_to_boolean);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64ToSilencedFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64ToSilencedFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_to_silenced_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64ToString>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64ToString>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_to_string);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64ToTagged>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64ToTagged>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_to_tagged);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Float64ToUint8Clamped>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Float64ToUint8Clamped>>) -> PairNodeBase = Self::find_or_prepare_insert_small_float64_to_uint8_clamped);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ForInNext>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ForInNext>>) -> PairNodeBase = Self::find_or_prepare_insert_small_for_in_next);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ForInPrepare>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ForInPrepare>>) -> PairNodeBase = Self::find_or_prepare_insert_small_for_in_prepare);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<FulfillPromise>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<FulfillPromise>>) -> PairNodeBase = Self::find_or_prepare_insert_small_fulfill_promise);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<FunctionEntryStackCheck>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<FunctionEntryStackCheck>>) -> PairNodeBase = Self::find_or_prepare_insert_small_function_entry_stack_check);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GapMove>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GapMove>>) -> PairNodeBase = Self::find_or_prepare_insert_small_gap_move);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GeneratorRestoreRegister>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GeneratorRestoreRegister>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generator_restore_register);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GeneratorStore>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GeneratorStore>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generator_store);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericAdd>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericAdd>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_add);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericBitwiseAnd>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericBitwiseAnd>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_bitwise_and);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericBitwiseNot>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericBitwiseNot>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_bitwise_not);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericBitwiseOr>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericBitwiseOr>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_bitwise_or);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericBitwiseXor>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericBitwiseXor>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_bitwise_xor);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericDecrement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericDecrement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_decrement);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericDivide>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericDivide>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_divide);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericEqual>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericEqual>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_equal);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericExponentiate>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericExponentiate>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_exponentiate);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericGreaterThan>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericGreaterThan>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_greater_than);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericGreaterThanOrEqual>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericGreaterThanOrEqual>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_greater_than_or_equal);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericIncrement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericIncrement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_increment);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericLessThan>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericLessThan>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_less_than);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericLessThanOrEqual>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericLessThanOrEqual>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_less_than_or_equal);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericModulus>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericModulus>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_modulus);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericMultiply>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericMultiply>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_multiply);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericNegate>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericNegate>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_negate);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericShiftLeft>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericShiftLeft>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_shift_left);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericShiftRight>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericShiftRight>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_shift_right);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericShiftRightLogical>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericShiftRightLogical>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_shift_right_logical);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericStrictEqual>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericStrictEqual>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_strict_equal);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GenericSubtract>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GenericSubtract>>) -> PairNodeBase = Self::find_or_prepare_insert_small_generic_subtract);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GetContinuationPreservedEmbedderData>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GetContinuationPreservedEmbedderData>>) -> PairNodeBase = Self::find_or_prepare_insert_small_get_continuation_preserved_embedder_data);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GetIterator>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GetIterator>>) -> PairNodeBase = Self::find_or_prepare_insert_small_get_iterator);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GetKeyedGeneric>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GetKeyedGeneric>>) -> PairNodeBase = Self::find_or_prepare_insert_small_get_keyed_generic);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GetSecondReturnedValue>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GetSecondReturnedValue>>) -> PairNodeBase = Self::find_or_prepare_insert_small_get_second_returned_value);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<GetTemplateObject>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<GetTemplateObject>>) -> PairNodeBase = Self::find_or_prepare_insert_small_get_template_object);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<HandleNoHeapWritesInterrupt>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<HandleNoHeapWritesInterrupt>>) -> PairNodeBase = Self::find_or_prepare_insert_small_handle_no_heap_writes_interrupt);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<HasInPrototypeChain>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<HasInPrototypeChain>>) -> PairNodeBase = Self::find_or_prepare_insert_small_has_in_prototype_chain);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<HeapConstant>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<HeapConstant>>) -> PairNodeBase = Self::find_or_prepare_insert_small_heap_constant);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<HoleyFloat64Constant>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<HoleyFloat64Constant>>) -> PairNodeBase = Self::find_or_prepare_insert_small_holey_float64_constant);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<HoleyFloat64IsUndefinedOrHole>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<HoleyFloat64IsUndefinedOrHole>>) -> PairNodeBase = Self::find_or_prepare_insert_small_holey_float64_is_undefined_or_hole);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<HoleyFloat64ToTagged>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<HoleyFloat64ToTagged>>) -> PairNodeBase = Self::find_or_prepare_insert_small_holey_float64_to_tagged);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Identity>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Identity>>) -> PairNodeBase = Self::find_or_prepare_insert_small_identity);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<InitialValue>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<InitialValue>>) -> PairNodeBase = Self::find_or_prepare_insert_small_initial_value);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32AbsWithOverflow>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32AbsWithOverflow>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_abs_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32Add>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32Add>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_add);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32AddWithOverflow>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32AddWithOverflow>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_add_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32BitwiseAnd>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32BitwiseAnd>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_bitwise_and);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32BitwiseNot>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32BitwiseNot>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_bitwise_not);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32BitwiseOr>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32BitwiseOr>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_bitwise_or);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32BitwiseXor>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32BitwiseXor>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_bitwise_xor);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32Compare>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32Compare>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_compare);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32Constant>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32Constant>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_constant);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32CountLeadingZeros>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32CountLeadingZeros>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_count_leading_zeros);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32Decrement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32Decrement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_decrement);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32DecrementWithOverflow>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32DecrementWithOverflow>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_decrement_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32Divide>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32Divide>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_divide);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32DivideWithOverflow>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32DivideWithOverflow>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_divide_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32Increment>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32Increment>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_increment);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32IncrementWithOverflow>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32IncrementWithOverflow>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_increment_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32ModulusWithOverflow>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32ModulusWithOverflow>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_modulus_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32Multiply>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32Multiply>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_multiply);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32MultiplyOverflownBits>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32MultiplyOverflownBits>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_multiply_overflown_bits);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32MultiplyWithOverflow>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32MultiplyWithOverflow>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_multiply_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32NegateWithOverflow>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32NegateWithOverflow>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_negate_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32ShiftLeft>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32ShiftLeft>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_shift_left);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32ShiftRight>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32ShiftRight>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_shift_right);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32ShiftRightLogical>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32ShiftRightLogical>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_shift_right_logical);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32Subtract>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32Subtract>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_subtract);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32SubtractWithOverflow>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32SubtractWithOverflow>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_subtract_with_overflow);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32ToBoolean>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32ToBoolean>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_to_boolean);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32ToNumber>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32ToNumber>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_to_number);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32ToString>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32ToString>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_to_string);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Int32ToUint8Clamped>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Int32ToUint8Clamped>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int32_to_uint8_clamped);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<IntPtrConstant>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<IntPtrConstant>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int_ptr_constant);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<IntPtrToBoolean>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<IntPtrToBoolean>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int_ptr_to_boolean);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<IntPtrToNumber>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<IntPtrToNumber>>) -> PairNodeBase = Self::find_or_prepare_insert_small_int_ptr_to_number);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Jump>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Jump>>) -> PairNodeBase = Self::find_or_prepare_insert_small_jump);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<JumpLoop>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<JumpLoop>>) -> PairNodeBase = Self::find_or_prepare_insert_small_jump_loop);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadContextSlot>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadContextSlot>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_context_slot);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadContextSlotNoCells>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadContextSlotNoCells>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_context_slot_no_cells);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadDataViewByteLength>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadDataViewByteLength>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_data_view_byte_length);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadDataViewDataPointer>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadDataViewDataPointer>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_data_view_data_pointer);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadDictionaryField>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadDictionaryField>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_dictionary_field);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadDoubleConstantTypedArrayElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadDoubleConstantTypedArrayElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_double_constant_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadDoubleDataViewElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadDoubleDataViewElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_double_data_view_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadDoubleTypedArrayElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadDoubleTypedArrayElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_double_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadEnumCacheLength>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadEnumCacheLength>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_enum_cache_length);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadFixedArrayElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadFixedArrayElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_fixed_array_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadFixedDoubleArrayElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadFixedDoubleArrayElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_fixed_double_array_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadGlobal>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadGlobal>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_global);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadHoleyFixedDoubleArrayElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadHoleyFixedDoubleArrayElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_holey_fixed_double_array_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadInt32DataViewElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadInt32DataViewElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_int32_data_view_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadNamedFromSuperGeneric>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadNamedFromSuperGeneric>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_named_from_super_generic);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadNamedGeneric>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadNamedGeneric>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_named_generic);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadSignedIntConstantTypedArrayElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadSignedIntConstantTypedArrayElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_signed_int_constant_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadSignedIntTypedArrayElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadSignedIntTypedArrayElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_signed_int_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadTaggedField>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadTaggedField>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_tagged_field);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadTaggedFieldByFieldIndex>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadTaggedFieldByFieldIndex>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_tagged_field_by_field_index);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadTypedArrayLength>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadTypedArrayLength>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_typed_array_length);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadUint32DataViewElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadUint32DataViewElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_uint32_data_view_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadUnsignedIntConstantTypedArrayElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadUnsignedIntConstantTypedArrayElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_unsigned_int_constant_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LoadUnsignedIntTypedArrayElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LoadUnsignedIntTypedArrayElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_load_unsigned_int_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<LogicalNot>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<LogicalNot>>) -> PairNodeBase = Self::find_or_prepare_insert_small_logical_not);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<MajorGCForCompilerTesting>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<MajorGCForCompilerTesting>>) -> PairNodeBase = Self::find_or_prepare_insert_small_major_gc_for_compiler_testing);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<MapPrototypeGet>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<MapPrototypeGet>>) -> PairNodeBase = Self::find_or_prepare_insert_small_map_prototype_get);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<MapPrototypeGetInt32Key>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<MapPrototypeGetInt32Key>>) -> PairNodeBase = Self::find_or_prepare_insert_small_map_prototype_get_int32_key);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<MaybeGrowFastElements>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<MaybeGrowFastElements>>) -> PairNodeBase = Self::find_or_prepare_insert_small_maybe_grow_fast_elements);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<MigrateMapIfNeeded>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<MigrateMapIfNeeded>>) -> PairNodeBase = Self::find_or_prepare_insert_small_migrate_map_if_needed);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<NewConsString>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<NewConsString>>) -> PairNodeBase = Self::find_or_prepare_insert_small_new_cons_string);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<NumberToString>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<NumberToString>>) -> PairNodeBase = Self::find_or_prepare_insert_small_number_to_string);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ObjectIsArray>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ObjectIsArray>>) -> PairNodeBase = Self::find_or_prepare_insert_small_object_is_array);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ProcessWasmArgument>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ProcessWasmArgument>>) -> PairNodeBase = Self::find_or_prepare_insert_small_process_wasm_argument);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ReduceInterruptBudgetForLoop>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ReduceInterruptBudgetForLoop>>) -> PairNodeBase = Self::find_or_prepare_insert_small_reduce_interrupt_budget_for_loop);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ReduceInterruptBudgetForReturn>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ReduceInterruptBudgetForReturn>>) -> PairNodeBase = Self::find_or_prepare_insert_small_reduce_interrupt_budget_for_return);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<RegisterInput>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<RegisterInput>>) -> PairNodeBase = Self::find_or_prepare_insert_small_register_input);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<RestLength>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<RestLength>>) -> PairNodeBase = Self::find_or_prepare_insert_small_rest_length);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Retain>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Retain>>) -> PairNodeBase = Self::find_or_prepare_insert_small_retain);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Return>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Return>>) -> PairNodeBase = Self::find_or_prepare_insert_small_return);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ReturnedValue>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ReturnedValue>>) -> PairNodeBase = Self::find_or_prepare_insert_small_returned_value);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<RootConstant>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<RootConstant>>) -> PairNodeBase = Self::find_or_prepare_insert_small_root_constant);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<SetContinuationPreservedEmbedderData>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<SetContinuationPreservedEmbedderData>>) -> PairNodeBase = Self::find_or_prepare_insert_small_set_continuation_preserved_embedder_data);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<SetKeyedGeneric>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<SetKeyedGeneric>>) -> PairNodeBase = Self::find_or_prepare_insert_small_set_keyed_generic);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<SetNamedGeneric>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<SetNamedGeneric>>) -> PairNodeBase = Self::find_or_prepare_insert_small_set_named_generic);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<SetPendingMessage>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<SetPendingMessage>>) -> PairNodeBase = Self::find_or_prepare_insert_small_set_pending_message);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<SetPrototypeHas>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<SetPrototypeHas>>) -> PairNodeBase = Self::find_or_prepare_insert_small_set_prototype_has);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<SmiConstant>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<SmiConstant>>) -> PairNodeBase = Self::find_or_prepare_insert_small_smi_constant);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<SmiToString>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<SmiToString>>) -> PairNodeBase = Self::find_or_prepare_insert_small_smi_to_string);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreContextSlotWithWriteBarrier>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreContextSlotWithWriteBarrier>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_context_slot_with_write_barrier);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreDoubleConstantTypedArrayElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreDoubleConstantTypedArrayElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_double_constant_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreDoubleDataViewElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreDoubleDataViewElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_double_data_view_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreDoubleTypedArrayElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreDoubleTypedArrayElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_double_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreFixedArrayElementNoWriteBarrier>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreFixedArrayElementNoWriteBarrier>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_fixed_array_element_no_write_barrier);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreFixedArrayElementWithWriteBarrier>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreFixedArrayElementWithWriteBarrier>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_fixed_array_element_with_write_barrier);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreFixedDoubleArrayElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreFixedDoubleArrayElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_fixed_double_array_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreFixedDoubleArrayHole>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreFixedDoubleArrayHole>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_fixed_double_array_hole);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreFixedHoleyDoubleArrayElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreFixedHoleyDoubleArrayElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_fixed_holey_double_array_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreFloat64ContextCell>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreFloat64ContextCell>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_float64_context_cell);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreGlobal>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreGlobal>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_global);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreInArrayLiteralGeneric>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreInArrayLiteralGeneric>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_in_array_literal_generic);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreInt32ContextCell>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreInt32ContextCell>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_int32_context_cell);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreInt32DataViewElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreInt32DataViewElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_int32_data_view_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreIntConstantTypedArrayElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreIntConstantTypedArrayElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_int_constant_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreIntTypedArrayElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreIntTypedArrayElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_int_typed_array_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreMap>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreMap>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_map);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreSmiContextCell>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreSmiContextCell>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_smi_context_cell);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreTaggedFieldNoWriteBarrier>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreTaggedFieldNoWriteBarrier>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_tagged_field_no_write_barrier);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreTaggedFieldWithWriteBarrier>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreTaggedFieldWithWriteBarrier>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_tagged_field_with_write_barrier);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StoreTrustedPointerFieldWithWriteBarrier>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StoreTrustedPointerFieldWithWriteBarrier>>) -> PairNodeBase = Self::find_or_prepare_insert_small_store_trusted_pointer_field_with_write_barrier);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StringAt>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StringAt>>) -> PairNodeBase = Self::find_or_prepare_insert_small_string_at);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StringConcat>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StringConcat>>) -> PairNodeBase = Self::find_or_prepare_insert_small_string_concat);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StringEqual>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StringEqual>>) -> PairNodeBase = Self::find_or_prepare_insert_small_string_equal);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StringIndexOf>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StringIndexOf>>) -> PairNodeBase = Self::find_or_prepare_insert_small_string_index_of);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StringLength>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StringLength>>) -> PairNodeBase = Self::find_or_prepare_insert_small_string_length);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StringLocaleCompareIntl>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StringLocaleCompareIntl>>) -> PairNodeBase = Self::find_or_prepare_insert_small_string_locale_compare_intl);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StringSlice>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StringSlice>>) -> PairNodeBase = Self::find_or_prepare_insert_small_string_slice);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<StringSubstring>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<StringSubstring>>) -> PairNodeBase = Self::find_or_prepare_insert_small_string_substring);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Switch>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Switch>>) -> PairNodeBase = Self::find_or_prepare_insert_small_switch);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TaggedCountLeadingZeros>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TaggedCountLeadingZeros>>) -> PairNodeBase = Self::find_or_prepare_insert_small_tagged_count_leading_zeros);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TaggedEqual>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TaggedEqual>>) -> PairNodeBase = Self::find_or_prepare_insert_small_tagged_equal);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TaggedIndexConstant>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TaggedIndexConstant>>) -> PairNodeBase = Self::find_or_prepare_insert_small_tagged_index_constant);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TaggedNotEqual>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TaggedNotEqual>>) -> PairNodeBase = Self::find_or_prepare_insert_small_tagged_not_equal);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TestInstanceOf>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TestInstanceOf>>) -> PairNodeBase = Self::find_or_prepare_insert_small_test_instance_of);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TestTypeOf>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TestTypeOf>>) -> PairNodeBase = Self::find_or_prepare_insert_small_test_type_of);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TestUndetectable>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TestUndetectable>>) -> PairNodeBase = Self::find_or_prepare_insert_small_test_undetectable);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Throw>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Throw>>) -> PairNodeBase = Self::find_or_prepare_insert_small_throw);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ThrowIfNotCallable>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ThrowIfNotCallable>>) -> PairNodeBase = Self::find_or_prepare_insert_small_throw_if_not_callable);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ThrowIfNotSuperConstructor>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ThrowIfNotSuperConstructor>>) -> PairNodeBase = Self::find_or_prepare_insert_small_throw_if_not_super_constructor);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ThrowReferenceErrorIfTdzHole>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ThrowReferenceErrorIfTdzHole>>) -> PairNodeBase = Self::find_or_prepare_insert_small_throw_reference_error_if_tdz_hole);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>>) -> PairNodeBase = Self::find_or_prepare_insert_small_throw_super_already_called_if_not_tdz_hole);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ThrowSuperNotCalledIfTdzHole>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ThrowSuperNotCalledIfTdzHole>>) -> PairNodeBase = Self::find_or_prepare_insert_small_throw_super_not_called_if_tdz_hole);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ToBoolean>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ToBoolean>>) -> PairNodeBase = Self::find_or_prepare_insert_small_to_boolean);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ToBooleanLogicalNot>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ToBooleanLogicalNot>>) -> PairNodeBase = Self::find_or_prepare_insert_small_to_boolean_logical_not);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ToName>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ToName>>) -> PairNodeBase = Self::find_or_prepare_insert_small_to_name);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ToNumberOrNumeric>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ToNumberOrNumeric>>) -> PairNodeBase = Self::find_or_prepare_insert_small_to_number_or_numeric);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ToObject>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ToObject>>) -> PairNodeBase = Self::find_or_prepare_insert_small_to_object);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<ToString>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<ToString>>) -> PairNodeBase = Self::find_or_prepare_insert_small_to_string);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TransitionAndStoreArrayElement>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TransitionAndStoreArrayElement>>) -> PairNodeBase = Self::find_or_prepare_insert_small_transition_and_store_array_element);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TransitionElementsKind>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TransitionElementsKind>>) -> PairNodeBase = Self::find_or_prepare_insert_small_transition_elements_kind);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TransitionElementsKindOrCheckMap>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TransitionElementsKindOrCheckMap>>) -> PairNodeBase = Self::find_or_prepare_insert_small_transition_elements_kind_or_check_map);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Trap>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Trap>>) -> PairNodeBase = Self::find_or_prepare_insert_small_trap);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TruncateCheckedNumberAsSafeIntToInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TruncateCheckedNumberAsSafeIntToInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_truncate_checked_number_as_safe_int_to_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TruncateCheckedNumberOrOddballToInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TruncateCheckedNumberOrOddballToInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_truncate_checked_number_or_oddball_to_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TruncateFloat64AsSafeIntToInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TruncateFloat64AsSafeIntToInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_truncate_float64_as_safe_int_to_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TruncateFloat64ToInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TruncateFloat64ToInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_truncate_float64_to_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TruncateHoleyFloat64AsSafeIntToInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TruncateHoleyFloat64AsSafeIntToInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_truncate_holey_float64_as_safe_int_to_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TruncateHoleyFloat64ToInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TruncateHoleyFloat64ToInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_truncate_holey_float64_to_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TruncateUint32ToInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TruncateUint32ToInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_truncate_uint32_to_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TruncateUnsafeNumberAsSafeIntToInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TruncateUnsafeNumberAsSafeIntToInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_truncate_unsafe_number_as_safe_int_to_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TruncateUnsafeNumberOrOddballToInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TruncateUnsafeNumberOrOddballToInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_truncate_unsafe_number_or_oddball_to_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TrustedConstant>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TrustedConstant>>) -> PairNodeBase = Self::find_or_prepare_insert_small_trusted_constant);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<TurbofanStaticAssert>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<TurbofanStaticAssert>>) -> PairNodeBase = Self::find_or_prepare_insert_small_turbofan_static_assert);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Uint32Constant>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Uint32Constant>>) -> PairNodeBase = Self::find_or_prepare_insert_small_uint32_constant);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Uint32ToNumber>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Uint32ToNumber>>) -> PairNodeBase = Self::find_or_prepare_insert_small_uint32_to_number);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<Uint32ToUint8Clamped>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Uint32ToUint8Clamped>>) -> PairNodeBase = Self::find_or_prepare_insert_small_uint32_to_uint8_clamped);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<UnsafeFloat64ToHoleyFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<UnsafeFloat64ToHoleyFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_unsafe_float64_to_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<UnsafeFloat64ToInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<UnsafeFloat64ToInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_unsafe_float64_to_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<UnsafeHoleyFloat64ToFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<UnsafeHoleyFloat64ToFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_unsafe_holey_float64_to_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<UnsafeHoleyFloat64ToInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<UnsafeHoleyFloat64ToInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_unsafe_holey_float64_to_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<UnsafeInt32ToUint32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<UnsafeInt32ToUint32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_unsafe_int32_to_uint32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<UnsafeNumberOrOddballToFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<UnsafeNumberOrOddballToFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_unsafe_number_or_oddball_to_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<UnsafeNumberOrOddballToHoleyFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<UnsafeNumberOrOddballToHoleyFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_unsafe_number_or_oddball_to_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<UnsafeNumberToFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<UnsafeNumberToFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_unsafe_number_to_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<UnsafeSmiTagFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<UnsafeSmiTagFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_unsafe_smi_tag_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<UnsafeSmiTagHoleyFloat64>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<UnsafeSmiTagHoleyFloat64>>) -> PairNodeBase = Self::find_or_prepare_insert_small_unsafe_smi_tag_holey_float64);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<UnsafeSmiTagInt32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<UnsafeSmiTagInt32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_unsafe_smi_tag_int32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<UnsafeSmiTagIntPtr>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<UnsafeSmiTagIntPtr>>) -> PairNodeBase = Self::find_or_prepare_insert_small_unsafe_smi_tag_int_ptr);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<UnsafeSmiTagUint32>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<UnsafeSmiTagUint32>>) -> PairNodeBase = Self::find_or_prepare_insert_small_unsafe_smi_tag_uint32);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<UnsafeSmiUntag>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<UnsafeSmiUntag>>) -> PairNodeBase = Self::find_or_prepare_insert_small_unsafe_smi_untag);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<UnwrapStringWrapper>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<UnwrapStringWrapper>>) -> PairNodeBase = Self::find_or_prepare_insert_small_unwrap_string_wrapper);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<UpdateJSArrayLength>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<UpdateJSArrayLength>>) -> PairNodeBase = Self::find_or_prepare_insert_small_update_js_array_length);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<VirtualObject>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<VirtualObject>>) -> PairNodeBase = Self::find_or_prepare_insert_small_virtual_object);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSnapshotTableSnapshot as FindOrPrepareInsertSmall<Ptr<WeakMapPrototypeGet>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<WeakMapPrototypeGet>>) -> PairNodeBase = Self::find_or_prepare_insert_small_weak_map_prototype_get);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetKey as FindOrPrepareInsertSmall<ObjectField, map_slot_type<ObjectField, Key>>: find_or_prepare_insert_small(&self, key: Ptr<ObjectField>) -> pair<Ptr<map_slot_type<ObjectField, Key>>, bool> = Self::find_or_prepare_insert_small_object_field);

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsertSmallI32<Ptr<Phi>, map_slot_type<Ptr<Phi>, T>>
    for raw_hash_set_2<FlatHashMapPolicy<Ptr<Phi>, T>>
where
    FlatHashMapPolicy<Ptr<Phi>, T>: Value,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(&self, key: Ptr<Ptr<Phi>>) -> pair<Ptr<map_slot_type<Ptr<Phi>, T>>, bool> {
        raw_hash_set_2::<FlatHashMapPolicy<Ptr<Phi>, T>>::find_or_prepare_insert_small_phi(self, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsertSmall<Ptr<Phi>, map_slot_type<Ptr<Phi>, T>>
    for raw_hash_set<
        FlatHashMapPolicy<Ptr<Phi>, T>,
        HashEqHash<Ptr<Phi>>,
        HashEqEq<Ptr<Phi>>,
        ZoneAllocator<pair<Ptr<Phi>, T>>,
    >
where
    Self: ToSlot<map_slot_type<Ptr<Phi>, T>>,
    FlatHashMapPolicy<Ptr<Phi>, T>: Value_2<HashEqHash<Ptr<Phi>>, HashEqEq<Ptr<Phi>>, ZoneAllocator<pair<Ptr<Phi>, T>>>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(&self, key: Ptr<Ptr<Phi>>) -> pair<Ptr<map_slot_type<Ptr<Phi>, T>>, bool> {
        raw_hash_set::<
            FlatHashMapPolicy<Ptr<Phi>, T>,
            HashEqHash<Ptr<Phi>>,
            HashEqEq<Ptr<Phi>>,
            ZoneAllocator<pair<Ptr<Phi>, T>>,
        >::find_or_prepare_insert_small_phi(self, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindOrPrepareInsertSmall<Ptr<ValueNode>, map_slot_type<Ptr<ValueNode>, T>>
    for raw_hash_set<
        FlatHashMapPolicy<Ptr<ValueNode>, T>,
        HashEqHash<Ptr<ValueNode>>,
        HashEqEq<Ptr<ValueNode>>,
        ZoneAllocator<pair<Ptr<ValueNode>, T>>,
    >
where
    Self: ToSlot<map_slot_type<Ptr<ValueNode>, T>>,
    FlatHashMapPolicy<Ptr<ValueNode>, T>:
        Value_2<HashEqHash<Ptr<ValueNode>>, HashEqEq<Ptr<ValueNode>>, ZoneAllocator<pair<Ptr<ValueNode>, T>>>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(
        &self,
        key: Ptr<Ptr<ValueNode>>,
    ) -> pair<Ptr<map_slot_type<Ptr<ValueNode>, T>>, bool> {
        raw_hash_set::<
            FlatHashMapPolicy<Ptr<ValueNode>, T>,
            HashEqHash<Ptr<ValueNode>>,
            HashEqEq<Ptr<ValueNode>>,
            ZoneAllocator<pair<Ptr<ValueNode>, T>>,
        >::find_or_prepare_insert_small_value_node(self, key)
    }
}

#[cfg(feature = "v8")]
rt::forward!(RawHashSetValueNodeValueNodeFlatHashMapPolicy as FindOrPrepareInsertSmall<Ptr<Phi>, map_slot_type<Ptr<ValueNode>, Ptr<ValueNode>>>: find_or_prepare_insert_small(&self, key: Ptr<Ptr<Phi>>) -> pair<Ptr<map_slot_type<Ptr<ValueNode>, Ptr<ValueNode>>>, bool> = Self::find_or_prepare_insert_small_phi);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<string>>> as FindOrPrepareInsertSmallString<string>: find_or_prepare_insert_small(&self, key: Ptr<DictionaryEntry<string>>) -> pair<Ptr<DictionaryEntry<string>>, bool> = Self::find_or_prepare_insert_small_string_dictionary_entry);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicyI32> as FindOrPrepareInsertSmallString<vector<i32, allocator<i32>>>: find_or_prepare_insert_small(&self, key: Ptr<DictionaryEntry<vector<i32, allocator<i32>>>>) -> PairI32VectorDictionaryEntryBool = Self::find_or_prepare_insert_small_i32_vector);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicyU8> as FindOrPrepareInsertSmallString<vector<u8, allocator<u8>>>: find_or_prepare_insert_small(&self, key: Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>) -> PairU8VectorDictionaryEntryBool = Self::find_or_prepare_insert_small_u8);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicyU16> as FindOrPrepareInsertSmallString<vector<u16, allocator<u16>>>: find_or_prepare_insert_small(&self, key: Ptr<DictionaryEntry<vector<u16, allocator<u16>>>>) -> PairU16DictionaryEntryBool = Self::find_or_prepare_insert_small_u16);

impl<K: Copy, T: Copy, Params0: Copy, Params1: Copy> FindOrPrepareInsertSmallDfaState<K, T>
    for raw_hash_set_2_2<FlatHashSetPolicy<T>, Params0, Params1>
where
    Self: FindOrPrepareInsertSooDfaState<K, T>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(&self, key: Ptr<K>) -> pair<Ptr<T>, bool> {
        raw_hash_set_2_2::<FlatHashSetPolicy<T>, Params0, Params1>::find_or_prepare_insert_small::<K>(self, key)
    }
}

impl<K: Copy, T: Copy, Policy: Copy> FindOrPrepareInsertSmallUsize<K, Ptr<T>> for RawHashSetHash<Policy, hash<K>>
where
    Self: FindOrPrepareInsertSooUsize<K, T>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_small(&self, key: Ptr<K>) -> pair<Ptr<Ptr<T>>, bool> {
        RawHashSetHash::<Policy, hash<K>>::find_or_prepare_insert_small::<T>(self, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Params0: Copy> FindOrPrepareInsertLarge<Ptr<T>, map_slot_type<Ptr<T>, U>>
    for RawHashSetHash<FlatHashMapPolicy<Ptr<T>, U>, Params0>
where
    HashElement<Params0, false, 8>: Call<Ptr<T>, Ptr<T>>,
    FlatHashMapPolicy<Ptr<T>, U>: Value_4<Params0>,
    HashEqEq<Ptr<T>>: CallWithValue<T, T, Ptr<T>>,
    FunctionRef<unsafe fn(usize, usize) -> usize>:
        function_ref::New<HashKey<Params0, Ptr<T>, false, 8>, HashKey<Params0, Ptr<T>, false, 8>>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_large(&self, key: Ptr<T>) -> pair<Ptr<map_slot_type<Ptr<T>, U>>, bool> {
        RawHashSetHash::<FlatHashMapPolicy<Ptr<T>, U>, Params0>::find_or_prepare_insert_large(self, key)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(RawHashSetUsize as FindOrPrepareInsertLarge<pair<usize, Ptr<Symbol>>, Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>>>: find_or_prepare_insert_large(&self, key: pair<usize, Ptr<Symbol>>) -> PairUsizePairPtr = Self::find_or_prepare_insert_large);

impl<T: Copy> InsertRange<__wrap_iter<Ptr<T>>> for raw_hash_set_2<FlatHashSetPolicy<T>>
where
    hash_policy_traits<FlatHashSetPolicy<T>>: Apply<
            Ptr<EmplaceDecomposable<Self>>,
            T,
            pair<raw_hash_set_iterator<FlatHashSetPolicy<T>, T>, bool>,
            EmplaceDecomposable<Self>,
            Ptr<T>,
            (),
        >,
{
    #[inline(always)]
    unsafe fn insert_range(&self, first: __wrap_iter<Ptr<T>>, last: __wrap_iter<Ptr<T>>) {
        raw_hash_set_2::<FlatHashSetPolicy<T>>::insert_range(self, first, last)
    }
}

#[cfg(feature = "redline")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<string_view>> as InsertRange<raw_hash_set_const_iterator<FlatHashSetPolicy<string_view>, string_view>>: insert_range(&self, first: raw_hash_set_const_iterator<FlatHashSetPolicy<string_view>, string_view>, last: raw_hash_set_const_iterator<FlatHashSetPolicy<string_view>, string_view>) = Self::insert_range_const_iterator);

pub trait FindOrPrepareInsertSmallI32<K, T>: Sized {
    unsafe fn find_or_prepare_insert_small(&self, key: Ptr<K>) -> pair<Ptr<T>, bool>;
}

pub trait FindOrPrepareInsertSmall<K, T>: Sized {
    unsafe fn find_or_prepare_insert_small(&self, key: Ptr<K>) -> pair<Ptr<T>, bool>;
}

pub trait FindOrPrepareInsertSmallUsize<K, T>: Sized {
    unsafe fn find_or_prepare_insert_small(&self, key: Ptr<K>) -> pair<Ptr<T>, bool>;
}

pub trait FindOrPrepareInsertSmallDfaState<K, T>: Sized {
    unsafe fn find_or_prepare_insert_small(&self, key: Ptr<K>) -> pair<Ptr<T>, bool>;
}

#[cfg(feature = "unittests")]
pub trait FindOrPrepareInsertSmallString<T>: Sized {
    unsafe fn find_or_prepare_insert_small(&self, key: Ptr<DictionaryEntry<T>>) -> pair<Ptr<DictionaryEntry<T>>, bool>;
}

pub trait FindOrPrepareInsertLarge<K, T>: Sized {
    unsafe fn find_or_prepare_insert_large(&self, key: K) -> pair<Ptr<T>, bool>;
}

#[cfg(feature = "v8")]
rt::forward!(RawHashSetI32 as raw_hash_map::FindOrPrepareInsert<Ptr<AstRawString>, map_slot_type<Ptr<AstRawString>, i32>, ()>: find_or_prepare_insert(&self, key: Ptr<Ptr<AstRawString>>) -> pair<Ptr<map_slot_type<Ptr<AstRawString>, i32>>, bool> = Self::find_or_prepare_insert::<Ptr<AstRawString>, map_slot_type<Ptr<AstRawString>, i32>, ()>);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetSourcePosition as raw_hash_map::FindOrPrepareInsert<Ptr<Instruction>, map_slot_type<Ptr<Instruction>, SourcePosition>, ()>: find_or_prepare_insert(&self, key: Ptr<Ptr<Instruction>>) -> pair<Ptr<map_slot_type<Ptr<Instruction>, SourcePosition>>, bool> = Self::find_or_prepare_insert::<Ptr<Instruction>, map_slot_type<Ptr<Instruction>, SourcePosition>, ()>);

#[cfg(feature = "v8")]
impl<T: Copy> raw_hash_map::FindOrPrepareInsert<Ptr<AllocateOp>, map_slot_type<Ptr<AllocateOp>, T>, ()>
    for raw_hash_set<
        FlatHashMapPolicy<Ptr<AllocateOp>, T>,
        HashEqHash<Ptr<AllocateOp>>,
        HashEqEq<Ptr<AllocateOp>>,
        ZoneAllocator<pair<Ptr<AllocateOp>, T>>,
    >
where
    Self: ToSlot<map_slot_type<Ptr<AllocateOp>, T>>,
    FlatHashMapPolicy<Ptr<AllocateOp>, T>:
        Value_2<HashEqHash<Ptr<AllocateOp>>, HashEqEq<Ptr<AllocateOp>>, ZoneAllocator<pair<Ptr<AllocateOp>, T>>>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(
        &self,
        key: Ptr<Ptr<AllocateOp>>,
    ) -> pair<Ptr<map_slot_type<Ptr<AllocateOp>, T>>, bool> {
        raw_hash_set::<
            FlatHashMapPolicy<Ptr<AllocateOp>, T>,
            HashEqHash<Ptr<AllocateOp>>,
            HashEqEq<Ptr<AllocateOp>>,
            ZoneAllocator<pair<Ptr<AllocateOp>, T>>,
        >::find_or_prepare_insert::<Ptr<AllocateOp>, map_slot_type<Ptr<AllocateOp>, T>, ()>(self, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> raw_hash_map::FindOrPrepareInsert<T, U, X>
    for raw_hash_set<V, Hash<T>, equal_to<T>, ZoneAllocator<W>>
where
    Self: FindOrPrepareInsertSmall<T, U> + ToSlot<U>,
    HashElement<Hash<T>, true, 0>: Call<T, T>,
    V: Value_2<Hash<T>, equal_to<T>, ZoneAllocator<W>> + Element<U, W>,
    hash_policy_traits<V>: Apply<Ptr<EqualElement<T, equal_to<T>>>, W, bool, EqualElement<T, equal_to<T>>, Ptr<W>, X>,
    FunctionRef<unsafe fn(usize, usize) -> usize>:
        function_ref::New<HashKey<Hash<T>, T, true, 0>, HashKey<Hash<T>, T, true, 0>>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(&self, key: Ptr<T>) -> pair<Ptr<U>, bool> {
        raw_hash_set::<V, Hash<T>, equal_to<T>, ZoneAllocator<W>>::find_or_prepare_insert::<T, U, X>(self, key)
    }
}

#[cfg(feature = "v8")]
rt::forward!(RawHashSetBlockPhis as raw_hash_map::FindOrPrepareInsert<Ptr<Block>, map_slot_type<Ptr<Block>, BlockPhis>, ()>: find_or_prepare_insert(&self, key: Ptr<Ptr<Block>>) -> pair<Ptr<map_slot_type<Ptr<Block>, BlockPhis>>, bool> = Self::find_or_prepare_insert::<Ptr<Block>, map_slot_type<Ptr<Block>, BlockPhis>, ()>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> raw_hash_map::FindOrPrepareInsert<Ptr<DeoptFrame>, T, ()>
    for raw_hash_set<U, HashEqHash<Ptr<DeoptFrame>>, HashEqEq<Ptr<DeoptFrame>>, ZoneAllocator<V>>
where
    Self: FindOrPrepareInsertSmall<Ptr<DeoptFrame>, T> + ToSlot<T>,
    U: Value_2<HashEqHash<Ptr<DeoptFrame>>, HashEqEq<Ptr<DeoptFrame>>, ZoneAllocator<V>> + Element<T, V>,
    hash_policy_traits<U>: Apply<
            Ptr<EqualElement<Ptr<DeoptFrame>, HashEqEq<Ptr<DeoptFrame>>>>,
            V,
            bool,
            EqualElement<Ptr<DeoptFrame>, HashEqEq<Ptr<DeoptFrame>>>,
            Ptr<V>,
            (),
        >,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(&self, key: Ptr<Ptr<DeoptFrame>>) -> pair<Ptr<T>, bool> {
        raw_hash_set::<U, HashEqHash<Ptr<DeoptFrame>>, HashEqEq<Ptr<DeoptFrame>>, ZoneAllocator<V>>::find_or_prepare_insert::<Ptr<DeoptFrame>, T, ()>(self, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> raw_hash_map::FindOrPrepareInsert<Ptr<InlinedAllocation>, map_slot_type<Ptr<InlinedAllocation>, T>, ()>
    for raw_hash_set<
        FlatHashMapPolicy<Ptr<InlinedAllocation>, T>,
        HashEqHash<Ptr<InlinedAllocation>>,
        HashEqEq<Ptr<InlinedAllocation>>,
        ZoneAllocator<pair<Ptr<InlinedAllocation>, T>>,
    >
where
    Self: ToSlot<map_slot_type<Ptr<InlinedAllocation>, T>>,
    FlatHashMapPolicy<Ptr<InlinedAllocation>, T>: Value_2<
            HashEqHash<Ptr<InlinedAllocation>>,
            HashEqEq<Ptr<InlinedAllocation>>,
            ZoneAllocator<pair<Ptr<InlinedAllocation>, T>>,
        >,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(
        &self,
        key: Ptr<Ptr<InlinedAllocation>>,
    ) -> pair<Ptr<map_slot_type<Ptr<InlinedAllocation>, T>>, bool> {
        raw_hash_set::<
            FlatHashMapPolicy<Ptr<InlinedAllocation>, T>,
            HashEqHash<Ptr<InlinedAllocation>>,
            HashEqEq<Ptr<InlinedAllocation>>,
            ZoneAllocator<pair<Ptr<InlinedAllocation>, T>>,
        >::find_or_prepare_insert::<Ptr<InlinedAllocation>, map_slot_type<Ptr<InlinedAllocation>, T>, ()>(
            self, key
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(RawHashSetValueNodeLoadTaggedField as raw_hash_map::FindOrPrepareInsert<Ptr<LoadTaggedField>, map_slot_type<Ptr<LoadTaggedField>, Ptr<ValueNode>>, ()>: find_or_prepare_insert(&self, key: Ptr<Ptr<LoadTaggedField>>) -> pair<Ptr<map_slot_type<Ptr<LoadTaggedField>, Ptr<ValueNode>>>, bool> = Self::find_or_prepare_insert::<Ptr<LoadTaggedField>, map_slot_type<Ptr<LoadTaggedField>, Ptr<ValueNode>>, ()>);

#[cfg(feature = "v8")]
impl<T: Copy>
    raw_hash_map::FindOrPrepareInsert<
        Ptr<T>,
        map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
        (),
    > for RawHashSetSnapshotTableSnapshot
where
    Self: FindOrPrepareInsertSmall<
            Ptr<T>,
            map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
        >,
    HashEqHash<Ptr<NodeBase>>: HashWithSeed_2<T, Ptr<T>>,
    HashEqEq<Ptr<NodeBase>>: CallWithValue<NodeBase, T, Ptr<T>>,
    FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<
            HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<T>, true, 0>,
            HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<T>, true, 0>,
        >,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(&self, key: Ptr<Ptr<T>>) -> PairNodeBase {
        RawHashSetSnapshotTableSnapshot::find_or_prepare_insert::<
            Ptr<T>,
            map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
            (),
        >(self, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> raw_hash_map::FindOrPrepareInsert<Ptr<Phi>, T, ()>
    for raw_hash_set<U, HashEqHash<Ptr<Phi>>, HashEqEq<Ptr<Phi>>, ZoneAllocator<V>>
where
    Self: FindOrPrepareInsertSmall<Ptr<Phi>, T> + ToSlot<T>,
    U: Value_2<HashEqHash<Ptr<Phi>>, HashEqEq<Ptr<Phi>>, ZoneAllocator<V>> + Element<T, V>,
    hash_policy_traits<U>: Apply<
            Ptr<EqualElement<Ptr<Phi>, HashEqEq<Ptr<Phi>>>>,
            V,
            bool,
            EqualElement<Ptr<Phi>, HashEqEq<Ptr<Phi>>>,
            Ptr<V>,
            (),
        >,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(&self, key: Ptr<Ptr<Phi>>) -> pair<Ptr<T>, bool> {
        raw_hash_set::<U, HashEqHash<Ptr<Phi>>, HashEqEq<Ptr<Phi>>, ZoneAllocator<V>>::find_or_prepare_insert::<
            Ptr<Phi>,
            T,
            (),
        >(self, key)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> raw_hash_map::FindOrPrepareInsert<Ptr<T>, U, ()>
    for raw_hash_set<V, HashEqHash<Ptr<ValueNode>>, HashEqEq<Ptr<ValueNode>>, ZoneAllocator<W>>
where
    Self: FindOrPrepareInsertSmall<Ptr<T>, U> + ToSlot<U>,
    HashEqHash<Ptr<ValueNode>>: HashWithSeed_2<T, Ptr<T>>,
    V: Value_2<HashEqHash<Ptr<ValueNode>>, HashEqEq<Ptr<ValueNode>>, ZoneAllocator<W>> + Element<U, W>,
    hash_policy_traits<V>: Apply<
            Ptr<EqualElement<Ptr<T>, HashEqEq<Ptr<ValueNode>>>>,
            W,
            bool,
            EqualElement<Ptr<T>, HashEqEq<Ptr<ValueNode>>>,
            Ptr<W>,
            (),
        >,
    FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<
            HashKey<HashEqHash<Ptr<ValueNode>>, Ptr<T>, true, 0>,
            HashKey<HashEqHash<Ptr<ValueNode>>, Ptr<T>, true, 0>,
        >,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(&self, key: Ptr<Ptr<T>>) -> pair<Ptr<U>, bool> {
        raw_hash_set::<V, HashEqHash<Ptr<ValueNode>>, HashEqEq<Ptr<ValueNode>>, ZoneAllocator<W>>::find_or_prepare_insert::<Ptr<T>, U, ()>(self, key)
    }
}

#[cfg(feature = "v8")]
rt::forward!(RawHashSetVirtualObject as raw_hash_map::FindOrPrepareInsert<Ptr<VirtualObject>, Ptr<VirtualObject>, ()>: find_or_prepare_insert(&self, key: Ptr<Ptr<VirtualObject>>) -> pair<Ptr<Ptr<VirtualObject>>, bool> = Self::find_or_prepare_insert::<Ptr<VirtualObject>, Ptr<VirtualObject>, ()>);

#[cfg(feature = "unittests")]
impl<T: Copy, Policy: Copy, U: Copy> FindOrPrepareInsert<string, T, U> for raw_hash_set_2<Policy>
where
    hash_policy_traits<Policy>: Apply<
            Ptr<EqualElement<string, StringEq, Ptr<string>>>,
            U,
            bool,
            EqualElement<string, StringEq, Ptr<string>>,
            Ptr<U>,
            (),
        >,
    Policy: Element<T, U> + Value,
    Self: EqualTo<string_view, T, string_view>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(&self, key: Ptr<string>) -> pair<Ptr<T>, bool> {
        raw_hash_set_2::<Policy>::find_or_prepare_insert_string::<T, U>(self, key)
    }
}

#[cfg(feature = "v8")]
impl<U: Copy, Policy: Copy, T: Copy> raw_hash_map::FindOrPrepareInsert<Ptr<BasicBlock>, U, ()>
    for raw_hash_set<Policy, HashEqHash<Ptr<BasicBlock>>, HashEqEq<Ptr<BasicBlock>>, ZoneAllocator<T>>
where
    Self: FindOrPrepareInsertSmall<Ptr<BasicBlock>, U> + ToSlot<U>,
    Policy: Value_2<HashEqHash<Ptr<BasicBlock>>, HashEqEq<Ptr<BasicBlock>>, ZoneAllocator<T>> + Element<U, T>,
    hash_policy_traits<Policy>: Apply<
            Ptr<EqualElement<Ptr<BasicBlock>, HashEqEq<Ptr<BasicBlock>>>>,
            T,
            bool,
            EqualElement<Ptr<BasicBlock>, HashEqEq<Ptr<BasicBlock>>>,
            Ptr<T>,
            (),
        >,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(&self, key: Ptr<Ptr<BasicBlock>>) -> pair<Ptr<U>, bool> {
        raw_hash_set::<Policy, HashEqHash<Ptr<BasicBlock>>, HashEqEq<Ptr<BasicBlock>>, ZoneAllocator<T>>::find_or_prepare_insert_basic_block::<U>(self, key)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> FindOrPrepareInsert<DictionaryEntry<T>, DictionaryEntry<T>, ()>
    for raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>>
where
    Self: FindOrPrepareInsertSmallString<T>,
    MixingHashState: HashWithSeedWithValue<Ptr<DictionaryEntry<T>>, DictionaryEntry<T>>,
    FlatHashSetPolicy<DictionaryEntry<T>>: Value,
    Ptr<DictionaryEntry<T>>: Eq<T>,
    FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<
            HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, Ptr<DictionaryEntry<T>>>,
            HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, Ptr<DictionaryEntry<T>>>,
        >,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(&self, key: Ptr<DictionaryEntry<T>>) -> pair<Ptr<DictionaryEntry<T>>, bool> {
        raw_hash_set_2::<FlatHashSetPolicy<DictionaryEntry<T>>>::find_or_prepare_insert_dictionary_entry(self, key)
    }
}

pub trait ConstructNodeBase<T, U, V, Args2, Args1>: Sized {
    unsafe fn construct(
        &self,
        slot: Ptr<map_slot_type<T, U>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<Args1>,
        args_3: Ptr<Args2>,
    );
}

pub trait Construct<T, Args1, Args0>: Sized {
    unsafe fn construct(&self, slot: Ptr<map_slot_type<Ptr<T>, Args1>>, args: Args0, args_2: Ptr<Args1>);
}

impl<T: Copy, U: Copy> UncheckedDeref<raw_hash_set_iterator<FlatHashMapPolicy<T, U>, map_slot_type<T, U>>, T, U>
    for raw_hash_set_2<FlatHashMapPolicy<T, U>>
{
    #[inline(always)]
    unsafe fn unchecked_deref(
        it: raw_hash_set_iterator<FlatHashMapPolicy<T, U>, map_slot_type<T, U>>,
    ) -> Ptr<pair<T, U>> {
        raw_hash_set_2::<FlatHashMapPolicy<T, U>>::unchecked_deref(it)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Params0: Copy, Params1: Copy>
    UncheckedDeref<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            Params0,
            Params1,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
        T,
        U,
    > for raw_hash_set<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>
{
    #[inline(always)]
    unsafe fn unchecked_deref(
        it: RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            Params0,
            Params1,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
    ) -> Ptr<pair<T, U>> {
        raw_hash_set::<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>::unchecked_deref(it)
    }
}

pub trait Control: Sized {
    unsafe fn control(&self) -> Ptr<ctrl_t>;
}

impl<T: Copy, U: Copy, Params0: Copy> Control for RawHashSetHash<FlatHashMapPolicy<Ptr<T>, U>, Params0> {
    #[inline(always)]
    unsafe fn control(&self) -> Ptr<ctrl_t> { RawHashSetHash::<FlatHashMapPolicy<Ptr<T>, U>, Params0>::control_2(self) }
}

#[cfg(feature = "torque_base")]
rt::forward!(RawHashSetUsize as Control: control(&self) -> Ptr<ctrl_t> = Self::control);
#[cfg(feature = "torque_base")]
rt::forward!(RawHashSetHash<NodeHashSetPolicy, hash<Item>> as Control: control(&self) -> Ptr<ctrl_t> = Self::control);

pub trait Destroy<T>: Sized {
    unsafe fn destroy(&self, slot: Ptr<T>);
}

#[cfg(feature = "v8")]
rt::forward!(RawHashSetBasePage as GetDestroySlotFn_3: get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> = Self::get_destroy_slot_fn);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<Ptr<DFAState>, i32>> as GetDestroySlotFn: get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> = Self::get_destroy_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetPhi as GetDestroySlotFn: get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> = Self::get_destroy_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBasicBlockZoneVector as GetDestroySlotFn_4: get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> = Self::get_destroy_slot_fn);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicy<usize, i32>> as GetDestroySlotFn: get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> = Self::get_destroy_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicyPooledVirtualMemory> as GetDestroySlotFn: get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> = Self::get_destroy_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashMapPolicyPooledPage> as GetDestroySlotFn: get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> = Self::get_destroy_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetHash<FlatHashMapPolicyTypedSlots, HashMutablePage> as GetDestroySlotFn_3: get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> = Self::get_destroy_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetHeapObject as GetDestroySlotFn_5: get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> = Self::get_destroy_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetRegister as GetDestroySlotFn_4: get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> = Self::get_destroy_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>> as GetDestroySlotFn: get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> = Self::get_destroy_slot_fn);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2_2<FlatHashSetPolicy<Ptr<DFAState>>, StateHash, StateEqual> as GetDestroySlotFn_5: get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> = Self::get_destroy_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetU32U32FlatHashSetPolicy as GetDestroySlotFn_2: get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> = Self::get_destroy_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<Ptr<NormalPage>>> as GetDestroySlotFn: get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> = Self::get_destroy_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetDeoptFrame as GetDestroySlotFn_2: get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> = Self::get_destroy_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetValueNodeValueNodeFlatHashSetPolicy as GetDestroySlotFn_2: get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> = Self::get_destroy_slot_fn);

pub trait HashOfBasePage<T, U, V, W>: Sized {
    unsafe fn hash_of(&self, slot: Ptr<T>) -> usize;
}

pub trait HashOf<T, U, V>: Sized {
    unsafe fn hash_of(&self, slot: Ptr<T>) -> usize;
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> GetDeallocBackingArrayFn for raw_hash_set_2<FlatHashMapPolicy<T, U>> {
    #[inline(always)]
    unsafe fn get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        raw_hash_set_2::<FlatHashMapPolicy<T, U>>::get_dealloc_backing_array_fn()
    }
}

#[cfg(feature = "v8")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<i32>> as GetDeallocBackingArrayFn: get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> = Self::get_dealloc_backing_array_fn);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<u32>> as GetDeallocBackingArrayFn: get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> = Self::get_dealloc_backing_array_fn);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<u8>> as GetDeallocBackingArrayFn: get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> = Self::get_dealloc_backing_array_fn_u8);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_set_2<FlatHashSetPolicy<u16>> as GetDeallocBackingArrayFn: get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> = Self::get_dealloc_backing_array_fn_u16);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetBasePage as GetDtorPolicy: get_dtor_policy() -> Ptr<DtorPolicy> = Self::get_dtor_policy_base_page);
#[cfg(feature = "v8")]
rt::forward!(RawHashSetHash<FlatHashMapPolicyTypedSlots, HashMutablePage> as GetDtorPolicy: get_dtor_policy() -> Ptr<DtorPolicy> = Self::get_dtor_policy);
#[cfg(feature = "torque_base")]
rt::forward!(RawHashSetUsize as GetDtorPolicy: get_dtor_policy() -> Ptr<DtorPolicy> = Self::get_dtor_policy);
#[cfg(feature = "torque_base")]
rt::forward!(RawHashSetHash<NodeHashSetPolicy, hash<Item>> as GetDtorPolicy: get_dtor_policy() -> Ptr<DtorPolicy> = Self::get_dtor_policy);

pub trait GetRef<SetType>: Sized {
    unsafe fn get_ref() -> Ptr<AllocPolicy>;
}

pub trait Value_2<Params0, Params1, Params2>: Sized {
    unsafe fn value() -> &'static rt::Const<PolicyFunctions>;
}

pub trait Value: Sized {
    unsafe fn value() -> &'static rt::Const<PolicyFunctions>;
}

pub trait Value_4<Params0>: Sized {
    unsafe fn value() -> &'static rt::Const<PolicyFunctions>;
}

pub trait Value_3<Params0, Params1>: Sized {
    unsafe fn value() -> &'static rt::Const<PolicyFunctions>;
}

#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicyBasicBlock as Value_2<Hash<pair<Ptr<ValueNode>, Ptr<ValueNode>>>, equal_to<pair<Ptr<ValueNode>, Ptr<ValueNode>>>, ZoneAllocator<PairValueNodePairConst>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_PAIR);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<HeapObjectHeader>, TraceDescriptor> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_FLAT_HASH_MAP_POLICY);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<Phi>, Ptr<ValueNode>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_PHI_FLAT_HASH_MAP_POLICY_2);
#[cfg(feature = "v8")]
rt::forward!(FlatHashSetPolicy<V<None_>> as Value_2<Hash<V<None_>>, equal_to<V<None_>>, ZoneAllocator<V<None_>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_NONE);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>> as Value_2<HashEqHash<Ptr<Phi>>, HashEqEq<Ptr<Phi>>, ZoneAllocatorPhi>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_PHI_FLAT_HASH_MAP_POLICY_HASH_EQ_HASH_2);
#[cfg(feature = "redline")]
rt::forward!(FlatHashMapPolicy<Ptr<Scope>, FlatHashSetStringView> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_SCOPE);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicyTypedSlots as Value_4<HashMutablePage>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_MUTABLE_PAGE);
#[cfg(feature = "unittests")]
rt::forward!(FlatHashMapPolicy<Ptr<DFAState>, i32> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_DFA_STATE_FLAT_HASH_MAP_POLICY);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_NODE_BASE);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<OpIndex, InstructionSelectorSum> as Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, InstructionSelectorSum>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_4);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<WasmCodePointer, u32> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_WASM_CODE_POINTER);
#[cfg(feature = "redline")]
rt::forward!(FlatHashSetPolicy<string_view> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_STRING_VIEW_FLAT_HASH_SET_POLICY);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<string, Ptr<HeapEntry>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_STRING);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_PHI_PAIR);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<OpIndex, BlockIndex> as Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, BlockIndex>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_2);
#[cfg(feature = "unittests")]
rt::forward!(FlatHashMapPolicy<usize, i32> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_USIZE);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<ValueNode>, Ptr<ValueNode>> as Value_2<HashEqHash<Ptr<ValueNode>>, HashEqEq<Ptr<ValueNode>>, ZoneAllocator<pair<Ptr<ValueNode>, Ptr<ValueNode>>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_FLAT_HASH_MAP_POLICY_2);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>> as Value_3<ObjectHasher, KeyEqualSafe>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<HeapObjectHeader>, WrapperInfo> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_FLAT_HASH_MAP_POLICY_3);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicyPhi as Value_2<HashEqHash<Ptr<BasicBlock>>, HashEqEq<Ptr<BasicBlock>>, ZoneAllocator<PairBasicBlock>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_4);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>> as Value_2<HashEqHash<Ptr<NodeBase>>, HashEqEq<Ptr<NodeBase>>, ZoneAllocatorNodeBase>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_NODE_BASE_HASH_EQ_HASH);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<OpIndex, SnapshotTableKey<bool, NoKeyData>> as Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocatorOpIndexBool>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_5);
#[cfg(feature = "v8")]
rt::forward!(FlatHashSetPolicy<TaggedUnion<UnionCppGCManagedBase>> as Value_3<ObjectHasher, KeyEqualSafe>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_JS_OBJECT);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<BasicBlock>, Ptr<BasicBlock>> as Value_2<HashEqHash<Ptr<BasicBlock>>, HashEqEq<Ptr<BasicBlock>>, ZoneAllocator<pair<Ptr<BasicBlock>, Ptr<BasicBlock>>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_2);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicyPooledPage as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_ISOLATE_FLAT_HASH_MAP_POLICY);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<i32, GapMoveTargets<XMMRegister>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_4);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<DeoptFrame>, pair<bytecode_register::Register, i32>> as Value_2<HashEqHash<Ptr<DeoptFrame>>, HashEqEq<Ptr<DeoptFrame>>, ZoneAllocatorDeoptFrame>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_DEOPT_FRAME_FLAT_HASH_MAP_POLICY);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyOpIndex> as Value_2<Hash<MemoryAddress>, equal_to<MemoryAddress>, ZoneAllocator<pair<MemoryAddress, SnapshotTableKeyOpIndex>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_MEMORY_ADDRESS);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<InlinedAllocation>, CandidateStatus> as Value_2<HashEqHash<Ptr<InlinedAllocation>>, HashEqEq<Ptr<InlinedAllocation>>, ZoneAllocator<pair<Ptr<InlinedAllocation>, CandidateStatus>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_INLINED_ALLOCATION_FLAT_HASH_MAP_POLICY_2);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<BasePage>, isize> as Value_4<hash<Ptr<BasePage>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_BASE_PAGE);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<OpIndex, ZoneVector<OpIndex>> as Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, ZoneVector<OpIndex>>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_3);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicyElidedStringPart as Value_2<Hash<V<String>>, equal_to<V<String>>, ZoneAllocator<PairStringV>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_STRING_V);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<i32, Ptr<HeapEntry>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<usize, Handle_2<HeapNumber>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::GET_POLICY_FUNCTIONS_VALUE_USIZE);
#[cfg(feature = "unittests")]
rt::forward!(FlatHashMapPolicy<i32, i32> as Value: value() -> &'static rt::Const<PolicyFunctions> = &crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicyPooledVirtualMemory as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_ISOLATE_FLAT_HASH_MAP_POLICY_2);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<OpIndex, Ptr<StringEscapeAnalysisReducerDeduplicator>> as Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, Ptr<StringEscapeAnalysisReducerDeduplicator>>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_8);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>> as Value_2<Hash<i32>, equal_to<i32>, ZoneAllocatorI32OpIndex>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_I32);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<Phi>, i32> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_PHI_FLAT_HASH_MAP_POLICY);
#[cfg(feature = "redline")]
rt::forward!(FlatHashMapPolicy<Ptr<Node>, Ptr<Node>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_NODE_FLAT_HASH_MAP_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(FlatHashSetPolicyU8 as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_U8_VECTOR);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<AllocateOp>, u32> as Value_2<HashEqHash<Ptr<AllocateOp>>, HashEqEq<Ptr<AllocateOp>>, ZoneAllocator<pair<Ptr<AllocateOp>, u32>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_ALLOCATE_OP);
#[cfg(feature = "unittests")]
rt::forward!(FlatHashMapPolicyASTNode as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_2);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability> as Value_2<Hash<pair<OpIndex, i32>>, equal_to<pair<OpIndex, i32>>, ZoneAllocatorOpIndexPair>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_PAIR);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<Instruction>, SourcePosition> as Value_2<HashEqHash<Ptr<Instruction>>, HashEqEq<Ptr<Instruction>>, ZoneAllocator<pair<Ptr<Instruction>, SourcePosition>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_INSTRUCTION);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<ValueNode>, isize> as Value_2<HashEqHash<Ptr<ValueNode>>, HashEqEq<Ptr<ValueNode>>, ZoneAllocator<pair<Ptr<ValueNode>, isize>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_FLAT_HASH_MAP_POLICY);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<i32, GapMoveTargetsRegister> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_3);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<OpIndex, BaseData> as Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, BaseData>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<AstRawString>, i32> as Value_2<HashEqHash<Ptr<AstRawString>>, HashEqEq<Ptr<AstRawString>>, ZoneAllocator<pair<Ptr<AstRawString>, i32>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_AST_RAW_STRING_FLAT_HASH_MAP_POLICY);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<ValueNode>, Ptr<BasicBlock>> as Value_2<HashEqHash<Ptr<ValueNode>>, HashEqEq<Ptr<ValueNode>>, ZoneAllocator<pair<Ptr<ValueNode>, Ptr<BasicBlock>>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_FLAT_HASH_MAP_POLICY_3);
#[cfg(feature = "unittests")]
rt::forward!(FlatHashMapPolicy<Ptr<Regexp>, i32> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_REGEXP);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<u32, u32> as Value_2<Hash<u32>, equal_to<u32>, ZoneAllocator<pair<u32, u32>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY_U32);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<u32, RegallocLoopInfo> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY_2);
#[cfg(feature = "unittests")]
rt::forward!(FlatHashSetPolicyI32 as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_I32_VECTOR);
#[cfg(feature = "unittests")]
rt::forward!(FlatHashSetPolicy<string> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_SET_POLICY);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<InlinedAllocation>, Ptr<BasicBlock>> as Value_2<HashEqHash<Ptr<InlinedAllocation>>, HashEqEq<Ptr<InlinedAllocation>>, ZoneAllocator<pair<Ptr<InlinedAllocation>, Ptr<BasicBlock>>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_INLINED_ALLOCATION_FLAT_HASH_MAP_POLICY);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<BasicBlock>, MaybeSnapshot<Ptr<ValueNode>, ObjectField>> as Value_2<HashEqHash<Ptr<BasicBlock>>, HashEqEq<Ptr<BasicBlock>>, ZoneAllocatorBasicBlock>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_FLAT_HASH_MAP_POLICY_3);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>> as Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocatorOpIndexMapMaskAndOr>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_6);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<i32, GapMoveTargets<Register>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_2);
#[cfg(feature = "unittests")]
rt::forward!(FlatHashMapPolicy<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_MAP_POLICY);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<Block>, BlockPhis> as Value_2<HashEqHash<Ptr<Block>>, HashEqEq<Ptr<Block>>, ZoneAllocator<pair<Ptr<Block>, BlockPhis>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_BLOCK);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<AllocateOp>, Ptr<AllocateOp>> as Value_2<HashEqHash<Ptr<AllocateOp>>, HashEqEq<Ptr<AllocateOp>>, ZoneAllocator<pair<Ptr<AllocateOp>, Ptr<AllocateOp>>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_ALLOCATE_OP_2);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<Phi>, Ptr<Phi>> as Value_2<HashEqHash<Ptr<Phi>>, HashEqEq<Ptr<Phi>>, ZoneAllocator<pair<Ptr<Phi>, Ptr<Phi>>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_PHI_FLAT_HASH_MAP_POLICY_HASH_EQ_HASH);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<ObjectField, Key> as Value_2<Hash<ObjectField>, equal_to<ObjectField>, ZoneAllocator<pair<ObjectField, Key>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_OBJECT_FIELD);
#[cfg(feature = "unittests")]
rt::forward!(FlatHashMapPolicy<SnapshotScopeId, Ptr<SnapshotSourceScopeData>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_SNAPSHOT_SCOPE_ID);
#[cfg(feature = "unittests")]
rt::forward!(FlatHashSetPolicyU16 as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_U16_VECTOR);
#[cfg(feature = "unittests")]
rt::forward!(FlatHashSetPolicy<DictionaryEntry<string>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_STRING_DICTIONARY_ENTRY);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<BlockIndex, OptionalVariable> as Value_2<Hash<BlockIndex>, equal_to<BlockIndex>, ZoneAllocator<pair<BlockIndex, OptionalVariable>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_BLOCK_INDEX);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<OpIndex, SnapshotTableKey<ValueType, NoKeyData>> as Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocatorOpIndexValueType>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_OP_INDEX_FLAT_HASH_MAP_POLICY_7);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<LoadTaggedField>, Ptr<ValueNode>> as Value_2<HashEqHash<Ptr<LoadTaggedField>>, HashEqEq<Ptr<LoadTaggedField>>, ZoneAllocator<pair<Ptr<LoadTaggedField>, Ptr<ValueNode>>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_LOAD_TAGGED_FIELD);
#[cfg(feature = "unittests")]
rt::forward!(FlatHashMapPolicyMoveOnlyAny as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_MAP_POLICY_2);
#[cfg(feature = "v8")]
rt::forward!(FlatHashSetPolicy<Tagged<String>> as Value_3<ObjectHasher, KeyEqualSafe>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_STRING_TAGGED);
#[cfg(feature = "redline")]
rt::forward!(FlatHashMapPolicy<string_view, Ptr<Binding>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_STRING_VIEW_FLAT_HASH_MAP_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(FlatHashMapPolicy<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_FAST_TYPE_ID_TYPE);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<u32, Ptr<HeapEntry>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_MAP_POLICY);
#[cfg(feature = "v8")]
rt::forward!(FlatHashMapPolicy<Ptr<HeapObjectHeader>, Ptr<HeapEntry>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_FLAT_HASH_MAP_POLICY_2);
#[cfg(feature = "redline")]
rt::forward!(FlatHashSetPolicy<Ptr<Binding>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_BINDING_2);
#[cfg(feature = "torque_base")]
rt::forward!(NodeHashMapPolicy as Value_4<hash<pair<usize, Ptr<Symbol>>>>: value() -> &'static rt::Const<PolicyFunctions> = &crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::GET_POLICY_FUNCTIONS_VALUE_USIZE);
#[cfg(feature = "v8")]
rt::forward!(FlatHashSetPolicy<Ptr<PackNode>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_PACK_NODE);
#[cfg(feature = "v8")]
rt::forward!(FlatHashSetPolicy<Ptr<AstRawString>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_AST_RAW_STRING_FLAT_HASH_SET_POLICY);
#[cfg(feature = "v8")]
rt::forward!(FlatHashSetPolicy<Ptr<Phi>> as Value_2<HashEqHash<Ptr<Phi>>, HashEqEq<Ptr<Phi>>, ZoneAllocator<Ptr<Phi>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_PHI_FLAT_HASH_SET_POLICY);
#[cfg(feature = "v8")]
rt::forward!(FlatHashSetPolicy<Ptr<BasicBlock>> as Value_2<HashEqHash<Ptr<BasicBlock>>, HashEqEq<Ptr<BasicBlock>>, ZoneAllocator<Ptr<BasicBlock>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_BASIC_BLOCK_FLAT_HASH_SET_POLICY);
#[cfg(feature = "v8")]
rt::forward!(FlatHashSetPolicy<Ptr<ValueNode>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_FLAT_HASH_SET_POLICY);
#[cfg(feature = "v8")]
rt::forward!(FlatHashSetPolicy<Ptr<ValueNode>> as Value_2<HashEqHash<Ptr<ValueNode>>, HashEqEq<Ptr<ValueNode>>, ZoneAllocator<Ptr<ValueNode>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_VALUE_NODE_FLAT_HASH_SET_POLICY_HASH_EQ_HASH);
#[cfg(feature = "v8")]
rt::forward!(FlatHashSetPolicy<Ptr<Isolate>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_ISOLATE_FLAT_HASH_SET_POLICY);
#[cfg(feature = "redline")]
rt::forward!(FlatHashSetPolicy<Ptr<Node>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_NODE_FLAT_HASH_SET_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(FlatHashSetPolicy<Ptr<Prefilter>> as Value_3<PrefilterHash, PrefilterEqual>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_PREFILTER);
#[cfg(feature = "v8")]
rt::forward!(FlatHashSetPolicy<Ptr<NormalPage>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_NORMAL_PAGE);
#[cfg(feature = "v8")]
rt::forward!(FlatHashSetPolicy<Ptr<DeoptFrame>> as Value_2<HashEqHash<Ptr<DeoptFrame>>, HashEqEq<Ptr<DeoptFrame>>, ZoneAllocator<Ptr<DeoptFrame>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_DEOPT_FRAME_FLAT_HASH_SET_POLICY);
#[cfg(feature = "torque_base")]
rt::forward!(NodeHashSetPolicy as Value_4<hash<Item>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_ITEM);
#[cfg(feature = "v8")]
rt::forward!(FlatHashSetPolicy<Ptr<VirtualObject>> as Value_2<HashEqHash<Ptr<VirtualObject>>, HashEqEq<Ptr<VirtualObject>>, ZoneAllocator<Ptr<VirtualObject>>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_VIRTUAL_OBJECT);
#[cfg(feature = "v8")]
rt::forward!(FlatHashSetPolicy<Ptr<InlinedAllocation>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_INLINED_ALLOCATION_FLAT_HASH_SET_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(FlatHashSetPolicy<Ptr<DFAState>> as Value_3<StateHash, StateEqual>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_DFA_STATE_FLAT_HASH_SET_POLICY);
#[cfg(feature = "v8")]
rt::forward!(FlatHashSetPolicy<Ptr<HeapObjectHeader>> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_HEAP_OBJECT_HEADER_FLAT_HASH_SET_POLICY_2);
#[cfg(feature = "v8")]
rt::forward!(FlatHashSetPolicy<i32> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_SET_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(FlatHashSetPolicy<u16> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_U16_FLAT_HASH_SET_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(FlatHashSetPolicy<u32> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_U32);
#[cfg(feature = "v8")]
rt::forward!(FlatHashSetPolicy<u32> as Value_2<Hash<u32>, equal_to<u32>, ZoneAllocator<u32>>: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_U32_FLAT_HASH_SET_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(FlatHashSetPolicy<u8> as Value: value() -> &'static rt::Const<PolicyFunctions> = &GET_POLICY_FUNCTIONS_VALUE_U8_FLAT_HASH_SET_POLICY);

/// Friend access for free functions in raw_hash_set.h.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashtableFreeFunctionsAccess {
    pub _empty: u8,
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
    *RANDOM_SEED_COUNTER.p().m() = (*RANDOM_SEED_COUNTER.p()).wrapping_add(increment);
    let value = *RANDOM_SEED_COUNTER.p();
    value ^ RANDOM_SEED_COUNTER.p().raw() as usize
}

rt::thread_local! { pub static RANDOM_SEED_COUNTER: usize; }

pub unsafe fn should_rehash_for_bug_detection(capacity: usize) -> bool {
    // Note: we can't use the abseil-random library because abseil-random
    // depends on swisstable. We want to return true with probability
    // `min(1, rehash_probability_constant() / capacity())`. In order to do this,
    // we probe based on a random hash and see if the offset is less than
    // rehash_probability_constant().
    probe(ProbeCapacity { capacity }, hash_of(Ptr::to(&mut random_seed()))).offset() < rehash_probability_constant()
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
pub unsafe fn slot_address(slot_array: Ptr<rt::c_void>, slot: usize, slot_size: usize) -> Ptr<rt::c_void> {
    slot_array.cast::<i8>().add(slot.wrapping_mul(slot_size)).cast()
}

/// Returns the address of the slot `i` iterations after `slot` assuming each
/// slot has the specified size.
#[inline]
pub unsafe fn next_slot(slot: Ptr<rt::c_void>, slot_size: usize, i: usize) -> Ptr<rt::c_void> {
    Ptr::new((slot.raw() as usize).wrapping_add(slot_size.wrapping_mul(i)) as *mut rt::c_void)
}

/// Returns the address of the slot just before `slot` assuming each slot has the
/// specified size.
#[inline]
pub unsafe fn prev_slot(slot: Ptr<rt::c_void>, slot_size: usize) -> Ptr<rt::c_void> {
    Ptr::new((slot.raw() as usize).wrapping_sub(slot_size) as *mut rt::c_void)
}

/// Returns next per-table seed.
/// Must be defined out-of-line to avoid MSVC error C2482 on some platforms,
/// which is caused by non-constexpr initialization.
pub unsafe fn next_hash_table_seed() -> u8 { random_seed() as u8 }

/// Returns a pointer to a generation to use for an empty hashtable.
pub unsafe fn empty_generation() -> Ptr<u8> {
    if swisstable_generations_enabled() {
        let num_empty_generations: usize = 1024;
        return EMPTY_GENERATIONS.p().cast::<u8>().add(random_seed() % num_empty_generations);
    }
    Ptr::null()
}

pub static EMPTY_GENERATIONS: rt::Const<[u8; 1024]> = rt::Const::new(rt::zeroed());

impl CommonFieldsGenerationInfoEnabled {
    /// Whether we should rehash on insert in order to detect bugs of using invalid
    /// references. We rehash on the first insertion after reserved_growth reaches
    /// 0 after a call to reserve. We also do a rehash with low probability
    /// whenever reserved_growth is zero.
    pub unsafe fn should_rehash_for_bug_detection_on_insert(&self, capacity: usize) -> bool {
        if self.reserved_growth == Self::RESERVED_GROWTH_JUST_RAN_OUT {
            return true;
        }
        if self.reserved_growth > 0 {
            return false;
        }
        should_rehash_for_bug_detection(capacity)
    }

    /// Similar to above, except that we don't depend on reserved_growth.
    pub unsafe fn should_rehash_for_bug_detection_on_move(&self, capacity: usize) -> bool {
        should_rehash_for_bug_detection(capacity)
    }
}

/// Probes an array of control bits using a probe sequence,
/// and returns the mask corresponding to the first group with a deleted or empty
/// slot.
#[inline]
pub unsafe fn probe_till_first_non_full_group(
    ctrl: Ptr<ctrl_t>,
    seq: Ptr<probe_seq>,
    capacity: usize,
) -> NonIterableBitMask<u32, 16> {
    loop {
        let g = GroupSse2Impl::new(ctrl.add((*seq).offset()));
        let mask = g.mask_empty_or_deleted();
        if mask.to_bool() {
            return mask;
        }
        seq.next();
    }
}

pub unsafe fn find_first_non_full_from_h1(cap: usize, ctrl: Ptr<ctrl_t>, h1: usize) -> FindInfo {
    let mut seq = probe_h1(ProbeCapacity { capacity: cap }, h1);
    if is_empty_or_deleted(*ctrl.add(seq.offset())) {
        // probe_length=
        return FindInfo { offset: seq.offset(), probe_length: 0 };
    }
    let mask = probe_till_first_non_full_group(ctrl, seq.p(), cap);
    FindInfo { offset: seq.offset_with_usize(mask.lowest_bit_set() as usize), probe_length: seq.index() }
}

/// Probes an array of control bits using a probe sequence derived from `hash`,
/// and returns the offset corresponding to the first deleted or empty slot.
///
/// Behavior when the entire table is full is undefined.
///
/// NOTE: this function must work with tables having both empty and deleted
/// slots in the same group. Such tables appear during `erase()`.
pub unsafe fn find_first_non_full(cap: usize, ctrl: Ptr<ctrl_t>, hash: usize) -> FindInfo {
    find_first_non_full_from_h1(cap, ctrl, hash)
}

/// Same as `find_first_non_full`, but returns the mask corresponding to the
/// first group with a deleted or empty slot.
pub unsafe fn find_first_non_full_group(
    common: CommonFields,
    hash: usize,
) -> pair<FindInfo, NonIterableBitMask<u32, 16>> {
    let mut seq = probe_common_fields(common, hash);
    let mask = probe_till_first_non_full_group(common.control(), seq.p(), common.capacity());
    pair::with_t1(FindInfo { offset: seq.offset(), probe_length: seq.index() }, mask)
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

pub unsafe fn iterate_over_full_slots_impl(
    c: CommonFields,
    slot_size: usize,
    cb: impl Fn(Ptr<ctrl_t>, Ptr<rt::c_void>) + Copy,
) {
    let cap = c.capacity();
    let mut ctrl = c.control();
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
        let begin = mask.begin();
        let end = mask.end();
        while ne_usize(begin, end) {
            let i = begin.deref();
            cb(ctrl.offset(i as isize), slot_address(slot, i as usize, slot_size));
            begin.inc();
        }
        return;
    }
    let mut remaining = c.size();
    while remaining != 0 {
        let range = GroupSse2Impl::new(ctrl).mask_full();
        let begin = range.begin();
        let end = range.end();
        while ne_u32(begin, end) {
            let i = begin.deref();
            cb(ctrl.offset(i as isize), slot_address(slot, i as usize, slot_size));
            remaining = remaining.wrapping_sub(1);
            begin.inc();
        }
        ctrl = ctrl.add(GroupSse2Impl::WIDTH);
        slot = next_slot(slot, slot_size, GroupSse2Impl::WIDTH);
    }
    // NOTE: erasure of the current element is allowed in callback for
    // absl::erase_if specialization. So we use `>=`.
}

pub unsafe fn iterate_over_full_slots_impl_fn(
    c: CommonFields,
    slot_size: usize,
    cb: FunctionRef<unsafe fn(usize, *const ctrl_t, *mut rt::c_void)>,
) {
    let cap = c.capacity();
    let mut ctrl = c.control();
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
        let begin = mask.begin();
        let end = mask.end();
        while ne_usize(begin, end) {
            let i = begin.deref();
            cb.call_ctrl_t(ctrl.offset(i as isize), slot_address(slot, i as usize, slot_size));
            begin.inc();
        }
        return;
    }
    let mut remaining = c.size();
    while remaining != 0 {
        let range = GroupSse2Impl::new(ctrl).mask_full();
        let begin = range.begin();
        let end = range.end();
        while ne_u32(begin, end) {
            let i = begin.deref();
            cb.call_ctrl_t(ctrl.offset(i as isize), slot_address(slot, i as usize, slot_size));
            remaining = remaining.wrapping_sub(1);
            begin.inc();
        }
        ctrl = ctrl.add(GroupSse2Impl::WIDTH);
        slot = next_slot(slot, slot_size, GroupSse2Impl::WIDTH);
    }
    // NOTE: erasure of the current element is allowed in callback for
    // absl::erase_if specialization. So we use `>=`.
}

impl CommonFields {
    pub unsafe fn assert_in_soo_mode_impl(&self) {}

    pub unsafe fn assert_not_debug_capacity_impl(&self) {
        let cap = self.maybe_invalid_capacity();
        if cap.is_destroyed() {
            let absl_raw_log_internal_basename =
                c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.cc".p().add(53);
            raw_log(
                log_severity::FATAL,
                absl_raw_log_internal_basename.raw(),
                297,
                c"Use of destroyed hash table.".as_ptr(),
            );
            rt::trap();
        }
        if swisstable_generations_enabled() && cap.is_moved_from() {
            if cap.is_self_moved_from() {
                // If this log triggers, then a hash table was move-assigned to itself
                // and then used again later without being reinitialized.
                let absl_raw_log_internal_basename =
                    c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.cc".p().add(53);
                raw_log(
                    log_severity::FATAL,
                    absl_raw_log_internal_basename.raw(),
                    303,
                    c"Use of self-move-assigned hash table.".as_ptr(),
                );
                rt::trap();
            }
            let absl_raw_log_internal_basename =
                c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.cc".p().add(53);
            raw_log(
                log_severity::FATAL,
                absl_raw_log_internal_basename.raw(),
                305,
                c"Use of moved-from hash table.".as_ptr(),
            );
            rt::trap();
        }
    }

    pub unsafe fn annotate_for_bug_detection_on_move_impl(&self, that: Ptr<Self>, policy: Ptr<PolicyFunctions>) {
        if !swisstable_generations_enabled() {
            return;
        }
        that.set_capacity(if self.p() == that {
            HashtableCapacity::create_self_moved_from()
        } else {
            HashtableCapacity::create_moved_from()
        });
        if !self.maybe_invalid_capacity().is_valid() || self.capacity() == policy.alloc_policy.soo_capacity() as usize {
            return;
        }
        if !self.empty() && self.should_rehash_for_bug_detection_on_move() {
            resize_allocated_table_with_seed_change(self.p(), policy, self.capacity());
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
pub unsafe fn convert_deleted_to_empty_and_full_to_deleted(ctrl: Ptr<ctrl_t>, capacity: usize) {
    let mut pos = ctrl;
    while pos < ctrl.add(capacity) {
        GroupSse2Impl::new(pos).convert_special_to_empty_and_full_to_deleted(pos);
        pos = pos.add(GroupSse2Impl::WIDTH);
    }
    // Copy the cloned ctrl bytes.
    rt::memcpy_inline(ctrl.add(capacity).add(1).cast::<rt::c_void>(), ctrl.cast::<rt::c_void>(), num_cloned_bytes());
    *ctrl.add(capacity).m() = ctrl_t_::SENTINEL;
}

/// Iterates over all full slots and calls `cb(const ctrl_t*, void*)`.
/// No insertion to the table is allowed during `cb` call.
/// Erasure is allowed only for the element passed to the callback.
/// The table must not be in SOO mode.
pub unsafe fn iterate_over_full_slots(
    c: Ptr<CommonFields>,
    slot_size: usize,
    cb: FunctionRef<unsafe fn(usize, *const ctrl_t, *mut rt::c_void)>,
) {
    iterate_over_full_slots_impl_fn(*c, slot_size, cb);
}

impl CommonFields {
    /// Initializes the GrowthInfo assuming we can grow `growth_left` elements
    /// and there are no DELETED slots in the table.
    pub unsafe fn init_growth_left_no_deleted(&self, growth_left: usize, capacity: usize) {
        if capacity <= GrowthInfoLowerBound::MAX_GROWTH_LEFT_LOWER_BOUND {
            self.inline_data.set_growth_info_lower_bound(GrowthInfoLowerBound::new(growth_left as u8));
        } else {
            let lower_bound = growth_left.min(GrowthInfoLowerBound::MAX_GROWTH_LEFT_LOWER_BOUND);
            self.inline_data.set_growth_info_lower_bound(GrowthInfoLowerBound::new(lower_bound as u8));
            self.set_growth_info_overflow(growth_left.wrapping_sub(lower_bound));
        }
    }

    /// The number of slots we can still fill without needing to rehash.
    /// Hot code paths should try to work with get_growth_left_lower_bound() instead.
    pub unsafe fn get_growth_left_total_slow(&self, capacity: usize) -> usize {
        let mut result = self.inline_data.growth_info_lower_bound().get_growth_left() as usize;
        if capacity > GrowthInfoLowerBound::MAX_GROWTH_LEFT_LOWER_BOUND {
            result = result.wrapping_add(self.get_overflow_growth_left());
        }
        result
    }

    /// Modifies the GrowthInfo to mark full element as empty.
    pub unsafe fn overwrite_full_as_empty(&self) {
        if (self.inline_data.growth_info_lower_bound().get_growth_left() as usize)
            < GrowthInfoLowerBound::MAX_GROWTH_LEFT_LOWER_BOUND
        {
            self.inline_data.overwrite_full_as_empty_in_lower_bound();
        } else {
            self.set_growth_info_overflow(self.get_overflow_growth_left().wrapping_add(1));
        }
    }

    /// Returns a GrowthInfoLowerBound object containing the information
    /// about minimum growth left.
    /// It guarantees that get_growth_left() will be > 0 if GetGrowthLeftTotal() > 0.
    /// It may optionally borrow some growth left from the full_growth_info.
    pub unsafe fn rebalance_growth_left_lower_bound(&self, capacity: usize) -> GrowthInfoLowerBound {
        let growth_left_lower_bound = self.get_growth_info_lower_bound();
        // For tables with deleted slots, we often call rebalance even if
        // we have growth left in the lower bound.
        if capacity <= GrowthInfoLowerBound::MAX_GROWTH_LEFT_LOWER_BOUND
            || growth_left_lower_bound.has_deleted_and_growth_left()
        {
            growth_left_lower_bound
        } else {
            self.rebalance_growth_left_lower_bound_large_capacity()
        }
    }

    #[inline(never)]
    pub unsafe fn rebalance_growth_left_lower_bound_large_capacity(&self) -> GrowthInfoLowerBound {
        let overflow_growth_left = self.get_overflow_growth_left();
        let lower_bound_growth_left = self.get_growth_left_lower_bound();
        let overflow_to_lower_bound_size = overflow_growth_left
            .min(GrowthInfoLowerBound::MAX_GROWTH_LEFT_LOWER_BOUND.wrapping_sub(lower_bound_growth_left));
        self.set_growth_info_overflow(overflow_growth_left.wrapping_sub(overflow_to_lower_bound_size));
        self.inline_data.increment_growth_info_lower_bound(overflow_to_lower_bound_size);
        let result = self.get_growth_info_lower_bound();
        result
    }

    pub unsafe fn infoz_from_control(&self, ctrl: Ptr<ctrl_t>) -> HashtablezInfoHandle {
        // growth_info is stored before control bytes.
        let mut res = rt::room!(HashtablezInfoHandle);
        let src = ctrl
            .cast::<i8>()
            .offset((metadata_before_control_size(/* has_infoz= */ true, self.capacity()) as isize).wrapping_neg())
            .cast::<rt::c_void>();
        rt::memcpy_inline(res.p().cast::<rt::c_void>(), src, size_of::<HashtablezInfoHandle>());
        res
    }

    pub unsafe fn infoz_ptr(&self) -> HashtablezInfoHandle { self.infoz_from_control(self.control()) }

    pub unsafe fn set_infoz(&self, mut infoz: HashtablezInfoHandle) {
        let dst = self
            .control()
            .cast::<i8>()
            .offset((metadata_before_control_size(/* has_infoz= */ true, self.capacity()) as isize).wrapping_neg())
            .cast::<rt::c_void>();
        rt::memcpy_inline(dst, infoz.p().cast::<rt::c_void>(), size_of::<HashtablezInfoHandle>());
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
    policy: Ptr<AllocPolicy>,
    common: Ptr<CommonFields>,
) -> Ptr<rt::c_void> {
    let custom = policy.cast::<CustomAllocPolicy>();
    Ptr::new(rt::known(custom.alloc_)(custom.get_char_alloc(common).raw(), alloc_size))
}

#[inline(never)]
#[cold]
pub unsafe fn custom_deallocate(
    backing_array: Ptr<rt::c_void>,
    alloc_size: usize,
    policy: Ptr<AllocPolicy>,
    common: Ptr<CommonFields>,
) {
    let custom = policy.cast::<CustomAllocPolicy>();
    rt::known(custom.dealloc)(custom.get_char_alloc(common).raw(), backing_array.raw(), alloc_size);
}

pub unsafe fn dealloc_backing_array_impl_with_capacity(
    c: Ptr<CommonFields>,
    policy: Ptr<AllocPolicy>,
    capacity: usize,
    ctrl: Ptr<ctrl_t>,
    slot_size: usize,
    has_infoz: bool,
    blocked_element_count: usize,
) {
    let layout = RawHashSetLayout::with_capacity(
        capacity,
        slot_size,
        policy.slot_align_mask as usize,
        has_infoz,
        blocked_element_count,
    );
    let backing_array = ctrl.offset((layout.control_offset() as isize).wrapping_neg()).cast::<rt::c_void>();
    let alloc_size = layout.alloc_size();
    // Unpoison before returning the memory to the allocator.
    if !policy.is_custom_alloc() {
        deallocate_backing_array::<AlignedType<8>>(c.cast(), backing_array, alloc_size);
    } else {
        custom_deallocate(backing_array, alloc_size, policy, c);
    }
}

pub unsafe fn dealloc_backing_array_impl(c: Ptr<CommonFields>, policy: Ptr<AllocPolicy>) {
    dealloc_backing_array_impl_with_capacity(
        c,
        policy,
        c.capacity(),
        c.control(),
        policy.slot_size as usize,
        c.has_infoz(),
        c.blocked_element_count(),
    );
}

/// Deallocates the backing array and unregister infoz if necessary.
/// REQUIRES: c.capacity > raw_hash_set::default_capacity().
pub unsafe fn unregister_and_dealloc_backing_array(
    c: Ptr<CommonFields>,
    policy: Ptr<DtorPolicy>,
    dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
    alloc_: Ptr<rt::c_void>,
) {
    Ptr::to(&mut c.infoz()).unregister();
    // Read `c.capacity()` after `unregister()` so `inline_data` does not need
    // to be spilled across the cold `unsample_slow` call (it is reloaded afterward
    // for `has_infoz()` and `blocked_element_count()` anyway).
    let layout = RawHashSetLayout::with_capacity(
        c.capacity(),
        policy.slot_size as usize,
        policy.slot_align_mask as usize,
        c.has_infoz(),
        c.blocked_element_count(),
    );
    let backing_array = c.control().offset((layout.control_offset() as isize).wrapping_neg()).cast::<rt::c_void>();
    // Unpoison before returning the memory to the allocator.
    rt::known(dealloc)(alloc_.raw(), backing_array.raw(), layout.alloc_size());
}

pub unsafe fn reset_growth_left(capacity: usize, occupied_elements: usize, common: Ptr<CommonFields>) {
    common.init_growth_left_no_deleted(capacity_to_growth(capacity).wrapping_sub(occupied_elements), capacity);
}

/// Finds guaranteed to exists empty slot from the given position.
/// NOTE: this function is almost never triggered inside of the
/// DropDeletesWithoutResize, so we keep it simple.
/// The table is rather sparse, so empty slot will be found very quickly.
pub unsafe fn find_empty_slot(start: usize, end: usize, ctrl: Ptr<ctrl_t>) -> usize {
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
pub unsafe fn find_first_full_slot(start: usize, end: usize, ctrl: Ptr<ctrl_t>) -> usize {
    for i in start..end {
        if is_full(*ctrl.add(i)) {
            return i;
        }
    }
    rt::trap();
}

pub unsafe fn prepare_insert_common(common: Ptr<CommonFields>) { common.increment_size(); }

/// Sets sanitizer poisoning for slot corresponding to control byte being set.
#[inline]
pub unsafe fn do_sanitize_on_set_ctrl(c: CommonFields, i: usize, h: ctrl_t, slot_size: usize) {
    let cap = c.capacity();
    c.slot_array(cap).cast::<i8>().add(i.wrapping_mul(slot_size));
    is_full(h);
}

/// Sets `ctrl[i]` to `h`.
///
/// Unlike setting it directly, this function will perform bounds checks and
/// mirror the value to the cloned tail if necessary.
#[inline]
pub unsafe fn set_ctrl_no_sanitize_impl(cap: usize, ctrl: Ptr<ctrl_t>, i: usize, h: ctrl_t) {
    // Select the base pointer rather than the index so `ctrl + cap + 1` does not
    // depend on `i`. When inlined, it can reuse `ctrl + cap` from `slot_array`
    // and be hoisted out of loops.
    let cloned_ctrl_base: Ptr<ctrl_t> = if i < num_cloned_bytes() { ctrl.add(cap).add(1) } else { ctrl };
    *ctrl.add(i).m() = h;
    *cloned_ctrl_base.add(i).m() = h;
}

#[inline]
pub unsafe fn set_ctrl(c: CommonFields, cap: usize, ctrl: Ptr<ctrl_t>, i: usize, h: ctrl_t, slot_size: usize) {
    do_sanitize_on_set_ctrl(c, i, h, slot_size);
    set_ctrl_no_sanitize_impl(cap, ctrl, i, h);
}

#[inline]
pub unsafe fn set_ctrl_u8(c: CommonFields, cap: usize, ctrl: Ptr<ctrl_t>, i: usize, h: u8, slot_size: usize) {
    set_ctrl(c, cap, ctrl, i, h as ctrl_t, slot_size);
}

/// Sets `ctrl[i]` to `ctrl_t::kSentinel`.
///
/// Unlike setting it directly, this function will perform bounds checks and
/// mirror the value to the cloned tail if necessary.
#[inline]
pub unsafe fn block_ctrl(cap: usize, ctrl: Ptr<ctrl_t>, i: usize) {
    set_ctrl_no_sanitize_impl(cap, ctrl, i, ctrl_t_::SENTINEL);
}

/// Like set_ctrl, but in a single group table, we can save some operations when
/// setting the cloned control byte.
#[inline]
pub unsafe fn set_ctrl_in_single_group_table(
    c: CommonFields,
    cap: usize,
    ctrl: Ptr<ctrl_t>,
    i: usize,
    h: ctrl_t,
    slot_size: usize,
) {
    do_sanitize_on_set_ctrl(c, i, h, slot_size);
    *ctrl.add(i).m() = h;
    *ctrl.add(i.wrapping_add(cap).wrapping_add(1)).m() = h;
}

/// Overload for setting to an occupied `h2_t` rather than a special `ctrl_t`.
#[inline]
pub unsafe fn set_ctrl_in_single_group_table_u8(
    c: CommonFields,
    cap: usize,
    ctrl: Ptr<ctrl_t>,
    i: usize,
    h: u8,
    slot_size: usize,
) {
    set_ctrl_in_single_group_table(c, cap, ctrl, i, h as ctrl_t, slot_size);
}

pub unsafe fn block_control_bytes(capacity: usize, ctrl: Ptr<ctrl_t>, mut blocked_element_count: usize) {
    while blocked_element_count > 0 {
        block_ctrl(capacity, ctrl, capacity.wrapping_sub(blocked_element_count));
        blocked_element_count -= 1;
    }
}

pub unsafe fn drop_deletes_without_resize_and_prepare_insert(
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    new_hash: usize,
    capacity: usize,
) -> Ptr<rt::c_void> {
    let set = common.cast::<rt::c_void>();
    let ctrl = common.control();
    let slot_array = common.slot_array(capacity);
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
    let blocked_element_count = common.blocked_element_count();
    convert_deleted_to_empty_and_full_to_deleted(ctrl, capacity);
    block_control_bytes(capacity, ctrl, blocked_element_count);
    let hash_fn = policy.hash_fn(common);
    let hasher = policy.hash_slot;
    let transfer_n = policy.transfer_n;
    let slot_size = policy.slot_size as usize;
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
            let hash: usize = rt::known(hasher)(hash_fn.raw(), slot_ptr.raw(), common.seed().seed());
            let target = find_first_non_full(capacity, ctrl, hash);
            let new_i = target.offset;
            total_probe_length = total_probe_length.wrapping_add(target.probe_length);
            // Verify if the old and new i fall within the same group wrt the hash.
            // If they do, we don't need to move the object as it falls already in the
            // best probe we can.
            let probe_offset = probe(ProbeCapacity { capacity }, hash).offset();
            let h2 = self::h2(hash);
            let probe_index = move |pos: usize| (pos.wrapping_sub(probe_offset) & capacity) / GroupSse2Impl::WIDTH;
            // Element doesn't move.
            if probe_index(new_i) == probe_index(i) {
                set_ctrl_u8(*common, capacity, ctrl, i, h2, slot_size);
                break 'next;
            }
            let new_slot_ptr = slot_address(slot_array, new_i, slot_size);
            if is_empty(*ctrl.add(new_i)) {
                // Transfer element to the empty spot.
                // set_ctrl poisons/unpoisons the slots so we have to call it at the
                // right time.
                set_ctrl_u8(*common, capacity, ctrl, new_i, h2, slot_size);
                rt::known(transfer_n)(set.raw(), new_slot_ptr.raw(), slot_ptr.raw(), 1);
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
                rt::known(transfer_n)(set.raw(), tmp_space.raw(), new_slot_ptr.raw(), 1);
                rt::known(transfer_n)(set.raw(), new_slot_ptr.raw(), slot_ptr.raw(), 1);
                rt::known(transfer_n)(set.raw(), slot_ptr.raw(), tmp_space.raw(), 1);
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
    reset_growth_left(capacity, common.size().wrapping_add(blocked_element_count), common);
    let find_info = find_first_non_full(capacity, ctrl, new_hash);
    set_ctrl_u8(*common, capacity, ctrl, find_info.offset, self::h2(new_hash), slot_size);
    Ptr::to(&mut common.infoz()).record_insert_miss(new_hash, find_info.probe_length);
    Ptr::to(&mut common.infoz()).record_rehash(total_probe_length);
    slot_address(slot_array, find_info.offset, slot_size)
}

pub unsafe fn was_never_full(capacity: usize, ctrl: Ptr<ctrl_t>, index: usize) -> bool {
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
    ctrl: Ptr<ctrl_t>,
    slot_array: Ptr<rt::c_void>,
    slot_size: usize,
    blocked_element_count: usize,
) {
    if capacity <= TWO_GROUP_CAPACITY {
        if is_small_capacity(capacity) {
            return;
        }
        rt::memset_inline(ctrl.cast::<rt::c_void>(), ctrl_t_::EMPTY as i32, GroupSse2Impl::WIDTH);
        rt::memset_inline(ctrl.add(capacity).cast::<rt::c_void>(), ctrl_t_::EMPTY as i32, GroupSse2Impl::WIDTH);
        if capacity == TWO_GROUP_CAPACITY {
            rt::memset_inline(
                ctrl.add(GroupSse2Impl::WIDTH).cast::<rt::c_void>(),
                ctrl_t_::EMPTY as i32,
                GroupSse2Impl::WIDTH,
            );
        }
    } else {
        rt::memset(
            ctrl.cast::<rt::c_void>(),
            ctrl_t_::EMPTY as i32,
            capacity.wrapping_add(1).wrapping_add(num_cloned_bytes()),
        );
    }
    *ctrl.add(capacity).m() = ctrl_t_::SENTINEL;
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
    new_ctrl: Ptr<ctrl_t>,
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
    rt::memset_inline(new_ctrl.add(NEW_CAPACITY).cast::<rt::c_void>(), ctrl_t_::EMPTY as i32, GroupSse2Impl::WIDTH);
    // Overwrite the first 8 bytes with first_ctrl_bytes.
    store64(new_ctrl.cast(), first_ctrl_bytes);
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
pub unsafe fn clear_backing_array_no_reuse(c: Ptr<CommonFields>, policy: Ptr<AllocPolicy>) {
    // We need to record infoz before calling dealloc, which will unregister
    // infoz. Check `is_sampled()` once so `c.infoz()` is not re-evaluated before
    // each cold Hashtablez call.
    let infoz = c.infoz();
    infoz.is_sampled();
    dealloc_backing_array_impl(c, policy);
    *c.m() = if policy.soo_enabled {
        CommonFields::new(soo_tag_t { _empty: 0 })
    } else {
        CommonFields::from_non_soo_tag_t(non_soo_tag_t { _empty: 0 })
    };
}

pub unsafe fn single_slot_address_no_soo_enabled(c: Ptr<CommonFields>) -> Ptr<rt::c_void> { c.single_non_soo_slot() }

pub unsafe fn single_slot_address_soo_enabled(c: Ptr<CommonFields>) -> Ptr<rt::c_void> { c.soo_data_mut() }

rt::forward!(Ptr<CommonFields> as SingleSlotAddress<false>: single_slot_address(c: Self) -> Ptr<rt::c_void> = single_slot_address_no_soo_enabled);
rt::forward!(Ptr<CommonFields> as SingleSlotAddress<true>: single_slot_address(c: Self) -> Ptr<rt::c_void> = single_slot_address_soo_enabled);

pub unsafe fn decrement_small_size_no_soo_enabled(c: Ptr<CommonFields>) { c.decrement_size(); }

pub unsafe fn decrement_small_size_soo_enabled(c: Ptr<CommonFields>) { c.set_empty_soo(); }

rt::forward!(Ptr<CommonFields> as DecrementSmallSize<false>: decrement_small_size(c: Self) = decrement_small_size_no_soo_enabled);
rt::forward!(Ptr<CommonFields> as DecrementSmallSize<true>: decrement_small_size(c: Self) = decrement_small_size_soo_enabled);

pub unsafe fn destruct_soo(
    c: Ptr<CommonFields>,
    policy: Ptr<DtorPolicy>,
    dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
    alloc_: Ptr<rt::c_void>,
) {
    if c.is_small() {
        rt::known(policy.destroy_slot)(c.raw() as *mut rt::c_void, c.soo_data_mut().raw());
        return;
    }
    if policy.destroy_slot.is_some() {
        destroy_slots(c, policy.slot_size as usize, policy.destroy_slot);
    }
    unregister_and_dealloc_backing_array(c, policy, dealloc, alloc_);
}

pub unsafe fn destruct_non_soo(
    c: Ptr<CommonFields>,
    policy: Ptr<DtorPolicy>,
    dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
    alloc_: Ptr<rt::c_void>,
) {
    if policy.destroy_slot.is_some() {
        if c.is_small() {
            if !c.empty_when_small() {
                const { assert!(MAX_SMALL_CAPACITY == 1) };
                rt::known(policy.destroy_slot)(c.raw() as *mut rt::c_void, c.single_non_soo_slot().raw());
            }
        } else {
            destroy_slots(c, policy.slot_size as usize, policy.destroy_slot);
        }
    }
    unregister_and_dealloc_backing_array(c, policy, dealloc, alloc_);
}

/// Type-erased versions of raw_hash_set::erase_meta_only{small,large}.
pub unsafe fn erase_meta_only_small(c: Ptr<CommonFields>, soo_enabled: bool, slot_size: usize) {
    if soo_enabled {
        c.set_empty_soo();
        return;
    }
    c.decrement_size();
    Ptr::to(&mut c.infoz()).record_erase();
}

pub unsafe fn erase_meta_only_large(c: Ptr<CommonFields>, index: usize, slot_size: usize) {
    c.decrement_size();
    Ptr::to(&mut c.infoz()).record_erase();
    let cap = c.capacity();
    let ctrl = c.control();
    if was_never_full(cap, ctrl, index) {
        set_ctrl(*c, cap, ctrl, index, ctrl_t_::EMPTY, slot_size);
        c.overwrite_full_as_empty();
        return;
    }
    c.overwrite_full_as_deleted();
    set_ctrl(*c, cap, ctrl, index, ctrl_t_::DELETED, slot_size);
}

/// Clears the backing array, either modifying it in place, or creating a new one
/// based on the value of "reuse". REQUIRES: c.capacity > MaxSmallCapacity().
pub unsafe fn clear_backing_array(c: Ptr<CommonFields>, policy: Ptr<AllocPolicy>, reuse: bool) {
    if reuse {
        let blocked_element_count = c.blocked_element_count();
        c.set_size_to_zero();
        let cap = c.capacity();
        let ctrl = c.control();
        let slot_array = c.slot_array(cap);
        reset_ctrl(cap, ctrl, slot_array, policy.slot_size as usize, blocked_element_count);
        reset_growth_left(cap, blocked_element_count, c);
        Ptr::to(&mut c.infoz()).record_storage_changed(0, c.capacity());
    } else {
        clear_backing_array_no_reuse(c, policy);
    }
}

/// Destroys all full slots in the backing array.
/// REQUIRES: !is_small(c.capacity()).
/// REQUIRES: destroy_slot != nullptr.
#[inline(never)]
pub unsafe fn destroy_slots(
    c: Ptr<CommonFields>,
    slot_size: usize,
    destroy_slot: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)>,
) {
    let destroy_slot_wrapper = move |_: Ptr<ctrl_t>, slot: Ptr<rt::c_void>| {
        rt::known(destroy_slot)(c.raw() as *mut rt::c_void, slot.raw());
    };
    iterate_over_full_slots_impl(*c, slot_size, destroy_slot_wrapper);
}

pub trait SingleSlotAddress<const SOO_ENABLED: bool>: Sized {
    unsafe fn single_slot_address(c: Ptr<CommonFields>) -> Ptr<rt::c_void>;
}

pub trait DecrementSmallSize<const SOO_ENABLED: bool>: Sized {
    unsafe fn decrement_small_size(c: Ptr<CommonFields>);
}

/// Type erased version of raw_hash_set::clear.
pub unsafe fn clear<const SOO_ENABLED: bool>(
    c: Ptr<CommonFields>,
    policy: Ptr<AllocPolicy>,
    destroy_slot: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)>,
) where
    Ptr<CommonFields>: SingleSlotAddress<SOO_ENABLED> + DecrementSmallSize<SOO_ENABLED>,
{
    if swisstable_generations_enabled() && c.maybe_invalid_capacity().is_moved_from() {
        c.set_capacity_usize(policy.soo_capacity() as usize);
    }
    let cap = c.capacity();
    if c.is_small() {
        // In the small case, we keep the backing array allocation because the
        // memory overhead is small compared to the potential benefits of reuse.
        if !c.empty_when_small() {
            if destroy_slot.is_some() {
                rt::known(destroy_slot)(
                    c.raw() as *mut rt::c_void,
                    <Ptr<CommonFields> as SingleSlotAddress<SOO_ENABLED>>::single_slot_address(c).raw(),
                );
            }
            <Ptr<CommonFields> as DecrementSmallSize<SOO_ENABLED>>::decrement_small_size(c);
            Ptr::to(&mut c.infoz()).record_storage_changed(0, cap);
        }
    } else {
        if destroy_slot.is_some() {
            destroy_slots(c, policy.slot_size as usize, destroy_slot);
        }
        // Iterating over this container is O(bucket_count()). When bucket_count()
        // is much greater than size(), iteration becomes prohibitively expensive.
        clear_backing_array_no_reuse(c, policy);
    }
}

/// Destructs all elements and deallocates the backing array tables.
/// For kSooEnabled = true:
/// REQUIRES: !c.is_small || !c.empty()
/// REQUIRES: !c.is_small || policy.destroy_slot != nullptr
/// For kSooEnabled = false:
/// REQUIRES: c.capacity > 0.
pub unsafe fn destruct_with_dealloc_and_alloc_no_soo_enabled(
    c: Ptr<CommonFields>,
    policy: Ptr<DtorPolicy>,
    dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
    alloc_: Ptr<rt::c_void>,
) {
    destruct_non_soo(c, policy, dealloc, alloc_);
}

pub unsafe fn destruct_with_dealloc_and_alloc_soo_enabled(
    c: Ptr<CommonFields>,
    policy: Ptr<DtorPolicy>,
    dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
    alloc_: Ptr<rt::c_void>,
) {
    destruct_soo(c, policy, dealloc, alloc_);
}

rt::forward!(Ptr<CommonFields> as Destruct<false>: destruct(c: Self, policy: Ptr<DtorPolicy>, dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>, alloc_: Ptr<rt::c_void>) = destruct_with_dealloc_and_alloc_no_soo_enabled);
rt::forward!(Ptr<CommonFields> as Destruct<true>: destruct(c: Self, policy: Ptr<DtorPolicy>, dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>, alloc_: Ptr<rt::c_void>) = destruct_with_dealloc_and_alloc_soo_enabled);

pub trait Destruct<const SOO_ENABLED: bool>: Sized {
    unsafe fn destruct(
        c: Ptr<CommonFields>,
        policy: Ptr<DtorPolicy>,
        dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
        alloc_: Ptr<rt::c_void>,
    );
}

/// REQUIRES: std::is_empty_v<Alloc>
pub unsafe fn destruct_with_dealloc<const SOO_ENABLED: bool>(
    c: Ptr<CommonFields>,
    policy: Ptr<DtorPolicy>,
    dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
) where
    Ptr<CommonFields>: Destruct<SOO_ENABLED>,
{
    <Ptr<CommonFields> as Destruct<SOO_ENABLED>>::destruct(c, policy, dealloc, /* alloc= */ c.cast());
}

/// REQUIRES: std::is_empty_v<Alloc> && dealloc == STANDARD_DEALLOC_BACKING_ARRAY_FN
pub unsafe fn destruct<const SOO_ENABLED: bool>(c: Ptr<CommonFields>, policy: Ptr<DtorPolicy>)
where
    Ptr<CommonFields>: Destruct<SOO_ENABLED>,
{
    destruct_with_dealloc::<SOO_ENABLED>(c, policy, *STANDARD_DEALLOC_BACKING_ARRAY_FN.p());
}

/// Asserts that hash and equal functors provided by the user are consistent,
/// meaning that `eq(k1, k2)` implies `hash(k1)==hash(k2)`.
pub unsafe fn assert_hash_eq_consistent_impl(
    common: Ptr<CommonFields>,
    hash_fn: Ptr<rt::c_void>,
    hash_slot: Option<unsafe fn(*const rt::c_void, *mut rt::c_void, usize) -> usize>,
    slot_size: usize,
    soo_enabled: bool,
    hash: usize,
    key: Ptr<rt::c_void>,
    equal: Option<unsafe fn(*mut rt::c_void, *const rt::c_void, *mut rt::c_void) -> bool>,
) {
    let seed = common.seed().seed();
    let assert_consistent = move |_: Ptr<ctrl_t>, slot: Ptr<rt::c_void>| {
        let is_key_equal: bool = rt::known(equal)(common.raw() as *mut rt::c_void, key.raw(), slot.raw());
        if !is_key_equal {
            return;
        }
        let is_hash_equal = hash == rt::known(hash_slot)(hash_fn.raw(), slot.raw(), seed);
    };
    if common.is_small() {
        // kSooEnabled=
        // kSooEnabled=
        assert_consistent(
            /* unused */ Ptr::null(),
            if soo_enabled {
                single_slot_address_soo_enabled(common)
            } else {
                single_slot_address_no_soo_enabled(common)
            },
        );
        return;
    }
    // We only do validation for small tables so that it's constant time.
    if common.capacity() > 16 {
        return;
    }
    iterate_over_full_slots(common, slot_size, rt::function_ref!(assert_consistent(_, _)));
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
    c: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    new_ctrl: Ptr<ctrl_t>,
    src_slot: Ptr<rt::c_void>,
    h1: usize,
    h2: u8,
) -> usize {
    let new_capacity = c.capacity();
    let target = find_first_non_full_from_h1(new_capacity, new_ctrl, h1);
    set_ctrl_no_sanitize_impl(new_capacity, new_ctrl, target.offset, h2 as ctrl_t);
    let slot_size = policy.slot_size as usize;
    let dst_slot =
        slot_address(new_ctrl.add(num_control_bytes_for_large_table(new_capacity)).cast(), target.offset, slot_size);
    rt::known(policy.transfer_n)(c.raw() as *mut rt::c_void, dst_slot.raw(), src_slot.raw(), 1);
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
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    old_ctrl: Ptr<ctrl_t>,
    mut old_slots: Ptr<rt::c_void>,
    old_capacity: usize,
    new_ctrl: Ptr<ctrl_t>,
    new_slots: Ptr<rt::c_void>,
) -> usize {
    let hash_fn = policy.hash_fn(common);
    let slot_size = policy.slot_size as usize;
    let seed = common.seed().seed();
    let new_capacity = common.capacity();
    let insert_slot = move |slot: Ptr<rt::c_void>| -> usize {
        if is_small_capacity(new_capacity) {
            rt::known(policy.transfer_n)(common.raw() as *mut rt::c_void, new_slots.raw(), slot.raw(), 1);
            return 0;
        }
        let hash: usize = rt::known(policy.hash_slot)(hash_fn.raw(), slot.raw(), seed);
        transfer_slot_to_new_position(common, policy, new_ctrl, slot, hash, h2(hash))
    };
    if is_small_capacity(old_capacity) {
        if common.size() == 1 {
            insert_slot(old_slots);
        }
        return 0;
    }
    let mut total_probe_length: usize = 0;
    for i in 0..old_capacity {
        if is_full(*old_ctrl.add(i)) {
            total_probe_length = total_probe_length.wrapping_add(insert_slot(old_slots));
        }
        old_slots = next_slot(old_slots, slot_size, 1);
    }
    total_probe_length
}

#[inline(never)]
#[cold]
pub unsafe fn report_growth_to_infoz_impl(
    common: Ptr<CommonFields>,
    infoz: HashtablezInfoHandle,
    hash: usize,
    total_probe_length: usize,
    distance_from_desired: usize,
) {
    common.set_has_infoz();
    common.set_infoz(infoz);
}

#[inline(never)]
#[cold]
pub unsafe fn report_single_group_table_growth_to_infoz(common: Ptr<CommonFields>, old_ctrl: Ptr<ctrl_t>, hash: usize) {
    report_growth_to_infoz_impl(
        common,
        common.infoz_from_control(old_ctrl),
        hash,
        /* total_probe_length= */ 0,
        /* distance_from_desired= */ 0,
    );
}

#[inline(never)]
#[cold]
pub unsafe fn report_single_element_table_growth_to_infoz_and_force_sample(
    common: Ptr<CommonFields>,
    policy: Ptr<AllocPolicy>,
    hasher: Ptr<rt::c_void>,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
) {
    let infoz = forced_try_sample(policy.cast());
    common.generate_new_seed(/* has_infoz= */ true);
    report_growth_to_infoz_impl(
        common,
        infoz,
        rt::known(get_hash)(hasher.raw(), common.seed().seed()),
        /* total_probe_length= */ 0,
        /* distance_from_desired= */ 0,
    );
}

#[inline(never)]
#[cold]
pub unsafe fn report_insert_miss_to_infoz(common: Ptr<CommonFields>, probe_length: usize, hash: usize) {
    Ptr::to(&mut common.infoz()).record_insert_miss(hash, probe_length);
}

#[inline(never)]
#[cold]
pub unsafe fn report_insert_miss_to_infoz_and_compute_hash(
    common: Ptr<CommonFields>,
    probe_length: usize,
    hasher: Ptr<rt::c_void>,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
) {
    Ptr::to(&mut common.infoz())
        .record_insert_miss(rt::known(get_hash)(hasher.raw(), common.seed().seed()), probe_length);
}

#[inline(never)]
#[cold]
pub unsafe fn report_insert_miss_to_infoz_and_get_slot(
    common: Ptr<CommonFields>,
    slot_size: usize,
    hash: usize,
    target: usize,
) -> Ptr<rt::c_void> {
    let cap = common.capacity();
    let seq = probe(ProbeCapacity { capacity: cap }, hash);
    while (target.wrapping_sub(seq.offset()) & cap) >= GroupSse2Impl::WIDTH {
        seq.next();
    }
    Ptr::to(&mut common.infoz()).record_insert_miss(hash, seq.index());
    slot_address(common.slot_array(cap), target, slot_size)
}

#[inline(never)]
#[cold]
pub unsafe fn report_growth_to_infoz(
    common: Ptr<CommonFields>,
    old_ctrl: Ptr<ctrl_t>,
    hash: usize,
    total_probe_length: usize,
    distance_from_desired: usize,
) {
    report_growth_to_infoz_impl(
        common,
        common.infoz_from_control(old_ctrl),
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
    common: Ptr<CommonFields>,
    infoz: HashtablezInfoHandle,
    total_probe_length: usize,
) {
    common.set_has_infoz();
    common.set_infoz(infoz);
}

#[inline(never)]
#[cold]
pub unsafe fn report_resize_to_infoz_and_force_sample(
    common: Ptr<CommonFields>,
    policy: Ptr<AllocPolicy>,
    total_probe_length: usize,
) {
    let infoz = forced_try_sample(policy.cast());
    common.set_has_infoz();
    common.set_infoz(infoz);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingArrayPtrs {
    pub ctrl: Ptr<ctrl_t>,
    pub slots: Ptr<rt::c_void>,
}

pub unsafe fn alloc_backing_array(
    common: Ptr<CommonFields>,
    policy: Ptr<AllocPolicy>,
    layout: Ptr<RawHashSetLayout>,
) -> BackingArrayPtrs {
    // Perform a direct call in the common case to allow for profile-guided
    // heap optimization (PGHO) to understand which allocation function is used.
    let mem = (if !policy.is_custom_alloc() {
        allocate_backing_array::<allocator<i8>, allocator<AlignedType<8>>, _>(common.cast(), layout.alloc_size())
    } else {
        custom_allocate(layout.alloc_size(), policy, common)
    })
    .cast::<i8>();
    BackingArrayPtrs { ctrl: mem.add(layout.control_offset()).cast(), slots: mem.add(layout.slot_offset()).cast() }
}

pub unsafe fn alloc_backing_array_usize(
    common: Ptr<CommonFields>,
    policy: Ptr<AllocPolicy>,
    new_capacity: usize,
    slot_size: usize,
    has_infoz: bool,
    blocked_element_count: usize,
) -> BackingArrayPtrs {
    alloc_backing_array(
        common,
        policy,
        Ptr::to(&mut RawHashSetLayout::with_capacity(
            new_capacity,
            slot_size,
            policy.slot_align_mask as usize,
            has_infoz,
            blocked_element_count,
        )),
    )
}

pub unsafe fn resize_empty_non_allocated_table_impl(
    common: Ptr<CommonFields>,
    policy: Ptr<AllocPolicy>,
    new_capacity: usize,
    blocked_element_count: usize,
    force_infoz: bool,
) {
    let slot_size = policy.slot_size as usize;
    let slot_align_mask = policy.slot_align_mask as usize;
    common.set_capacity_usize(new_capacity);
    common.init_blocked_element_count(blocked_element_count);
    let has_infoz = policy.is_hashtablez_enabled() && (force_infoz || should_sample_next_table());
    let BackingArrayPtrs { ctrl: new_ctrl, slots: new_slots } = alloc_backing_array(
        common,
        policy,
        Ptr::to(&mut RawHashSetLayout::with_capacity(
            new_capacity,
            slot_size,
            slot_align_mask,
            has_infoz,
            blocked_element_count,
        )),
    );
    common.set_control(new_ctrl);
    common.generate_new_seed(has_infoz);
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
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    new_capacity: usize,
    force_sample_soo: bool,
) {
    let alloc_policy = policy.alloc_policy;
    // Note: `has_infoz` determines the layout of the backing array and may be
    // set even if `infoz` is not sampled (see
    // `report_resize_to_infoz_and_force_sample`).
    let mut infoz = rt::room!(HashtablezInfoHandle);
    let has_infoz: bool;
    if force_sample_soo {
        _ = infoz.p();
        _ = Ptr::to(&mut forced_try_sample(alloc_policy.cast()));
        // If the table was not sampled (including when hashtablez is disabled for
        // this table), do not resize.
        if !infoz.is_sampled() {
            return;
        }
        has_infoz = true;
    } else {
        has_infoz = common.has_infoz();
        _ = infoz.p();
        _ = Ptr::to(&mut common.infoz());
    }
    let old_capacity = common.capacity();
    let was_soo = old_capacity == alloc_policy.soo_capacity() as usize;
    // `old_ctrl` is not used for SOO tables.
    let old_ctrl: Ptr<ctrl_t> = if was_soo { Ptr::null() } else { common.control() };
    let old_slots: Ptr<rt::c_void> = if was_soo {
        common.soo_data_mut()
    } else if is_small_capacity(old_capacity) {
        common.single_non_soo_slot()
    } else {
        common.slot_array(old_capacity)
    };
    let old_blocked_element_count = common.blocked_element_count();
    let slot_size = policy.slot_size as usize;
    common.set_capacity_usize(new_capacity);
    common.set_blocked_element_count_to_zero();
    let BackingArrayPtrs { ctrl: new_ctrl, slots: new_slots } = alloc_backing_array_usize(
        common,
        alloc_policy,
        new_capacity,
        slot_size,
        has_infoz,
        /* blocked_element_count= */ 0,
    );
    common.generate_new_seed(has_infoz);
    reset_ctrl(new_capacity, new_ctrl, new_slots, slot_size, /* blocked_element_count= */ 0);
    let total_probe_length =
        find_new_positions_and_transfer_slots(common, policy, old_ctrl, old_slots, old_capacity, new_ctrl, new_slots);
    // Control is set in `common` only after the transfer to avoid overriding
    // the SOO data.
    common.set_control(new_ctrl);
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
    reset_growth_left(new_capacity, common.size(), common);
    if has_infoz {
        // Forced sampling of a full SOO table is not reported as a rehash.
        report_resize_to_infoz(common, infoz, if force_sample_soo { NO_REHASH } else { total_probe_length });
    }
}

pub unsafe fn grow_into_single_group_shuffle_control_bytes(
    old_ctrl: Ptr<ctrl_t>,
    old_capacity: usize,
    old_blocked_element_count: usize,
    new_ctrl: Ptr<ctrl_t>,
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
    let mut copied_bytes = load64(old_ctrl.add(old_capacity).cast());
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
        store64(new_ctrl.cast(), copied_bytes);
        // Prepend kSentinel byte to the beginning of copied_bytes.
        // We have maximum 3 non-empty bytes at the beginning of copied_bytes for
        // group size 8.
        // Example:
        // old_ctrl = 012S012EEEE
        // before =   E012EEEE
        // after  =   SE012EEE
        copied_bytes = (copied_bytes << 8) ^ GROW_INTO_SINGLE_GROUP_SHUFFLE_CONTROL_BYTES_SENTINAL64;
        store64(new_ctrl.add(new_capacity).cast(), copied_bytes);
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
    rt::memset_inline(new_ctrl.add(half_width).cast::<rt::c_void>(), ctrl_t_::EMPTY as i32, half_width);
    // Fill the second half of the mirrored control bytes with kEmpty.
    rt::memset_inline(
        new_ctrl.add(new_capacity).add(half_width).cast::<rt::c_void>(),
        ctrl_t_::EMPTY as i32,
        half_width,
    );
    // Copy the first half of the non-mirrored control bytes.
    store64(new_ctrl.cast(), copied_bytes);
    *new_ctrl.add(new_capacity).m() = ctrl_t_::SENTINEL;
    // Copy the first half of the mirrored control bytes.
    store64(new_ctrl.add(new_capacity).add(1).cast(), copied_bytes);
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

/// Decodes information about probed elements from contiguous memory.
/// Finds new position for each element and transfers it to the new slots.
/// Returns the total probe length.
#[inline(never)]
pub unsafe fn decode_and_insert_impl_probed_item4_bytes(
    c: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    mut start: Ptr<ProbedItem4Bytes>,
    end: Ptr<ProbedItem4Bytes>,
    old_slots: Ptr<rt::c_void>,
) -> usize {
    let new_ctrl = c.control();
    let slot_size = policy.slot_size as usize;
    let mut total_probe_length: usize = 0;
    while start < end {
        let old_index = start.source_offset() as usize;
        total_probe_length = total_probe_length.wrapping_add(transfer_slot_to_new_position(
            c,
            policy,
            new_ctrl,
            slot_address(old_slots, old_index, slot_size),
            start.h1() as usize,
            start.h2() as u8,
        ));
        start = start.add(1);
    }
    total_probe_length
}

#[inline(never)]
pub unsafe fn decode_and_insert_impl_probed_item16_bytes(
    c: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    mut start: Ptr<ProbedItem16Bytes>,
    end: Ptr<ProbedItem16Bytes>,
    old_slots: Ptr<rt::c_void>,
) -> usize {
    let new_ctrl = c.control();
    let slot_size = policy.slot_size as usize;
    let mut total_probe_length: usize = 0;
    while start < end {
        let old_index: usize = start.source_offset();
        total_probe_length = total_probe_length.wrapping_add(transfer_slot_to_new_position(
            c,
            policy,
            new_ctrl,
            slot_address(old_slots, old_index, slot_size),
            start.h1(),
            start.h2() as u8,
        ));
        start = start.add(1);
    }
    total_probe_length
}

#[inline(never)]
pub unsafe fn decode_and_insert_impl_probed_item8_bytes(
    c: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    mut start: Ptr<ProbedItem8Bytes>,
    end: Ptr<ProbedItem8Bytes>,
    old_slots: Ptr<rt::c_void>,
) -> usize {
    let new_ctrl = c.control();
    let slot_size = policy.slot_size as usize;
    let mut total_probe_length: usize = 0;
    while start < end {
        let old_index: usize = start.source_offset();
        total_probe_length = total_probe_length.wrapping_add(transfer_slot_to_new_position(
            c,
            policy,
            new_ctrl,
            slot_address(old_slots, old_index, slot_size),
            start.h1(),
            start.h2() as u8,
        ));
        start = start.add(1);
    }
    total_probe_length
}

rt::forward!(Ptr<CommonFields> as DecodeAndInsertImpl<ProbedItem4Bytes>: decode_and_insert_impl(c: Self, policy: Ptr<PolicyFunctions>, start: Ptr<ProbedItem4Bytes>, end: Ptr<ProbedItem4Bytes>, old_slots: Ptr<rt::c_void>) -> usize = decode_and_insert_impl_probed_item4_bytes);
rt::forward!(Ptr<CommonFields> as DecodeAndInsertImpl<ProbedItem16Bytes>: decode_and_insert_impl(c: Self, policy: Ptr<PolicyFunctions>, start: Ptr<ProbedItem16Bytes>, end: Ptr<ProbedItem16Bytes>, old_slots: Ptr<rt::c_void>) -> usize = decode_and_insert_impl_probed_item16_bytes);
rt::forward!(Ptr<CommonFields> as DecodeAndInsertImpl<ProbedItem8Bytes>: decode_and_insert_impl(c: Self, policy: Ptr<PolicyFunctions>, start: Ptr<ProbedItem8Bytes>, end: Ptr<ProbedItem8Bytes>, old_slots: Ptr<rt::c_void>) -> usize = decode_and_insert_impl_probed_item8_bytes);

/// Sentinel value for the start of marked elements.
/// Signals that there are no marked elements.
pub const NO_MARKED_ELEMENTS_SENTINEL: usize = usize::MAX;

/// Process probed elements that did not fit into available buffers.
/// We marked them in control bytes as MARKED_FOR_SLOW_TRANSFER.
/// Hash recomputation and full probing is done here.
/// This use case should be extremely rare.
#[inline(never)]
pub unsafe fn process_probed_marked_elements(
    c: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    old_ctrl: Ptr<ctrl_t>,
    old_slots: Ptr<rt::c_void>,
    start: usize,
) -> usize {
    let old_capacity = previous_capacity(c.capacity());
    let slot_size = policy.slot_size as usize;
    let mut total_probe_length: usize = 0;
    let hash_fn = policy.hash_fn(c);
    let hash_slot = policy.hash_slot;
    let seed = c.seed().seed();
    for old_index in start..old_capacity {
        if *old_ctrl.add(old_index) != ctrl_t_::MARKED_FOR_SLOW_TRANSFER {
            continue;
        }
        let src_slot = slot_address(old_slots, old_index, slot_size);
        let hash: usize = rt::known(hash_slot)(hash_fn.raw(), src_slot.raw(), seed);
        total_probe_length = total_probe_length.wrapping_add(transfer_slot_to_new_position(
            c,
            policy,
            c.control(),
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
pub const MAX_LOCAL_BUFFER_OLD_CAPACITY: usize = PROBED_ELEMENTS_BUFFER_SIZE / size_of::<ProbedItem4Bytes>() - 1;

const _: () = assert!(
    ((MAX_LOCAL_BUFFER_OLD_CAPACITY + 1) & MAX_LOCAL_BUFFER_OLD_CAPACITY) == 0 && MAX_LOCAL_BUFFER_OLD_CAPACITY > 0
);

pub const MAX_LOCAL_BUFFER_NEW_CAPACITY: usize = MAX_LOCAL_BUFFER_OLD_CAPACITY * 2 + 1;

const _: () = assert!(MAX_LOCAL_BUFFER_NEW_CAPACITY <= ProbedItem4Bytes::MAX_NEW_CAPACITY as usize);

const _: () = assert!(MAX_LOCAL_BUFFER_NEW_CAPACITY * 2 + 1 <= ProbedItem4Bytes::MAX_NEW_CAPACITY as usize);

/// Initializes mirrored control bytes after
/// transfer_unprobed_elements_to_next_capacity.
pub unsafe fn initialize_mirrored_control_bytes(new_ctrl: Ptr<ctrl_t>, new_capacity: usize) {
    rt::memcpy_inline(
        new_ctrl.add(new_capacity).add(1).cast::<rt::c_void>(),
        new_ctrl.cast::<rt::c_void>(),
        GroupSse2Impl::WIDTH - 1,
    );
    *new_ctrl.add(new_capacity).m() = ctrl_t_::SENTINEL;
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
    pub common: Ptr<CommonFields>,
    pub policy: Ptr<PolicyFunctions>,
    pub control: Ptr<ctrl_t>,
    pub old_slots: Ptr<rt::c_void>,
    pub new_capacity: usize,
    pub new_ctrl: Ptr<ctrl_t>,
    pub new_slots: Ptr<rt::c_void>,
    /// If local_buffer_full is false, then pos_/end_ are in the local buffer,
    /// otherwise, they're in the overflow buffer.
    pub pos: Ptr<ProbedItemType>,
    pub end: Ptr<rt::c_void>,
    pub marked_elements_starting_position: usize,
    pub local_buffer_full: bool,
    pub buffer: [ProbedItemType; N],
}

impl<ProbedItemType: Copy, const GUARANTEED_FIT_TO_BUFFER: bool, const N: usize>
    ProbedItemEncoder<ProbedItemType, GUARANTEED_FIT_TO_BUFFER, N>
{
    #[inline]
    pub unsafe fn construct<const M: usize>(
        &self,
        common: Ptr<CommonFields>,
        policy: Ptr<PolicyFunctions>,
        control: Ptr<ctrl_t>,
        old_slots: Ptr<rt::c_void>,
        new_capacity: usize,
    ) {
        self.m().common = common;
        self.m().policy = policy;
        self.m().control = control;
        self.m().old_slots = old_slots;
        self.m().new_capacity = new_capacity;
        self.m().new_ctrl = common.control();
        self.m().new_slots = common.slot_array(new_capacity);
        self.m().pos = self.buffer.p().cast();
        self.m().end = self.buffer.p().cast::<ProbedItemType>().add(M).cast();
        self.m().marked_elements_starting_position = NO_MARKED_ELEMENTS_SENTINEL;
        self.m().local_buffer_full = false;
    }

    /// Transfers item to the first probe group if possible, otherwise encodes it
    /// into the best available location.
    #[inline]
    pub unsafe fn encode_probed_element(&self, hash: usize, source_offset: usize)
    where
        Self: EncodeItem<ProbedItemType>,
        ProbedItemType: New,
    {
        let h1 = hash;
        let new_capacity = self.new_capacity;
        let old_capacity = previous_capacity(new_capacity);
        // Try to insert element into the first probe group.
        // new_ctrl is not yet fully initialized so we can't use regular search via
        // find_first_non_full.
        //
        // We can search in the first probe group only if it is located in already
        // initialized part of the table.
        if (h1 & old_capacity) < source_offset {
            let new_ctrl = self.new_ctrl;
            let offset = h1 & new_capacity;
            let new_g = GroupSse2Impl::new(new_ctrl.add(offset));
            let mask = new_g.mask_non_full();
            if mask.to_bool() {
                let new_index = offset.wrapping_add(mask.lowest_bit_set() as usize);
                *new_ctrl.add(new_index).m() = h2(hash) as ctrl_t;
                let slot_size = self.policy.slot_size as usize;
                let new_slot = slot_address(self.new_slots, new_index, slot_size);
                let old_slot = slot_address(self.old_slots, source_offset, slot_size);
                rt::known(self.policy.transfer_n)(
                    self.common.raw() as *mut rt::c_void,
                    new_slot.raw(),
                    old_slot.raw(),
                    1,
                );
                return;
            }
        }
        <Self as EncodeItem<ProbedItemType>>::encode_item(
            self,
            <ProbedItemType as New>::new(h2(hash), source_offset, h1),
        );
    }
}

impl<ProbedItemType: Copy, const N: usize> ProbedItemEncoder<ProbedItemType, false, N> {
    /// Decodes information about probed elements from all available sources.
    /// Finds new position for each element and transfers it to the new slots.
    /// Returns the total probe length.
    #[inline]
    pub unsafe fn decode_and_insert_to_table<const M: usize>(&self) -> usize
    where
        Ptr<CommonFields>: DecodeAndInsertImpl<ProbedItemType>,
    {
        if self.pos == self.buffer.p().cast() {
            return 0;
        }
        let mut total_probe_length = <Ptr<CommonFields> as DecodeAndInsertImpl<ProbedItemType>>::decode_and_insert_impl(
            self.common,
            self.policy,
            self.buffer.p().cast(),
            if self.local_buffer_full { self.buffer.p().cast::<ProbedItemType>().add(M) } else { self.pos },
            self.old_slots,
        );
        if !self.local_buffer_full {
            return total_probe_length;
        }
        total_probe_length = total_probe_length.wrapping_add(self.decode_and_insert_to_table_overflow());
        total_probe_length
    }

    /// Encode item into the best available location.
    #[inline]
    pub unsafe fn encode_item(&self, item: ProbedItemType)
    where
        Self: ProcessEncodeWithOverflow<ProbedItemType>,
    {
        if self.pos.cast() >= self.end {
            <Self as ProcessEncodeWithOverflow<ProbedItemType>>::process_encode_with_overflow(self, item);
            return;
        }
        *self.pos.m() = item;
        self.m().pos = self.pos.add(1);
    }

    #[inline]
    pub unsafe fn align_to_next_item(ptr: Ptr<rt::c_void>) -> Ptr<ProbedItemType> {
        Ptr::new(align_up_to(ptr.raw() as usize, align_of::<ProbedItemType>()) as *mut ProbedItemType)
    }

    #[inline]
    pub unsafe fn overflow_buffer_start(&self) -> Ptr<ProbedItemType> {
        // We reuse GrowthInfo memory as well.
        Self::align_to_next_item(
            self.control
                .offset(
                    (metadata_before_control_size(
                        /* has_infoz= */ false,
                        next_capacity(MAX_LOCAL_BUFFER_OLD_CAPACITY),
                    ) as isize)
                        .wrapping_neg(),
                )
                .cast(),
        )
    }

    /// Decodes information about probed elements from control buffer and processes
    /// marked elements.
    /// Finds new position for each element and transfers it to the new slots.
    /// Returns the total probe length.
    #[inline(never)]
    pub unsafe fn decode_and_insert_to_table_overflow(&self) -> usize
    where
        Ptr<CommonFields>: DecodeAndInsertImpl<ProbedItemType>,
    {
        let mut total_probe_length = <Ptr<CommonFields> as DecodeAndInsertImpl<ProbedItemType>>::decode_and_insert_impl(
            self.common,
            self.policy,
            self.overflow_buffer_start(),
            self.pos,
            self.old_slots,
        );
        if self.marked_elements_starting_position == NO_MARKED_ELEMENTS_SENTINEL {
            return total_probe_length;
        }
        total_probe_length = total_probe_length.wrapping_add(process_probed_marked_elements(
            self.common,
            self.policy,
            self.control,
            self.old_slots,
            self.marked_elements_starting_position,
        ));
        total_probe_length
    }
}

impl ProbedItemEncoder<ProbedItem4Bytes, true, 128> {
    #[inline]
    pub unsafe fn decode_and_insert_to_table(&self) -> usize {
        if self.pos == self.buffer.p().cast() {
            return 0;
        }
        decode_and_insert_impl_probed_item4_bytes(
            self.common,
            self.policy,
            self.buffer.p().cast(),
            self.pos,
            self.old_slots,
        )
    }

    #[inline]
    pub unsafe fn encode_item(&self, item: ProbedItem4Bytes) {
        *self.pos.m() = item;
        self.m().pos = self.pos.add(1);
    }
}

impl ProbedItemEncoder<ProbedItem4Bytes, false, 128> {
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
    pub unsafe fn process_encode_with_overflow(&self, item: ProbedItem4Bytes) {
        if !self.local_buffer_full {
            self.m().local_buffer_full = true;
            self.m().pos = self.overflow_buffer_start();
        }
        let source_offset = item.source_offset() as usize;
        // We are in fallback mode so we can't reuse control buffer anymore.
        // Probed elements are marked as MARKED_FOR_SLOW_TRANSFER in the control
        // buffer.
        if self.marked_elements_starting_position != NO_MARKED_ELEMENTS_SENTINEL {
            *self.control.add(source_offset).m() = ctrl_t_::MARKED_FOR_SLOW_TRANSFER;
            return;
        }
        // Refresh the end pointer to the new available position.
        // Invariant: if pos < end, then we have at least sizeof(ProbedItem) bytes
        // to write.
        self.m().end = self
            .control
            .add(source_offset)
            .add(1)
            .offset((size_of::<ProbedItem4Bytes>() as isize).wrapping_neg())
            .cast();
        if self.pos.cast() < self.end {
            *self.pos.m() = item;
            self.m().pos = self.pos.add(1);
            return;
        }
        *self.control.add(source_offset).m() = ctrl_t_::MARKED_FOR_SLOW_TRANSFER;
        self.m().marked_elements_starting_position = source_offset;
        // Now we will always fall down to `ProcessEncodeWithOverflow`.
    }
}

impl ProbedItemEncoder<ProbedItem16Bytes, false, 32> {
    #[inline(never)]
    pub unsafe fn process_encode_with_overflow(&self, item: ProbedItem16Bytes) {
        if !self.local_buffer_full {
            self.m().local_buffer_full = true;
            self.m().pos = self.overflow_buffer_start();
        }
        let source_offset: usize = item.source_offset();
        // We are in fallback mode so we can't reuse control buffer anymore.
        // Probed elements are marked as MARKED_FOR_SLOW_TRANSFER in the control
        // buffer.
        if self.marked_elements_starting_position != NO_MARKED_ELEMENTS_SENTINEL {
            *self.control.add(source_offset).m() = ctrl_t_::MARKED_FOR_SLOW_TRANSFER;
            return;
        }
        // Refresh the end pointer to the new available position.
        // Invariant: if pos < end, then we have at least sizeof(ProbedItem) bytes
        // to write.
        self.m().end = self
            .control
            .add(source_offset)
            .add(1)
            .offset((size_of::<ProbedItem16Bytes>() as isize).wrapping_neg())
            .cast();
        if self.pos.cast() < self.end {
            *self.pos.m() = item;
            self.m().pos = self.pos.add(1);
            return;
        }
        *self.control.add(source_offset).m() = ctrl_t_::MARKED_FOR_SLOW_TRANSFER;
        self.m().marked_elements_starting_position = source_offset;
        // Now we will always fall down to `ProcessEncodeWithOverflow`.
    }

    pub const BUFFER_SIZE: usize = PROBED_ELEMENTS_BUFFER_SIZE / size_of::<ProbedItem16Bytes>();
}

impl ProbedItemEncoder<ProbedItem8Bytes, false, 64> {
    #[inline(never)]
    pub unsafe fn process_encode_with_overflow(&self, item: ProbedItem8Bytes) {
        if !self.local_buffer_full {
            self.m().local_buffer_full = true;
            self.m().pos = self.overflow_buffer_start();
        }
        let source_offset: usize = item.source_offset();
        // We are in fallback mode so we can't reuse control buffer anymore.
        // Probed elements are marked as MARKED_FOR_SLOW_TRANSFER in the control
        // buffer.
        if self.marked_elements_starting_position != NO_MARKED_ELEMENTS_SENTINEL {
            *self.control.add(source_offset).m() = ctrl_t_::MARKED_FOR_SLOW_TRANSFER;
            return;
        }
        // Refresh the end pointer to the new available position.
        // Invariant: if pos < end, then we have at least sizeof(ProbedItem) bytes
        // to write.
        self.m().end = self
            .control
            .add(source_offset)
            .add(1)
            .offset((size_of::<ProbedItem8Bytes>() as isize).wrapping_neg())
            .cast();
        if self.pos.cast() < self.end {
            *self.pos.m() = item;
            self.m().pos = self.pos.add(1);
            return;
        }
        *self.control.add(source_offset).m() = ctrl_t_::MARKED_FOR_SLOW_TRANSFER;
        self.m().marked_elements_starting_position = source_offset;
        // Now we will always fall down to `ProcessEncodeWithOverflow`.
    }

    pub const BUFFER_SIZE: usize = PROBED_ELEMENTS_BUFFER_SIZE / size_of::<ProbedItem8Bytes>();
}

pub const BUFFER_SIZE: usize = PROBED_ELEMENTS_BUFFER_SIZE / size_of::<ProbedItem4Bytes>();

pub trait EncodeItem<ProbedItemType>: Sized {
    unsafe fn encode_item(&self, item: ProbedItemType);
}

pub trait New: Sized {
    unsafe fn new(h2_arg: u8, source_offset_arg: usize, h1_arg: usize) -> Self;
}

pub trait DecodeAndInsertImpl<ProbedItem>: Sized {
    unsafe fn decode_and_insert_impl(
        c: Ptr<CommonFields>,
        policy: Ptr<PolicyFunctions>,
        start: Ptr<ProbedItem>,
        end: Ptr<ProbedItem>,
        old_slots: Ptr<rt::c_void>,
    ) -> usize;
}

impl<ProbedItemType: Copy, const N: usize, const M: usize> DecodeAndInsertToTable<M>
    for ProbedItemEncoder<ProbedItemType, false, N>
where
    Ptr<CommonFields>: DecodeAndInsertImpl<ProbedItemType>,
{
    #[inline(always)]
    unsafe fn decode_and_insert_to_table(&self) -> usize {
        ProbedItemEncoder::<ProbedItemType, false, N>::decode_and_insert_to_table::<M>(self)
    }
}

rt::forward!(ProbedItemEncoder<ProbedItem4Bytes, true, 128> as DecodeAndInsertToTable<0>: decode_and_insert_to_table(&self) -> usize = Self::decode_and_insert_to_table);

pub trait ProcessEncodeWithOverflow<ProbedItemType>: Sized {
    unsafe fn process_encode_with_overflow(&self, item: ProbedItemType);
}

impl<ProbedItemType: Copy, const N: usize> EncodeItem<ProbedItemType> for ProbedItemEncoder<ProbedItemType, false, N>
where
    Self: ProcessEncodeWithOverflow<ProbedItemType>,
{
    #[inline(always)]
    unsafe fn encode_item(&self, item: ProbedItemType) {
        ProbedItemEncoder::<ProbedItemType, false, N>::encode_item(self, item)
    }
}

rt::forward!(ProbedItemEncoder<ProbedItem4Bytes, true, 128> as EncodeItem<ProbedItem4Bytes>: encode_item(&self, item: ProbedItem4Bytes) = Self::encode_item);
rt::forward!(ProbedItemEncoder<ProbedItem4Bytes, false, 128> as ProcessEncodeWithOverflow<ProbedItem4Bytes>: process_encode_with_overflow(&self, item: ProbedItem4Bytes) = Self::process_encode_with_overflow);
rt::forward!(ProbedItemEncoder<ProbedItem16Bytes, false, 32> as ProcessEncodeWithOverflow<ProbedItem16Bytes>: process_encode_with_overflow(&self, item: ProbedItem16Bytes) = Self::process_encode_with_overflow);
rt::forward!(ProbedItemEncoder<ProbedItem8Bytes, false, 64> as ProcessEncodeWithOverflow<ProbedItem8Bytes>: process_encode_with_overflow(&self, item: ProbedItem8Bytes) = Self::process_encode_with_overflow);

pub trait DecodeAndInsertToTable<const N: usize>: Sized {
    unsafe fn decode_and_insert_to_table(&self) -> usize;
}

/// Grows to next capacity with specified encoder type.
/// Encoder is used to store probed elements that are processed later.
/// Different encoder is used depending on the capacity of the table.
/// Returns total probe length.
pub unsafe fn grow_to_next_capacity<T: Copy, const N: bool, const M: usize, const K: usize, const L: usize>(
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    old_ctrl: Ptr<ctrl_t>,
    old_slots: Ptr<rt::c_void>,
    new_capacity: usize,
) -> usize
where
    ProbedItemEncoder<T, N, M>: EncodeItem<T> + DecodeAndInsertToTable<L>,
    T: New,
{
    rt::local!(ProbedItemEncoder<T, N, M>, encoder = ProbedItemEncoder::<T, N, M>::construct::<K>(common, policy, old_ctrl, old_slots, new_capacity));
    rt::known(policy.transfer_unprobed_elements_to_next_capacity)(
        common.raw(),
        old_ctrl.raw(),
        encoder.raw() as *mut rt::c_void,
        old_slots.raw(),
        previous_capacity(new_capacity),
        Some(|probed_storage: *mut rt::c_void, hash: usize, source_offset: usize| {
            let probed_storage = Ptr::new(probed_storage);
            let encoder_ptr = probed_storage.cast::<ProbedItemEncoder<T, N, M>>();
            encoder_ptr.encode_probed_element(hash, source_offset);
        }),
    );
    initialize_mirrored_control_bytes(common.control(), new_capacity);
    <ProbedItemEncoder<T, N, M> as DecodeAndInsertToTable<L>>::decode_and_insert_to_table(&encoder)
}

/// Grows to next capacity for relatively small tables so that even if all
/// elements are probed, we don't need to overflow the local buffer.
/// Returns total probe length.
pub unsafe fn grow_to_next_capacity_that_fits_in_local_buffer(
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    old_ctrl: Ptr<ctrl_t>,
    old_slots: Ptr<rt::c_void>,
    new_capacity: usize,
) -> usize {
    // kGuaranteedFitToBuffer=
    grow_to_next_capacity::<ProbedItem4Bytes, true, 128, { BUFFER_SIZE }, _>(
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
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    old_ctrl: Ptr<ctrl_t>,
    old_slots: Ptr<rt::c_void>,
    new_capacity: usize,
) -> usize {
    grow_to_next_capacity::<ProbedItem4Bytes, false, 128, { BUFFER_SIZE }, { BUFFER_SIZE }>(
        common,
        policy,
        old_ctrl,
        old_slots,
        new_capacity,
    )
}

pub unsafe fn grow_to_next_capacity8_bytes_encoder(
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    old_ctrl: Ptr<ctrl_t>,
    old_slots: Ptr<rt::c_void>,
    new_capacity: usize,
) -> usize {
    grow_to_next_capacity::<
        ProbedItem8Bytes,
        false,
        64,
        { ProbedItemEncoder::<ProbedItem8Bytes, false, 64>::BUFFER_SIZE },
        { ProbedItemEncoder::<ProbedItem8Bytes, false, 64>::BUFFER_SIZE },
    >(common, policy, old_ctrl, old_slots, new_capacity)
}

pub unsafe fn grow_to_next_capacity16_bytes_encoder(
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    old_ctrl: Ptr<ctrl_t>,
    old_slots: Ptr<rt::c_void>,
    new_capacity: usize,
) -> usize {
    grow_to_next_capacity::<
        ProbedItem16Bytes,
        false,
        32,
        { ProbedItemEncoder::<ProbedItem16Bytes, false, 32>::BUFFER_SIZE },
        { ProbedItemEncoder::<ProbedItem16Bytes, false, 32>::BUFFER_SIZE },
    >(common, policy, old_ctrl, old_slots, new_capacity)
}

/// Grows to next capacity for tables with relatively large capacity so that we
/// can't guarantee that all probed elements fit in the local buffer. Returns
/// total probe length.
pub unsafe fn grow_to_next_capacity_overflow_local_buffer(
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    old_ctrl: Ptr<ctrl_t>,
    old_slots: Ptr<rt::c_void>,
    new_capacity: usize,
) -> usize {
    if new_capacity <= ProbedItem4Bytes::MAX_NEW_CAPACITY as usize {
        return grow_to_next_capacity4_bytes_encoder(common, policy, old_ctrl, old_slots, new_capacity);
    }
    if new_capacity <= ProbedItem8Bytes::MAX_NEW_CAPACITY {
        return grow_to_next_capacity8_bytes_encoder(common, policy, old_ctrl, old_slots, new_capacity);
    }
    // 16 bytes encoding supports the maximum swisstable capacity.
    grow_to_next_capacity16_bytes_encoder(common, policy, old_ctrl, old_slots, new_capacity)
}

/// Dispatches to the appropriate `grow_to_next_capacity*` function based on the
/// capacity of the table. Returns total probe length.
#[inline(never)]
pub unsafe fn grow_to_next_capacity_dispatch(
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    old_ctrl: Ptr<ctrl_t>,
    old_slots: Ptr<rt::c_void>,
    new_capacity: usize,
) -> usize {
    if new_capacity <= MAX_LOCAL_BUFFER_NEW_CAPACITY {
        grow_to_next_capacity_that_fits_in_local_buffer(common, policy, old_ctrl, old_slots, new_capacity)
    } else {
        grow_to_next_capacity_overflow_local_buffer(common, policy, old_ctrl, old_slots, new_capacity)
    }
}

pub unsafe fn increment_small_size_non_soo(common: Ptr<CommonFields>, policy: Ptr<AllocPolicy>) {
    common.increment_size();
}

pub unsafe fn grow1_to3_and_prepare_insert(
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    hasher: Ptr<rt::c_void>,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
    has_infoz: bool,
    new_slots: Ptr<rt::c_void>,
) -> Ptr<rt::c_void> {
    // TODO(b/413062340): Refactor to reuse more code with
    // grow_soo_table_to_next_capacity_and_prepare_insert.
    // 1-element tables can't have any blocked elements.
    let old_capacity: usize = 1;
    let new_capacity: usize = 3;
    if !has_infoz {
        // When we're sampled, we already have a seed.
        common.generate_new_seed(/* has_infoz= */ false);
    }
    let new_hash: usize = rt::known(get_hash)(hasher.raw(), common.seed().seed());
    let new_h2 = h2(new_hash);
    let orig_hash: usize = rt::known(policy.hash_slot)(
        policy.hash_fn(common).raw(),
        common.single_non_soo_slot().raw(),
        common.seed().seed(),
    );
    let offset = resize1_to3_new_offset(new_hash);
    let new_ctrl = new_slots.cast::<ctrl_t>().offset((num_control_bytes(new_capacity) as isize).wrapping_neg());
    initialize_three_elements_control_bytes(h2(orig_hash), new_h2, offset, new_ctrl);
    // Read `old_slots` and `slot_size` after the hash calls to avoid keeping
    // them live across indirect calls.
    let old_slots = common.single_non_soo_slot();
    // old_slots == old_ctrl in case of capacity == 1.
    let old_ctrl = old_slots.cast::<ctrl_t>();
    common.set_control(new_ctrl);
    let slot_size = policy.slot_size as usize;
    let old_element_target = next_slot(new_slots, slot_size, 1);
    // Compute `new_element_target_slot` before `transfer_n` to free up registers
    // of `new_slots` and `offset`.
    let new_element_target_slot = slot_address(new_slots, offset, slot_size);
    rt::known(policy.transfer_n)(common.raw() as *mut rt::c_void, old_element_target.raw(), old_slots.raw(), 1);
    // Group `common` updates together so `inline_data` is modified in a single
    // load-store sequence.
    common.set_capacity_usize(new_capacity);
    common.init_growth_left_no_deleted(new_capacity - 2, new_capacity);
    prepare_insert_common(common);
    if has_infoz {
        report_single_group_table_growth_to_infoz(common, old_ctrl, new_hash);
    }
    // Deallocate after `report_single_group_table_growth_to_infoz`, because it reads
    // infoz from old_ctrl.
    dealloc_backing_array_impl_with_capacity(
        common,
        policy.alloc_policy,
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
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    new_hash: usize,
    old_capacity: usize,
) -> Ptr<rt::c_void> {
    let new_capacity = next_capacity(old_capacity);
    let slot_size = policy.slot_size as usize;
    let alloc_policy = policy.alloc_policy;
    let BackingArrayPtrs { ctrl: new_ctrl, slots: new_slots } = alloc_backing_array_usize(
        common,
        alloc_policy,
        new_capacity,
        slot_size,
        common.has_infoz(),
        /* blocked_element_count= */ 0,
    );
    // Read old `common` fields after `alloc_backing_array` to avoid spilling them
    // across the call.
    let old_ctrl = common.control();
    let old_slots = common.slot_array(old_capacity);
    let old_blocked_element_count = common.blocked_element_count();
    let old_size = common.size();
    // Group all `common` updates together so `inline_data` is modified in a
    // single load-store sequence.
    common.set_capacity_usize(new_capacity);
    common.set_blocked_element_count_to_zero();
    common.set_control(new_ctrl);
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
        rt::known(policy.transfer_n)(common.raw() as *mut rt::c_void, target.raw(), old_slots.raw(), old_size);
    } else {
        total_probe_length = grow_to_next_capacity_dispatch(common, policy, old_ctrl, old_slots, new_capacity);
        find_info = find_first_non_full(new_capacity, new_ctrl, new_hash);
        set_ctrl_u8(*common, new_capacity, new_ctrl, find_info.offset, new_h2, slot_size);
    }
    // Reload `has_infoz` to avoid spilling across the indirect call.
    let has_infoz = common.has_infoz();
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
        const {
            assert!(
                if 1 <= GrowthInfoLowerBound::MAX_GROWTH_LEFT_LOWER_BOUND { 0usize } else { size_of::<usize>() } == 0
            )
        };
        const {
            assert!(
                if 3 <= GrowthInfoLowerBound::MAX_GROWTH_LEFT_LOWER_BOUND { 0usize } else { size_of::<usize>() } == 0
            )
        };
        let metadata_size: usize =
            (if has_infoz { size_of::<HashtablezInfoHandle>() + size_of::<usize>() } else { 0usize })
                .wrapping_add(num_generation_bytes());
        const { assert!(if 1 <= MAX_SMALL_CAPACITY { 0usize } else { 2 + (GroupSse2Impl::WIDTH - 1) } == 0) };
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
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    hasher: Ptr<rt::c_void>,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
) -> Ptr<rt::c_void> {
    let is_empty = common.empty_when_small();
    if common.capacity() == 1 && is_empty {
        increment_small_size_non_soo(common, policy.alloc_policy);
        // Compute before `RecordInsertMissCold` to avoid reloading `control`.
        let res = common.single_non_soo_slot();
        // Call NOINLINE function to move infoz instructions out of line.
        if common.has_infoz() {
            report_insert_miss_to_infoz_and_compute_hash(common, /* probe_length= */ 0, hasher, get_hash);
        }
        return res;
    }
    let size = if is_empty { 0i32 } else { 1i32 } as usize;
    let slot_size = policy.slot_size as usize;
    let alloc_policy = policy.alloc_policy;
    let slot_align_mask = alloc_policy.slot_align_mask as usize;
    let has_infoz: bool =
        if is_empty { alloc_policy.is_hashtablez_enabled() && should_sample_next_table() } else { common.has_infoz() };
    let new_slots = alloc_backing_array(
        common,
        alloc_policy,
        Ptr::to(&mut RawHashSetLayout::create_for_small_non_soo_growth(size, slot_size, slot_align_mask, has_infoz)),
    )
    .slots;
    if is_empty {
        // Growing from 0 to 1 capacity.
        let new_capacity: usize = 1;
        common.set_capacity_usize(new_capacity);
        common.set_control(new_slots.cast());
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
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    new_hash: usize,
    cap: usize,
) -> Ptr<rt::c_void> {
    // Do these calculations in 64-bit to avoid overflow.
    if common.size().wrapping_mul(32) <= cap.wrapping_sub(MAX_BLOCKED_ELEMENTS_FOR_LARGE_TABLES).wrapping_mul(25) {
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
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    hash: usize,
) -> Ptr<rt::c_void> {
    let cap = common.capacity();
    let growth_info_lower_bound = common.rebalance_growth_left_lower_bound(cap);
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
    let slot_size = policy.slot_size as usize;
    let ctrl = common.control();
    let target = find_first_non_full(cap, ctrl, hash);
    // Read `ctrl` before `prepare_insert_common` so `common` updates coalesce.
    common.overwrite_control_as_full(*ctrl.add(target.offset));
    prepare_insert_common(common);
    // Compute before `set_ctrl*` to avoid reloading `control`.
    let res = slot_address(common.slot_array(cap), target.offset, slot_size);
    set_ctrl_u8(*common, cap, ctrl, target.offset, h2(hash), slot_size);
    if common.has_infoz() {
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
    common: Ptr<CommonFields>,
    policy: Ptr<AllocPolicy>,
    hasher: Ptr<rt::c_void>,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
) -> Ptr<rt::c_void> {
    let new_capacity: usize = 3;
    resize_empty_non_allocated_table_impl(
        common,
        policy,
        new_capacity,
        /* blocked_element_count= */ 0,
        /* force_infoz= */ true,
    );
    prepare_insert_common(common);
    common.overwrite_empty_as_full();
    let new_hash: usize = rt::known(get_hash)(hasher.raw(), common.seed().seed());
    let slot_size = policy.slot_size as usize;
    // Compute before `set_ctrl*` to avoid reloading `control`.
    let res = slot_address(common.slot_array(new_capacity), soo_slot_index(), slot_size);
    set_ctrl_in_single_group_table_u8(
        *common,
        new_capacity,
        common.control(),
        soo_slot_index(),
        h2(new_hash),
        slot_size,
    );
    if common.has_infoz() {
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
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    new_size: usize,
) {
    let new_capacity = size_to_capacity(new_size);
    resize_empty_non_allocated_table_impl(
        common,
        policy.alloc_policy,
        new_capacity,
        blocked_element_count_for_reserved_table(new_capacity, new_size),
        /* force_infoz= */ false,
    );
    // This is after resize, to ensure that we have completed the allocation
    // and have potentially sampled the hashtable.
    Ptr::to(&mut common.infoz()).record_reservation(new_size);
}

/// Type erased version of raw_hash_set::reserve for tables that have an
/// allocated backing array.
///
/// Requires:
///   1. `c.capacity() > policy.soo_capacity()` OR `!c.empty()`.
/// Reserving already allocated tables is considered to be a rare case.
#[inline(never)]
pub unsafe fn reserve_allocated_table(common: Ptr<CommonFields>, policy: Ptr<PolicyFunctions>, new_size: usize) {
    let new_capacity = size_to_capacity(new_size);
    // TODO(b/382423690): consider using grow_to_next_capacity, when applicable.
    resize_table_with_seed_change_impl(common, policy, new_capacity, /* force_sample_soo= */ false);
    Ptr::to(&mut common.infoz()).record_reservation(new_size);
}

/// Grows a full SOO table to the next capacity and forces it to be sampled. SOO
/// tables need to switch from SOO to heap in order to store the infoz. No-op if
/// sampling is disabled or not possible.
pub unsafe fn grow_full_soo_table_to_next_capacity_force_sampling(
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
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
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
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
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    hasher: Ptr<rt::c_void>,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
    force_sampling: bool,
) -> Ptr<rt::c_void> {
    if force_sampling {
        // The table is empty, it is only used for forced sampling of SOO tables.
        return grow_empty_soo_table_to_next_capacity_force_sampling_and_prepare_insert(
            common,
            policy.alloc_policy,
            hasher,
            get_hash,
        );
    }
    // Generate the seed and compute hashes before `alloc_backing_array` so
    // `hasher`, `get_hash`, and `new_ctrl`/`new_slots` do not need to be spilled
    // across calls.
    common.generate_new_seed(/* has_infoz= */ false);
    let new_hash: usize = rt::known(get_hash)(hasher.raw(), common.seed().seed());
    let soo_slot_h2 = h2(rt::known(policy.hash_slot)(
        policy.hash_fn(common).raw(),
        common.soo_data_mut().raw(),
        common.seed().seed(),
    ));
    // Since the table is not empty, it will not be sampled.
    // The decision to sample was already made during the first insertion.
    //
    // We do not set control and slots in CommonFields yet to avoid overriding
    // SOO data.
    let alloc_policy = policy.alloc_policy;
    let slot_size = policy.slot_size as usize;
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
    common.set_capacity_usize(GROW_SOO_TABLE_TO_NEXT_CAPACITY_AND_PREPARE_INSERT_NEW_CAPACITY);
    common.init_growth_left_no_deleted(
        GROW_SOO_TABLE_TO_NEXT_CAPACITY_AND_PREPARE_INSERT_NEW_CAPACITY - 2,
        GROW_SOO_TABLE_TO_NEXT_CAPACITY_AND_PREPARE_INSERT_NEW_CAPACITY,
    );
    prepare_insert_common(common);
    let offset = resize1_to3_new_offset(new_hash);
    initialize_three_elements_control_bytes(soo_slot_h2, h2(new_hash), offset, new_ctrl);
    let target_slot = slot_address(new_slots, soo_slot_index(), slot_size);
    let new_slot = slot_address(new_slots, offset, slot_size);
    rt::known(policy.transfer_n)(common.raw() as *mut rt::c_void, target_slot.raw(), common.soo_data_mut().raw(), 1);
    common.set_control(new_ctrl);
    // Full SOO table couldn't be sampled. If SOO table is sampled, it would
    // have been resized to the next capacity.
    new_slot
}

pub unsafe fn grow_soo_table_to_next_capacity_and_prepare_insert<const SOO_SLOT_MEMCPY_SIZE: usize>(
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    hasher: Ptr<rt::c_void>,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
    force_sampling: bool,
) -> Ptr<rt::c_void> {
    if force_sampling {
        // The table is empty, it is only used for forced sampling of SOO tables.
        return grow_empty_soo_table_to_next_capacity_force_sampling_and_prepare_insert(
            common,
            policy.alloc_policy,
            hasher,
            get_hash,
        );
    }
    // Generate the seed and compute hashes before `alloc_backing_array` so
    // `hasher`, `get_hash`, and `new_ctrl`/`new_slots` do not need to be spilled
    // across calls.
    common.generate_new_seed(/* has_infoz= */ false);
    let new_hash: usize = rt::known(get_hash)(hasher.raw(), common.seed().seed());
    let soo_slot_h2 = h2(rt::known(policy.hash_slot)(
        policy.hash_fn(common).raw(),
        common.soo_data_mut().raw(),
        common.seed().seed(),
    ));
    // Since the table is not empty, it will not be sampled.
    // The decision to sample was already made during the first insertion.
    //
    // We do not set control and slots in CommonFields yet to avoid overriding
    // SOO data.
    let alloc_policy = policy.alloc_policy;
    let slot_size = policy.slot_size as usize;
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
    common.set_capacity_usize(GROW_SOO_TABLE_TO_NEXT_CAPACITY_AND_PREPARE_INSERT_NEW_CAPACITY);
    common.init_growth_left_no_deleted(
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
    rt::memcpy_inline(target_slot, common.soo_data_mut(), SOO_SLOT_MEMCPY_SIZE);
    common.set_control(new_ctrl);
    // Full SOO table couldn't be sampled. If SOO table is sampled, it would
    // have been resized to the next capacity.
    new_slot
}

pub const GROW_SOO_TABLE_TO_NEXT_CAPACITY_AND_PREPARE_INSERT_NEW_CAPACITY: usize = 3;

/// Type erased version of raw_hash_set::rehash.
/// Requires: `n <= MaxValidCapacity()`.
pub unsafe fn rehash(common: Ptr<CommonFields>, policy: Ptr<PolicyFunctions>, n: usize) {
    let cap = common.capacity();
    // `alloc_policy` is read at each use (rather than once at the top) so that
    // `policy` stays in its argument register for the calls that need it.
    let clear_backing_array = move || {
        clear_backing_array_no_reuse(common, policy.alloc_policy);
    };
    let slot_size = policy.slot_size as usize;
    let soo_capacity = policy.alloc_policy.soo_capacity() as usize;
    if n == 0 {
        if cap <= soo_capacity {
            return;
        }
        if common.empty() {
            clear_backing_array();
            return;
        }
        if common.size() <= soo_capacity {
            // When the table is already sampled, we keep it sampled.
            if common.has_infoz() {
                if cap > INITIAL_SAMPLED_CAPACITY {
                    resize_allocated_table_with_seed_change(common, policy, INITIAL_SAMPLED_CAPACITY);
                }
                // This asserts that we didn't lose sampling coverage in `resize`.
                return;
            }
            // Reducing from large capacity to SOO.
            let mut tmp_slot = rt::room!(HeapOrSoo);
            let begin_offset = find_first_full_slot(0, cap, common.control());
            rt::known(policy.transfer_n)(
                common.raw() as *mut rt::c_void,
                tmp_slot.p().raw() as *mut rt::c_void,
                slot_address(common.slot_array(cap), begin_offset, slot_size).raw(),
                1,
            );
            clear_backing_array();
            rt::known(policy.transfer_n)(
                common.raw() as *mut rt::c_void,
                common.soo_data_mut().raw(),
                tmp_slot.p().raw() as *mut rt::c_void,
                1,
            );
            common.set_full_soo();
            return;
        }
    }
    // bitor is a faster way of doing `max` here. We will round up to the next
    // power-of-2-minus-1, so bitor is good enough.
    let new_capacity = normalize_capacity(n | size_to_capacity(common.size()));
    // n == 0 unconditionally rehashes as per the standard.
    if n == 0 || new_capacity > cap {
        if cap == soo_capacity && common.empty() {
            resize_empty_non_allocated_table_impl(
                common,
                policy.alloc_policy,
                new_capacity,
                /* blocked_element_count= */ 0,
                /* force_infoz= */ false,
            );
        } else {
            resize_table_with_seed_change_impl(common, policy, new_capacity, /* force_sample_soo= */ false);
        }
        // This is after resize, to ensure that we have completed the allocation
        // and have potentially sampled the hashtable.
        Ptr::to(&mut common.infoz()).record_reservation(n);
    }
}

pub const INITIAL_SAMPLED_CAPACITY: usize = 3;

/// Type erased version of copy constructor.
pub unsafe fn copy(
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    other: Ptr<CommonFields>,
    copy_fn: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, *const rt::c_void)>,
) {
    let size = other.size();
    if size == 0 {
        return;
    }
    let alloc_policy = policy.alloc_policy;
    let soo_capacity = alloc_policy.soo_capacity() as usize;
    let slot_size = policy.slot_size as usize;
    let soo_enabled = alloc_policy.soo_enabled;
    if size == 1 {
        if soo_enabled {
            common.set_full_soo();
        } else {
            reserve_empty_non_allocated_table_to_fit_new_size(common, policy, 1);
            increment_small_size_non_soo(common, alloc_policy);
        }
        let other_capacity = other.capacity();
        let other_slot: Ptr<rt::c_void> = if other_capacity <= soo_capacity {
            other.soo_data()
        } else if is_small_capacity(other_capacity) {
            other.single_non_soo_slot()
        } else {
            slot_address(
                other.slot_array(other_capacity),
                find_first_full_slot(0, other_capacity, other.control()),
                slot_size,
            )
        };
        // kSooEnabled=
        rt::known(copy_fn)(
            common.raw() as *mut rt::c_void,
            (if soo_enabled { common.soo_data_mut() } else { single_slot_address_no_soo_enabled(common) }).raw(),
            other_slot.raw(),
        );
        if soo_enabled {
            if alloc_policy.is_hashtablez_enabled() && should_sample_next_table() {
                grow_full_soo_table_to_next_capacity_force_sampling(common, policy);
            }
        } else {
            Ptr::to(&mut common.infoz()).record_storage_changed(1, 1);
        }
        return;
    }
    reserve_table_to_fit_new_size(common, policy, size);
    let blocked_element_count = common.blocked_element_count();
    common.infoz();
    let cap = common.capacity();
    let mut offset = cap;
    let hash_fn = policy.hash_fn(common);
    let hasher = policy.hash_slot;
    let seed = common.seed().seed();
    let target_slot_array = common.slot_array(cap);
    {
        let slot_size_2 = slot_size;
        let offset = offset.p();
        let a = move |_: Ptr<ctrl_t>, that_slot: Ptr<rt::c_void>| {
            // The table is guaranteed to be empty, so we can do faster than
            // a full `insert`.
            let hash: usize = rt::known(hasher)(hash_fn.raw(), that_slot.raw(), seed);
            let ctrl = common.control();
            let target = find_first_non_full(cap, ctrl, hash);
            *offset.m() = target.offset;
            set_ctrl_u8(*common, cap, ctrl, *offset, h2(hash), slot_size);
            rt::known(copy_fn)(
                common.raw() as *mut rt::c_void,
                slot_address(target_slot_array, *offset, slot_size).raw(),
                that_slot.raw(),
            );
        };
        iterate_over_full_slots_impl(*other, slot_size_2, a)
    }
    common.increment_size_with_n(size);
    reset_growth_left(cap, size.wrapping_add(blocked_element_count), common);
}

/// Type erased version of raw_hash_set::reserve. Requires:
///   1. `new_size > policy.soo_capacity`.
///   2. `new_size <= kMaxValidSize`.
pub unsafe fn reserve_table_to_fit_new_size(
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    mut new_size: usize,
) {
    let alloc_policy = policy.alloc_policy;
    new_size = new_size.min(max_valid_size(alloc_policy.key_size as usize, policy.slot_size as usize));
    let cap = common.capacity();
    if common.empty() && cap <= alloc_policy.soo_capacity() as usize {
        reserve_empty_non_allocated_table_to_fit_new_size(common, policy, new_size);
        return;
    }
    let max_size_before_growth: usize =
        if is_small_capacity(cap) { cap } else { common.size().wrapping_add(common.get_growth_left_total_slow(cap)) };
    if new_size <= max_size_before_growth {
        return;
    }
    reserve_allocated_table(common, policy, new_size);
}

pub unsafe fn prepare_insert_large_impl(
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    hash: usize,
    mask_empty: NonIterableBitMask<u32, 16>,
    mut target_group_offset: usize,
) -> Ptr<rt::c_void> {
    // When there are no deleted slots in the table
    // and growth_left is positive, we can insert at the first
    // empty slot in the probe sequence (target).
    if !common.get_growth_info_lower_bound().has_no_deleted_and_growth_left() {
        return prepare_insert_large_slow(common, policy, hash);
    }
    prepare_insert_common(common);
    common.overwrite_empty_as_full();
    let cap = common.capacity();
    target_group_offset = target_group_offset.wrapping_add(mask_empty.lowest_bit_set() as usize);
    target_group_offset &= cap;
    let slot_size = policy.slot_size as usize;
    // Compute before `set_ctrl` to avoid reloading `control`.
    let res = slot_address(common.slot_array(cap), target_group_offset, slot_size);
    set_ctrl_u8(*common, cap, common.control(), target_group_offset, h2(hash), slot_size);
    // Call NOINLINE function to move infoz instructions out of line.
    if common.has_infoz() {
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
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    hash: usize,
    mask_empty: NonIterableBitMask<u32, 16>,
    target_group_offset: usize,
) -> Ptr<rt::c_void> {
    // NOLINTNEXTLINE(misc-static-assert)
    prepare_insert_large_impl(common, policy, hash, mask_empty, target_group_offset)
}

/// Same as above, but with generations enabled, we may end up changing the seed,
/// which means we need to be able to recompute the hash.
pub unsafe fn prepare_insert_large_generations_enabled(
    common: Ptr<CommonFields>,
    policy: Ptr<PolicyFunctions>,
    mut hash: usize,
    mut mask_empty: NonIterableBitMask<u32, 16>,
    mut target_group_offset: usize,
    recompute_hash: FunctionRef<unsafe fn(usize, usize) -> usize>,
) -> Ptr<rt::c_void> {
    // NOLINTNEXTLINE(misc-static-assert)
    let cap = common.capacity();
    let growth_left = common.get_growth_left_total_slow(cap);
    // As an optimization, we avoid calling should_rehash_for_bug_detection if we
    // will end up rehashing anyways.
    if growth_left > 0 && common.should_rehash_for_bug_detection_on_insert() {
        // Move to a different heap allocation in order to detect bugs.
        resize_allocated_table_with_seed_change(common, policy, cap);
        hash = recompute_hash.call_2(common.seed().seed());
        let t = find_first_non_full_group(*common, hash);
        let target_group = t.first;
        mask_empty = t.second;
        target_group_offset = target_group.offset;
    }
    prepare_insert_large_impl(common, policy, hash, mask_empty, target_group_offset)
}

const _: () = assert!(size_of::<HeapPtrs>() == 8);

#[cfg(feature = "libv8.so")]
#[path = "../../../../../embed/third_party/abseil_cpp/absl/container/internal/raw_hash_set.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
