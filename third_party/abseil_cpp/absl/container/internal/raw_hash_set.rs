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

use crate::imports::{RawLog_31c60, RawLog_41f1a};
use crate::lib::__bit::countl::countl_zero_usize;
use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_JsType, vector__ConstructTransaction, vector_i32, vector_u16};
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::internal::endian::{Load64, Store64};
use crate::lib::third_party::abseil_cpp::absl::base::internal::unaligned_access::{UnalignedLoad64, UnalignedStore64};
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::log_severity;
use crate::lib::third_party::abseil_cpp::absl::base::macros::HardeningAbort;
use crate::lib::third_party::abseil_cpp::absl::base::prefetch::PrefetchToLocalCache;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::{
    absl_FunctionRef_fn_22b1b, absl_FunctionRef_fn_280ac,
};
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173, tie_FindInfo_e5b3, tuple_FindInfo_ref_e4d3};
use crate::src::base::hashing::hash;
use crate::src::common::globals::WasmCodePointer;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::common_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    AlignedType, Allocate, Deallocate, EqualElement, EqualElement_i32_equal_to_i32, EqualElement_u32_equal_to_u32,
    EqualElement_usize_equal_to_usize, HashElement, HashElement_Hash_i32_1_0, HashElement_Hash_u32_1_0,
    HashElement_Hash_usize_1_0, HashtableSooCapacity, HashtableTypeInfo, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::hash_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::{
    BitMask_u32_16, BitMask_usize_8_3, GroupPortableImpl, GroupSse2Impl, IsDeleted, IsEmpty, IsEmptyOrDeleted, IsFull,
    NonIterableBitMask_u32_16, TrailingZeros_usize, ctrl_t, ctrl_t_, op_ne, op_ne_BitMask_usize_8_3_ref,
};
use crate::third_party::abseil_cpp::absl::container::internal::hashtablez_sampler::{
    ForcedTrySample, HashtablezInfoHandle, ShouldSampleNextTable,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set_resize_impl::{
    ProbedItem16Bytes, ProbedItem4Bytes, ProbedItem8Bytes,
};
use crate::third_party::abseil_cpp::absl::hash::hash::HashOf_usize;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{Identifier, Node};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{Binding, Scope};
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::container_internal_HashElement_Hash_1_0_fd2cf;
#[cfg(feature = "torque_base")]
use crate::lib::__utility::pair::pair_61bd;
#[cfg(feature = "torque_base")]
use crate::src::base::hashing::hash_pair_usize_Symbol_ptr;
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::Item;
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::node_hash_map::NodeHashMapPolicy_5927;
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::node_hash_set::NodeHashSetPolicy_Item;
#[cfg(feature = "unittests")]
use crate::lib::__memory::unique_ptr::unique_ptr_MoveOnlyAny;
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::vector_ASTNode_ptr;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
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
use crate::include::cppgc::trace_trait::TraceDescriptor;
#[cfg(feature = "v8")]
use crate::lib::__functional::operations::equal_to_pair_OpIndex_i32;
#[cfg(feature = "v8")]
use crate::lib::__memory::allocator::allocator_9bdd;
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::unique_ptr_TypedSlots;
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::{
    pair_1028, pair_BasicBlock_ptr_MaybeSnapshot, pair_DeoptFrame_ptr_pair_Register_i32, pair_NodeBase_ptr_Snapshot,
    pair_const_BlockIndex_035c, pair_const_OpIndex_ZoneVector_OpIndex, pair_const_V_String__c781, pair_const_i32_9ae8,
};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::{vector_PooledPage, vector_PooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::SmallVector_Tagged_HeapObject_1;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position::SourcePosition;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::Instruction;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{BaseData, MemoryAddress};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::AllocateOp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    Key, SnapshotTableKey_MapMaskAndOr_NoKeyData, SnapshotTableKey_ValueNode_ptr_NoKeyData,
    SnapshotTableKey_ValueType_NoKeyData, SnapshotTableKey_bool_NoKeyData,
    turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer_6c3f_Deduplicator;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
#[cfg(feature = "v8")]
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    DeallocateBackingArray_4_ZoneAllocator_i8, DeallocateBackingArray_4_allocator_i8,
    DeallocateBackingArray_8_ZoneAllocator_i8, container_internal_AllocPolicy_S_kP_a8ac7,
};
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_snapshot::CppGraphBuilderImpl_WrapperInfo;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::{MutablePage, hash_MutablePage_ptr};
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::{
    ParallelMoveResolver_GapMoveTargets, ParallelMoveResolver_Register_1_GapMoveTargets,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller_NodeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    DeoptFrame, InlinedAllocation, LoadTaggedField, NodeBase, Phi, ValueNode, VirtualObject,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::RegallocBlockInfo_RegallocLoopInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
#[cfg(feature = "v8")]
use crate::src::objects::objects::{Object_Hasher, Object_KeyEqualSafe};
#[cfg(feature = "v8")]
use crate::src::objects::string::String_;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_351e1, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::objects::union::Union_JSObject_bc8a;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface::TurboshaftGraphBuildingInterface_BlockPhis;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{
    ZoneAllocator, ZoneAllocator_1b93, ZoneAllocator_2516, ZoneAllocator_3338, ZoneAllocator_3628, ZoneAllocator_3672,
    ZoneAllocator_40c4, ZoneAllocator_4cc7, ZoneAllocator_5449, ZoneAllocator_5e4d, ZoneAllocator_6244,
    ZoneAllocator_6e76, ZoneAllocator_7189, ZoneAllocator_93c7, ZoneAllocator_9cbb, ZoneAllocator_eebc,
    ZoneAllocator_f68d, ZoneAllocator_pair_const_AllocateOp_ptr_u32, ZoneAllocator_pair_const_AstRawString_ptr_i32,
    ZoneAllocator_pair_const_Block_ptr_BlockPhis, ZoneAllocator_pair_const_ObjectField_Key,
    ZoneAllocator_pair_const_OpIndex_BlockIndex, ZoneAllocator_pair_const_Phi_ptr_Phi_ptr,
    ZoneAllocator_pair_const_ValueNode_ptr_isize, ZoneAllocator_pair_const_u32_u32,
    internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
};
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVector_pair_Phi_ptr_Key;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapPolicy_BasicBlock_ptr_MaybeSnapshot, FlatHashMapPolicy_BlockIndex_6995,
    FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32, FlatHashMapPolicy_NodeBase_ptr_Snapshot,
    FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex, FlatHashMapPolicy_V_String__6c52, FlatHashMapPolicy_i32_2a0c,
    FlatHashMapPolicy_pair_OpIndex_i32_b5c0,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetPolicy_f50e, FlatHashSetPolicy_string_view, flat_hash_set_string_view_8258,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::common::{CommonAccess, node_handle};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_OpIndex_equal_to_OpIndex, EqualElement_mutrtcvoid_Eq, EqualElement_string_view_StringEq,
    HashElement_Hash_OpIndex_1_0, HashElement_Hasher_0_8, HashElement_StringHash_1_0,
    container_internal_HashElement_Hash_1_0_bc3d7, map_slot_type_BasicBlock_ptr_MaybeSnapshot,
    map_slot_type_BlockIndex_f6c8, map_slot_type_DeoptFrame_ptr_pair_Register_i32, map_slot_type_NodeBase_ptr_Snapshot,
    map_slot_type_OpIndex_ZoneVector_OpIndex, map_slot_type_V_String__7626, map_slot_type_i32_ec83,
    map_slot_type_pair_OpIndex_i32_36c9,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEq_Eq, HashEq_Hash, StringEq, StringHash,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash_pair_OpIndex_i32;

pub static kDefaultIterSlot: rt::Global<i8> = rt::Global::zeroed();

/// We need one full byte followed by a sentinel byte for iterator::operator++.
pub static kSooControl: rt::Const<[ctrl_t; 2]> = rt::Const::new([0, ctrl_t_::kSentinel]);

/// We need one full byte followed by a sentinel byte for iterator::operator++.
pub static kInsertIteratorControl: rt::Const<[ctrl_t; 2]> = rt::Const::new([0, ctrl_t_::kSentinel]);

/// Returns "random" seed.
#[inline]
pub unsafe fn RandomSeed() -> usize {
    let kIncrement: usize = 0xad53;
    *RandomSeed_counter.p() = (*RandomSeed_counter.p()).wrapping_add(kIncrement);
    let value = *RandomSeed_counter.p();
    value ^ RandomSeed_counter.p() as usize
}

rt::thread_local! { pub static RandomSeed_counter: usize; }

pub unsafe fn ShouldRehashForBugDetection(capacity: usize) -> bool {
    // Note: we can't use the abseil-random library because abseil-random
    // depends on swisstable. We want to return true with probability
    // `min(1, RehashProbabilityConstant() / capacity())`. In order to do this,
    // we probe based on a random hash and see if the offset is less than
    // RehashProbabilityConstant().
    probe_seq_16::offset(&probe(ProbeCapacity { capacity }, HashOf_usize(&RandomSeed()))) < RehashProbabilityConstant()
}

/// Returns the offset of the new element after resize from capacity 1 to 3.
pub unsafe fn Resize1To3NewOffset(hash: usize) -> usize {
    // After resize from capacity 1 to 3, we always have exactly the slot with
    // index 1 occupied, so we need to insert either at index 0 or index 2.
    hash & 2
}

/// Returns the address of the ith slot in slots where each slot occupies
/// slot_size.
#[inline]
pub unsafe fn SlotAddress(slot_array: *mut rt::c_void, slot: usize, slot_size: usize) -> *mut rt::c_void {
    (slot_array as *mut i8).add(slot.wrapping_mul(slot_size)) as *mut rt::c_void
}

/// Returns the address of the slot `i` iterations after `slot` assuming each
/// slot has the specified size.
#[inline]
pub unsafe fn NextSlot(slot: *mut rt::c_void, slot_size: usize, i: usize) -> *mut rt::c_void {
    (slot as usize).wrapping_add(slot_size.wrapping_mul(i)) as *mut rt::c_void
}

/// Returns the address of the slot just before `slot` assuming each slot has the
/// specified size.
#[inline]
pub unsafe fn PrevSlot(slot: *mut rt::c_void, slot_size: usize) -> *mut rt::c_void {
    (slot as usize).wrapping_sub(slot_size) as *mut rt::c_void
}

/// Returns next per-table seed.
/// Must be defined out-of-line to avoid MSVC error C2482 on some platforms,
/// which is caused by non-constexpr initialization.
pub unsafe fn NextHashTableSeed() -> u8 { RandomSeed() as u8 }

/// Returns a pointer to a generation to use for an empty hashtable.
pub unsafe fn EmptyGeneration() -> *mut u8 {
    if SwisstableGenerationsEnabled() {
        let kNumEmptyGenerations: usize = 1024;
        return (EmptyGeneration_kEmptyGenerations.p() as *const u8).add(RandomSeed() % kNumEmptyGenerations)
            as *mut u8;
    }
    std::ptr::null_mut::<u8>()
}

pub static EmptyGeneration_kEmptyGenerations: rt::Const<[u8; 1024]> = rt::Const::new(rt::zeroed());

impl CommonFieldsGenerationInfoEnabled {
    /// Whether we should rehash on insert in order to detect bugs of using invalid
    /// references. We rehash on the first insertion after reserved_growth_ reaches
    /// 0 after a call to reserve. We also do a rehash with low probability
    /// whenever reserved_growth_ is zero.
    pub unsafe fn should_rehash_for_bug_detection_on_insert(this: *const Self, capacity: usize) -> bool {
        if (*this).reserved_growth_ == Self::kReservedGrowthJustRanOut {
            return true;
        }
        if (*this).reserved_growth_ > 0 {
            return false;
        }
        ShouldRehashForBugDetection(capacity)
    }

    /// Similar to above, except that we don't depend on reserved_growth_.
    pub unsafe fn should_rehash_for_bug_detection_on_move(this: *const Self, capacity: usize) -> bool {
        ShouldRehashForBugDetection(capacity)
    }
}

/// Probes an array of control bits using a probe sequence,
/// and returns the mask corresponding to the first group with a deleted or empty
/// slot.
#[inline]
pub unsafe fn probe_till_first_non_full_group(
    ctrl: *const ctrl_t,
    seq: *mut probe_seq_16,
    capacity: usize,
) -> NonIterableBitMask_u32_16 {
    loop {
        let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(seq)));
        let mask = g.MaskEmptyOrDeleted();
        if mask.to_bool() {
            return mask;
        }
        probe_seq_16::next(seq);
    }
}

pub unsafe fn find_first_non_full_from_h1(cap: usize, ctrl: *const ctrl_t, h1: usize) -> FindInfo {
    let mut seq = probe_h1(ProbeCapacity { capacity: cap }, h1);
    if IsEmptyOrDeleted(*ctrl.add(probe_seq_16::offset(&raw const seq))) {
        // probe_length=
        return FindInfo { offset: probe_seq_16::offset(&raw const seq), probe_length: 0 };
    }
    let mask = probe_till_first_non_full_group(ctrl, &raw mut seq, cap);
    FindInfo {
        offset: probe_seq_16::offset_usize(&raw const seq, mask.container_internal_LowestBitSet_const_51005() as usize),
        probe_length: probe_seq_16::index(&raw const seq),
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
pub unsafe fn find_first_non_full_group(
    common: CommonFields,
    hash: usize,
) -> pair<FindInfo, NonIterableBitMask_u32_16> {
    let mut seq = probe_CommonFields_ref(common, hash);
    let mask = probe_till_first_non_full_group(common.control(), &raw mut seq, common.capacity());
    pair::<FindInfo, NonIterableBitMask_u32_16>::__Cr_new_T_T_141_d5787(
        FindInfo { offset: probe_seq_16::offset(&raw const seq), probe_length: probe_seq_16::index(&raw const seq) },
        mask,
    )
}

/// Whether a table fits in half a group. A half-group table fits entirely into a
/// probing group, i.e., has a capacity < `Group::kWidth`.
///
/// In half-group mode we are able to use the whole capacity. The extra control
/// bytes give us at least one "empty" control byte to stop the iteration.
/// This is important to make 1 a valid capacity.
///
/// In half-group mode only the first `capacity` control bytes after the sentinel
/// are valid. The rest contain dummy ctrl_t::kEmpty values that do not
/// represent a real slot.
#[inline]
pub unsafe fn is_half_group(capacity: usize) -> bool { capacity < GroupSse2Impl::kWidth - 1 }

pub unsafe fn local_IterateOverFullSlotsImpl_Lambda_CommonFields_ref_usize_Lambda_227_38e29(
    c: CommonFields,
    slot_size: usize,
    cb: Copy__Lambda,
) {
    let cap = c.capacity();
    let mut ctrl = c.control() as *const ctrl_t;
    let mut slot = c.slot_array(cap);
    if is_half_group(cap) {
        // Mirrored/cloned control bytes in half-group table are also located in the
        // first group (starting from position 0). We are taking group from position
        // `capacity` in order to avoid duplicates.

        // Half-group tables capacity fits into portable group, where
        // GroupPortableImpl::MaskFull is more efficient for the
        // capacity <= GroupPortableImpl::kWidth.
        // Group starts from kSentinel slot, so indices in the mask will
        // be increased by 1.
        let mask = GroupPortableImpl::new(ctrl.add(cap)).MaskFull();
        ctrl = ctrl.sub(1);
        slot = PrevSlot(slot, slot_size);
        let mut begin_1 = mask.begin();
        let end_1 = mask.container_internal_end_const_905e5();
        while op_ne_BitMask_usize_8_3_ref(begin_1, end_1) {
            let i = begin_1.container_internal_op_deref_const_6c724();
            Copy__Lambda::call(&raw const cb, ctrl.offset(i as isize), SlotAddress(slot, i as usize, slot_size));
            BitMask_usize_8_3::container_internal_op_inc_8bb74(&raw mut begin_1);
        }
        return;
    }
    let mut remaining = c.size();
    while remaining != 0 {
        let range_2 = GroupSse2Impl::new(ctrl).MaskFull();
        let mut begin_2 = range_2.begin();
        let end_2 = range_2.container_internal_end_const_ddf3a();
        while op_ne(begin_2, end_2) {
            let i = begin_2.container_internal_op_deref_const_a6164();
            Copy__Lambda::call(&raw const cb, ctrl.offset(i as isize), SlotAddress(slot, i as usize, slot_size));
            remaining = remaining.wrapping_sub(1);
            BitMask_u32_16::container_internal_op_inc_2d63d(&raw mut begin_2);
        }
        ctrl = ctrl.add(GroupSse2Impl::kWidth);
        slot = NextSlot(slot, slot_size, GroupSse2Impl::kWidth);
    }
    // NOTE: erasure of the current element is allowed in callback for
    // absl::erase_if specialization. So we use `>=`.
}

pub unsafe fn local_IterateOverFullSlotsImpl_Lambda_CommonFields_ref_usize_Lambda_227_80a1d(
    c: CommonFields,
    slot_size: usize,
    cb: DestroySlots_Lambda,
) {
    let cap = c.capacity();
    let mut ctrl = c.control() as *const ctrl_t;
    let mut slot = c.slot_array(cap);
    if is_half_group(cap) {
        // Mirrored/cloned control bytes in half-group table are also located in the
        // first group (starting from position 0). We are taking group from position
        // `capacity` in order to avoid duplicates.

        // Half-group tables capacity fits into portable group, where
        // GroupPortableImpl::MaskFull is more efficient for the
        // capacity <= GroupPortableImpl::kWidth.
        // Group starts from kSentinel slot, so indices in the mask will
        // be increased by 1.
        let mask = GroupPortableImpl::new(ctrl.add(cap)).MaskFull();
        ctrl = ctrl.sub(1);
        slot = PrevSlot(slot, slot_size);
        let mut begin_1 = mask.begin();
        let end_1 = mask.container_internal_end_const_905e5();
        while op_ne_BitMask_usize_8_3_ref(begin_1, end_1) {
            let i = begin_1.container_internal_op_deref_const_6c724();
            DestroySlots_Lambda::call(&raw const cb, ctrl.offset(i as isize), SlotAddress(slot, i as usize, slot_size));
            BitMask_usize_8_3::container_internal_op_inc_8bb74(&raw mut begin_1);
        }
        return;
    }
    let mut remaining = c.size();
    while remaining != 0 {
        let range_2 = GroupSse2Impl::new(ctrl).MaskFull();
        let mut begin_2 = range_2.begin();
        let end_2 = range_2.container_internal_end_const_ddf3a();
        while op_ne(begin_2, end_2) {
            let i = begin_2.container_internal_op_deref_const_a6164();
            DestroySlots_Lambda::call(&raw const cb, ctrl.offset(i as isize), SlotAddress(slot, i as usize, slot_size));
            remaining = remaining.wrapping_sub(1);
            BitMask_u32_16::container_internal_op_inc_2d63d(&raw mut begin_2);
        }
        ctrl = ctrl.add(GroupSse2Impl::kWidth);
        slot = NextSlot(slot, slot_size, GroupSse2Impl::kWidth);
    }
    // NOTE: erasure of the current element is allowed in callback for
    // absl::erase_if specialization. So we use `>=`.
}

pub unsafe fn IterateOverFullSlotsImpl_FunctionRef_fn(
    c: CommonFields,
    slot_size: usize,
    cb: absl_FunctionRef_fn_22b1b,
) {
    let cap = c.capacity();
    let mut ctrl = c.control() as *const ctrl_t;
    let mut slot = c.slot_array(cap);
    if is_half_group(cap) {
        // Mirrored/cloned control bytes in half-group table are also located in the
        // first group (starting from position 0). We are taking group from position
        // `capacity` in order to avoid duplicates.

        // Half-group tables capacity fits into portable group, where
        // GroupPortableImpl::MaskFull is more efficient for the
        // capacity <= GroupPortableImpl::kWidth.
        // Group starts from kSentinel slot, so indices in the mask will
        // be increased by 1.
        let mask = GroupPortableImpl::new(ctrl.add(cap)).MaskFull();
        ctrl = ctrl.sub(1);
        slot = PrevSlot(slot, slot_size);
        let mut begin_1 = mask.begin();
        let end_1 = mask.container_internal_end_const_905e5();
        while op_ne_BitMask_usize_8_3_ref(begin_1, end_1) {
            let i = begin_1.container_internal_op_deref_const_6c724();
            cb.call_T_T_const(ctrl.offset(i as isize), SlotAddress(slot, i as usize, slot_size));
            BitMask_usize_8_3::container_internal_op_inc_8bb74(&raw mut begin_1);
        }
        return;
    }
    let mut remaining = c.size();
    while remaining != 0 {
        let range_2 = GroupSse2Impl::new(ctrl).MaskFull();
        let mut begin_2 = range_2.begin();
        let end_2 = range_2.container_internal_end_const_ddf3a();
        while op_ne(begin_2, end_2) {
            let i = begin_2.container_internal_op_deref_const_a6164();
            cb.call_T_T_const(ctrl.offset(i as isize), SlotAddress(slot, i as usize, slot_size));
            remaining = remaining.wrapping_sub(1);
            BitMask_u32_16::container_internal_op_inc_2d63d(&raw mut begin_2);
        }
        ctrl = ctrl.add(GroupSse2Impl::kWidth);
        slot = NextSlot(slot, slot_size, GroupSse2Impl::kWidth);
    }
    // NOTE: erasure of the current element is allowed in callback for
    // absl::erase_if specialization. So we use `>=`.
}

impl CommonFields {
    pub unsafe fn AssertInSooModeImpl(this: *const Self) {}

    pub unsafe fn AssertNotDebugCapacityImpl(this: *const Self) {
        let cap = (*this).maybe_invalid_capacity();
        if cap.IsDestroyed() {
            let absl_raw_log_internal_basename: *const i8 =
                c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.cc".as_ptr().add(53);
            RawLog_31c60(
                log_severity::kFatal,
                absl_raw_log_internal_basename,
                297,
                c"Use of destroyed hash table.".as_ptr(),
            );
            rt::trap();
        }
        if SwisstableGenerationsEnabled() && cap.IsMovedFrom() {
            if cap.IsSelfMovedFrom() {
                // If this log triggers, then a hash table was move-assigned to itself
                // and then used again later without being reinitialized.
                let absl_raw_log_internal_basename: *const i8 =
                    c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.cc".as_ptr().add(53);
                RawLog_31c60(
                    log_severity::kFatal,
                    absl_raw_log_internal_basename,
                    303,
                    c"Use of self-move-assigned hash table.".as_ptr(),
                );
                rt::trap();
            }
            let absl_raw_log_internal_basename: *const i8 =
                c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.cc".as_ptr().add(53);
            RawLog_31c60(
                log_severity::kFatal,
                absl_raw_log_internal_basename,
                305,
                c"Use of moved-from hash table.".as_ptr(),
            );
            rt::trap();
        }
    }

    pub unsafe fn AnnotateForBugDetectionOnMoveImpl(this: *mut Self, that: *mut Self, policy: *const PolicyFunctions) {
        if !SwisstableGenerationsEnabled() {
            return;
        }
        Self::set_capacity_HashtableCapacity(
            that,
            if this == that { HashtableCapacity::CreateSelfMovedFrom() } else { HashtableCapacity::CreateMovedFrom() },
        );
        if !(*this).maybe_invalid_capacity().IsValid()
            || (*this).capacity() == (*(*policy).alloc_policy).base.soo_capacity() as usize
        {
            return;
        }
        if !(*this).empty() && (*this).should_rehash_for_bug_detection_on_move() {
            ResizeAllocatedTableWithSeedChange(this, policy, (*this).capacity());
        }
    }
}

/// Applies the following mapping to every byte in the control array:
///   * kDeleted -> kEmpty
///   * kEmpty -> kEmpty
///   * _ -> kDeleted
/// PRECONDITION:
///   IsValidCapacity(capacity)
///   ctrl[capacity] == ctrl_t::kSentinel
///   ctrl[i] != ctrl_t::kSentinel for all i < capacity
pub unsafe fn ConvertDeletedToEmptyAndFullToDeleted(ctrl: *mut ctrl_t, capacity: usize) {
    let mut pos = ctrl;
    while pos < ctrl.add(capacity) {
        GroupSse2Impl::new(pos).ConvertSpecialToEmptyAndFullToDeleted(pos);
        pos = pos.add(GroupSse2Impl::kWidth);
    }
    // Copy the cloned ctrl bytes.
    rt::memcpy_inline(ctrl.add(capacity).add(1) as *mut rt::c_void, ctrl as *const rt::c_void, NumClonedBytes());
    *ctrl.add(capacity) = ctrl_t_::kSentinel;
}

/// Iterates over all full slots and calls `cb(const ctrl_t*, void*)`.
/// No insertion to the table is allowed during `cb` call.
/// Erasure is allowed only for the element passed to the callback.
/// The table must not be in SOO mode.
pub unsafe fn IterateOverFullSlots(c: *const CommonFields, slot_size: usize, cb: absl_FunctionRef_fn_22b1b) {
    IterateOverFullSlotsImpl_FunctionRef_fn(*c, slot_size, cb);
}

impl CommonFields {
    /// Initializes the GrowthInfo assuming we can grow `growth_left` elements
    /// and there are no kDeleted slots in the table.
    pub unsafe fn InitGrowthLeftNoDeleted(this: *mut Self, growth_left: usize, capacity: usize) {
        if capacity <= GrowthInfoLowerBound::kMaxGrowthLeftLowerBound {
            HashtableInlineData::set_growth_info_lower_bound(
                &raw mut (*this).inline_data_,
                GrowthInfoLowerBound::new(growth_left as u8),
            );
        } else {
            let lower_bound = growth_left.min(GrowthInfoLowerBound::kMaxGrowthLeftLowerBound);
            HashtableInlineData::set_growth_info_lower_bound(
                &raw mut (*this).inline_data_,
                GrowthInfoLowerBound::new(lower_bound as u8),
            );
            Self::SetGrowthInfoOverflow(this, growth_left.wrapping_sub(lower_bound));
        }
    }

    /// The number of slots we can still fill without needing to rehash.
    /// Hot code paths should try to work with GetGrowthLeftLowerBound() instead.
    pub unsafe fn GetGrowthLeftTotalSlow(this: *const Self, capacity: usize) -> usize {
        let mut result = (*this).inline_data_.growth_info_lower_bound().GetGrowthLeft() as usize;
        if capacity > GrowthInfoLowerBound::kMaxGrowthLeftLowerBound {
            result = result.wrapping_add((*this).GetOverflowGrowthLeft());
        }
        result
    }

    /// Modifies the GrowthInfo to mark full element as empty.
    pub unsafe fn OverwriteFullAsEmpty(this: *mut Self) {
        if ((*this).inline_data_.growth_info_lower_bound().GetGrowthLeft() as usize)
            < GrowthInfoLowerBound::kMaxGrowthLeftLowerBound
        {
            HashtableInlineData::overwrite_full_as_empty_in_lower_bound(&raw mut (*this).inline_data_);
        } else {
            Self::SetGrowthInfoOverflow(this, (*this).GetOverflowGrowthLeft().wrapping_add(1));
        }
    }

    /// Returns a GrowthInfoLowerBound object containing the information
    /// about minimum growth left.
    /// It guarantees that GetGrowthLeft() will be > 0 if GetGrowthLeftTotal() > 0.
    /// It may optionally borrow some growth left from the full_growth_info.
    pub unsafe fn RebalanceGrowthLeftLowerBound(this: *mut Self, capacity: usize) -> GrowthInfoLowerBound {
        let growth_left_lower_bound = (*this).GetGrowthInfoLowerBound();
        // For tables with deleted slots, we often call rebalance even if
        // we have growth left in the lower bound.
        if capacity <= GrowthInfoLowerBound::kMaxGrowthLeftLowerBound
            || growth_left_lower_bound.HasDeletedAndGrowthLeft()
        {
            growth_left_lower_bound
        } else {
            Self::RebalanceGrowthLeftLowerBoundLargeCapacity(this)
        }
    }

    #[inline(never)]
    pub unsafe fn RebalanceGrowthLeftLowerBoundLargeCapacity(this: *mut Self) -> GrowthInfoLowerBound {
        let overflow_growth_left = (*this).GetOverflowGrowthLeft();
        let lower_bound_growth_left = (*this).GetGrowthLeftLowerBound();
        let overflow_to_lower_bound_size = overflow_growth_left
            .min(GrowthInfoLowerBound::kMaxGrowthLeftLowerBound.wrapping_sub(lower_bound_growth_left));
        Self::SetGrowthInfoOverflow(this, overflow_growth_left.wrapping_sub(overflow_to_lower_bound_size));
        HashtableInlineData::increment_growth_info_lower_bound(
            &raw mut (*this).inline_data_,
            overflow_to_lower_bound_size,
        );
        let result = (*this).GetGrowthInfoLowerBound();
        result
    }

    pub unsafe fn infoz_from_control(this: *const Self, ctrl: *mut ctrl_t) -> HashtablezInfoHandle {
        // growth_info is stored before control bytes.
        let mut res = rt::room!(HashtablezInfoHandle);
        let src = (ctrl as *mut i8)
            .offset((MetadataBeforeControlSize(/* has_infoz= */ true, (*this).capacity()) as isize).wrapping_neg())
            as *mut rt::c_void;
        rt::memcpy_inline(&raw mut res as *mut rt::c_void, src, size_of::<HashtablezInfoHandle>());
        res
    }

    pub unsafe fn infoz_ptr(this: *const Self) -> HashtablezInfoHandle {
        Self::infoz_from_control(this, (*this).control())
    }

    pub unsafe fn set_infoz(this: *mut Self, mut infoz: HashtablezInfoHandle) {
        let dst = ((*this).control() as *mut i8)
            .offset((MetadataBeforeControlSize(/* has_infoz= */ true, (*this).capacity()) as isize).wrapping_neg())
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
pub unsafe fn CustomAllocate(
    alloc_size: usize,
    policy: *const AllocPolicy,
    common: *mut CommonFields,
) -> *mut rt::c_void {
    let custom = policy as *const CustomAllocPolicy;
    rt::known((*custom).alloc_)(CustomAllocPolicy::get_char_alloc(custom, common), alloc_size)
}

#[inline(never)]
#[cold]
pub unsafe fn CustomDeallocate(
    backing_array: *mut rt::c_void,
    alloc_size: usize,
    policy: *const AllocPolicy,
    common: *mut CommonFields,
) {
    let custom = policy as *const CustomAllocPolicy;
    rt::known((*custom).dealloc)(CustomAllocPolicy::get_char_alloc(custom, common), backing_array, alloc_size);
}

pub unsafe fn DeallocBackingArrayImpl_usize(
    c: *mut CommonFields,
    policy: *const AllocPolicy,
    capacity: usize,
    ctrl: *mut ctrl_t,
    slot_size: usize,
    has_infoz: bool,
    blocked_element_count: usize,
) {
    let layout = RawHashSetLayout::new_usize(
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
        DeallocateBackingArray_8_allocator_i8(c as *mut rt::c_void, backing_array, alloc_size);
    } else {
        CustomDeallocate(backing_array, alloc_size, policy, c);
    }
}

pub unsafe fn DeallocBackingArrayImpl(c: *mut CommonFields, policy: *const AllocPolicy) {
    DeallocBackingArrayImpl_usize(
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
/// REQUIRES: c.capacity > raw_hash_set::DefaultCapacity().
pub unsafe fn UnregisterAndDeallocBackingArray(
    c: *mut CommonFields,
    policy: *const DtorPolicy,
    dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
    alloc_: *mut rt::c_void,
) {
    HashtablezInfoHandle::Unregister(&mut CommonFields::infoz(c));
    // Read `c.capacity()` after `Unregister()` so `inline_data_` does not need
    // to be spilled across the cold `UnsampleSlow` call (it is reloaded afterward
    // for `has_infoz()` and `blocked_element_count()` anyway).
    let layout = RawHashSetLayout::new_usize(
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

pub unsafe fn ResetGrowthLeft(capacity: usize, occupied_elements: usize, common: *mut CommonFields) {
    CommonFields::InitGrowthLeftNoDeleted(common, CapacityToGrowth(capacity).wrapping_sub(occupied_elements), capacity);
}

/// Finds guaranteed to exists empty slot from the given position.
/// NOTE: this function is almost never triggered inside of the
/// DropDeletesWithoutResize, so we keep it simple.
/// The table is rather sparse, so empty slot will be found very quickly.
pub unsafe fn FindEmptySlot(start: usize, end: usize, ctrl: *const ctrl_t) -> usize {
    for i in start..end {
        if IsEmpty(*ctrl.add(i)) {
            return i;
        }
    }
    rt::trap()
}

/// Finds guaranteed to exist full slot starting from the given position.
/// NOTE: this function is only triggered for rehash(0), when we need to
/// go back to SOO state, so we keep it simple.
pub unsafe fn FindFirstFullSlot(start: usize, end: usize, ctrl: *const ctrl_t) -> usize {
    for i in start..end {
        if IsFull(*ctrl.add(i)) {
            return i;
        }
    }
    rt::trap()
}

pub unsafe fn PrepareInsertCommon(common: *mut CommonFields) { CommonFields::increment_size(common); }

/// Sets sanitizer poisoning for slot corresponding to control byte being set.
#[inline]
pub unsafe fn DoSanitizeOnSetCtrl(c: CommonFields, i: usize, h: ctrl_t, slot_size: usize) {
    let cap = c.capacity();
    (c.slot_array(cap) as *const i8).add(i.wrapping_mul(slot_size));
    IsFull(h);
}

/// Sets `ctrl[i]` to `h`.
///
/// Unlike setting it directly, this function will perform bounds checks and
/// mirror the value to the cloned tail if necessary.
#[inline]
pub unsafe fn SetCtrlNoSanitizeImpl(cap: usize, ctrl: *mut ctrl_t, i: usize, h: ctrl_t) {
    // Select the base pointer rather than the index so `ctrl + cap + 1` does not
    // depend on `i`. When inlined, it can reuse `ctrl + cap` from `slot_array`
    // and be hoisted out of loops.
    let cloned_ctrl_base: *mut ctrl_t = if i < NumClonedBytes() { ctrl.add(cap).add(1) } else { ctrl };
    *ctrl.add(i) = h;
    *cloned_ctrl_base.add(i) = h;
}

#[inline]
pub unsafe fn SetCtrl_ctrl_t(c: CommonFields, cap: usize, ctrl: *mut ctrl_t, i: usize, h: ctrl_t, slot_size: usize) {
    DoSanitizeOnSetCtrl(c, i, h, slot_size);
    SetCtrlNoSanitizeImpl(cap, ctrl, i, h);
}

#[inline]
pub unsafe fn SetCtrl(c: CommonFields, cap: usize, ctrl: *mut ctrl_t, i: usize, h: u8, slot_size: usize) {
    SetCtrl_ctrl_t(c, cap, ctrl, i, h as ctrl_t, slot_size);
}

/// Sets `ctrl[i]` to `ctrl_t::kSentinel`.
///
/// Unlike setting it directly, this function will perform bounds checks and
/// mirror the value to the cloned tail if necessary.
#[inline]
pub unsafe fn BlockCtrl(cap: usize, ctrl: *mut ctrl_t, i: usize) {
    SetCtrlNoSanitizeImpl(cap, ctrl, i, ctrl_t_::kSentinel);
}

/// Like SetCtrl, but in a single group table, we can save some operations when
/// setting the cloned control byte.
#[inline]
pub unsafe fn SetCtrlInSingleGroupTable_ctrl_t(
    c: CommonFields,
    cap: usize,
    ctrl: *mut ctrl_t,
    i: usize,
    h: ctrl_t,
    slot_size: usize,
) {
    DoSanitizeOnSetCtrl(c, i, h, slot_size);
    *ctrl.add(i) = h;
    *ctrl.add(i.wrapping_add(cap).wrapping_add(1)) = h;
}

/// Overload for setting to an occupied `h2_t` rather than a special `ctrl_t`.
#[inline]
pub unsafe fn SetCtrlInSingleGroupTable(
    c: CommonFields,
    cap: usize,
    ctrl: *mut ctrl_t,
    i: usize,
    h: u8,
    slot_size: usize,
) {
    SetCtrlInSingleGroupTable_ctrl_t(c, cap, ctrl, i, h as ctrl_t, slot_size);
}

pub unsafe fn BlockControlBytes(capacity: usize, ctrl: *mut ctrl_t, mut blocked_element_count: usize) {
    while blocked_element_count > 0 {
        BlockCtrl(capacity, ctrl, capacity.wrapping_sub(blocked_element_count));
        blocked_element_count = blocked_element_count.wrapping_sub(1);
    }
}

pub unsafe fn DropDeletesWithoutResizeAndPrepareInsert(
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
    ConvertDeletedToEmptyAndFullToDeleted(ctrl, capacity);
    BlockControlBytes(capacity, ctrl, blocked_element_count);
    let hash_fn = PolicyFunctions::hash_fn(policy, common);
    let hasher = (*policy).hash_slot;
    let transfer_n = (*policy).transfer_n;
    let slot_size = (*policy).slot_size as usize;
    let mut total_probe_length: usize = 0;
    let mut slot_ptr = SlotAddress(slot_array, 0, slot_size);
    // The index of an empty slot that can be used as temporary memory for
    // the swap operation.
    let kUnknownId: usize = usize::MAX;
    let mut tmp_space_id = kUnknownId;
    let mut i: usize = 0;
    while i != capacity {
        'next: {
            if IsEmpty(*ctrl.add(i)) {
                tmp_space_id = i;
                break 'next;
            }
            if !IsDeleted(*ctrl.add(i)) {
                break 'next;
            }
            let hash: usize = rt::known(hasher)(hash_fn, slot_ptr, (*common).seed().seed());
            let target = find_first_non_full(capacity, ctrl, hash);
            let new_i = target.offset;
            total_probe_length = total_probe_length.wrapping_add(target.probe_length);
            // Verify if the old and new i fall within the same group wrt the hash.
            // If they do, we don't need to move the object as it falls already in the
            // best probe we can.
            let probe_offset = probe_seq_16::offset(&probe(ProbeCapacity { capacity }, hash));
            let h2 = H2(hash);
            let probe_index = DropDeletesWithoutResizeAndPrepareInsert_Lambda { probe_offset, capacity };
            // Element doesn't move.
            if DropDeletesWithoutResizeAndPrepareInsert_Lambda::call(&raw const probe_index, new_i)
                == DropDeletesWithoutResizeAndPrepareInsert_Lambda::call(&raw const probe_index, i)
            {
                SetCtrl(*common, capacity, ctrl, i, h2, slot_size);
                break 'next;
            }
            let new_slot_ptr = SlotAddress(slot_array, new_i, slot_size);
            if IsEmpty(*ctrl.add(new_i)) {
                // Transfer element to the empty spot.
                // SetCtrl poisons/unpoisons the slots so we have to call it at the
                // right time.
                SetCtrl(*common, capacity, ctrl, new_i, h2, slot_size);
                rt::known(transfer_n)(set, new_slot_ptr, slot_ptr, 1);
                SetCtrl_ctrl_t(*common, capacity, ctrl, i, ctrl_t_::kEmpty, slot_size);
                // Initialize or change empty space id.
                tmp_space_id = i;
            } else {
                SetCtrl(*common, capacity, ctrl, new_i, h2, slot_size);
                // Until we are done rehashing, DELETED marks previously FULL slots.

                if tmp_space_id == kUnknownId {
                    tmp_space_id = FindEmptySlot(i.wrapping_add(1), capacity, ctrl);
                }
                let tmp_space = SlotAddress(slot_array, tmp_space_id, slot_size);
                // Swap i and new_i elements.
                rt::known(transfer_n)(set, tmp_space, new_slot_ptr, 1);
                rt::known(transfer_n)(set, new_slot_ptr, slot_ptr, 1);
                rt::known(transfer_n)(set, slot_ptr, tmp_space, 1);
                // repeat the processing of the ith slot
                i = i.wrapping_sub(1);
                slot_ptr = PrevSlot(slot_ptr, slot_size);
            }
        }
        i = i.wrapping_add(1);
        slot_ptr = NextSlot(slot_ptr, slot_size, 1);
    }
    // Prepare insert for the new element.
    PrepareInsertCommon(common);
    ResetGrowthLeft(capacity, (*common).size().wrapping_add(blocked_element_count), common);
    let find_info = find_first_non_full(capacity, ctrl, new_hash);
    SetCtrl(*common, capacity, ctrl, find_info.offset, H2(new_hash), slot_size);
    HashtablezInfoHandle::RecordInsertMiss(&mut CommonFields::infoz(common), new_hash, find_info.probe_length);
    HashtablezInfoHandle::RecordRehash(&mut CommonFields::infoz(common), total_probe_length);
    SlotAddress(slot_array, find_info.offset, slot_size)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DropDeletesWithoutResizeAndPrepareInsert_Lambda {
    pub probe_offset: usize,
    pub capacity: usize,
}

impl DropDeletesWithoutResizeAndPrepareInsert_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, pos: usize) -> usize {
        (pos.wrapping_sub((*this).probe_offset) & (*this).capacity) / GroupSse2Impl::kWidth
    }
}

pub unsafe fn WasNeverFull(capacity: usize, ctrl: *mut ctrl_t, index: usize) -> bool {
    if is_single_group(capacity) {
        return true;
    }
    let index_before = index.wrapping_sub(GroupSse2Impl::kWidth) & capacity;
    let empty_after = GroupSse2Impl::new(ctrl.add(index)).MaskEmpty();
    let empty_before = GroupSse2Impl::new(ctrl.add(index_before)).MaskEmpty();
    // We count how many consecutive non empties we have to the right and to the
    // left of `it`. If the sum is >= kWidth then there is at least one probe
    // window that might have seen a full group.
    empty_before.to_bool()
        && empty_after.to_bool()
        && (empty_after.TrailingZeros() as usize).wrapping_add(empty_before.LeadingZeros() as usize)
            < GroupSse2Impl::kWidth
}

/// Updates the control bytes to indicate a completely empty table such that all
/// control bytes are kEmpty except for the kSentinel bytes.
/// If the table has blocked elements, last `blocked_element_count` are set to
/// kSentinel.
pub unsafe fn ResetCtrl(
    capacity: usize,
    ctrl: *mut ctrl_t,
    slot_array: *mut rt::c_void,
    slot_size: usize,
    blocked_element_count: usize,
) {
    if capacity <= ResetCtrl_kTwoGroupCapacity {
        if IsSmallCapacity(capacity) {
            return;
        }
        rt::memset_inline(ctrl as *mut rt::c_void, ctrl_t_::kEmpty as i32, GroupSse2Impl::kWidth);
        rt::memset_inline(ctrl.add(capacity) as *mut rt::c_void, ctrl_t_::kEmpty as i32, GroupSse2Impl::kWidth);
        if capacity == ResetCtrl_kTwoGroupCapacity {
            rt::memset_inline(
                ctrl.add(GroupSse2Impl::kWidth) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
        }
    } else {
        rt::memset(
            ctrl as *mut rt::c_void,
            ctrl_t_::kEmpty as i32,
            capacity.wrapping_add(1).wrapping_add(NumClonedBytes()),
        );
    }
    *ctrl.add(capacity) = ctrl_t_::kSentinel;
    BlockControlBytes(capacity, ctrl, blocked_element_count);
}

pub const ResetCtrl_kTwoGroupCapacity: usize = 2 * GroupSse2Impl::kWidth - 1;

/// Initializes control bytes for growing from capacity 1 to 3.
/// `orig_h2` is placed in the position `SooSlotIndex()`.
/// `new_h2` is placed in the position `new_offset`.
#[inline(always)]
pub unsafe fn InitializeThreeElementsControlBytes(orig_h2: u8, new_h2: u8, new_offset: usize, new_ctrl: *mut ctrl_t) {
    // The first 8 bytes, where SOO slot original and mirrored positions are
    // replaced with 0.
    // Result will look like: E0ESE0EE
    let soo_h2 = orig_h2 as usize;
    let new_h2_xor_empty = (new_h2 ^ ctrl_t_::kEmpty as u8) as usize;
    // Fill the original and mirrored bytes for SOO slot.
    // Result will look like:
    // EHESEHEE
    // Where H = soo_h2, E = kEmpty, S = kSentinel.
    let mut first_ctrl_bytes = soo_h2.wrapping_shl(8usize.wrapping_mul(SooSlotIndex()) as u32)
        | InitializeThreeElementsControlBytes_kFirstCtrlBytesWithZeroes
        | soo_h2.wrapping_shl(8usize.wrapping_mul(InitializeThreeElementsControlBytes_kMirroredSooSlotIndex) as u32);
    // Replace original and mirrored empty bytes for the new position.
    // Result for new_offset 0 will look like:
    // NHESNHEE
    // Where H = soo_h2, N = H2(new_hash), E = kEmpty, S = kSentinel.
    // Result for new_offset 2 will look like:
    // EHNSEHNE
    first_ctrl_bytes ^= new_h2_xor_empty.wrapping_shl(8usize.wrapping_mul(new_offset) as u32);
    let new_mirrored_offset = new_offset.wrapping_add(InitializeThreeElementsControlBytes_kNewCapacity).wrapping_add(1);
    first_ctrl_bytes ^= new_h2_xor_empty.wrapping_shl(8usize.wrapping_mul(new_mirrored_offset) as u32);
    // Fill last bytes with kEmpty.
    rt::memset_inline(
        new_ctrl.add(InitializeThreeElementsControlBytes_kNewCapacity) as *mut rt::c_void,
        ctrl_t_::kEmpty as i32,
        GroupSse2Impl::kWidth,
    );
    // Overwrite the first 8 bytes with first_ctrl_bytes.
    Store64(new_ctrl as *mut rt::c_void, first_ctrl_bytes);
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

pub const InitializeThreeElementsControlBytes_kNewCapacity: usize = 3;

pub const InitializeThreeElementsControlBytes_kMirroredSooSlotIndex: usize = 5;

/// The first 8 bytes, where SOO slot original and mirrored positions are
/// replaced with 0.
/// Result will look like: E0ESE0EE
pub const InitializeThreeElementsControlBytes_kFirstCtrlBytesWithZeroes: usize = 9259401387916132480;

/// Clears the backing array and sets the common fields to the default values for
/// empty non-allocated tables. REQUIRES: c.capacity > policy.soo_capacity.
pub unsafe fn ClearBackingArrayNoReuse(c: *mut CommonFields, policy: *const AllocPolicy) {
    // We need to record infoz before calling dealloc, which will unregister
    // infoz. Check `IsSampled()` once so `c.infoz()` is not re-evaluated before
    // each cold Hashtablez call.
    let infoz = CommonFields::infoz(c);
    infoz.IsSampled();
    DeallocBackingArrayImpl(c, policy);
    *c = if (*policy).base.soo_enabled {
        CommonFields::new(soo_tag_t { _empty: 0 })
    } else {
        CommonFields::new_non_soo_tag_t(non_soo_tag_t { _empty: 0 })
    };
}

pub unsafe fn SingleSlotAddress_0(c: *mut CommonFields) -> *mut rt::c_void { (*c).single_non_soo_slot() }

pub unsafe fn SingleSlotAddress_1(c: *mut CommonFields) -> *mut rt::c_void { CommonFields::soo_data(c) }

pub unsafe fn DecrementSmallSize_0(c: *mut CommonFields) { CommonFields::decrement_size(c); }

pub unsafe fn DecrementSmallSize_1(c: *mut CommonFields) { CommonFields::set_empty_soo(c); }

pub unsafe fn DestructSoo(
    c: *mut CommonFields,
    policy: *const DtorPolicy,
    dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
    alloc_: *mut rt::c_void,
) {
    if (*c).is_small() {
        rt::known((*policy).destroy_slot)(c as *mut rt::c_void, CommonFields::soo_data(c));
        return;
    }
    if !(*policy).destroy_slot.is_none() {
        DestroySlots(c, (*policy).slot_size as usize, (*policy).destroy_slot);
    }
    UnregisterAndDeallocBackingArray(c, policy, dealloc, alloc_);
}

pub unsafe fn DestructNonSoo(
    c: *mut CommonFields,
    policy: *const DtorPolicy,
    dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
    alloc_: *mut rt::c_void,
) {
    if !(*policy).destroy_slot.is_none() {
        if (*c).is_small() {
            if !(*c).empty_when_small() {
                rt::known((*policy).destroy_slot)(c as *mut rt::c_void, (*c).single_non_soo_slot());
            }
        } else {
            DestroySlots(c, (*policy).slot_size as usize, (*policy).destroy_slot);
        }
    }
    UnregisterAndDeallocBackingArray(c, policy, dealloc, alloc_);
}

/// Type-erased versions of raw_hash_set::erase_meta_only_{small,large}.
pub unsafe fn EraseMetaOnlySmall(c: *mut CommonFields, soo_enabled: bool, slot_size: usize) {
    if soo_enabled {
        CommonFields::set_empty_soo(c);
        return;
    }
    CommonFields::decrement_size(c);
    HashtablezInfoHandle::RecordErase(&mut CommonFields::infoz(c));
}

pub unsafe fn EraseMetaOnlyLarge(c: *mut CommonFields, index: usize, slot_size: usize) {
    CommonFields::decrement_size(c);
    HashtablezInfoHandle::RecordErase(&mut CommonFields::infoz(c));
    let cap = (*c).capacity();
    let ctrl = (*c).control();
    if WasNeverFull(cap, ctrl, index) {
        SetCtrl_ctrl_t(*c, cap, ctrl, index, ctrl_t_::kEmpty, slot_size);
        CommonFields::OverwriteFullAsEmpty(c);
        return;
    }
    CommonFields::OverwriteFullAsDeleted(c);
    SetCtrl_ctrl_t(*c, cap, ctrl, index, ctrl_t_::kDeleted, slot_size);
}

/// Clears the backing array, either modifying it in place, or creating a new one
/// based on the value of "reuse". REQUIRES: c.capacity > MaxSmallCapacity().
pub unsafe fn ClearBackingArray(c: *mut CommonFields, policy: *const AllocPolicy, reuse: bool) {
    if reuse {
        let blocked_element_count = (*c).blocked_element_count();
        CommonFields::set_size_to_zero(c);
        let cap = (*c).capacity();
        let ctrl = (*c).control();
        let slot_array = (*c).slot_array(cap);
        ResetCtrl(cap, ctrl, slot_array, (*policy).base.slot_size as usize, blocked_element_count);
        ResetGrowthLeft(cap, blocked_element_count, c);
        HashtablezInfoHandle::RecordStorageChanged(&mut CommonFields::infoz(c), 0, (*c).capacity());
    } else {
        ClearBackingArrayNoReuse(c, policy);
    }
}

/// Destroys all full slots in the backing array.
/// REQUIRES: !is_small(c.capacity()).
/// REQUIRES: destroy_slot != nullptr.
#[inline(never)]
pub unsafe fn DestroySlots(
    c: *mut CommonFields,
    slot_size: usize,
    mut destroy_slot: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)>,
) {
    let destroy_slot_wrapper = DestroySlots_Lambda { destroy_slot: &raw mut destroy_slot, c };
    local_IterateOverFullSlotsImpl_Lambda_CommonFields_ref_usize_Lambda_227_80a1d(*c, slot_size, destroy_slot_wrapper);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DestroySlots_Lambda {
    pub destroy_slot: *mut Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)>,
    pub c: *mut CommonFields,
}

impl DestroySlots_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const ctrl_t, slot: *mut rt::c_void) {
        rt::known(*(*this).destroy_slot)((*this).c as *mut rt::c_void, slot);
    }
}

/// Type erased version of raw_hash_set::clear.
pub unsafe fn Clear_0(
    c: *mut CommonFields,
    policy: *const AllocPolicy,
    destroy_slot: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)>,
) {
    if SwisstableGenerationsEnabled() && (*c).maybe_invalid_capacity().IsMovedFrom() {
        CommonFields::set_capacity(c, (*policy).base.soo_capacity() as usize);
    }
    let cap = (*c).capacity();
    if (*c).is_small() {
        // In the small case, we keep the backing array allocation because the
        // memory overhead is small compared to the potential benefits of reuse.
        if !(*c).empty_when_small() {
            if !destroy_slot.is_none() {
                rt::known(destroy_slot)(c as *mut rt::c_void, SingleSlotAddress_0(c));
            }
            DecrementSmallSize_0(c);
            HashtablezInfoHandle::RecordStorageChanged(&mut CommonFields::infoz(c), 0, cap);
        }
    } else {
        if !destroy_slot.is_none() {
            DestroySlots(c, (*policy).base.slot_size as usize, destroy_slot);
        }
        // Iterating over this container is O(bucket_count()). When bucket_count()
        // is much greater than size(), iteration becomes prohibitively expensive.
        ClearBackingArrayNoReuse(c, policy);
    }
}

pub unsafe fn Clear_1(
    c: *mut CommonFields,
    policy: *const AllocPolicy,
    destroy_slot: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)>,
) {
    if SwisstableGenerationsEnabled() && (*c).maybe_invalid_capacity().IsMovedFrom() {
        CommonFields::set_capacity(c, (*policy).base.soo_capacity() as usize);
    }
    let cap = (*c).capacity();
    if (*c).is_small() {
        // In the small case, we keep the backing array allocation because the
        // memory overhead is small compared to the potential benefits of reuse.
        if !(*c).empty_when_small() {
            if !destroy_slot.is_none() {
                rt::known(destroy_slot)(c as *mut rt::c_void, SingleSlotAddress_1(c));
            }
            DecrementSmallSize_1(c);
            HashtablezInfoHandle::RecordStorageChanged(&mut CommonFields::infoz(c), 0, cap);
        }
    } else {
        if !destroy_slot.is_none() {
            DestroySlots(c, (*policy).base.slot_size as usize, destroy_slot);
        }
        // Iterating over this container is O(bucket_count()). When bucket_count()
        // is much greater than size(), iteration becomes prohibitively expensive.
        ClearBackingArrayNoReuse(c, policy);
    }
}

/// Destructs all elements and deallocates the backing array tables.
/// For kSooEnabled = true:
/// REQUIRES: !c.is_small || !c.empty()
/// REQUIRES: !c.is_small || policy.destroy_slot != nullptr
/// For kSooEnabled = false:
/// REQUIRES: c.capacity > 0.
pub unsafe fn Destruct_0_CommonFields_ref_DtorPolicy_ref_fn_void_ptr_101(
    c: *mut CommonFields,
    policy: *const DtorPolicy,
    dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
    alloc_: *mut rt::c_void,
) {
    DestructNonSoo(c, policy, dealloc, alloc_);
}

pub unsafe fn Destruct_1_CommonFields_ref_DtorPolicy_ref_fn_void_ptr_101(
    c: *mut CommonFields,
    policy: *const DtorPolicy,
    dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
    alloc_: *mut rt::c_void,
) {
    DestructSoo(c, policy, dealloc, alloc_);
}

/// REQUIRES: std::is_empty_v<Alloc>
pub unsafe fn Destruct_0_CommonFields_ref_DtorPolicy_ref_fn_1022(
    c: *mut CommonFields,
    policy: *const DtorPolicy,
    dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
) {
    Destruct_0_CommonFields_ref_DtorPolicy_ref_fn_void_ptr_101(
        c,
        policy,
        dealloc,
        /* alloc= */ c as *mut rt::c_void,
    );
}

pub unsafe fn Destruct_1_CommonFields_ref_DtorPolicy_ref_fn_1022(
    c: *mut CommonFields,
    policy: *const DtorPolicy,
    dealloc: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>,
) {
    Destruct_1_CommonFields_ref_DtorPolicy_ref_fn_void_ptr_101(
        c,
        policy,
        dealloc,
        /* alloc= */ c as *mut rt::c_void,
    );
}

/// REQUIRES: std::is_empty_v<Alloc> && dealloc == kStandardDeallocBackingArrayFn
pub unsafe fn Destruct_0(c: *mut CommonFields, policy: *const DtorPolicy) {
    Destruct_0_CommonFields_ref_DtorPolicy_ref_fn_1022(c, policy, *kStandardDeallocBackingArrayFn.p());
}

pub unsafe fn Destruct_1(c: *mut CommonFields, policy: *const DtorPolicy) {
    Destruct_1_CommonFields_ref_DtorPolicy_ref_fn_1022(c, policy, *kStandardDeallocBackingArrayFn.p());
}

/// Asserts that hash and equal functors provided by the user are consistent,
/// meaning that `eq(k1, k2)` implies `hash(k1)==hash(k2)`.
pub unsafe fn AssertHashEqConsistentImpl(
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
    let assert_consistent = AssertHashEqConsistentImpl_Lambda {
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
        AssertHashEqConsistentImpl_Lambda::call(
            &raw const assert_consistent,
            /* unused */ std::ptr::null::<ctrl_t>(),
            if soo_enabled { SingleSlotAddress_1(common) } else { SingleSlotAddress_0(common) },
        );
        return;
    }
    // We only do validation for small tables so that it's constant time.
    if (*common).capacity() > 16 {
        return;
    }
    IterateOverFullSlots(
        common,
        slot_size,
        absl_FunctionRef_fn_22b1b::absl_new_Lambda_ref_void_Lambda_ref_111_d5392(&raw const assert_consistent),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertHashEqConsistentImpl_Lambda {
    pub equal: *mut Option<unsafe fn(*mut rt::c_void, *const rt::c_void, *mut rt::c_void) -> bool>,
    pub common: *mut CommonFields,
    pub key: *mut *const rt::c_void,
    pub hash: *mut usize,
    pub hash_slot: *mut Option<unsafe fn(*const rt::c_void, *mut rt::c_void, usize) -> usize>,
    pub hash_fn: *mut *const rt::c_void,
    pub seed: *const usize,
}

impl AssertHashEqConsistentImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const ctrl_t, slot: *mut rt::c_void) {
        let is_key_equal: bool = rt::known(*(*this).equal)((*this).common as *mut rt::c_void, *(*this).key, slot);
        if !is_key_equal {
            return;
        }
        let is_hash_equal = *(*this).hash == rt::known(*(*this).hash_slot)(*(*this).hash_fn, slot, *(*this).seed);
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
pub unsafe fn TransferSlotToNewPosition(
    c: *mut CommonFields,
    policy: *const PolicyFunctions,
    new_ctrl: *mut ctrl_t,
    src_slot: *mut rt::c_void,
    h1: usize,
    h2: u8,
) -> usize {
    let new_capacity = (*c).capacity();
    let target = find_first_non_full_from_h1(new_capacity, new_ctrl, h1);
    SetCtrlNoSanitizeImpl(new_capacity, new_ctrl, target.offset, h2 as ctrl_t);
    let slot_size = (*policy).slot_size as usize;
    let dst_slot = SlotAddress(
        new_ctrl.add(NumControlBytesForLargeTable(new_capacity)) as *mut rt::c_void,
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
pub unsafe fn FindNewPositionsAndTransferSlots(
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
    let insert_slot = FindNewPositionsAndTransferSlots_Lambda {
        new_capacity: &raw const new_capacity,
        policy,
        common,
        new_slots: &raw mut new_slots,
        hash_fn: &raw mut hash_fn,
        seed: &raw const seed,
        new_ctrl: &raw mut new_ctrl,
    };
    if IsSmallCapacity(old_capacity) {
        if (*common).size() == 1 {
            FindNewPositionsAndTransferSlots_Lambda::call(&raw const insert_slot, old_slots);
        }
        return 0;
    }
    let mut total_probe_length: usize = 0;
    for i in 0..old_capacity {
        if IsFull(*old_ctrl.add(i)) {
            total_probe_length = total_probe_length
                .wrapping_add(FindNewPositionsAndTransferSlots_Lambda::call(&raw const insert_slot, old_slots));
        }
        old_slots = NextSlot(old_slots, slot_size, 1);
    }
    total_probe_length
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindNewPositionsAndTransferSlots_Lambda {
    pub new_capacity: *const usize,
    pub policy: *const PolicyFunctions,
    pub common: *mut CommonFields,
    pub new_slots: *mut *mut rt::c_void,
    pub hash_fn: *mut *const rt::c_void,
    pub seed: *const usize,
    pub new_ctrl: *mut *mut ctrl_t,
}

impl FindNewPositionsAndTransferSlots_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut rt::c_void) -> usize {
        if IsSmallCapacity(*(*this).new_capacity) {
            rt::known((*(*this).policy).transfer_n)((*this).common as *mut rt::c_void, *(*this).new_slots, slot, 1);
            return 0;
        }
        let hash: usize = rt::known((*(*this).policy).hash_slot)(*(*this).hash_fn, slot, *(*this).seed);
        TransferSlotToNewPosition((*this).common, (*this).policy, *(*this).new_ctrl, slot, hash, H2(hash))
    }
}

#[inline(never)]
#[cold]
pub unsafe fn ReportGrowthToInfozImpl(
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
pub unsafe fn ReportSingleGroupTableGrowthToInfoz(common: *mut CommonFields, old_ctrl: *mut ctrl_t, hash: usize) {
    ReportGrowthToInfozImpl(
        common,
        CommonFields::infoz_from_control(common, old_ctrl),
        hash,
        /* total_probe_length= */ 0,
        /* distance_from_desired= */ 0,
    );
}

#[inline(never)]
#[cold]
pub unsafe fn ReportSingleElementTableGrowthToInfozAndForceSample(
    common: *mut CommonFields,
    policy: *const AllocPolicy,
    hasher: *mut rt::c_void,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
) {
    let infoz = ForcedTrySample(policy as *const HashtableTypeInfo);
    CommonFields::generate_new_seed(common, /* has_infoz= */ true);
    ReportGrowthToInfozImpl(
        common,
        infoz,
        rt::known(get_hash)(hasher, (*common).seed().seed()),
        /* total_probe_length= */ 0,
        /* distance_from_desired= */ 0,
    );
}

#[inline(never)]
#[cold]
pub unsafe fn ReportInsertMissToInfoz(common: *mut CommonFields, probe_length: usize, hash: usize) {
    HashtablezInfoHandle::RecordInsertMiss(&mut CommonFields::infoz(common), hash, probe_length);
}

#[inline(never)]
#[cold]
pub unsafe fn ReportInsertMissToInfozAndComputeHash(
    common: *mut CommonFields,
    probe_length: usize,
    hasher: *mut rt::c_void,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
) {
    HashtablezInfoHandle::RecordInsertMiss(
        &mut CommonFields::infoz(common),
        rt::known(get_hash)(hasher, (*common).seed().seed()),
        probe_length,
    );
}

#[inline(never)]
#[cold]
pub unsafe fn ReportInsertMissToInfozAndGetSlot(
    common: *mut CommonFields,
    slot_size: usize,
    hash: usize,
    target: usize,
) -> *mut rt::c_void {
    let cap = (*common).capacity();
    let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
    while (target.wrapping_sub(probe_seq_16::offset(&raw const seq)) & cap) >= GroupSse2Impl::kWidth {
        probe_seq_16::next(&raw mut seq);
    }
    HashtablezInfoHandle::RecordInsertMiss(&mut CommonFields::infoz(common), hash, probe_seq_16::index(&raw const seq));
    SlotAddress((*common).slot_array(cap), target, slot_size)
}

#[inline(never)]
#[cold]
pub unsafe fn ReportGrowthToInfoz(
    common: *mut CommonFields,
    old_ctrl: *mut ctrl_t,
    hash: usize,
    total_probe_length: usize,
    distance_from_desired: usize,
) {
    ReportGrowthToInfozImpl(
        common,
        CommonFields::infoz_from_control(common, old_ctrl),
        hash,
        total_probe_length,
        distance_from_desired,
    );
}

/// Passed as `total_probe_length` to `ReportResizeToInfoz` when the resize must
/// not be reported as a rehash.
pub const kNoRehash: usize = usize::MAX;

#[inline(never)]
#[cold]
pub unsafe fn ReportResizeToInfoz(common: *mut CommonFields, infoz: HashtablezInfoHandle, total_probe_length: usize) {
    CommonFields::set_has_infoz(common);
    CommonFields::set_infoz(common, infoz);
}

#[inline(never)]
#[cold]
pub unsafe fn ReportResizeToInfozAndForceSample(
    common: *mut CommonFields,
    policy: *const AllocPolicy,
    total_probe_length: usize,
) {
    let infoz = ForcedTrySample(policy as *const HashtableTypeInfo);
    CommonFields::set_has_infoz(common);
    CommonFields::set_infoz(common, infoz);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingArrayPtrs {
    pub ctrl: *mut ctrl_t,
    pub slots: *mut rt::c_void,
}

pub unsafe fn AllocBackingArray(
    common: *mut CommonFields,
    policy: *const AllocPolicy,
    layout: *const RawHashSetLayout,
) -> BackingArrayPtrs {
    // Perform a direct call in the common case to allow for profile-guided
    // heap optimization (PGHO) to understand which allocation function is used.
    let mem = if !(*policy).base.is_custom_alloc() {
        AllocateBackingArray_8_allocator_i8(common as *mut rt::c_void, RawHashSetLayout::alloc_size(layout))
    } else {
        CustomAllocate(RawHashSetLayout::alloc_size(layout), policy, common)
    } as *mut i8;
    BackingArrayPtrs {
        ctrl: mem.add(RawHashSetLayout::control_offset(layout)) as *mut ctrl_t,
        slots: mem.add(RawHashSetLayout::slot_offset(layout)) as *mut rt::c_void,
    }
}

pub unsafe fn AllocBackingArray_usize(
    common: *mut CommonFields,
    policy: *const AllocPolicy,
    new_capacity: usize,
    slot_size: usize,
    has_infoz: bool,
    blocked_element_count: usize,
) -> BackingArrayPtrs {
    AllocBackingArray(
        common,
        policy,
        &RawHashSetLayout::new_usize(
            new_capacity,
            slot_size,
            (*policy).base.slot_align_mask as usize,
            has_infoz,
            blocked_element_count,
        ),
    )
}

pub unsafe fn ResizeEmptyNonAllocatedTableImpl(
    common: *mut CommonFields,
    policy: *const AllocPolicy,
    new_capacity: usize,
    blocked_element_count: usize,
    force_infoz: bool,
) {
    let slot_size = (*policy).base.slot_size as usize;
    let slot_align_mask = (*policy).base.slot_align_mask as usize;
    CommonFields::set_capacity(common, new_capacity);
    CommonFields::init_blocked_element_count(common, blocked_element_count);
    let has_infoz = (*policy).base.is_hashtablez_enabled() && (force_infoz || ShouldSampleNextTable());
    let parts = AllocBackingArray(
        common,
        policy,
        &RawHashSetLayout::new_usize(new_capacity, slot_size, slot_align_mask, has_infoz, blocked_element_count),
    );
    CommonFields::set_control(common, parts.ctrl);
    CommonFields::generate_new_seed(common, has_infoz);
    ResetCtrl(new_capacity, parts.ctrl, parts.slots, slot_size, blocked_element_count);
    ResetGrowthLeft(new_capacity, blocked_element_count, common);
    if has_infoz {
        ReportResizeToInfozAndForceSample(common, policy, 0);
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
pub unsafe fn ResizeTableWithSeedChangeImpl(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    new_capacity: usize,
    force_sample_soo: bool,
) {
    let alloc_policy = (*policy).alloc_policy;
    // Note: `has_infoz` determines the layout of the backing array and may be
    // set even if `infoz` is not sampled (see
    // `ReportResizeToInfozAndForceSample`).
    let mut infoz = rt::room!(HashtablezInfoHandle);
    let has_infoz: bool;
    if force_sample_soo {
        _ = &raw mut infoz;
        _ = &mut ForcedTrySample(alloc_policy as *const HashtableTypeInfo);
        // If the table was not sampled (including when hashtablez is disabled for
        // this table), do not resize.
        if !infoz.IsSampled() {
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
        CommonFields::soo_data(common)
    } else if IsSmallCapacity(old_capacity) {
        (*common).single_non_soo_slot()
    } else {
        (*common).slot_array(old_capacity)
    };
    let old_blocked_element_count = (*common).blocked_element_count();
    let slot_size = (*policy).slot_size as usize;
    CommonFields::set_capacity(common, new_capacity);
    CommonFields::set_blocked_element_count_to_zero(common);
    let parts = AllocBackingArray_usize(
        common,
        alloc_policy,
        new_capacity,
        slot_size,
        has_infoz,
        /* blocked_element_count= */ 0,
    );
    CommonFields::generate_new_seed(common, has_infoz);
    ResetCtrl(new_capacity, parts.ctrl, parts.slots, slot_size, /* blocked_element_count= */ 0);
    let total_probe_length =
        FindNewPositionsAndTransferSlots(common, policy, old_ctrl, old_slots, old_capacity, parts.ctrl, parts.slots);
    // Control is set in `common` only after the transfer to avoid overriding
    // the SOO data.
    CommonFields::set_control(common, parts.ctrl);
    // `old_ctrl` is `nullptr` iff `was_soo`. Checking `old_ctrl != nullptr`
    // instead of `!was_soo` avoids keeping `was_soo` (or `soo_capacity`) live
    // across the calls above, since `old_ctrl` is already kept live for
    // `DeallocBackingArrayImpl`.
    if !old_ctrl.is_null() {
        DeallocBackingArrayImpl_usize(
            common,
            alloc_policy,
            old_capacity,
            old_ctrl,
            slot_size,
            has_infoz,
            old_blocked_element_count,
        );
    }
    ResetGrowthLeft(new_capacity, (*common).size(), common);
    if has_infoz {
        // Forced sampling of a full SOO table is not reported as a rehash.
        ReportResizeToInfoz(common, infoz, if force_sample_soo { kNoRehash } else { total_probe_length });
    }
}

pub unsafe fn GrowIntoSingleGroupShuffleControlBytes(
    old_ctrl: *mut ctrl_t,
    old_capacity: usize,
    old_blocked_element_count: usize,
    new_ctrl: *mut ctrl_t,
    new_capacity: usize,
) {
    let kHalfWidth = GroupSse2Impl::kWidth / 2;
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
    let mut copied_bytes = Load64(old_ctrl.add(old_capacity) as *const rt::c_void);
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
    copied_bytes ^= GrowIntoSingleGroupShuffleControlBytes_kEmptyXorSentinel;
    if old_blocked_element_count > 0 {
        // Replacing blocked sentinel elements with kEmpty.
        let mut blocked_mask = GrowIntoSingleGroupShuffleControlBytes_kAllBytesEmptyXorSentinel;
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
    if GroupSse2Impl::kWidth == 8 {
        // With group size 8, we can grow with two write operations.
        Store64(new_ctrl as *mut rt::c_void, copied_bytes);
        // Prepend kSentinel byte to the beginning of copied_bytes.
        // We have maximum 3 non-empty bytes at the beginning of copied_bytes for
        // group size 8.
        // Example:
        // old_ctrl = 012S012EEEE
        // before =   E012EEEE
        // after  =   SE012EEE
        copied_bytes = (copied_bytes << 8) ^ GrowIntoSingleGroupShuffleControlBytes_kSentinal64;
        Store64(new_ctrl.add(new_capacity) as *mut rt::c_void, copied_bytes);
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
    rt::memset_inline(new_ctrl.add(kHalfWidth) as *mut rt::c_void, ctrl_t_::kEmpty as i32, kHalfWidth);
    // Fill the second half of the mirrored control bytes with kEmpty.
    rt::memset_inline(
        new_ctrl.add(new_capacity).add(kHalfWidth) as *mut rt::c_void,
        ctrl_t_::kEmpty as i32,
        kHalfWidth,
    );
    // Copy the first half of the non-mirrored control bytes.
    Store64(new_ctrl as *mut rt::c_void, copied_bytes);
    *new_ctrl.add(new_capacity) = ctrl_t_::kSentinel;
    // Copy the first half of the mirrored control bytes.
    Store64(new_ctrl.add(new_capacity).add(1) as *mut rt::c_void, copied_bytes);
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
pub const GrowIntoSingleGroupShuffleControlBytes_kEmptyXorSentinel: usize =
    (ctrl_t_::kEmpty as u8 as i32 ^ ctrl_t_::kSentinel as u8 as i32) as usize;

/// Replacing blocked sentinel elements with kEmpty.
pub const GrowIntoSingleGroupShuffleControlBytes_kAllBytesEmptyXorSentinel: usize =
    (ctrl_t_::kEmpty as u8 as i32 ^ ctrl_t_::kSentinel as u8 as i32) as usize * 0x0101010101010101;

pub const GrowIntoSingleGroupShuffleControlBytes_kSentinal64: usize = ctrl_t_::kSentinel as u8 as usize;

/// Size of the buffer we allocate on stack for storing probed elements in
/// GrowToNextCapacity algorithm.
pub const kProbedElementsBufferSize: usize = 512;

/// Decodes information about probed elements from contiguous memory.
/// Finds new position for each element and transfers it to the new slots.
/// Returns the total probe length.
#[inline(never)]
pub unsafe fn DecodeAndInsertImpl_ProbedItem4Bytes(
    c: *mut CommonFields,
    policy: *const PolicyFunctions,
    mut start: *const ProbedItem4Bytes,
    end: *const ProbedItem4Bytes,
    old_slots: *mut rt::c_void,
) -> usize {
    let new_ctrl = (*c).control();
    let slot_size = (*policy).slot_size as usize;
    let mut total_probe_length: usize = 0;
    while start < end {
        let old_index = (*start).source_offset() as usize;
        total_probe_length = total_probe_length.wrapping_add(TransferSlotToNewPosition(
            c,
            policy,
            new_ctrl,
            SlotAddress(old_slots, old_index, slot_size),
            (*start).h1() as usize,
            (*start).h2() as u8,
        ));
        start = start.add(1);
    }
    total_probe_length
}

#[inline(never)]
pub unsafe fn DecodeAndInsertImpl_ProbedItem16Bytes(
    c: *mut CommonFields,
    policy: *const PolicyFunctions,
    mut start: *const ProbedItem16Bytes,
    end: *const ProbedItem16Bytes,
    old_slots: *mut rt::c_void,
) -> usize {
    let new_ctrl = (*c).control();
    let slot_size = (*policy).slot_size as usize;
    let mut total_probe_length: usize = 0;
    while start < end {
        let old_index: usize = (*start).source_offset();
        total_probe_length = total_probe_length.wrapping_add(TransferSlotToNewPosition(
            c,
            policy,
            new_ctrl,
            SlotAddress(old_slots, old_index, slot_size),
            (*start).h1(),
            (*start).h2() as u8,
        ));
        start = start.add(1);
    }
    total_probe_length
}

#[inline(never)]
pub unsafe fn DecodeAndInsertImpl_ProbedItem8Bytes(
    c: *mut CommonFields,
    policy: *const PolicyFunctions,
    mut start: *const ProbedItem8Bytes,
    end: *const ProbedItem8Bytes,
    old_slots: *mut rt::c_void,
) -> usize {
    let new_ctrl = (*c).control();
    let slot_size = (*policy).slot_size as usize;
    let mut total_probe_length: usize = 0;
    while start < end {
        let old_index: usize = (*start).source_offset();
        total_probe_length = total_probe_length.wrapping_add(TransferSlotToNewPosition(
            c,
            policy,
            new_ctrl,
            SlotAddress(old_slots, old_index, slot_size),
            (*start).h1(),
            (*start).h2() as u8,
        ));
        start = start.add(1);
    }
    total_probe_length
}

/// Sentinel value for the start of marked elements.
/// Signals that there are no marked elements.
pub const kNoMarkedElementsSentinel: usize = usize::MAX;

/// Process probed elements that did not fit into available buffers.
/// We marked them in control bytes as kMarkedForSlowTransfer.
/// Hash recomputation and full probing is done here.
/// This use case should be extremely rare.
#[inline(never)]
pub unsafe fn ProcessProbedMarkedElements(
    c: *mut CommonFields,
    policy: *const PolicyFunctions,
    old_ctrl: *mut ctrl_t,
    old_slots: *mut rt::c_void,
    start: usize,
) -> usize {
    let old_capacity = PreviousCapacity((*c).capacity());
    let slot_size = (*policy).slot_size as usize;
    let mut total_probe_length: usize = 0;
    let hash_fn = PolicyFunctions::hash_fn(policy, c);
    let hash_slot = (*policy).hash_slot;
    let seed = (*c).seed().seed();
    for old_index in start..old_capacity {
        if *old_ctrl.add(old_index) != ctrl_t_::kMarkedForSlowTransfer {
            continue;
        }
        let src_slot = SlotAddress(old_slots, old_index, slot_size);
        let hash: usize = rt::known(hash_slot)(hash_fn, src_slot, seed);
        total_probe_length = total_probe_length.wrapping_add(TransferSlotToNewPosition(
            c,
            policy,
            (*c).control(),
            src_slot,
            hash,
            H2(hash),
        ));
    }
    total_probe_length
}

/// The largest old capacity for which it is guaranteed that all probed elements
/// fit in ProbedItemEncoder's local buffer.
/// For such tables, `encode_probed_element` is trivial.
pub const kMaxLocalBufferOldCapacity: usize = kProbedElementsBufferSize / size_of::<ProbedItem4Bytes>() - 1;

pub const kMaxLocalBufferNewCapacity: usize = 255;

/// Initializes mirrored control bytes after
/// transfer_unprobed_elements_to_next_capacity.
pub unsafe fn InitializeMirroredControlBytes(new_ctrl: *mut ctrl_t, new_capacity: usize) {
    rt::memcpy_inline(
        new_ctrl.add(new_capacity).add(1) as *mut rt::c_void,
        new_ctrl as *const rt::c_void,
        GroupSse2Impl::kWidth - 1,
    );
    *new_ctrl.add(new_capacity) = ctrl_t_::kSentinel;
}

/// Encodes probed elements into available memory.
/// At first, a local (on stack) buffer is used. The size of the buffer is
/// kProbedElementsBufferSize bytes.
/// When the local buffer is full, we switch to `control_` buffer. We are allowed
/// to overwrite `control_` buffer till the `source_offset` byte. In case we have
/// no space in `control_` buffer, we fallback to a naive algorithm for all the
/// rest of the probed elements. We mark elements as kSentinel in control bytes
/// and later process them fully. See ProcessMarkedElements for details. It
/// should be extremely rare.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProbedItemEncoder<ProbedItemType, const kGuaranteedFitToBuffer: bool, const N: usize> {
    pub common_: *mut CommonFields,
    pub policy_: *const PolicyFunctions,
    pub control_: *mut ctrl_t,
    pub old_slots_: *mut rt::c_void,
    pub new_capacity_: usize,
    pub new_ctrl_: *mut ctrl_t,
    pub new_slots_: *mut rt::c_void,
    /// If local_buffer_full_ is false, then pos_/end_ are in the local buffer,
    /// otherwise, they're in the overflow buffer.
    pub pos_: *mut ProbedItemType,
    pub end_: *const rt::c_void,
    pub marked_elements_starting_position_: usize,
    pub local_buffer_full_: bool,
    pub buffer_: [ProbedItemType; N],
}

pub type ProbedItemEncoder_ProbedItem4Bytes = ProbedItemEncoder<ProbedItem4Bytes, false, 128>;

pub type ProbedItemEncoder_ProbedItem4Bytes_1 = ProbedItemEncoder<ProbedItem4Bytes, true, 128>;

pub type ProbedItemEncoder_ProbedItem16Bytes = ProbedItemEncoder<ProbedItem16Bytes, false, 32>;

pub type ProbedItemEncoder_ProbedItem8Bytes = ProbedItemEncoder<ProbedItem8Bytes, false, 64>;

impl<ProbedItemType: Copy, const kGuaranteedFitToBuffer: bool, const N: usize>
    ProbedItemEncoder<ProbedItemType, kGuaranteedFitToBuffer, N>
{
    #[inline]
    pub unsafe fn ctor<const M: usize>(
        this: *mut Self,
        common: *mut CommonFields,
        policy: *const PolicyFunctions,
        control: *mut ctrl_t,
        old_slots: *mut rt::c_void,
        new_capacity: usize,
    ) {
        (*this).common_ = common;
        (*this).policy_ = policy;
        (*this).control_ = control;
        (*this).old_slots_ = old_slots;
        (*this).new_capacity_ = new_capacity;
        (*this).new_ctrl_ = (*common).control();
        (*this).new_slots_ = (*common).slot_array(new_capacity);
        (*this).pos_ = &raw mut (*this).buffer_ as *mut ProbedItemType;
        (*this).end_ = (&raw mut (*this).buffer_ as *mut ProbedItemType).add(M) as *const rt::c_void;
        (*this).marked_elements_starting_position_ = kNoMarkedElementsSentinel;
        (*this).local_buffer_full_ = false;
    }
}

impl ProbedItemEncoder_ProbedItem4Bytes {
    /// Transfers item to the first probe group if possible, otherwise encodes it
    /// into the best available location.
    #[inline]
    pub unsafe fn local_EncodeProbedElement_usize_usize_2a1a9(this: *mut Self, hash: usize, source_offset: usize) {
        let h1 = hash;
        let new_capacity = (*this).new_capacity_;
        let old_capacity = PreviousCapacity(new_capacity);
        // Try to insert element into the first probe group.
        // new_ctrl is not yet fully initialized so we can't use regular search via
        // find_first_non_full.
        //
        // We can search in the first probe group only if it is located in already
        // initialized part of the table.
        if (h1 & old_capacity) < source_offset {
            let new_ctrl = (*this).new_ctrl_;
            let offset = h1 & new_capacity;
            let new_g = GroupSse2Impl::new(new_ctrl.add(offset));
            let mask = new_g.MaskNonFull();
            if mask.base.to_bool() {
                let new_index = offset.wrapping_add(mask.base.container_internal_LowestBitSet_const_51005() as usize);
                *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                let slot_size = (*(*this).policy_).slot_size as usize;
                let new_slot = SlotAddress((*this).new_slots_, new_index, slot_size);
                let old_slot = SlotAddress((*this).old_slots_, source_offset, slot_size);
                rt::known((*(*this).policy_).transfer_n)((*this).common_ as *mut rt::c_void, new_slot, old_slot, 1);
                return;
            }
        }
        Self::local_EncodeItem_ProbedItem4Bytes_dbc88(this, ProbedItem4Bytes::new(H2(hash), source_offset, h1));
    }

    /// Decodes information about probed elements from all available sources.
    /// Finds new position for each element and transfers it to the new slots.
    /// Returns the total probe length.
    #[inline]
    pub unsafe fn local_DecodeAndInsertToTable_const_f49a4(this: *const Self) -> usize {
        if (*this).pos_ as *const ProbedItem4Bytes == &raw const (*this).buffer_ as *const ProbedItem4Bytes {
            return 0;
        }
        let mut total_probe_length = DecodeAndInsertImpl_ProbedItem4Bytes(
            (*this).common_,
            (*this).policy_,
            &raw const (*this).buffer_ as *const ProbedItem4Bytes,
            if (*this).local_buffer_full_ {
                (&raw const (*this).buffer_ as *const ProbedItem4Bytes).add(kBufferSize)
            } else {
                (*this).pos_
            },
            (*this).old_slots_,
        );
        if !(*this).local_buffer_full_ {
            return total_probe_length;
        }
        total_probe_length =
            total_probe_length.wrapping_add(Self::local_DecodeAndInsertToTableOverflow_const_36ee1(this));
        total_probe_length
    }

    /// Encode item into the best available location.
    #[inline]
    pub unsafe fn local_EncodeItem_ProbedItem4Bytes_dbc88(this: *mut Self, item: ProbedItem4Bytes) {
        if (*this).pos_ as *const rt::c_void >= (*this).end_ {
            Self::ProcessEncodeWithOverflow(this, item);
            return;
        }
        *(*this).pos_ = item;
        (*this).pos_ = (*this).pos_.add(1);
    }

    /// Encodes item when previously allocated buffer is full.
    /// At first that happens when local buffer is full.
    /// We switch from the local buffer to the control buffer.
    /// Every time this function is called, the available buffer is extended till
    /// `item.source_offset` byte in the control buffer.
    /// After the buffer is extended, this function wouldn't be called till the
    /// buffer is exhausted.
    ///
    /// If there's no space in the control buffer, we fallback to naive algorithm
    /// and mark probed elements as kMarkedForSlowTransfer in the control buffer.
    /// In this case, we will call this function for every subsequent probed
    /// element.
    #[inline(never)]
    pub unsafe fn ProcessEncodeWithOverflow(this: *mut Self, item: ProbedItem4Bytes) {
        if !(*this).local_buffer_full_ {
            (*this).local_buffer_full_ = true;
            (*this).pos_ = Self::OverflowBufferStart(this);
        }
        let source_offset = item.source_offset() as usize;
        // We are in fallback mode so we can't reuse control buffer anymore.
        // Probed elements are marked as kMarkedForSlowTransfer in the control
        // buffer.
        if (*this).marked_elements_starting_position_ != kNoMarkedElementsSentinel {
            *(*this).control_.add(source_offset) = ctrl_t_::kMarkedForSlowTransfer;
            return;
        }
        // Refresh the end pointer to the new available position.
        // Invariant: if pos < end, then we have at least sizeof(ProbedItem) bytes
        // to write.
        (*this).end_ =
            (*this).control_.add(source_offset).add(1).offset((size_of::<ProbedItem4Bytes>() as isize).wrapping_neg())
                as *const rt::c_void;
        if ((*this).pos_ as *const rt::c_void) < (*this).end_ {
            *(*this).pos_ = item;
            (*this).pos_ = (*this).pos_.add(1);
            return;
        }
        *(*this).control_.add(source_offset) = ctrl_t_::kMarkedForSlowTransfer;
        (*this).marked_elements_starting_position_ = source_offset;
        // Now we will always fall down to `ProcessEncodeWithOverflow`.
    }

    /// Decodes information about probed elements from control buffer and processes
    /// marked elements.
    /// Finds new position for each element and transfers it to the new slots.
    /// Returns the total probe length.
    #[inline(never)]
    pub unsafe fn local_DecodeAndInsertToTableOverflow_const_36ee1(this: *const Self) -> usize {
        let mut total_probe_length = DecodeAndInsertImpl_ProbedItem4Bytes(
            (*this).common_,
            (*this).policy_,
            Self::OverflowBufferStart(this),
            (*this).pos_,
            (*this).old_slots_,
        );
        if (*this).marked_elements_starting_position_ == kNoMarkedElementsSentinel {
            return total_probe_length;
        }
        total_probe_length = total_probe_length.wrapping_add(ProcessProbedMarkedElements(
            (*this).common_,
            (*this).policy_,
            (*this).control_,
            (*this).old_slots_,
            (*this).marked_elements_starting_position_,
        ));
        total_probe_length
    }
}

impl ProbedItemEncoder_ProbedItem4Bytes_1 {
    #[inline]
    pub unsafe fn local_EncodeProbedElement_usize_usize_ab05e(this: *mut Self, hash: usize, source_offset: usize) {
        let h1 = hash;
        let new_capacity = (*this).new_capacity_;
        let old_capacity = PreviousCapacity(new_capacity);
        // Try to insert element into the first probe group.
        // new_ctrl is not yet fully initialized so we can't use regular search via
        // find_first_non_full.
        //
        // We can search in the first probe group only if it is located in already
        // initialized part of the table.
        if (h1 & old_capacity) < source_offset {
            let new_ctrl = (*this).new_ctrl_;
            let offset = h1 & new_capacity;
            let new_g = GroupSse2Impl::new(new_ctrl.add(offset));
            let mask = new_g.MaskNonFull();
            if mask.base.to_bool() {
                let new_index = offset.wrapping_add(mask.base.container_internal_LowestBitSet_const_51005() as usize);
                *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                let slot_size = (*(*this).policy_).slot_size as usize;
                let new_slot = SlotAddress((*this).new_slots_, new_index, slot_size);
                let old_slot = SlotAddress((*this).old_slots_, source_offset, slot_size);
                rt::known((*(*this).policy_).transfer_n)((*this).common_ as *mut rt::c_void, new_slot, old_slot, 1);
                return;
            }
        }
        Self::local_EncodeItem_ProbedItem4Bytes_4afc6(this, ProbedItem4Bytes::new(H2(hash), source_offset, h1));
    }

    #[inline]
    pub unsafe fn local_DecodeAndInsertToTable_const_83542(this: *const Self) -> usize {
        if (*this).pos_ as *const ProbedItem4Bytes == &raw const (*this).buffer_ as *const ProbedItem4Bytes {
            return 0;
        }
        DecodeAndInsertImpl_ProbedItem4Bytes(
            (*this).common_,
            (*this).policy_,
            &raw const (*this).buffer_ as *const ProbedItem4Bytes,
            (*this).pos_,
            (*this).old_slots_,
        )
    }

    #[inline]
    pub unsafe fn local_EncodeItem_ProbedItem4Bytes_4afc6(this: *mut Self, item: ProbedItem4Bytes) {
        *(*this).pos_ = item;
        (*this).pos_ = (*this).pos_.add(1);
    }
}

impl ProbedItemEncoder_ProbedItem16Bytes {
    #[inline]
    pub unsafe fn local_EncodeProbedElement_usize_usize_cbe52(this: *mut Self, hash: usize, source_offset: usize) {
        let h1 = hash;
        let new_capacity = (*this).new_capacity_;
        let old_capacity = PreviousCapacity(new_capacity);
        // Try to insert element into the first probe group.
        // new_ctrl is not yet fully initialized so we can't use regular search via
        // find_first_non_full.
        //
        // We can search in the first probe group only if it is located in already
        // initialized part of the table.
        if (h1 & old_capacity) < source_offset {
            let new_ctrl = (*this).new_ctrl_;
            let offset = h1 & new_capacity;
            let new_g = GroupSse2Impl::new(new_ctrl.add(offset));
            let mask = new_g.MaskNonFull();
            if mask.base.to_bool() {
                let new_index = offset.wrapping_add(mask.base.container_internal_LowestBitSet_const_51005() as usize);
                *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                let slot_size = (*(*this).policy_).slot_size as usize;
                let new_slot = SlotAddress((*this).new_slots_, new_index, slot_size);
                let old_slot = SlotAddress((*this).old_slots_, source_offset, slot_size);
                rt::known((*(*this).policy_).transfer_n)((*this).common_ as *mut rt::c_void, new_slot, old_slot, 1);
                return;
            }
        }
        Self::EncodeItem_ProbedItem16Bytes(this, ProbedItem16Bytes::new(H2(hash), source_offset, h1));
    }

    #[inline]
    pub unsafe fn local_DecodeAndInsertToTable_const_5e1e8(this: *const Self) -> usize {
        if (*this).pos_ as *const ProbedItem16Bytes == &raw const (*this).buffer_ as *const ProbedItem16Bytes {
            return 0;
        }
        let mut total_probe_length = DecodeAndInsertImpl_ProbedItem16Bytes(
            (*this).common_,
            (*this).policy_,
            &raw const (*this).buffer_ as *const ProbedItem16Bytes,
            if (*this).local_buffer_full_ {
                (&raw const (*this).buffer_ as *const ProbedItem16Bytes).add(Self::local_kBufferSize_42125)
            } else {
                (*this).pos_
            },
            (*this).old_slots_,
        );
        if !(*this).local_buffer_full_ {
            return total_probe_length;
        }
        total_probe_length =
            total_probe_length.wrapping_add(Self::local_DecodeAndInsertToTableOverflow_const_e965c(this));
        total_probe_length
    }

    #[inline]
    pub unsafe fn EncodeItem_ProbedItem16Bytes(this: *mut Self, item: ProbedItem16Bytes) {
        if (*this).pos_ as *const rt::c_void >= (*this).end_ {
            Self::ProcessEncodeWithOverflow_ProbedItem16Bytes(this, item);
            return;
        }
        *(*this).pos_ = item;
        (*this).pos_ = (*this).pos_.add(1);
    }

    #[inline(never)]
    pub unsafe fn ProcessEncodeWithOverflow_ProbedItem16Bytes(this: *mut Self, item: ProbedItem16Bytes) {
        if !(*this).local_buffer_full_ {
            (*this).local_buffer_full_ = true;
            (*this).pos_ = Self::OverflowBufferStart(this);
        }
        let source_offset: usize = item.source_offset();
        // We are in fallback mode so we can't reuse control buffer anymore.
        // Probed elements are marked as kMarkedForSlowTransfer in the control
        // buffer.
        if (*this).marked_elements_starting_position_ != kNoMarkedElementsSentinel {
            *(*this).control_.add(source_offset) = ctrl_t_::kMarkedForSlowTransfer;
            return;
        }
        // Refresh the end pointer to the new available position.
        // Invariant: if pos < end, then we have at least sizeof(ProbedItem) bytes
        // to write.
        (*this).end_ =
            (*this).control_.add(source_offset).add(1).offset((size_of::<ProbedItem16Bytes>() as isize).wrapping_neg())
                as *const rt::c_void;
        if ((*this).pos_ as *const rt::c_void) < (*this).end_ {
            *(*this).pos_ = item;
            (*this).pos_ = (*this).pos_.add(1);
            return;
        }
        *(*this).control_.add(source_offset) = ctrl_t_::kMarkedForSlowTransfer;
        (*this).marked_elements_starting_position_ = source_offset;
        // Now we will always fall down to `ProcessEncodeWithOverflow`.
    }

    #[inline(never)]
    pub unsafe fn local_DecodeAndInsertToTableOverflow_const_e965c(this: *const Self) -> usize {
        let mut total_probe_length = DecodeAndInsertImpl_ProbedItem16Bytes(
            (*this).common_,
            (*this).policy_,
            Self::OverflowBufferStart(this),
            (*this).pos_,
            (*this).old_slots_,
        );
        if (*this).marked_elements_starting_position_ == kNoMarkedElementsSentinel {
            return total_probe_length;
        }
        total_probe_length = total_probe_length.wrapping_add(ProcessProbedMarkedElements(
            (*this).common_,
            (*this).policy_,
            (*this).control_,
            (*this).old_slots_,
            (*this).marked_elements_starting_position_,
        ));
        total_probe_length
    }

    pub const local_kBufferSize_42125: usize = kProbedElementsBufferSize / size_of::<ProbedItem16Bytes>();
}

impl ProbedItemEncoder_ProbedItem8Bytes {
    #[inline]
    pub unsafe fn local_EncodeProbedElement_usize_usize_312cf(this: *mut Self, hash: usize, source_offset: usize) {
        let h1 = hash;
        let new_capacity = (*this).new_capacity_;
        let old_capacity = PreviousCapacity(new_capacity);
        // Try to insert element into the first probe group.
        // new_ctrl is not yet fully initialized so we can't use regular search via
        // find_first_non_full.
        //
        // We can search in the first probe group only if it is located in already
        // initialized part of the table.
        if (h1 & old_capacity) < source_offset {
            let new_ctrl = (*this).new_ctrl_;
            let offset = h1 & new_capacity;
            let new_g = GroupSse2Impl::new(new_ctrl.add(offset));
            let mask = new_g.MaskNonFull();
            if mask.base.to_bool() {
                let new_index = offset.wrapping_add(mask.base.container_internal_LowestBitSet_const_51005() as usize);
                *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                let slot_size = (*(*this).policy_).slot_size as usize;
                let new_slot = SlotAddress((*this).new_slots_, new_index, slot_size);
                let old_slot = SlotAddress((*this).old_slots_, source_offset, slot_size);
                rt::known((*(*this).policy_).transfer_n)((*this).common_ as *mut rt::c_void, new_slot, old_slot, 1);
                return;
            }
        }
        Self::EncodeItem_ProbedItem8Bytes(this, ProbedItem8Bytes::new(H2(hash), source_offset, h1));
    }

    #[inline]
    pub unsafe fn local_DecodeAndInsertToTable_const_f2b06(this: *const Self) -> usize {
        if (*this).pos_ as *const ProbedItem8Bytes == &raw const (*this).buffer_ as *const ProbedItem8Bytes {
            return 0;
        }
        let mut total_probe_length = DecodeAndInsertImpl_ProbedItem8Bytes(
            (*this).common_,
            (*this).policy_,
            &raw const (*this).buffer_ as *const ProbedItem8Bytes,
            if (*this).local_buffer_full_ {
                (&raw const (*this).buffer_ as *const ProbedItem8Bytes).add(Self::local_kBufferSize_ef2be)
            } else {
                (*this).pos_
            },
            (*this).old_slots_,
        );
        if !(*this).local_buffer_full_ {
            return total_probe_length;
        }
        total_probe_length =
            total_probe_length.wrapping_add(Self::local_DecodeAndInsertToTableOverflow_const_ab409(this));
        total_probe_length
    }

    #[inline]
    pub unsafe fn EncodeItem_ProbedItem8Bytes(this: *mut Self, item: ProbedItem8Bytes) {
        if (*this).pos_ as *const rt::c_void >= (*this).end_ {
            Self::ProcessEncodeWithOverflow_ProbedItem8Bytes(this, item);
            return;
        }
        *(*this).pos_ = item;
        (*this).pos_ = (*this).pos_.add(1);
    }

    #[inline(never)]
    pub unsafe fn ProcessEncodeWithOverflow_ProbedItem8Bytes(this: *mut Self, item: ProbedItem8Bytes) {
        if !(*this).local_buffer_full_ {
            (*this).local_buffer_full_ = true;
            (*this).pos_ = Self::OverflowBufferStart(this);
        }
        let source_offset: usize = item.source_offset();
        // We are in fallback mode so we can't reuse control buffer anymore.
        // Probed elements are marked as kMarkedForSlowTransfer in the control
        // buffer.
        if (*this).marked_elements_starting_position_ != kNoMarkedElementsSentinel {
            *(*this).control_.add(source_offset) = ctrl_t_::kMarkedForSlowTransfer;
            return;
        }
        // Refresh the end pointer to the new available position.
        // Invariant: if pos < end, then we have at least sizeof(ProbedItem) bytes
        // to write.
        (*this).end_ =
            (*this).control_.add(source_offset).add(1).offset((size_of::<ProbedItem8Bytes>() as isize).wrapping_neg())
                as *const rt::c_void;
        if ((*this).pos_ as *const rt::c_void) < (*this).end_ {
            *(*this).pos_ = item;
            (*this).pos_ = (*this).pos_.add(1);
            return;
        }
        *(*this).control_.add(source_offset) = ctrl_t_::kMarkedForSlowTransfer;
        (*this).marked_elements_starting_position_ = source_offset;
        // Now we will always fall down to `ProcessEncodeWithOverflow`.
    }

    #[inline(never)]
    pub unsafe fn local_DecodeAndInsertToTableOverflow_const_ab409(this: *const Self) -> usize {
        let mut total_probe_length = DecodeAndInsertImpl_ProbedItem8Bytes(
            (*this).common_,
            (*this).policy_,
            Self::OverflowBufferStart(this),
            (*this).pos_,
            (*this).old_slots_,
        );
        if (*this).marked_elements_starting_position_ == kNoMarkedElementsSentinel {
            return total_probe_length;
        }
        total_probe_length = total_probe_length.wrapping_add(ProcessProbedMarkedElements(
            (*this).common_,
            (*this).policy_,
            (*this).control_,
            (*this).old_slots_,
            (*this).marked_elements_starting_position_,
        ));
        total_probe_length
    }

    pub const local_kBufferSize_ef2be: usize = kProbedElementsBufferSize / size_of::<ProbedItem8Bytes>();
}

impl<ProbedItemType: Copy, const N: usize> ProbedItemEncoder<ProbedItemType, false, N> {
    #[inline]
    pub unsafe fn AlignToNextItem(ptr: *mut rt::c_void) -> *mut ProbedItemType {
        AlignUpTo(ptr as usize, align_of::<ProbedItemType>()) as *mut ProbedItemType
    }

    #[inline]
    pub unsafe fn OverflowBufferStart(this: *const Self) -> *mut ProbedItemType {
        // We reuse GrowthInfo memory as well.
        Self::AlignToNextItem(
            (*this).control_.offset(
                (MetadataBeforeControlSize(/* has_infoz= */ false, NextCapacity(kMaxLocalBufferOldCapacity)) as isize)
                    .wrapping_neg(),
            ) as *mut rt::c_void,
        )
    }
}

pub const kBufferSize: usize = kProbedElementsBufferSize / size_of::<ProbedItem4Bytes>();

/// Grows to next capacity with specified encoder type.
/// Encoder is used to store probed elements that are processed later.
/// Different encoder is used depending on the capacity of the table.
/// Returns total probe length.
pub unsafe fn GrowToNextCapacity_f9aa(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    old_ctrl: *mut ctrl_t,
    old_slots: *mut rt::c_void,
    new_capacity: usize,
) -> usize {
    rt::local!(encoder, ProbedItemEncoder_ProbedItem4Bytes);
    ProbedItemEncoder_ProbedItem4Bytes::ctor::<{ kBufferSize }>(
        encoder,
        common,
        policy,
        old_ctrl,
        old_slots,
        new_capacity,
    );
    rt::known((*policy).transfer_unprobed_elements_to_next_capacity)(
        common,
        old_ctrl,
        encoder as *mut rt::c_void,
        old_slots,
        PreviousCapacity(new_capacity),
        GrowToNextCapacity_Lambda::<ProbedItemEncoder_ProbedItem4Bytes>::local_to_fn_const_a5fe7(
            &GrowToNextCapacity_Lambda::<ProbedItemEncoder_ProbedItem4Bytes> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        ),
    );
    InitializeMirroredControlBytes((*common).control(), new_capacity);
    ProbedItemEncoder_ProbedItem4Bytes::local_DecodeAndInsertToTable_const_f49a4(encoder)
}

pub unsafe fn GrowToNextCapacity_c4fc(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    old_ctrl: *mut ctrl_t,
    old_slots: *mut rt::c_void,
    new_capacity: usize,
) -> usize {
    rt::local!(encoder, ProbedItemEncoder_ProbedItem4Bytes_1);
    ProbedItemEncoder_ProbedItem4Bytes_1::ctor::<{ kBufferSize }>(
        encoder,
        common,
        policy,
        old_ctrl,
        old_slots,
        new_capacity,
    );
    rt::known((*policy).transfer_unprobed_elements_to_next_capacity)(
        common,
        old_ctrl,
        encoder as *mut rt::c_void,
        old_slots,
        PreviousCapacity(new_capacity),
        GrowToNextCapacity_Lambda::<ProbedItemEncoder_ProbedItem4Bytes_1>::local_to_fn_const_6e2be(
            &GrowToNextCapacity_Lambda::<ProbedItemEncoder_ProbedItem4Bytes_1> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        ),
    );
    InitializeMirroredControlBytes((*common).control(), new_capacity);
    ProbedItemEncoder_ProbedItem4Bytes_1::local_DecodeAndInsertToTable_const_83542(encoder)
}

pub unsafe fn GrowToNextCapacity_05ff(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    old_ctrl: *mut ctrl_t,
    old_slots: *mut rt::c_void,
    new_capacity: usize,
) -> usize {
    rt::local!(encoder, ProbedItemEncoder_ProbedItem16Bytes);
    ProbedItemEncoder_ProbedItem16Bytes::ctor::<{ ProbedItemEncoder_ProbedItem16Bytes::local_kBufferSize_42125 }>(
        encoder,
        common,
        policy,
        old_ctrl,
        old_slots,
        new_capacity,
    );
    rt::known((*policy).transfer_unprobed_elements_to_next_capacity)(
        common,
        old_ctrl,
        encoder as *mut rt::c_void,
        old_slots,
        PreviousCapacity(new_capacity),
        GrowToNextCapacity_Lambda::<ProbedItemEncoder_ProbedItem16Bytes>::local_to_fn_const_b6d10(
            &GrowToNextCapacity_Lambda::<ProbedItemEncoder_ProbedItem16Bytes> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        ),
    );
    InitializeMirroredControlBytes((*common).control(), new_capacity);
    ProbedItemEncoder_ProbedItem16Bytes::local_DecodeAndInsertToTable_const_5e1e8(encoder)
}

pub unsafe fn GrowToNextCapacity_8c4b(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    old_ctrl: *mut ctrl_t,
    old_slots: *mut rt::c_void,
    new_capacity: usize,
) -> usize {
    rt::local!(encoder, ProbedItemEncoder_ProbedItem8Bytes);
    ProbedItemEncoder_ProbedItem8Bytes::ctor::<{ ProbedItemEncoder_ProbedItem8Bytes::local_kBufferSize_ef2be }>(
        encoder,
        common,
        policy,
        old_ctrl,
        old_slots,
        new_capacity,
    );
    rt::known((*policy).transfer_unprobed_elements_to_next_capacity)(
        common,
        old_ctrl,
        encoder as *mut rt::c_void,
        old_slots,
        PreviousCapacity(new_capacity),
        GrowToNextCapacity_Lambda::<ProbedItemEncoder_ProbedItem8Bytes>::local_to_fn_const_21870(
            &GrowToNextCapacity_Lambda::<ProbedItemEncoder_ProbedItem8Bytes> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        ),
    );
    InitializeMirroredControlBytes((*common).control(), new_capacity);
    ProbedItemEncoder_ProbedItem8Bytes::local_DecodeAndInsertToTable_const_f2b06(encoder)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowToNextCapacity_Lambda<Encoder> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Encoder>,
}

impl GrowToNextCapacity_Lambda<ProbedItemEncoder_ProbedItem4Bytes> {
    #[inline]
    pub unsafe fn local___invoke_void_ptr_usize_usize_64705(
        probed_storage: *mut rt::c_void,
        hash: usize,
        source_offset: usize,
    ) {
        Self::local_call_void_ptr_usize_usize_const_2af0d(
            std::ptr::null::<Self>(),
            probed_storage,
            hash,
            source_offset,
        );
    }

    #[inline]
    pub unsafe fn local_to_fn_const_a5fe7(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize)> {
        Some(Self::local___invoke_void_ptr_usize_usize_64705)
    }

    #[inline]
    pub unsafe fn local_call_void_ptr_usize_usize_const_2af0d(
        this: *const Self,
        probed_storage: *mut rt::c_void,
        hash: usize,
        source_offset: usize,
    ) {
        let encoder_ptr = probed_storage as *mut ProbedItemEncoder_ProbedItem4Bytes;
        ProbedItemEncoder_ProbedItem4Bytes::local_EncodeProbedElement_usize_usize_2a1a9(
            encoder_ptr,
            hash,
            source_offset,
        );
    }
}

impl GrowToNextCapacity_Lambda<ProbedItemEncoder_ProbedItem4Bytes_1> {
    #[inline]
    pub unsafe fn local___invoke_void_ptr_usize_usize_cd206(
        probed_storage: *mut rt::c_void,
        hash: usize,
        source_offset: usize,
    ) {
        Self::local_call_void_ptr_usize_usize_const_78d43(
            std::ptr::null::<Self>(),
            probed_storage,
            hash,
            source_offset,
        );
    }

    #[inline]
    pub unsafe fn local_to_fn_const_6e2be(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize)> {
        Some(Self::local___invoke_void_ptr_usize_usize_cd206)
    }

    #[inline]
    pub unsafe fn local_call_void_ptr_usize_usize_const_78d43(
        this: *const Self,
        probed_storage: *mut rt::c_void,
        hash: usize,
        source_offset: usize,
    ) {
        let encoder_ptr = probed_storage as *mut ProbedItemEncoder_ProbedItem4Bytes_1;
        ProbedItemEncoder_ProbedItem4Bytes_1::local_EncodeProbedElement_usize_usize_ab05e(
            encoder_ptr,
            hash,
            source_offset,
        );
    }
}

impl GrowToNextCapacity_Lambda<ProbedItemEncoder_ProbedItem8Bytes> {
    #[inline]
    pub unsafe fn local___invoke_void_ptr_usize_usize_375ac(
        probed_storage: *mut rt::c_void,
        hash: usize,
        source_offset: usize,
    ) {
        Self::local_call_void_ptr_usize_usize_const_59540(
            std::ptr::null::<Self>(),
            probed_storage,
            hash,
            source_offset,
        );
    }

    #[inline]
    pub unsafe fn local_to_fn_const_21870(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize)> {
        Some(Self::local___invoke_void_ptr_usize_usize_375ac)
    }

    #[inline]
    pub unsafe fn local_call_void_ptr_usize_usize_const_59540(
        this: *const Self,
        probed_storage: *mut rt::c_void,
        hash: usize,
        source_offset: usize,
    ) {
        let encoder_ptr = probed_storage as *mut ProbedItemEncoder_ProbedItem8Bytes;
        ProbedItemEncoder_ProbedItem8Bytes::local_EncodeProbedElement_usize_usize_312cf(
            encoder_ptr,
            hash,
            source_offset,
        );
    }
}

impl GrowToNextCapacity_Lambda<ProbedItemEncoder_ProbedItem16Bytes> {
    #[inline]
    pub unsafe fn local___invoke_void_ptr_usize_usize_0f9f7(
        probed_storage: *mut rt::c_void,
        hash: usize,
        source_offset: usize,
    ) {
        Self::local_call_void_ptr_usize_usize_const_fafc7(
            std::ptr::null::<Self>(),
            probed_storage,
            hash,
            source_offset,
        );
    }

    #[inline]
    pub unsafe fn local_to_fn_const_b6d10(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize)> {
        Some(Self::local___invoke_void_ptr_usize_usize_0f9f7)
    }

    #[inline]
    pub unsafe fn local_call_void_ptr_usize_usize_const_fafc7(
        this: *const Self,
        probed_storage: *mut rt::c_void,
        hash: usize,
        source_offset: usize,
    ) {
        let encoder_ptr = probed_storage as *mut ProbedItemEncoder_ProbedItem16Bytes;
        ProbedItemEncoder_ProbedItem16Bytes::local_EncodeProbedElement_usize_usize_cbe52(
            encoder_ptr,
            hash,
            source_offset,
        );
    }
}

/// Grows to next capacity for relatively small tables so that even if all
/// elements are probed, we don't need to overflow the local buffer.
/// Returns total probe length.
pub unsafe fn GrowToNextCapacityThatFitsInLocalBuffer(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    old_ctrl: *mut ctrl_t,
    old_slots: *mut rt::c_void,
    new_capacity: usize,
) -> usize {
    // kGuaranteedFitToBuffer=
    GrowToNextCapacity_c4fc(common, policy, old_ctrl, old_slots, new_capacity)
}

/// Grows to next capacity with different encodings. Returns total probe length.
/// These functions are useful to simplify profile analysis.
pub unsafe fn GrowToNextCapacity4BytesEncoder(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    old_ctrl: *mut ctrl_t,
    old_slots: *mut rt::c_void,
    new_capacity: usize,
) -> usize {
    GrowToNextCapacity_f9aa(common, policy, old_ctrl, old_slots, new_capacity)
}

pub unsafe fn GrowToNextCapacity8BytesEncoder(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    old_ctrl: *mut ctrl_t,
    old_slots: *mut rt::c_void,
    new_capacity: usize,
) -> usize {
    GrowToNextCapacity_8c4b(common, policy, old_ctrl, old_slots, new_capacity)
}

pub unsafe fn GrowToNextCapacity16BytesEncoder(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    old_ctrl: *mut ctrl_t,
    old_slots: *mut rt::c_void,
    new_capacity: usize,
) -> usize {
    GrowToNextCapacity_05ff(common, policy, old_ctrl, old_slots, new_capacity)
}

/// Grows to next capacity for tables with relatively large capacity so that we
/// can't guarantee that all probed elements fit in the local buffer. Returns
/// total probe length.
pub unsafe fn GrowToNextCapacityOverflowLocalBuffer(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    old_ctrl: *mut ctrl_t,
    old_slots: *mut rt::c_void,
    new_capacity: usize,
) -> usize {
    if new_capacity <= ProbedItem4Bytes::kMaxNewCapacity as usize {
        return GrowToNextCapacity4BytesEncoder(common, policy, old_ctrl, old_slots, new_capacity);
    }
    if new_capacity <= ProbedItem8Bytes::kMaxNewCapacity {
        return GrowToNextCapacity8BytesEncoder(common, policy, old_ctrl, old_slots, new_capacity);
    }
    // 16 bytes encoding supports the maximum swisstable capacity.
    GrowToNextCapacity16BytesEncoder(common, policy, old_ctrl, old_slots, new_capacity)
}

/// Dispatches to the appropriate `GrowToNextCapacity*` function based on the
/// capacity of the table. Returns total probe length.
#[inline(never)]
pub unsafe fn GrowToNextCapacityDispatch(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    old_ctrl: *mut ctrl_t,
    old_slots: *mut rt::c_void,
    new_capacity: usize,
) -> usize {
    if new_capacity <= kMaxLocalBufferNewCapacity {
        GrowToNextCapacityThatFitsInLocalBuffer(common, policy, old_ctrl, old_slots, new_capacity)
    } else {
        GrowToNextCapacityOverflowLocalBuffer(common, policy, old_ctrl, old_slots, new_capacity)
    }
}

pub unsafe fn IncrementSmallSizeNonSoo(common: *mut CommonFields, policy: *const AllocPolicy) {
    CommonFields::increment_size(common);
}

pub unsafe fn Grow1To3AndPrepareInsert(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    hasher: *mut rt::c_void,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
    has_infoz: bool,
    new_slots: *mut rt::c_void,
) -> *mut rt::c_void {
    // TODO(b/413062340): Refactor to reuse more code with
    // GrowSooTableToNextCapacityAndPrepareInsert.
    // 1-element tables can't have any blocked elements.
    let kOldCapacity: usize = 1;
    let kNewCapacity: usize = 3;
    if !has_infoz {
        // When we're sampled, we already have a seed.
        CommonFields::generate_new_seed(common, /* has_infoz= */ false);
    }
    let new_hash: usize = rt::known(get_hash)(hasher, (*common).seed().seed());
    let new_h2 = H2(new_hash);
    let orig_hash: usize = rt::known((*policy).hash_slot)(
        PolicyFunctions::hash_fn(policy, common),
        (*common).single_non_soo_slot(),
        (*common).seed().seed(),
    );
    let offset = Resize1To3NewOffset(new_hash);
    let new_ctrl = (new_slots as *mut ctrl_t).offset((NumControlBytes(kNewCapacity) as isize).wrapping_neg());
    InitializeThreeElementsControlBytes(H2(orig_hash), new_h2, offset, new_ctrl);
    // Read `old_slots` and `slot_size` after the hash calls to avoid keeping
    // them live across indirect calls.
    let old_slots = (*common).single_non_soo_slot();
    // old_slots == old_ctrl in case of capacity == 1.
    let old_ctrl = old_slots as *mut ctrl_t;
    CommonFields::set_control(common, new_ctrl);
    let slot_size = (*policy).slot_size as usize;
    let old_element_target = NextSlot(new_slots, slot_size, 1);
    // Compute `new_element_target_slot` before `transfer_n` to free up registers
    // of `new_slots` and `offset`.
    let new_element_target_slot = SlotAddress(new_slots, offset, slot_size);
    rt::known((*policy).transfer_n)(common as *mut rt::c_void, old_element_target, old_slots, 1);
    // Group `common` updates together so `inline_data_` is modified in a single
    // load-store sequence.
    CommonFields::set_capacity(common, kNewCapacity);
    CommonFields::InitGrowthLeftNoDeleted(common, kNewCapacity.wrapping_sub(2), kNewCapacity);
    PrepareInsertCommon(common);
    if has_infoz {
        ReportSingleGroupTableGrowthToInfoz(common, old_ctrl, new_hash);
    }
    // Deallocate after `ReportSingleGroupTableGrowthToInfoz`, because it reads
    // infoz from old_ctrl.
    DeallocBackingArrayImpl_usize(
        common,
        (*policy).alloc_policy,
        kOldCapacity,
        old_ctrl,
        slot_size,
        has_infoz,
        /* blocked_element_count= */ 0,
    );
    new_element_target_slot
}

/// Grows to next capacity and prepares insert for the given new_hash.
/// Returns the offset of the new element.
pub unsafe fn GrowToNextCapacityAndPrepareInsert(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    new_hash: usize,
    old_capacity: usize,
) -> *mut rt::c_void {
    let new_capacity = NextCapacity(old_capacity);
    let slot_size = (*policy).slot_size as usize;
    let alloc_policy = (*policy).alloc_policy;
    let parts = AllocBackingArray_usize(
        common,
        alloc_policy,
        new_capacity,
        slot_size,
        (*common).has_infoz(),
        /* blocked_element_count= */ 0,
    );
    // Read old `common` fields after `AllocBackingArray` to avoid spilling them
    // across the call.
    let old_ctrl = (*common).control();
    let old_slots = (*common).slot_array(old_capacity);
    let old_blocked_element_count = (*common).blocked_element_count();
    let old_size = (*common).size();
    // Group all `common` updates together so `inline_data_` is modified in a
    // single load-store sequence.
    CommonFields::set_capacity(common, new_capacity);
    CommonFields::set_blocked_element_count_to_zero(common);
    CommonFields::set_control(common, parts.ctrl);
    PrepareInsertCommon(common);
    ResetGrowthLeft(new_capacity, old_size.wrapping_add(1), common);
    let new_h2 = H2(new_hash);
    let mut total_probe_length: usize = 0;
    let find_info: FindInfo;
    if is_single_group(new_capacity) {
        GrowIntoSingleGroupShuffleControlBytes(
            old_ctrl,
            old_capacity,
            old_blocked_element_count,
            parts.ctrl,
            new_capacity,
        );
        // We put the new element either at the beginning or at the end of the
        // table with approximately equal probability.
        let offset: usize = if (new_hash & 1) != 0 { 0 } else { new_capacity.wrapping_sub(1) };
        SetCtrlInSingleGroupTable(*common, new_capacity, parts.ctrl, offset, new_h2, slot_size);
        find_info = FindInfo { offset, probe_length: 0 };
        // Single group tables have all slots full on resize. So we can transfer
        // all slots without checking the control bytes.
        let target = NextSlot(parts.slots, slot_size, 1);
        rt::known((*policy).transfer_n)(common as *mut rt::c_void, target, old_slots, old_size);
    } else {
        total_probe_length = GrowToNextCapacityDispatch(common, policy, old_ctrl, old_slots, new_capacity);
        find_info = find_first_non_full(new_capacity, parts.ctrl, new_hash);
        SetCtrl(*common, new_capacity, parts.ctrl, find_info.offset, new_h2, slot_size);
    }
    // Reload `has_infoz` to avoid spilling across the indirect call.
    let has_infoz = (*common).has_infoz();
    if has_infoz {
        ReportGrowthToInfoz(common, old_ctrl, new_hash, total_probe_length, find_info.probe_length);
    }
    // Deallocate after `ReportGrowthToInfoz`, because it reads infoz from
    // old_ctrl.
    DeallocBackingArrayImpl_usize(
        common,
        alloc_policy,
        old_capacity,
        old_ctrl,
        slot_size,
        has_infoz,
        old_blocked_element_count,
    );
    SlotAddress(parts.slots, find_info.offset, slot_size)
}

impl RawHashSetLayout {
    /// Creates a layout for a small non-SOO table growing from capacity
    /// 0 -> 1 (`size == 0`) or 1 -> 3 (`size == 1`).
    pub unsafe fn CreateForSmallNonSooGrowth(
        size: usize,
        slot_size: usize,
        slot_align_mask: usize,
        has_infoz: bool,
    ) -> Self {
        // Since `GrowthInfoSizeForCapacity` is 0 for capacities 1 and 3, compute
        // `metadata_size` directly without `MetadataBeforeControlSize` to avoid its
        // `ABSL_PREDICT_FALSE(has_infoz)` branch and allow a branchless shift.
        let metadata_size: usize =
            (if has_infoz { size_of::<HashtablezInfoHandle>() + size_of::<usize>() } else { 0usize })
                .wrapping_add(NumGenerationBytes());
        let num_control_bytes = size.wrapping_mul(NumControlBytes(3));
        let new_capacity = NextCapacity(size);
        let slots_size = new_capacity.wrapping_mul(slot_size);
        let mut layout = Self::new(uninitialized_tag_t { _empty: 0 });
        layout.slot_offset_ = AlignUpToMask(metadata_size.wrapping_add(num_control_bytes), slot_align_mask);
        layout.control_offset_ = layout.slot_offset_.wrapping_sub(num_control_bytes);
        layout.generation_offset_ = layout.control_offset_.wrapping_sub(NumGenerationBytes());
        layout.alloc_size_ = layout.slot_offset_.wrapping_add(slots_size);
        layout
    }
}

/// PrepareInsert for small tables (is_small()==true).
/// Returns the new slot.
/// Hash is only computed if the table is sampled or grew to large size
/// (is_small()==false).
pub unsafe fn PrepareInsertSmallNonSoo(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    hasher: *mut rt::c_void,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
) -> *mut rt::c_void {
    let is_empty = (*common).empty_when_small();
    if (*common).capacity() == 1 && is_empty {
        IncrementSmallSizeNonSoo(common, (*policy).alloc_policy);
        // Compute before `RecordInsertMissCold` to avoid reloading `control_`.
        let res = (*common).single_non_soo_slot();
        // Call NOINLINE function to move infoz instructions out of line.
        if (*common).has_infoz() {
            ReportInsertMissToInfozAndComputeHash(common, /* probe_length= */ 0, hasher, get_hash);
        }
        return res;
    }
    let size = if is_empty { 0i32 } else { 1i32 } as usize;
    let slot_size = (*policy).slot_size as usize;
    let alloc_policy = (*policy).alloc_policy;
    let slot_align_mask = (*alloc_policy).base.slot_align_mask as usize;
    let has_infoz: bool = if is_empty {
        (*alloc_policy).base.is_hashtablez_enabled() && ShouldSampleNextTable()
    } else {
        (*common).has_infoz()
    };
    let new_slots = AllocBackingArray(
        common,
        alloc_policy,
        &RawHashSetLayout::CreateForSmallNonSooGrowth(size, slot_size, slot_align_mask, has_infoz),
    )
    .slots;
    if is_empty {
        // Growing from 0 to 1 capacity.
        let kNewCapacity: usize = 1;
        CommonFields::set_capacity(common, kNewCapacity);
        CommonFields::set_control(common, new_slots as *mut ctrl_t);
        PrepareInsertCommon(common);
        if has_infoz {
            ReportSingleElementTableGrowthToInfozAndForceSample(common, alloc_policy, hasher, get_hash);
        }
        return new_slots;
    }
    Grow1To3AndPrepareInsert(common, policy, hasher, get_hash, has_infoz, new_slots)
}

#[inline(never)]
#[cold]
pub unsafe fn RehashOrGrowToNextCapacityAndPrepareInsert(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    new_hash: usize,
    cap: usize,
) -> *mut rt::c_void {
    // Do these calculations in 64-bit to avoid overflow.
    if (*common).size().wrapping_mul(32) <= cap.wrapping_sub(kMaxBlockedElementsForLargeTables).wrapping_mul(25) {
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
        DropDeletesWithoutResizeAndPrepareInsert(common, policy, new_hash, cap)
    } else {
        // Otherwise grow the container.
        GrowToNextCapacityAndPrepareInsert(common, policy, new_hash, cap)
    }
}

/// Slow path for PrepareInsertLarge that is called when the table has deleted
/// slots or need to be resized or rehashed.
#[inline(never)]
pub unsafe fn PrepareInsertLargeSlow(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    hash: usize,
) -> *mut rt::c_void {
    let cap = (*common).capacity();
    let growth_info_lower_bound = CommonFields::RebalanceGrowthLeftLowerBound(common, cap);
    if growth_info_lower_bound.HasNoGrowthLeftAndNoDeleted() {
        // Table without deleted slots (>95% cases) that needs to be resized.
        return GrowToNextCapacityAndPrepareInsert(common, policy, hash, cap);
    }
    if growth_info_lower_bound.HasNoGrowthLeftAndHaveDeleted() {
        // Table with deleted slots that needs to be rehashed or resized.
        return RehashOrGrowToNextCapacityAndPrepareInsert(common, policy, hash, cap);
    }
    // Covers two cases:
    // 1. Table with deleted slots that has space for the inserting element.
    // 2. Table without deleted slots that has space and GrowthInfoView was
    //    rebalanced.
    let slot_size = (*policy).slot_size as usize;
    let ctrl = (*common).control();
    let target = find_first_non_full(cap, ctrl, hash);
    // Read `ctrl` before `PrepareInsertCommon` so `common` updates coalesce.
    CommonFields::OverwriteControlAsFull(common, *ctrl.add(target.offset));
    PrepareInsertCommon(common);
    // Compute before `SetCtrl*` to avoid reloading `control_`.
    let res = SlotAddress((*common).slot_array(cap), target.offset, slot_size);
    SetCtrl(*common, cap, ctrl, target.offset, H2(hash), slot_size);
    if (*common).has_infoz() {
        ReportInsertMissToInfoz(common, target.probe_length, hash);
    }
    res
}

/// Resizes empty non-allocated SOO table to NextCapacity(SooCapacity()),
/// forces the table to be sampled and prepares the insert.
/// SOO tables need to switch from SOO to heap in order to store the infoz.
/// Requires:
///   1. `c.capacity() == SooCapacity()`.
///   2. `c.empty()`.
#[inline(never)]
pub unsafe fn GrowEmptySooTableToNextCapacityForceSamplingAndPrepareInsert(
    common: *mut CommonFields,
    policy: *const AllocPolicy,
    hasher: *mut rt::c_void,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
) -> *mut rt::c_void {
    let kNewCapacity: usize = 3;
    ResizeEmptyNonAllocatedTableImpl(
        common,
        policy,
        kNewCapacity,
        /* blocked_element_count= */ 0,
        /* force_infoz= */ true,
    );
    PrepareInsertCommon(common);
    CommonFields::OverwriteEmptyAsFull(common);
    let new_hash: usize = rt::known(get_hash)(hasher, (*common).seed().seed());
    let slot_size = (*policy).base.slot_size as usize;
    // Compute before `SetCtrl*` to avoid reloading `control_`.
    let res = SlotAddress((*common).slot_array(kNewCapacity), SooSlotIndex(), slot_size);
    SetCtrlInSingleGroupTable(*common, kNewCapacity, (*common).control(), SooSlotIndex(), H2(new_hash), slot_size);
    if (*common).has_infoz() {
        ReportInsertMissToInfoz(common, /* probe_length= */ 0, new_hash);
    }
    res
}

/// Returns the number of elements to block for the given capacity and reserved
/// size.
pub unsafe fn BlockedElementCountForReservedTable(capacity: usize, reserved_size: usize) -> usize {
    if !IsCapacityValidForBlockedElements(capacity) {
        return 0;
    }
    let blocked_elements = CapacityToGrowth(capacity).wrapping_sub(reserved_size);
    if is_single_group(capacity) {
        // Single group tables never probes, so we can block all the slots.
        return blocked_elements;
    }
    blocked_elements.min(kMaxBlockedElementsForLargeTables)
}

/// Resizes empty non-allocated table to the capacity to fit new_size elements.
/// Requires:
///   1. `c.capacity() == policy.soo_capacity()`.
///   2. `c.empty()`.
///   3. `new_size > policy.soo_capacity()`.
/// The table will be attempted to be sampled.
pub unsafe fn ReserveEmptyNonAllocatedTableToFitNewSize(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    new_size: usize,
) {
    let new_capacity = SizeToCapacity(new_size);
    ResizeEmptyNonAllocatedTableImpl(
        common,
        (*policy).alloc_policy,
        new_capacity,
        BlockedElementCountForReservedTable(new_capacity, new_size),
        /* force_infoz= */ false,
    );
    // This is after resize, to ensure that we have completed the allocation
    // and have potentially sampled the hashtable.
    HashtablezInfoHandle::RecordReservation(&mut CommonFields::infoz(common), new_size);
}

/// Type erased version of raw_hash_set::reserve for tables that have an
/// allocated backing array.
///
/// Requires:
///   1. `c.capacity() > policy.soo_capacity()` OR `!c.empty()`.
/// Reserving already allocated tables is considered to be a rare case.
#[inline(never)]
pub unsafe fn ReserveAllocatedTable(common: *mut CommonFields, policy: *const PolicyFunctions, new_size: usize) {
    let new_capacity = SizeToCapacity(new_size);
    // TODO(b/382423690): consider using GrowToNextCapacity, when applicable.
    ResizeTableWithSeedChangeImpl(common, policy, new_capacity, /* force_sample_soo= */ false);
    HashtablezInfoHandle::RecordReservation(&mut CommonFields::infoz(common), new_size);
}

/// Grows a full SOO table to the next capacity and forces it to be sampled. SOO
/// tables need to switch from SOO to heap in order to store the infoz. No-op if
/// sampling is disabled or not possible.
pub unsafe fn GrowFullSooTableToNextCapacityForceSampling(common: *mut CommonFields, policy: *const PolicyFunctions) {
    ResizeTableWithSeedChangeImpl(common, policy, NextCapacity(SooCapacity()), /* force_sample_soo= */ true);
}

/// Resizes table with allocated slots and change the table seed.
/// Tables with SOO enabled must have capacity > policy.soo_capacity.
/// No sampling will be performed since table is already allocated.
pub unsafe fn ResizeAllocatedTableWithSeedChange(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    new_capacity: usize,
) {
    ResizeTableWithSeedChangeImpl(common, policy, new_capacity, /* force_sample_soo= */ false);
}

/// Resizes SOO table to the NextCapacity(SooCapacity()) and prepares insert for
/// the given new_hash. Returns the new slot.
/// All possible template combinations are defined in cc file to improve
/// compilation time.
/// Resizes a full SOO table to the NextCapacity(SooCapacity()).
pub unsafe fn GrowSooTableToNextCapacityAndPrepareInsert_0_0(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    hasher: *mut rt::c_void,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
    force_sampling: bool,
) -> *mut rt::c_void {
    if force_sampling {
        // The table is empty, it is only used for forced sampling of SOO tables.
        return GrowEmptySooTableToNextCapacityForceSamplingAndPrepareInsert(
            common,
            (*policy).alloc_policy,
            hasher,
            get_hash,
        );
    }
    // Generate the seed and compute hashes before `AllocBackingArray` so
    // `hasher`, `get_hash`, and `new_ctrl`/`new_slots` do not need to be spilled
    // across calls.
    CommonFields::generate_new_seed(common, /* has_infoz= */ false);
    let new_hash: usize = rt::known(get_hash)(hasher, (*common).seed().seed());
    let soo_slot_h2 = H2(rt::known((*policy).hash_slot)(
        PolicyFunctions::hash_fn(policy, common),
        CommonFields::soo_data(common),
        (*common).seed().seed(),
    ));
    // Since the table is not empty, it will not be sampled.
    // The decision to sample was already made during the first insertion.
    //
    // We do not set control and slots in CommonFields yet to avoid overriding
    // SOO data.
    let alloc_policy = (*policy).alloc_policy;
    let slot_size = (*policy).slot_size as usize;
    let parts = AllocBackingArray_usize(
        common,
        alloc_policy,
        GrowSooTableToNextCapacityAndPrepareInsert_kNewCapacity,
        slot_size,
        /* has_infoz= */ false,
        /* blocked_element_count= */ 0,
    );
    // Group `common` updates together after `AllocBackingArray` so `inline_data_`
    // is modified in a single load-store sequence.
    CommonFields::set_capacity(common, GrowSooTableToNextCapacityAndPrepareInsert_kNewCapacity);
    CommonFields::InitGrowthLeftNoDeleted(
        common,
        GrowSooTableToNextCapacityAndPrepareInsert_kNewCapacity.wrapping_sub(2),
        GrowSooTableToNextCapacityAndPrepareInsert_kNewCapacity,
    );
    PrepareInsertCommon(common);
    let offset = Resize1To3NewOffset(new_hash);
    InitializeThreeElementsControlBytes(soo_slot_h2, H2(new_hash), offset, parts.ctrl);
    let target_slot = SlotAddress(parts.slots, SooSlotIndex(), slot_size);
    let new_slot = SlotAddress(parts.slots, offset, slot_size);
    rt::known((*policy).transfer_n)(common as *mut rt::c_void, target_slot, CommonFields::soo_data(common), 1);
    CommonFields::set_control(common, parts.ctrl);
    // Full SOO table couldn't be sampled. If SOO table is sampled, it would
    // have been resized to the next capacity.
    new_slot
}

pub unsafe fn GrowSooTableToNextCapacityAndPrepareInsert<const SooSlotMemcpySize: usize>(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    hasher: *mut rt::c_void,
    get_hash: Option<unsafe fn(*mut rt::c_void, usize) -> usize>,
    force_sampling: bool,
) -> *mut rt::c_void {
    if force_sampling {
        // The table is empty, it is only used for forced sampling of SOO tables.
        return GrowEmptySooTableToNextCapacityForceSamplingAndPrepareInsert(
            common,
            (*policy).alloc_policy,
            hasher,
            get_hash,
        );
    }
    // Generate the seed and compute hashes before `AllocBackingArray` so
    // `hasher`, `get_hash`, and `new_ctrl`/`new_slots` do not need to be spilled
    // across calls.
    CommonFields::generate_new_seed(common, /* has_infoz= */ false);
    let new_hash: usize = rt::known(get_hash)(hasher, (*common).seed().seed());
    let soo_slot_h2 = H2(rt::known((*policy).hash_slot)(
        PolicyFunctions::hash_fn(policy, common),
        CommonFields::soo_data(common),
        (*common).seed().seed(),
    ));
    // Since the table is not empty, it will not be sampled.
    // The decision to sample was already made during the first insertion.
    //
    // We do not set control and slots in CommonFields yet to avoid overriding
    // SOO data.
    let alloc_policy = (*policy).alloc_policy;
    let slot_size = (*policy).slot_size as usize;
    let parts = AllocBackingArray_usize(
        common,
        alloc_policy,
        GrowSooTableToNextCapacityAndPrepareInsert_kNewCapacity,
        slot_size,
        /* has_infoz= */ false,
        /* blocked_element_count= */ 0,
    );
    // Group `common` updates together after `AllocBackingArray` so `inline_data_`
    // is modified in a single load-store sequence.
    CommonFields::set_capacity(common, GrowSooTableToNextCapacityAndPrepareInsert_kNewCapacity);
    CommonFields::InitGrowthLeftNoDeleted(
        common,
        GrowSooTableToNextCapacityAndPrepareInsert_kNewCapacity.wrapping_sub(2),
        GrowSooTableToNextCapacityAndPrepareInsert_kNewCapacity,
    );
    PrepareInsertCommon(common);
    let offset = Resize1To3NewOffset(new_hash);
    InitializeThreeElementsControlBytes(soo_slot_h2, H2(new_hash), offset, parts.ctrl);
    let target_slot = SlotAddress(parts.slots, SooSlotIndex(), slot_size);
    let new_slot = SlotAddress(parts.slots, offset, slot_size);
    // Target slot is placed at index 1, but capacity is at
    // minimum 3. So we are allowed to copy at least twice as much
    // memory.
    rt::memcpy_inline(target_slot, CommonFields::soo_data(common), SooSlotMemcpySize);
    CommonFields::set_control(common, parts.ctrl);
    // Full SOO table couldn't be sampled. If SOO table is sampled, it would
    // have been resized to the next capacity.
    new_slot
}

pub const GrowSooTableToNextCapacityAndPrepareInsert_kNewCapacity: usize = 3;

/// Type erased version of raw_hash_set::rehash.
/// Requires: `n <= MaxValidCapacity()`.
pub unsafe fn Rehash(common: *mut CommonFields, policy: *const PolicyFunctions, n: usize) {
    let cap = (*common).capacity();
    // `alloc_policy` is read at each use (rather than once at the top) so that
    // `policy` stays in its argument register for the calls that need it.
    let clear_backing_array = Rehash_Lambda { common, policy };
    let slot_size = (*policy).slot_size as usize;
    let soo_capacity = (*(*policy).alloc_policy).base.soo_capacity() as usize;
    if n == 0 {
        if cap <= soo_capacity {
            return;
        }
        if (*common).empty() {
            Rehash_Lambda::call(&raw const clear_backing_array);
            return;
        }
        if (*common).size() <= soo_capacity {
            // When the table is already sampled, we keep it sampled.
            if (*common).has_infoz() {
                if cap > Rehash_kInitialSampledCapacity {
                    ResizeAllocatedTableWithSeedChange(common, policy, Rehash_kInitialSampledCapacity);
                }
                // This asserts that we didn't lose sampling coverage in `resize`.
                return;
            }
            // Reducing from large capacity to SOO.
            let mut tmp_slot = rt::room!(HeapOrSoo);
            let begin_offset = FindFirstFullSlot(0, cap, (*common).control());
            rt::known((*policy).transfer_n)(
                common as *mut rt::c_void,
                &raw mut tmp_slot as *mut rt::c_void,
                SlotAddress((*common).slot_array(cap), begin_offset, slot_size),
                1,
            );
            Rehash_Lambda::call(&raw const clear_backing_array);
            rt::known((*policy).transfer_n)(
                common as *mut rt::c_void,
                CommonFields::soo_data(common),
                &raw mut tmp_slot as *mut rt::c_void,
                1,
            );
            CommonFields::set_full_soo(common);
            return;
        }
    }
    // bitor is a faster way of doing `max` here. We will round up to the next
    // power-of-2-minus-1, so bitor is good enough.
    let new_capacity = NormalizeCapacity(n | SizeToCapacity((*common).size()));
    // n == 0 unconditionally rehashes as per the standard.
    if n == 0 || new_capacity > cap {
        if cap == soo_capacity && (*common).empty() {
            ResizeEmptyNonAllocatedTableImpl(
                common,
                (*policy).alloc_policy,
                new_capacity,
                /* blocked_element_count= */ 0,
                /* force_infoz= */ false,
            );
        } else {
            ResizeTableWithSeedChangeImpl(common, policy, new_capacity, /* force_sample_soo= */ false);
        }
        // This is after resize, to ensure that we have completed the allocation
        // and have potentially sampled the hashtable.
        HashtablezInfoHandle::RecordReservation(&mut CommonFields::infoz(common), n);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rehash_Lambda {
    pub common: *mut CommonFields,
    pub policy: *const PolicyFunctions,
}

impl Rehash_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { ClearBackingArrayNoReuse((*this).common, (*(*this).policy).alloc_policy); }
}

pub const Rehash_kInitialSampledCapacity: usize = 3;

/// Type erased version of copy constructor.
pub unsafe fn Copy_(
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
            ReserveEmptyNonAllocatedTableToFitNewSize(common, policy, 1);
            IncrementSmallSizeNonSoo(common, alloc_policy);
        }
        let other_capacity = (*other).capacity();
        let other_slot: *const rt::c_void = if other_capacity <= soo_capacity {
            CommonFields::soo_data_const(other)
        } else {
            if IsSmallCapacity(other_capacity) {
                (*other).single_non_soo_slot()
            } else {
                SlotAddress(
                    (*other).slot_array(other_capacity),
                    FindFirstFullSlot(0, other_capacity, (*other).control()),
                    slot_size,
                )
            }
        };
        // kSooEnabled=
        rt::known(copy_fn)(
            common as *mut rt::c_void,
            if soo_enabled { CommonFields::soo_data(common) } else { SingleSlotAddress_0(common) },
            other_slot,
        );
        if soo_enabled {
            if (*alloc_policy).base.is_hashtablez_enabled() && ShouldSampleNextTable() {
                GrowFullSooTableToNextCapacityForceSampling(common, policy);
            }
        } else {
            HashtablezInfoHandle::RecordStorageChanged(&mut CommonFields::infoz(common), 1, 1);
        }
        return;
    }
    ReserveTableToFitNewSize(common, policy, size);
    let blocked_element_count = (*common).blocked_element_count();
    let mut infoz = CommonFields::infoz(common);
    let cap = (*common).capacity();
    let mut offset = cap;
    let mut hash_fn = PolicyFunctions::hash_fn(policy, common);
    let mut hasher = (*policy).hash_slot;
    let seed = (*common).seed().seed();
    let mut target_slot_array = (*common).slot_array(cap);
    local_IterateOverFullSlotsImpl_Lambda_CommonFields_ref_usize_Lambda_227_38e29(
        *other,
        slot_size,
        Copy__Lambda {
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
    CommonFields::increment_size_usize(common, size);
    ResetGrowthLeft(cap, size.wrapping_add(blocked_element_count), common);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Copy__Lambda {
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

impl Copy__Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const ctrl_t, that_slot: *mut rt::c_void) {
        // The table is guaranteed to be empty, so we can do faster than
        // a full `insert`.
        let hash: usize = rt::known(*(*this).hasher)(*(*this).hash_fn, that_slot, *(*this).seed);
        let ctrl = (*(*this).common).control();
        let target = find_first_non_full(*(*this).cap, ctrl, hash);
        *(*this).offset = target.offset;
        SetCtrl(*(*this).common, *(*this).cap, ctrl, *(*this).offset, H2(hash), *(*this).slot_size);
        rt::known(*(*this).copy_fn)(
            (*this).common as *mut rt::c_void,
            SlotAddress(*(*this).target_slot_array, *(*this).offset, *(*this).slot_size),
            that_slot,
        );
    }
}

/// Type erased version of raw_hash_set::reserve. Requires:
///   1. `new_size > policy.soo_capacity`.
///   2. `new_size <= kMaxValidSize`.
pub unsafe fn ReserveTableToFitNewSize(common: *mut CommonFields, policy: *const PolicyFunctions, mut new_size: usize) {
    let alloc_policy = (*policy).alloc_policy;
    new_size = new_size.min(MaxValidSize_8((*alloc_policy).base.key_size as usize, (*policy).slot_size as usize));
    let cap = (*common).capacity();
    if (*common).empty() && cap <= (*alloc_policy).base.soo_capacity() as usize {
        ReserveEmptyNonAllocatedTableToFitNewSize(common, policy, new_size);
        return;
    }
    let max_size_before_growth: usize = if IsSmallCapacity(cap) {
        cap
    } else {
        (*common).size().wrapping_add(CommonFields::GetGrowthLeftTotalSlow(common, cap))
    };
    if new_size <= max_size_before_growth {
        return;
    }
    ReserveAllocatedTable(common, policy, new_size);
}

pub unsafe fn PrepareInsertLargeImpl(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    hash: usize,
    mask_empty: NonIterableBitMask_u32_16,
    mut target_group_offset: usize,
) -> *mut rt::c_void {
    // When there are no deleted slots in the table
    // and growth_left is positive, we can insert at the first
    // empty slot in the probe sequence (target).
    if !(*common).GetGrowthInfoLowerBound().HasNoDeletedAndGrowthLeft() {
        return PrepareInsertLargeSlow(common, policy, hash);
    }
    PrepareInsertCommon(common);
    CommonFields::OverwriteEmptyAsFull(common);
    let cap = (*common).capacity();
    target_group_offset =
        target_group_offset.wrapping_add(mask_empty.container_internal_LowestBitSet_const_51005() as usize);
    target_group_offset &= cap;
    let slot_size = (*policy).slot_size as usize;
    // Compute before `SetCtrl` to avoid reloading `control_`.
    let res = SlotAddress((*common).slot_array(cap), target_group_offset, slot_size);
    SetCtrl(*common, cap, (*common).control(), target_group_offset, H2(hash), slot_size);
    // Call NOINLINE function to move infoz instructions out of line.
    if (*common).has_infoz() {
        return ReportInsertMissToInfozAndGetSlot(common, slot_size, hash, target_group_offset);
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
pub unsafe fn PrepareInsertLarge(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    hash: usize,
    mask_empty: NonIterableBitMask_u32_16,
    target_group_offset: usize,
) -> *mut rt::c_void {
    // NOLINTNEXTLINE(misc-static-assert)
    PrepareInsertLargeImpl(common, policy, hash, mask_empty, target_group_offset)
}

/// Same as above, but with generations enabled, we may end up changing the seed,
/// which means we need to be able to recompute the hash.
pub unsafe fn PrepareInsertLargeGenerationsEnabled(
    common: *mut CommonFields,
    policy: *const PolicyFunctions,
    mut hash: usize,
    mut mask_empty: NonIterableBitMask_u32_16,
    mut target_group_offset: usize,
    recompute_hash: absl_FunctionRef_fn_280ac,
) -> *mut rt::c_void {
    // NOLINTNEXTLINE(misc-static-assert)
    let cap = (*common).capacity();
    let growth_left = CommonFields::GetGrowthLeftTotalSlow(common, cap);
    // As an optimization, we avoid calling ShouldRehashForBugDetection if we
    // will end up rehashing anyways.
    if growth_left > 0 && (*common).should_rehash_for_bug_detection_on_insert() {
        // Move to a different heap allocation in order to detect bugs.
        ResizeAllocatedTableWithSeedChange(common, policy, cap);
        hash = recompute_hash.absl_call_T_const_1d4c1((*common).seed().seed());
        let mut target_group = rt::room!(FindInfo);
        let mut t_2 = find_first_non_full_group(*common, hash);
        tuple_FindInfo_ref_e4d3::op_assign_FindInfo_aaee(
            &mut tie_FindInfo_e5b3(&raw mut target_group, &raw mut mask_empty),
            &raw mut t_2,
        );
        target_group_offset = target_group.offset;
    }
    PrepareInsertLargeImpl(common, policy, hash, mask_empty, target_group_offset)
}

/// A sentinel value for empty generations. Using 0 makes it easy to constexpr
/// initialize an array of this value.
#[inline]
pub unsafe fn SentinelEmptyGeneration() -> u8 { 0 }

#[inline]
pub unsafe fn SwisstableDebugEnabled() -> bool { true }

#[inline]
pub unsafe fn SwisstableGenerationsEnabled() -> bool { false }

#[inline]
pub unsafe fn NumGenerationBytes() -> usize { 0 }

/// Returns a pointer to a control byte that can be used by default-constructed
/// iterators. We don't expect this pointer to be dereferenced.
#[inline]
pub unsafe fn DefaultIterSlot() -> *mut rt::c_void { kDefaultIterSlot.p() as *mut rt::c_void }

/// Returns a pointer to a full byte followed by a sentinel byte.
#[inline]
pub unsafe fn SooControl() -> *mut ctrl_t {
    // Const must be cast away here; no uses of this function will actually write
    // to it because it is only used for SOO iterators.
    kSooControl.p() as *mut ctrl_t
}

/// Whether ctrl is from the SooControl array.
#[inline]
pub unsafe fn IsSooControl(ctrl: *const ctrl_t) -> bool { ctrl == SooControl() as *const ctrl_t }

/// Returns a pointer to a full byte followed by a sentinel byte.
#[inline]
pub unsafe fn InsertIteratorControl() -> *mut ctrl_t {
    // Const must be cast away here; no uses of this function will actually write
    // to it because it is only used for iterators returned by `insert` and
    // similar.
    kInsertIteratorControl.p() as *mut ctrl_t
}

/// Whether ctrl is special value for iterators returned by `insert` and similar.
#[inline]
pub unsafe fn IsInsertIteratorControl(ctrl: *const ctrl_t) -> bool { ctrl == InsertIteratorControl() as *const ctrl_t }

/// Returns whether `generation` is a generation for an empty hashtable that
/// could be returned by EmptyGeneration().
#[inline]
pub unsafe fn IsEmptyGeneration(generation: *const u8) -> bool { *generation == SentinelEmptyGeneration() }

#[inline]
pub unsafe fn SooCapacity() -> usize { HashtableSooCapacity() }

/// Maximum capacity of a table where we don't need to hash any keys.
pub const kMaxSmallCapacity: usize = 1;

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
pub unsafe fn IsSmallCapacity(capacity: usize) -> bool { capacity <= kMaxSmallCapacity }

/// Whether a table fits entirely into a probing group.
/// Arbitrary order of elements in such tables is correct.
#[inline]
pub unsafe fn is_single_group(capacity: usize) -> bool { capacity <= GroupSse2Impl::kWidth }

/// Whether `cap` is a valid capacity for a table that can store blocked
/// elements.
#[inline]
pub unsafe fn IsCapacityValidForBlockedElements(cap: usize) -> bool { !IsSmallCapacity(cap) }

/// Converts `n` into the next valid capacity, per `IsValidCapacity`.
#[inline]
pub unsafe fn NormalizeCapacity(n: usize) -> usize {
    if n != 0 { (!0usize).wrapping_shr(countl_zero_usize(n) as u32) } else { 1 }
}

/// Returns the next valid capacity after `n`.
#[inline]
pub unsafe fn NextCapacity(n: usize) -> usize { n.wrapping_mul(2).wrapping_add(1) }

/// Returns the previous valid capacity before `n`.
#[inline]
pub unsafe fn PreviousCapacity(n: usize) -> usize { n / 2 }

/// General notes on capacity/growth methods below:
/// - We use 7/8th as maximum load factor. For 16-wide groups, that gives an
///   average of two empty slots per group.
/// - For (capacity+1) < Group::kWidth, growth == capacity. In this case, we
///   never need to probe (the whole table fits in one group) so we don't need a
///   load factor less than 1.
/// - For tables with capacity <= kMaxCapacityForLoadFactorOne, we leave one
///   empty slot.
/// - For capacity > kMaxCapacityForLoadFactorOne, growth is 7/8*capacity.
pub const kMaxCapacityForLoadFactorOne: usize = GroupSse2Impl::kWidth * 4 - 1;

/// Given `capacity`, applies the load factor; i.e., it returns the maximum
/// number of values we should put into the table before a resizing rehash.
#[inline]
pub unsafe fn CapacityToGrowth(capacity: usize) -> usize {
    // `capacity*7/8`
    if capacity <= kMaxCapacityForLoadFactorOne {
        // For small capacities we leave at most one empty slot.
        return capacity.wrapping_sub((capacity >= GroupSse2Impl::kWidth - 1) as usize);
    }
    capacity.wrapping_sub(capacity / 8)
}

/// Given `size`, "unapplies" the load factor to find how large the capacity
/// should be to stay within the load factor.
///
/// For size == 0, returns 0.
/// For other values, returns the same as `NormalizeCapacity(size*8/7)`.
#[inline]
pub unsafe fn SizeToCapacity(size: usize) -> usize {
    if size == 0 {
        return 0;
    }
    // The minimum possible capacity is NormalizeCapacity(size).
    // Shifting right `~size_t{}` by `leading_zeros` yields
    // NormalizeCapacity(size).
    // Tables larger than half a group require at least one empty slot.
    let mut leading_zeros = countl_zero_usize(size.wrapping_add((size >= GroupSse2Impl::kWidth / 2) as usize));
    if size < kMaxCapacityForLoadFactorOne {
        return (!0usize).wrapping_shr(leading_zeros as u32);
    }
    let kLast3Bits: usize = 7 << (size_of::<usize>() * 8 - 3);
    // max_size_for_next_capacity = max_load_factor * next_capacity
    //                            = (7/8) * (~size_t{} >> leading_zeros)
    //                            = (7/8*~size_t{}) >> leading_zeros
    //                            = kLast3Bits >> leading_zeros
    let max_size_for_next_capacity = kLast3Bits.wrapping_shr(leading_zeros as u32);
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
    /// Capacity stored as uint8_t as log2, i.e. capacity = 2^capacity_data_ - 1.
    pub capacity_data_: u8,
}

impl HashtableCapacity {
    #[inline]
    pub unsafe fn CreateMovedFrom() -> Self { Self::new_InvalidCapacity(Self::kMovedFrom) }

    #[inline]
    pub unsafe fn CreateSelfMovedFrom() -> Self { Self::new_InvalidCapacity(Self::kSelfMovedFrom) }

    #[inline]
    pub unsafe fn new_uninitialized_tag_t(p1: uninitialized_tag_t) -> Self { Self { capacity_data_: 0 } }

    #[inline]
    pub unsafe fn new(capacity: usize) -> Self {
        Self { capacity_data_: TrailingZeros_usize(capacity.wrapping_add(1)) as u8 }
    }

    /// Creates capacity from the value that was returned by `ToRawData()`.
    /// This is needed to use bitfield for capacity.
    /// At least on Windows combination uint8_t and uint64_t bitfield in one struct
    /// is not optimized by compiler.
    #[inline]
    pub unsafe fn FromRawData(capacity: usize) -> Self {
        let mut cap: Self = Self::new_uninitialized_tag_t(uninitialized_tag_t { _empty: 0 });
        cap.capacity_data_ = capacity as u8;
        cap
    }

    #[inline]
    pub unsafe fn ToRawData(self) -> u8 { self.capacity_data_ }

    #[inline]
    pub unsafe fn IsValid(self) -> bool { self.capacity_data_ as i32 <= Self::kAboveMaxValidCapacity as i32 }

    #[inline]
    pub unsafe fn IsDestroyed(self) -> bool { self.capacity_data_ == Self::kDestroyed }

    /// Returns true if the table is moved-from including self moved-from.
    #[inline]
    pub unsafe fn IsMovedFrom(self) -> bool { self.capacity_data_ as i32 >= Self::kMovedFrom as i32 }

    #[inline]
    pub unsafe fn IsSelfMovedFrom(self) -> bool { self.capacity_data_ == Self::kSelfMovedFrom }

    #[inline]
    pub unsafe fn capacity(self) -> usize { 1usize.wrapping_shl(self.capacity_data_ as u32).wrapping_sub(1) }

    #[inline]
    pub unsafe fn is_small(self) -> bool {
        // Small tables have capacity 0 or 1.
        // Comparing capacity_data_ directly leads to a better generated code.
        // One byte comparison is used before computing the capacity in order to
        // detect small tables faster for critical path.
        self.capacity_data_ <= 1
    }
}

/// We use these sentinel capacity values in debug mode to indicate different
/// classes of bugs.
pub type HashtableCapacity_InvalidCapacity = u8;
impl HashtableCapacity {
    pub const kAboveMaxValidCapacity: HashtableCapacity_InvalidCapacity = 64 - 10;
    pub const kReentrance: HashtableCapacity_InvalidCapacity = 55;
    pub const kDestroyed: HashtableCapacity_InvalidCapacity = 56;
    /// These two must be last because we use `>= kMovedFrom` to mean moved-from.
    pub const kMovedFrom: HashtableCapacity_InvalidCapacity = 57;
    pub const kSelfMovedFrom: HashtableCapacity_InvalidCapacity = 58;

    #[inline]
    pub unsafe fn new_InvalidCapacity(capacity: HashtableCapacity_InvalidCapacity) -> Self {
        Self { capacity_data_: capacity }
    }
}

/// Per table hash salt. This gets mixed into H1 to randomize iteration order
/// per-table.
/// The seed is needed to ensure non-determinism of iteration order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerTableSeed {
    pub seed_: u16,
}

impl PerTableSeed {
    /// Returns the seed for the table.
    #[inline]
    pub unsafe fn seed(self) -> usize { self.seed_ as usize }

    #[inline]
    pub unsafe fn new(seed: usize) -> Self { Self { seed_: seed as u16 } }
}

// Stored the information regarding number of slots we can still fill
// without needing to rehash.
//
// We want to ensure sufficient number of empty slots in the table in order
// to keep probe sequences relatively short. Empty slot in the probe group
// is required to stop probing.
//
// Tombstones (kDeleted slots) are not included in the growth capacity,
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
// See also `CapacityToGrowth()`.
//
// GrowthInfoLowerBound is stored as 8 bits in HashtableInlineData.
// For capacity > kMaxGrowthLeftLowerBound we additionally store 8 bytes
// at the beginning of the backing array. Storing GrowthInfoLowerBound in
// HashtableInlineData helps to avoid any branching in the hottest code
// accessing GrowthInfo. GrowthInfoLowerBound has 7 bits to store the growth
// left and 1 bit to store whether the table has any deleted slots. GrowthInfo
// overflow for capacity > kMaxGrowthLeftLowerBound is stored as unaligned
// uint64_t.

/// One byte encoding of lower bound GrowthInfo.
/// It encodes number of growth left from 0 to kMaxGrowthLeftLowerBound and
/// whether the table has any deleted slots.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowthInfoLowerBound {
    pub growth_left_: u8,
}

impl GrowthInfoLowerBound {
    pub const kGrowthLeftMask: u8 = 0x7F;

    pub const kDeletedBit: u8 = 0x80;

    pub const kMaxGrowthLeftLowerBound: usize = 127;

    #[inline]
    pub unsafe fn new(growth_left: u8) -> Self { Self { growth_left_: growth_left } }

    /// Returns the raw one byte encoded value of the GrowthInfoLowerBound.
    #[inline]
    pub unsafe fn ToRawData(self) -> u8 { self.growth_left_ }

    /// Returns true if table satisfies two properties:
    /// 1. Guaranteed to have no kDeleted slots.
    /// 2. There is a place for at least one element to grow.
    #[inline]
    pub unsafe fn HasNoDeletedAndGrowthLeft(self) -> bool { self.growth_left_ as i8 > 0 }

    /// Returns true if table satisfies two properties:
    /// 1. May have kDeleted slots (kDeletedBit == 1).
    /// 2. There is a place for at least one element to grow.
    #[inline]
    pub unsafe fn HasDeletedAndGrowthLeft(self) -> bool { self.growth_left_ > Self::kDeletedBit }

    /// Returns true if the table satisfies two properties:
    /// 1. Guaranteed to have no kDeleted slots.
    /// 2. There is no growth left.
    #[inline]
    pub unsafe fn HasNoGrowthLeftAndNoDeleted(self) -> bool { self.growth_left_ == 0 }

    /// Returns true if GetGrowthLeft() == 0 and HasNoDeleted() is false.
    /// It is slightly more efficient.
    #[inline]
    pub unsafe fn HasNoGrowthLeftAndHaveDeleted(self) -> bool { self.growth_left_ == Self::kDeletedBit }

    /// Returns the minimum number of elements left to grow.
    /// Use GrowthInfoView::GetGrowthLeftTotal() to get the total number of
    /// elements left to grow. For tables with capacity <=
    /// kMaxGrowthLeftLowerBound, this is the same as GetGrowthLeftTotal().
    #[inline]
    pub unsafe fn GetGrowthLeft(self) -> u8 { self.growth_left_ & Self::kGrowthLeftMask }
}

/// Capacity, size and also has additionally
/// 1) one bit that stores whether we have infoz.
/// 2) kBlockedElementsBitCount bits that stores number of blocked elements in
///    the table.
/// 3) kSeedBitCount bits for the seed. (For SOO tables, the lowest bit of the
///    seed is repurposed to track if sampling has been tried).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashtableInlineData {
    pub data_: usize,
}

impl HashtableInlineData {
    /// The number of bits in the seed. It is big enough to ensure
    /// non-determinism of iteration order. We store the seed inside a uint64_t
    /// together with size and other metadata.
    pub const kSeedBitCount: usize = 5;

    pub const kGrowthInfoLowerBoundBitCount: usize = 8;

    pub const kBlockedElementBitCount: usize = 3;

    pub const kMaxBlockedElementCount: usize = (1 << Self::kBlockedElementBitCount) - 1;

    pub const kCapacityBitCount: usize = 6;

    pub const kHasInfozShift: usize = Self::kCapacityBitCount;

    /// We have one unused bit so that the seed is within a single byte of `data_`.
    /// This allows `gbswap_64` in `absl::Hash` to simplify to a single shift.
    pub const kSeedShift: usize = Self::kHasInfozShift + 1 + 1;

    pub const kSizeBitCount: usize = 64
        - (Self::kBlockedElementBitCount
            + Self::kSeedBitCount
            + Self::kGrowthInfoLowerBoundBitCount
            + 1
            + 1
            + Self::kCapacityBitCount);

    #[inline]
    pub unsafe fn new(capacity: HashtableCapacity, p2: no_seed_empty_tag_t) -> Self {
        Self { data_: Self::CapacityBits(capacity) }
    }

    #[inline]
    pub unsafe fn new_full_soo_tag_t(
        capacity: HashtableCapacity,
        p2: full_soo_tag_t,
        has_tried_sampling: bool,
    ) -> Self {
        Self {
            data_: Self::CapacityBits(capacity)
                | Self::kSizeOneNoMetadata
                | if has_tried_sampling { Self::kSooHasTriedSamplingMask } else { 0 },
        }
    }

    #[inline]
    pub unsafe fn capacity(self) -> HashtableCapacity {
        HashtableCapacity::FromRawData((self.data_ & Self::kCapacityMask) as u8 as usize)
    }

    #[inline]
    pub unsafe fn is_small(self) -> bool { self.capacity().is_small() }

    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, c: HashtableCapacity) {
        (*this).data_ = ((*this).data_ & !Self::kCapacityMask) | Self::CapacityBits(c);
    }

    /// Returns actual size of the table.
    #[inline]
    pub unsafe fn size(self) -> usize { self.data_.wrapping_shr(Self::kSizeShift as u32) }

    #[inline]
    pub unsafe fn increment_size(this: *mut Self) {
        (*this).data_ = (*this).data_.wrapping_add(Self::kSizeOneNoMetadata);
    }

    #[inline]
    pub unsafe fn increment_size_usize(this: *mut Self, size: usize) {
        (*this).data_ = (*this).data_.wrapping_add(size.wrapping_shl(Self::kSizeShift as u32));
    }

    #[inline]
    pub unsafe fn decrement_size(this: *mut Self) {
        (*this).data_ = (*this).data_.wrapping_sub(Self::kSizeOneNoMetadata);
    }

    /// Returns true if the table is empty.
    #[inline]
    pub unsafe fn empty(self) -> bool { self.data_ < Self::kSizeOneNoMetadata }

    /// Returns true if a small table (capacity <= 1) is empty.
    #[inline]
    pub unsafe fn empty_when_small(self) -> bool { (self.data_ & Self::kSizeOneNoMetadata) == 0 }

    /// Returns true if an empty SOO table has already queried should_sample_soo().
    #[inline]
    pub unsafe fn soo_has_tried_sampling(self) -> bool { (self.data_ & Self::kSooHasTriedSamplingMask) != 0 }

    /// Sets the size, but keeps all the metadata bits.
    #[inline]
    pub unsafe fn set_size(this: *mut Self, size: usize) {
        (*this).data_ = ((*this).data_ & Self::kMetadataMask) | size.wrapping_shl(Self::kSizeShift as u32);
    }

    #[inline]
    pub unsafe fn seed(self) -> PerTableSeed { PerTableSeed::new(self.data_ & Self::kSeedMask) }

    #[inline]
    pub unsafe fn generate_new_seed(this: *mut Self) { Self::set_seed(this, NextHashTableSeed()); }

    /// We need to use a constant seed when the table is sampled so that sampled
    /// hashes use the same seed and can e.g. identify stuck bits accurately.
    #[inline]
    pub unsafe fn set_sampled_seed(this: *mut Self) { Self::set_seed(this, Self::kSampledSeed); }

    /// Returns true if the table has infoz.
    #[inline]
    pub unsafe fn has_infoz(self) -> bool { (self.data_ & Self::kHasInfozMask) != 0 }

    /// Sets the has_infoz bit.
    #[inline]
    pub unsafe fn set_has_infoz(this: *mut Self) { (*this).data_ |= Self::kHasInfozMask; }

    /// Returns the number of blocked elements in the table.
    #[inline]
    pub unsafe fn blocked_element_count(self) -> usize {
        (self.data_ & Self::kBlockedElementMask).wrapping_shr(Self::kBlockedElementsShift as u32)
    }

    /// Initializes the number of blocked elements in the table.
    /// Requires:
    ///   1. `blocked_element_count() == 0`.
    ///   2. `count <= kMaxBlockedElementCount`.
    #[inline]
    pub unsafe fn init_blocked_element_count(this: *mut Self, count: usize) {
        (*this).data_ |= count.wrapping_shl(Self::kBlockedElementsShift as u32);
    }

    #[inline]
    pub unsafe fn set_blocked_element_count_to_zero(this: *mut Self) { (*this).data_ &= !Self::kBlockedElementMask; }

    #[inline]
    pub unsafe fn growth_info_lower_bound(self) -> GrowthInfoLowerBound {
        GrowthInfoLowerBound::new(
            (self.data_ & Self::kGrowthInfoLowerBoundMask).wrapping_shr(Self::kGrowthInfoLowerBoundShift as u32) as u8,
        )
    }

    #[inline]
    pub unsafe fn set_growth_info_lower_bound(this: *mut Self, growth_info_lower_bound: GrowthInfoLowerBound) {
        (*this).data_ = ((*this).data_ & !Self::kGrowthInfoLowerBoundMask)
            | (growth_info_lower_bound.ToRawData() as usize).wrapping_shl(Self::kGrowthInfoLowerBoundShift as u32);
    }

    /// Overwrites single empty slot with a full slot.
    /// Must be called when growth left lower bound is positive.
    #[inline]
    pub unsafe fn overwrite_empty_as_full(this: *mut Self) {
        (*this).data_ = (*this).data_.wrapping_sub(Self::kGrowthInfoLowerBoundOne);
    }

    /// Overwrites single full slot with an empty slot.
    /// Must be called when growth left lower bound is less than
    /// kMaxGrowthLeftLowerBound.
    #[inline]
    pub unsafe fn overwrite_full_as_empty_in_lower_bound(this: *mut Self) {
        Self::increment_growth_info_lower_bound(this, 1);
    }

    /// Increments the growth left lower bound by the given increment.
    /// Must be called when the growth left lower bound + increment does not exceed
    /// kMaxGrowthLeftLowerBound.
    #[inline]
    pub unsafe fn increment_growth_info_lower_bound(this: *mut Self, increment: usize) {
        (*this).data_ = (*this).data_.wrapping_add(increment.wrapping_shl(Self::kGrowthInfoLowerBoundShift as u32));
    }

    /// Overwrites specified control element with full slot.
    /// Must be called when growth left lower bound is >= IsEmpty(ctrl).
    #[inline]
    pub unsafe fn overwrite_control_as_full(this: *mut Self, ctrl: ctrl_t) {
        (*this).data_ =
            (*this).data_.wrapping_sub((IsEmpty(ctrl) as usize).wrapping_shl(Self::kGrowthInfoLowerBoundShift as u32));
    }

    /// Overwrites single full slot with a deleted slot.
    #[inline]
    pub unsafe fn overwrite_full_as_deleted(this: *mut Self) {
        (*this).data_ |= ((GrowthInfoLowerBound::kDeletedBit as i32) << Self::kGrowthInfoLowerBoundShift) as usize;
    }

    // Bit layout of `data_` from MSB to LSB:
    // (40 bits)      : size
    // (8 bits)       : growth_info_lower_bound
    // (3 bits)       : blocked_element_count
    // (5 bits)       : seed
    // (1 bit)        : unused
    // (1 bit)        : has_infoz
    // (6 bits)       : capacity (the low 6 bits of the first byte)
    // Note: for size to overflow would require ~2^43 bytes of RAM, which is
    // impractical. We don't split these components of `data_` into separate bit
    // field elements because we get worse generated code that way.
    // TODO(ezb): if we have 41 bits for size, then on ARM, we will be able to use
    // a single instruction for size increase/decrease.

    pub const kSizeShift: usize = 64 - Self::kSizeBitCount;

    pub const kSizeOneNoMetadata: usize = 1 << Self::kSizeShift;

    pub const kMetadataMask: usize = Self::kSizeOneNoMetadata - 1;

    pub const kCapacityMask: usize = ((1i32 << Self::kCapacityBitCount) - 1) as usize;

    pub const kHasInfozMask: usize = 1 << Self::kHasInfozShift;

    pub const kSeedMask: usize = ((1 << Self::kSeedBitCount) - 1) << Self::kSeedShift;

    pub const kBlockedElementsShift: usize = Self::kSeedShift + Self::kSeedBitCount;

    pub const kBlockedElementMask: usize = Self::kMaxBlockedElementCount << Self::kBlockedElementsShift;

    pub const kGrowthInfoLowerBoundShift: usize = Self::kBlockedElementsShift + Self::kBlockedElementBitCount;

    pub const kGrowthInfoLowerBoundOne: usize = 1 << Self::kGrowthInfoLowerBoundShift;

    pub const kGrowthInfoLowerBoundMask: usize = 0xff << Self::kGrowthInfoLowerBoundShift;

    /// For SOO tables, the seed is unused, and its lowest bit is repurposed to
    /// track whether the table has already queried should_sample_soo().
    pub const kSooHasTriedSamplingMask: usize = 1 << Self::kSeedShift;

    /// We need to use a constant seed when the table is sampled so that sampled
    /// hashes use the same seed and can e.g. identify stuck bits accurately.
    pub const kSampledSeed: u8 = ((1i32 << Self::kSeedBitCount) - 1) as u8;

    /// Returns the bits of `data_` that encode `capacity`.
    #[inline]
    pub unsafe fn CapacityBits(capacity: HashtableCapacity) -> usize { capacity.ToRawData() as usize }

    #[inline]
    pub unsafe fn set_seed(this: *mut Self, seed: u8) {
        (*this).data_ = ((*this).data_ & !Self::kSeedMask)
            | ((seed as usize).wrapping_shl(Self::kSeedShift as u32) & Self::kSeedMask);
    }
}

/// For large tables, we limit the number of blocked elements to maintain O(1)
/// average case lookup complexity.
pub const kMaxBlockedElementsForLargeTables: usize = 5;

/// Extracts the H2 portion of a hash: the 7 most significant bits.
///
/// These are used as an occupied control byte.
#[inline]
pub unsafe fn H2(hash: usize) -> u8 { hash.wrapping_shr((size_of::<usize>() * 8 - 7) as u32) as u8 }

/// When there is an insertion with no reserved growth, we rehash with
/// probability `min(1, RehashProbabilityConstant() / capacity())`. Using a
/// constant divided by capacity ensures that inserting N elements is still O(N)
/// in the average case. Using the constant 16 means that we expect to rehash ~8
/// times more often than when generations are disabled. We are adding expected
/// rehash_probability * #insertions/capacity_growth = 16/capacity * ((7/8 -
/// 7/16) * capacity)/capacity_growth = ~7 extra rehashes per capacity growth.
#[inline]
pub unsafe fn RehashProbabilityConstant() -> usize { 16 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonFieldsGenerationInfoEnabled {
    /// The number of insertions remaining that are guaranteed to not rehash due to
    /// a prior call to reserve. Note: we store reserved growth in addition to
    /// reservation size because calls to erase() decrease size_ but don't decrease
    /// reserved growth.
    pub reserved_growth_: usize,
    /// The maximum argument to reserve() since the container was cleared. We need
    /// to keep track of this, in addition to reserved growth, because we reset
    /// reserved growth to this when erase(begin(), end()) is called.
    pub reservation_size_: usize,
    /// Pointer to the generation counter, which is used to validate iterators and
    /// is stored in the backing array between the control bytes and the slots.
    /// Note that we can't store the generation inside the container itself and
    /// keep a pointer to the container in the iterators because iterators must
    /// remain valid when the container is moved.
    /// Note: we could derive this pointer from the control pointer, but it makes
    /// the code more complicated, and there's a benefit in having the sizes of
    /// raw_hash_set in sanitizer mode and non-sanitizer mode a bit more different,
    /// which is that tests are less likely to rely on the size remaining the same.
    pub generation_: *mut u8,
}

impl CommonFieldsGenerationInfoEnabled {
    /// A sentinel value for reserved_growth_ indicating that we just ran out of
    /// reserved growth on the last insertion. When reserve is called and then
    /// insertions take place, reserved_growth_'s state machine is N, ..., 1,
    /// kReservedGrowthJustRanOut, 0.
    pub const kReservedGrowthJustRanOut: usize = usize::MAX;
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
/// `Group::kWidth`-width probe window starting from any control byte.
#[inline]
pub unsafe fn NumClonedBytes() -> usize { GroupSse2Impl::kWidth - 1 }

/// Returns the number of control bytes including cloned assuming large table.
#[inline]
pub unsafe fn NumControlBytesForLargeTable(capacity: usize) -> usize {
    capacity.wrapping_add(1).wrapping_add(NumClonedBytes())
}

/// Returns the number of control bytes including cloned.
#[inline]
pub unsafe fn NumControlBytes(capacity: usize) -> usize {
    if IsSmallCapacity(capacity) { 0 } else { NumControlBytesForLargeTable(capacity) }
}

/// Returns the size in bytes table with given capacity use to store GrowthInfo.
/// Returns 0 for small tables that store GrowthInfo in the inline data.
#[inline]
pub unsafe fn GrowthInfoSizeForCapacity(capacity: usize) -> usize {
    if capacity <= GrowthInfoLowerBound::kMaxGrowthLeftLowerBound { 0 } else { size_of::<usize>() }
}

/// Computes the size of the metadata before the control bytes. infoz,
/// growth_info and generation are stored at the beginning of the backing array.
#[inline]
pub unsafe fn MetadataBeforeControlSize(has_infoz: bool, capacity: usize) -> usize {
    if has_infoz {
        // We always allocate 8 bytes of growth info for sampled tables to allow
        // branchless access to infoz pointer.
        return (size_of::<HashtablezInfoHandle>() + size_of::<usize>()).wrapping_add(NumGenerationBytes());
    }
    GrowthInfoSizeForCapacity(capacity).wrapping_add(NumGenerationBytes())
}

/// Returns the offset of the next item after `offset` that is aligned to `align`
/// bytes. `align` must be a power of two.
#[inline]
pub unsafe fn AlignUpTo(offset: usize, align: usize) -> usize {
    offset.wrapping_add(align).wrapping_sub(1) & (!align).wrapping_add(1)
}

/// Same as `AlignUpTo(offset, align_mask + 1)`. `align_mask` must be one less
/// than a power of two. Taking the mask avoids negating the alignment (and with
/// BMI1 the computation is just `add` + `andn`).
#[inline]
pub unsafe fn AlignUpToMask(offset: usize, align_mask: usize) -> usize { offset.wrapping_add(align_mask) & !align_mask }

/// Helper class for computing offsets and allocation size of hash set fields.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawHashSetLayout {
    pub control_offset_: usize,
    pub generation_offset_: usize,
    pub slot_offset_: usize,
    pub alloc_size_: usize,
}

impl RawHashSetLayout {
    /// `slot_align_mask` is `alignof(slot_type) - 1`.
    #[inline]
    pub unsafe fn new_usize(
        capacity: usize,
        slot_size: usize,
        slot_align_mask: usize,
        has_infoz: bool,
        blocked_element_count: usize,
    ) -> Self {
        let metadata_size = MetadataBeforeControlSize(has_infoz, capacity);
        let num_control_bytes = NumControlBytes(capacity);
        let mut this = Self {
            control_offset_: 0,
            generation_offset_: 0,
            slot_offset_: AlignUpToMask(metadata_size.wrapping_add(num_control_bytes), slot_align_mask),
            alloc_size_: 0,
        };
        this.control_offset_ = this.slot_offset_.wrapping_sub(num_control_bytes);
        this.generation_offset_ = this.control_offset_.wrapping_sub(NumGenerationBytes());
        this.alloc_size_ =
            this.slot_offset_.wrapping_add(capacity.wrapping_sub(blocked_element_count).wrapping_mul(slot_size));
        this
    }

    /// Returns precomputed offset from the start of the backing allocation of
    /// control.
    #[inline]
    pub unsafe fn control_offset(this: *const Self) -> usize { (*this).control_offset_ }

    /// Given the capacity of a table, computes the offset (from the start of the
    /// backing allocation) at which the slots begin.
    #[inline]
    pub unsafe fn slot_offset(this: *const Self) -> usize { (*this).slot_offset_ }

    /// Given the capacity of a table, computes the total size of the backing
    /// array.
    #[inline]
    pub unsafe fn alloc_size(this: *const Self) -> usize { (*this).alloc_size_ }

    #[inline]
    pub unsafe fn new(p1: uninitialized_tag_t) -> Self {
        Self { control_offset_: 0, generation_offset_: 0, slot_offset_: 0, alloc_size_: 0 }
    }
}

/// This allows us to work around an uninitialized memory warning when
/// constructing begin() iterators in empty hashtables.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeInitializedPtr_ctrl_t {
    pub p: *mut ctrl_t,
}

impl MaybeInitializedPtr_ctrl_t {
    #[inline]
    pub unsafe fn get(self) -> *mut ctrl_t { self.p }

    #[inline]
    pub unsafe fn set(this: *mut Self, ptr: *mut ctrl_t) { (*this).p = ptr; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapPtrs {
    /// The control bytes (and, also, a pointer near to the base of the backing
    /// array).
    ///
    /// This contains `capacity + 1 + NumClonedBytes()` entries.
    ///
    /// Note that growth_info is stored immediately before this pointer.
    /// May be uninitialized for small tables.
    pub control: MaybeInitializedPtr_ctrl_t,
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
    pub unsafe fn soo_data(&self) -> *mut [u8; 8] { &raw const *self as *mut [u8; 8] }
}

impl HeapOrSoo {
    #[inline]
    pub unsafe fn control(this: *mut Self) -> *mut MaybeInitializedPtr_ctrl_t { &raw mut (*this).heap.control }

    #[inline]
    pub unsafe fn control_const(self) -> MaybeInitializedPtr_ctrl_t { self.heap.control }

    #[inline]
    pub unsafe fn get_soo_data(this: *mut Self) -> *mut rt::c_void { (*this).soo_data() as *mut rt::c_void }

    #[inline]
    pub unsafe fn get_soo_data_const(this: *const Self) -> *const rt::c_void { (*this).soo_data() as *const rt::c_void }
}

/// Returns true if a slot with the given size and alignment can be stored inline
/// in `HeapOrSoo`, i.e. small object optimization (SOO) is used for it.
#[inline]
pub unsafe fn FitsInSooSlot(slot_size: usize, slot_align: usize) -> bool {
    slot_size <= size_of::<HeapOrSoo>() && slot_align <= align_of::<HeapOrSoo>()
}

/// CommonFields hold the fields in raw_hash_set that do not depend
/// on template parameters. This allows us to conveniently pass all
/// of this state to helper functions as a single argument.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonFields {
    pub inline_data_: HashtableInlineData,
    /// Either the heap pointer or the SOO slot.
    pub heap_or_soo_: HeapOrSoo,
}

impl CommonFields {
    #[inline]
    pub unsafe fn new(p1: soo_tag_t) -> Self {
        Self {
            inline_data_: HashtableInlineData::new(
                HashtableCapacity::new(SooCapacity()),
                no_seed_empty_tag_t { _empty: 0 },
            ),
            heap_or_soo_: rt::room!(HeapOrSoo),
        }
    }

    #[inline]
    pub unsafe fn new_full_soo_tag_t(p1: full_soo_tag_t, has_tried_sampling: bool) -> Self {
        Self {
            inline_data_: HashtableInlineData::new_full_soo_tag_t(
                HashtableCapacity::new(SooCapacity()),
                full_soo_tag_t { _empty: 0 },
                has_tried_sampling,
            ),
            heap_or_soo_: rt::room!(HeapOrSoo),
        }
    }

    #[inline]
    pub unsafe fn new_non_soo_tag_t(p1: non_soo_tag_t) -> Self {
        Self {
            inline_data_: HashtableInlineData::new(HashtableCapacity::new(0), no_seed_empty_tag_t { _empty: 0 }),
            heap_or_soo_: rt::room!(HeapOrSoo),
        }
    }

    #[inline]
    pub unsafe fn CreateDefault_1() -> Self { Self::new(soo_tag_t { _empty: 0 }) }

    /// The inline data for SOO is written on top of control_/slots_.
    #[inline]
    pub unsafe fn soo_data_const(this: *const Self) -> *const rt::c_void {
        HeapOrSoo::get_soo_data_const(&raw const (*this).heap_or_soo_)
    }

    #[inline]
    pub unsafe fn soo_data(this: *mut Self) -> *mut rt::c_void {
        HeapOrSoo::get_soo_data(&raw mut (*this).heap_or_soo_)
    }

    #[inline]
    pub unsafe fn control(self) -> *mut ctrl_t { self.heap_or_soo_.control_const().get() }

    #[inline]
    pub unsafe fn set_control(this: *mut Self, c: *mut ctrl_t) {
        MaybeInitializedPtr_ctrl_t::set(HeapOrSoo::control(&raw mut (*this).heap_or_soo_), c);
    }

    /// Returns pointer to the slots of a table with explicit capacity that must be
    /// equal to the actual capacity of the table.
    /// Table must be large.
    /// Note: we can't use `slots()` because Qt defines `slots` as a macro.
    /// Note: we take `ctrl` as a parameter so that raw_hash_set can benefit from
    /// the separate storage assumption.
    #[inline]
    pub unsafe fn slot_array_ctrl_t_ptr(self, ctrl: *mut ctrl_t, capacity: usize) -> *mut rt::c_void {
        ctrl.add(NumControlBytesForLargeTable(capacity)) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn slot_array(self, cap: usize) -> *mut rt::c_void { self.slot_array_ctrl_t_ptr(self.control(), cap) }

    /// Returns pointer to the single slot of a table with capacity 1.
    #[inline]
    pub unsafe fn single_non_soo_slot(self) -> *mut rt::c_void { self.control() as *mut rt::c_void }

    /// The number of filled slots.
    #[inline]
    pub unsafe fn size(self) -> usize { self.inline_data_.size() }

    /// Sets the size to zero, but keeps hashinfoz bit and seed.
    #[inline]
    pub unsafe fn set_size_to_zero(this: *mut Self) { HashtableInlineData::set_size(&raw mut (*this).inline_data_, 0); }

    #[inline]
    pub unsafe fn set_empty_soo(this: *mut Self) { HashtableInlineData::set_size(&raw mut (*this).inline_data_, 0); }

    #[inline]
    pub unsafe fn set_full_soo(this: *mut Self) { HashtableInlineData::set_size(&raw mut (*this).inline_data_, 1); }

    #[inline]
    pub unsafe fn increment_size(this: *mut Self) {
        HashtableInlineData::increment_size(&raw mut (*this).inline_data_);
    }

    #[inline]
    pub unsafe fn increment_size_usize(this: *mut Self, n: usize) {
        HashtableInlineData::increment_size_usize(&raw mut (*this).inline_data_, n);
    }

    #[inline]
    pub unsafe fn decrement_size(this: *mut Self) {
        HashtableInlineData::decrement_size(&raw mut (*this).inline_data_);
    }

    #[inline]
    pub unsafe fn empty(self) -> bool { self.inline_data_.empty() }

    #[inline]
    pub unsafe fn empty_when_small(self) -> bool { self.inline_data_.empty_when_small() }

    #[inline]
    pub unsafe fn soo_has_tried_sampling(self) -> bool { self.inline_data_.soo_has_tried_sampling() }

    /// The seed used for the hash function.
    #[inline]
    pub unsafe fn seed(self) -> PerTableSeed { self.inline_data_.seed() }

    /// Generates a new seed the hash function.
    /// The table will be invalidated if `!empty()` because hash is being changed.
    /// In such cases, we will need to rehash the table.
    #[inline]
    pub unsafe fn generate_new_seed(this: *mut Self, has_infoz: bool) {
        // Note: we can't use has_infoz() here because we set has_infoz later than
        // we generate the seed.
        if has_infoz {
            HashtableInlineData::set_sampled_seed(&raw mut (*this).inline_data_);
            return;
        }
        HashtableInlineData::generate_new_seed(&raw mut (*this).inline_data_);
    }

    #[inline]
    pub unsafe fn capacity_impl(self) -> HashtableCapacity {
        let cap: HashtableCapacity = self.inline_data_.capacity();
        cap
    }

    #[inline]
    pub unsafe fn capacity(self) -> usize { self.capacity_impl().capacity() }

    /// We have a separate alias for callsites in which the capacity may be
    /// invalid.
    #[inline]
    pub unsafe fn maybe_invalid_capacity(self) -> HashtableCapacity { self.inline_data_.capacity() }

    #[inline]
    pub unsafe fn set_capacity_HashtableCapacity(this: *mut Self, c: HashtableCapacity) {
        HashtableInlineData::set_capacity(&raw mut (*this).inline_data_, c);
    }

    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, c: usize) {
        Self::set_capacity_HashtableCapacity(this, HashtableCapacity::new(c));
    }

    #[inline]
    pub unsafe fn is_small(self) -> bool { self.inline_data_.is_small() }

    /// Returns the GrowthInfoLowerBound of the table.
    /// This value is used to determine the minimum number of elements that can be
    /// inserted into the table before a rehash is required.
    #[inline]
    pub unsafe fn GetGrowthInfoLowerBound(self) -> GrowthInfoLowerBound { self.inline_data_.growth_info_lower_bound() }

    /// Returns the number of growth left in the lower bound of the table.
    #[inline]
    pub unsafe fn GetGrowthLeftLowerBound(self) -> usize {
        self.inline_data_.growth_info_lower_bound().GetGrowthLeft() as usize
    }

    /// Modifies the GrowthInfo to mark full element as deleted.
    #[inline]
    pub unsafe fn OverwriteFullAsDeleted(this: *mut Self) {
        HashtableInlineData::overwrite_full_as_deleted(&raw mut (*this).inline_data_);
    }

    /// Modifies the GrowthInfo to mark empty element as full.
    /// Requires: GetGrowthLeftLowerBound() > 0.
    #[inline]
    pub unsafe fn OverwriteEmptyAsFull(this: *mut Self) {
        HashtableInlineData::overwrite_empty_as_full(&raw mut (*this).inline_data_);
    }

    /// Modifies the control byte to mark the element as full.
    /// Requires: GetGrowthLeftLowerBound() > IsEmpty(ctrl).
    #[inline]
    pub unsafe fn OverwriteControlAsFull(this: *mut Self, ctrl: ctrl_t) {
        HashtableInlineData::overwrite_control_as_full(&raw mut (*this).inline_data_, ctrl);
    }

    #[inline]
    pub unsafe fn has_infoz(self) -> bool { self.inline_data_.has_infoz() }

    #[inline]
    pub unsafe fn set_has_infoz(this: *mut Self) { HashtableInlineData::set_has_infoz(&raw mut (*this).inline_data_); }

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
    pub unsafe fn blocked_element_count(self) -> usize { self.inline_data_.blocked_element_count() }

    /// Initializes the number of blocked elements in the table.
    /// Requires:
    ///   1. `blocked_element_count() == 0`.
    ///   2. `count <= kMaxBlockedElementCount`.
    #[inline]
    pub unsafe fn init_blocked_element_count(this: *mut Self, count: usize) {
        HashtableInlineData::init_blocked_element_count(&raw mut (*this).inline_data_, count);
    }

    #[inline]
    pub unsafe fn set_blocked_element_count_to_zero(this: *mut Self) {
        HashtableInlineData::set_blocked_element_count_to_zero(&raw mut (*this).inline_data_);
    }

    /// Move fields other than heap_or_soo_.
    #[inline]
    pub unsafe fn move_non_heap_or_soo_fields(this: *mut Self, that: *mut Self) {
        (*this).inline_data_ = (*that).inline_data_;
    }

    #[inline]
    pub unsafe fn GrowthInfoOverflowAddress(self) -> *mut rt::c_void {
        // growth_info_overflow_size=
        (self.control() as usize).wrapping_sub(size_of::<usize>()).wrapping_sub(NumGenerationBytes()) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn GetOverflowGrowthLeft(self) -> usize { UnalignedLoad64(self.GrowthInfoOverflowAddress()) }

    #[inline]
    pub unsafe fn SetGrowthInfoOverflow(this: *mut Self, overflow: usize) {
        UnalignedStore64((*this).GrowthInfoOverflowAddress(), overflow);
    }
}

/// Dereferences `ptr`. The function is named in order to provide a helpful error
/// message when users see crashing stack traces. Note that this function is not
/// guaranteed to crash when `ptr` is invalid if sanitizer mode is not enabled.
pub unsafe fn CrashIfIteratorIsInvalid<T: Copy>(ptr: *const T) -> T {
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
pub unsafe fn AssertIsFull_void(
    ctrl: *const *const ctrl_t,
    slot: *const rt::c_void,
    generation: u8,
    generation_ptr: *const u8,
    operation: *const i8,
) {
    if !SwisstableDebugEnabled() {
        return;
    }
    // `SwisstableDebugEnabled()` is also true for release builds with hardening
    // enabled. To minimize their impact in those builds:
    // - use `ABSL_PREDICT_FALSE()` to provide a compiler hint for code layout
    // - use `ABSL_RAW_LOG()` with a format string to reduce code size and improve
    //   the chances that the hot paths will be inlined.
    if slot.is_null() {
        let absl_raw_log_internal_basename: *const i8 =
            c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".as_ptr().add(53);
        RawLog_41f1a(
            log_severity::kFatal,
            absl_raw_log_internal_basename,
            1720,
            c"%s called on end() iterator.".as_ptr(),
            operation,
        );
        rt::trap();
    }
    if slot == DefaultIterSlot() as *const rt::c_void {
        let absl_raw_log_internal_basename: *const i8 =
            c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".as_ptr().add(53);
        RawLog_41f1a(
            log_severity::kFatal,
            absl_raw_log_internal_basename,
            1724,
            c"%s called on default-constructed iterator.".as_ptr(),
            operation,
        );
        rt::trap();
    }
    if SwisstableGenerationsEnabled() {
        if generation != CrashIfIteratorIsInvalid::<u8>(generation_ptr) {
            let absl_raw_log_internal_basename: *const i8 =
                c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".as_ptr().add(53);
            RawLog_41f1a(log_severity::kFatal, absl_raw_log_internal_basename, 1732, c"%s called on invalid iterator. The table could have rehashed or moved since this iterator was initialized.".as_ptr(), operation);
            rt::trap();
        }
        if !IsFull(CrashIfIteratorIsInvalid::<ctrl_t>(*ctrl)) {
            let absl_raw_log_internal_basename: *const i8 =
                c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".as_ptr().add(53);
            RawLog_41f1a(
                log_severity::kFatal,
                absl_raw_log_internal_basename,
                1738,
                c"%s called on invalid iterator. The element was likely erased.".as_ptr(),
                operation,
            );
            rt::trap();
        }
    } else if !IsFull(CrashIfIteratorIsInvalid::<ctrl_t>(*ctrl)) {
        let absl_raw_log_internal_basename: *const i8 =
            c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".as_ptr().add(53);
        RawLog_41f1a(log_severity::kFatal, absl_raw_log_internal_basename, 1747, c"%s called on invalid iterator. The element might have been erased or the table might have rehashed. Consider running with --config=asan to diagnose rehashing issues.".as_ptr(), operation);
        rt::trap();
    }
}

/// Note that for comparisons, null/end iterators are valid.
#[inline]
pub unsafe fn AssertIsValidForComparison_void(
    ctrl: *const *const ctrl_t,
    slot: *const rt::c_void,
    generation: u8,
    generation_ptr: *const u8,
) {
    if !SwisstableDebugEnabled() {
        return;
    }
    let ctrl_is_valid_for_comparison = slot.is_null()
        || slot == DefaultIterSlot() as *const rt::c_void
        || IsFull(CrashIfIteratorIsInvalid::<ctrl_t>(*ctrl));
    if SwisstableGenerationsEnabled() {
        if generation != CrashIfIteratorIsInvalid::<u8>(generation_ptr) {
            // Note: in the case of a rehash, we would expect to see a sanitizer crash
            // in CrashIfIteratorIsInvalid so this assertion will only catch moved
            // table cases, unless we're using a custom allocator that does not
            // deallocate the old backing array (e.g. an arena allocator).
            let absl_raw_log_internal_basename: *const i8 = c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".as_ptr().add(53);
            RawLog_31c60(log_severity::kFatal, absl_raw_log_internal_basename, 1772, c"Invalid iterator comparison. The table was likely moved (or possibly rehashed) since this iterator was initialized.".as_ptr());
            rt::trap();
        }
        if !ctrl_is_valid_for_comparison {
            let absl_raw_log_internal_basename: *const i8 = c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".as_ptr().add(53);
            RawLog_31c60(log_severity::kFatal, absl_raw_log_internal_basename, 1776, c"Invalid iterator comparison. The element was likely erased.".as_ptr());
            rt::trap();
        }
    } else if !(ctrl_is_valid_for_comparison && !c"Invalid iterator comparison. The element might have been erased or the table might have rehashed. Consider running with --config=asan to diagnose rehashing issues.".as_ptr().is_null()) {
        HardeningAbort();
    }
}

/// If the two iterators come from the same container, then their pointers will
/// interleave such that ctrl_a <= ctrl_b < slot_a <= slot_b or vice/versa.
#[inline]
pub unsafe fn AreItersFromSameContainer_void(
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
    if IsInsertIteratorControl(*ctrl_a) || IsInsertIteratorControl(*ctrl_b) {
        return true;
    }
    let a_is_soo: bool = IsSooControl(*ctrl_a);
    if a_is_soo != IsSooControl(*ctrl_b) {
        return false;
    }
    if a_is_soo {
        return slot_a == slot_b;
    }
    let mut low_ctrl = *ctrl_a as *const rt::c_void;
    let mut hi_ctrl = *ctrl_b as *const rt::c_void;
    if *ctrl_a > *ctrl_b {
        __Cr_swap_T_T_41_4e003::<*const rt::c_void>(&raw mut low_ctrl, &raw mut hi_ctrl);
        __Cr_swap_T_T_41_4e003::<*const rt::c_void>(&raw mut slot_a, &raw mut slot_b);
    }
    hi_ctrl < slot_a && slot_a <= slot_b
}

/// Asserts that two iterators come from the same container.
/// Note: we take slots by reference so that it's not UB if they're uninitialized
/// as long as we don't read them (when ctrl is null).
#[inline]
pub unsafe fn AssertSameContainer_void(
    ctrl_a: *const *const ctrl_t,
    ctrl_b: *const *const ctrl_t,
    slot_a: *const rt::c_void,
    slot_b: *const rt::c_void,
    generation_ptr_a: *const u8,
    generation_ptr_b: *const u8,
) {
    if !SwisstableDebugEnabled() {
        return;
    }
    // `SwisstableDebugEnabled()` is also true for release builds with hardening
    // enabled. To minimize their impact in those builds:
    // - use `ABSL_PREDICT_FALSE()` to provide a compiler hint for code layout
    // - use `ABSL_RAW_LOG()` with a format string to reduce code size and improve
    //   the chances that the hot paths will be inlined.

    // fail_if(is_invalid, message) crashes when is_invalid is true and provides
    // an error message based on `message`.
    let fail_if = AssertSameContainer_void_Lambda { _empty: 0 };
    let a_is_default = slot_a == DefaultIterSlot() as *const rt::c_void;
    let b_is_default = slot_b == DefaultIterSlot() as *const rt::c_void;
    if a_is_default && b_is_default {
        return;
    }
    AssertSameContainer_void_Lambda::call(
        &raw const fail_if,
        a_is_default != b_is_default,
        c"Comparing default-constructed hashtable iterator with a non-default-constructed hashtable iterator.".as_ptr(),
    );
    if SwisstableGenerationsEnabled() {
        if generation_ptr_a == generation_ptr_b {
            return;
        }
        let a_is_empty: bool = IsEmptyGeneration(generation_ptr_a);
        let b_is_empty: bool = IsEmptyGeneration(generation_ptr_b);
        AssertSameContainer_void_Lambda::call(&raw const fail_if, a_is_empty != b_is_empty, c"Comparing an iterator from an empty hashtable with an iterator from a non-empty hashtable.".as_ptr());
        AssertSameContainer_void_Lambda::call(&raw const fail_if, a_is_empty && b_is_empty, c"Comparing iterators from different empty hashtables.".as_ptr());
        let a_is_end = slot_a.is_null();
        let b_is_end = slot_b.is_null();
        AssertSameContainer_void_Lambda::call(&raw const fail_if, a_is_end || b_is_end, c"Comparing iterator with an end() iterator from a different hashtable.".as_ptr());
        AssertSameContainer_void_Lambda::call(&raw const fail_if, true, c"Comparing non-end() iterators from different hashtables.".as_ptr());
    } else if !(AreItersFromSameContainer_void(ctrl_a, ctrl_b, slot_a, slot_b) && !c"Invalid iterator comparison. The iterators may be from different containers or the container might have rehashed or moved. Consider running with --config=asan to diagnose issues.".as_ptr().is_null()) {
        HardeningAbort();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertSameContainer_void_Lambda {
    pub _empty: u8,
}

impl AssertSameContainer_void_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, is_invalid: bool, message: *const i8) {
        if is_invalid {
            let absl_raw_log_internal_basename: *const i8 =
                c"../../third_party/abseil-cpp/absl/container/internal/raw_hash_set.h".as_ptr().add(53);
            RawLog_41f1a(
                log_severity::kFatal,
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
pub struct probe_seq_16 {
    pub capacity_: usize,
    pub offset_: usize,
    /// We keep track of the next index rather than the current index to get better
    /// generated code. See e.g. https://godbolt.org/z/6jvWd135G.
    pub next_index_: usize,
}

impl probe_seq_16 {
    /// Creates a new probe sequence using `hash` as the initial value of the
    /// sequence and `capacity` as the mask to apply to each value in the
    /// progression.
    #[inline]
    pub unsafe fn new(capacity: ProbeCapacity, hash: usize) -> Self {
        let mut this = Self { capacity_: capacity.capacity, offset_: 0, next_index_: 16 };
        this.offset_ = hash & this.capacity_;
        this
    }

    /// The offset within the table, i.e., the value `p(i)` above.
    #[inline]
    pub unsafe fn offset(this: *const Self) -> usize { (*this).offset_ }

    #[inline]
    pub unsafe fn offset_usize(this: *const Self, i: usize) -> usize {
        (*this).offset_.wrapping_add(i) & (*this).capacity_
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) {
        (*this).offset_ = (*this).offset_.wrapping_add((*this).next_index_);
        (*this).offset_ &= (*this).capacity_;
        (*this).next_index_ = (*this).next_index_.wrapping_add(16);
    }

    /// 0-based probe index, a multiple of `Width`.
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize { (*this).next_index_.wrapping_sub(16) }
}

/// Begins a probing operation on `common.control`, using `hash`.
#[inline]
pub unsafe fn probe_h1(capacity: ProbeCapacity, h1: usize) -> probe_seq_16 { probe_seq_16::new(capacity, h1) }

#[inline]
pub unsafe fn probe(capacity: ProbeCapacity, hash: usize) -> probe_seq_16 { probe_h1(capacity, hash) }

#[inline]
pub unsafe fn probe_CommonFields_ref(common: CommonFields, hash: usize) -> probe_seq_16 {
    probe(ProbeCapacity { capacity: common.capacity() }, hash)
}

pub const kProbedElementIndexSentinel: usize = usize::MAX;

/// Implementation detail of transfer_unprobed_elements_to_next_capacity_fn.
/// Tries to find the new index for an element with `hash` for growth to the next
/// capacity.
/// Returns kProbedElementIndexSentinel if element was probed in the table before
/// growth.
///
/// If element is located in the first probing group in the table before growth,
/// returns one of two positions: `old_index` or `old_index + old_capacity + 1`.
#[inline]
pub unsafe fn TryFindNewIndexWithoutProbing_void(
    hash: usize,
    old_index: usize,
    old_capacity: usize,
    new_capacity: usize,
) -> usize {
    let h1 = hash;
    // The first probe group starts with h1 & capacity.
    // All following groups start at (h1 + Group::kWidth * K) & capacity.
    // If old_index is in the first probe group, (old_index - h1) & old_capacity
    // is the index within the floating group (< Group::kWidth).
    let index_diff = old_index.wrapping_sub(h1) & old_capacity;
    if index_diff < GroupSse2Impl::kWidth {
        let new_index = h1.wrapping_add(index_diff) & new_capacity;
        return new_index;
    }
    kProbedElementIndexSentinel
}

/// Allocates `n` bytes for a backing array.
pub unsafe fn AllocateBackingArray_8_allocator_i8(alloc_: *mut rt::c_void, n: usize) -> *mut rt::c_void {
    Allocate::<i8, AlignedType<8, *mut rt::c_void>>(alloc_ as *mut allocator<i8>, n)
}

pub unsafe fn DeallocateBackingArray_8_allocator_i8(alloc_: *mut rt::c_void, backing_array: *mut rt::c_void, n: usize) {
    Deallocate::<i8, AlignedType<8, *mut rt::c_void>>(alloc_ as *mut allocator<i8>, backing_array, n);
}

pub static kStandardDeallocBackingArrayFn: rt::Const<Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)>> =
    rt::Const::new(Some(DeallocateBackingArray_8_allocator_i8));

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
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn GetRef() -> *const Self { container_internal_AllocPolicy_S_kP_a8ac7.p() as *const Self }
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
pub struct AllocPolicy_P<const kSlotSize: u32, const kKeySize: u32, const kValueSize: u32> {
    pub _empty: u8,
}

pub type AllocPolicy_P_16_8_16_16 = AllocPolicy_P<16, 16, 16>;

pub type AllocPolicy_P_16_8_4_16 = AllocPolicy_P<16, 4, 16>;

pub type AllocPolicy_P_16_8_8_16 = AllocPolicy_P<16, 8, 16>;

pub type AllocPolicy_P_24_8_16_24 = AllocPolicy_P<24, 16, 24>;

pub type AllocPolicy_P_24_8_24_24 = AllocPolicy_P<24, 24, 24>;

pub type AllocPolicy_P_24_8_8_24 = AllocPolicy_P<24, 8, 24>;

pub type AllocPolicy_P_32_8_24_32 = AllocPolicy_P<32, 24, 32>;

pub type AllocPolicy_P_32_8_4_32 = AllocPolicy_P<32, 4, 32>;

pub type AllocPolicy_P_32_8_8_32 = AllocPolicy_P<32, 8, 32>;

pub type AllocPolicy_P_40_8_24_40 = AllocPolicy_P<40, 24, 40>;

pub type AllocPolicy_P_40_8_4_40 = AllocPolicy_P<40, 4, 40>;

pub type AllocPolicy_P_40_8_40_40 = AllocPolicy_P<40, 40, 40>;

pub type AllocPolicy_P_40_8_8_40 = AllocPolicy_P<40, 8, 40>;

pub type AllocPolicy_P_48_8_4_48 = AllocPolicy_P<48, 4, 48>;

pub type AllocPolicy_P_48_8_8_48 = AllocPolicy_P<48, 8, 48>;

pub type AllocPolicy_P_8_8_16_40 = AllocPolicy_P<8, 16, 40>;

pub type AllocPolicy_P_8_8_48_48 = AllocPolicy_P<8, 48, 48>;

pub type AllocPolicy_P_8_8_8_8 = AllocPolicy_P<8, 8, 8>;

/// PolicyFunctions bundles together some information for a particular
/// raw_hash_set<T, ...> instantiation. This information is passed to
/// type-erased functions that want to do small amounts of type-specific
/// work.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PolicyFunctions {
    /// Duplicated from `AllocPolicy` to avoid an extra pointer
    /// indirection in hot functions (such as `PrepareInsertLarge`).
    pub slot_size: u32,
    pub hasher_offset: u32,
    /// Returns the hash of the pointed-to slot.
    pub hash_slot: Option<unsafe fn(*const rt::c_void, *mut rt::c_void, usize) -> usize>,
    /// Transfers the contents of `count` slots from src_slot to dst_slot.
    /// We use ability to transfer several slots in single group table growth.
    pub transfer_n: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, usize)>,
    pub alloc_policy: *const AllocPolicy,
    /// Implementation detail of GrowToNextCapacity.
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

// The following functions are used for calculating the max valid size of the
// table. This is important for security to avoid overflowing size_t when
// calculating the allocation size of the backing array
// (https://nvd.nist.gov/vuln/detail/CVE-2025-0838). We also limit the max valid
// size based on the size of the key_type, and this is an optimization because
// we ABSL_ASSUME that the size is less than MaxValidSize, which can enable
// other optimizations for tables with small keys.

#[inline]
pub unsafe fn MaxSizeAtMaxValidCapacity_8(slot_size: usize) -> usize {
    // We shift right by 2 for a safe margin against overflow.
    let kMaxValidCapacity: usize = 0x3fffffffffffffff;
    rt::div(CapacityToGrowth(kMaxValidCapacity), slot_size)
}

#[inline]
pub unsafe fn MaxStorableSize() -> usize { (1 << HashtableInlineData::kSizeBitCount) - 1 }

/// There are no more than 2^sizeof(key_type) unique key_types (and hashtable
/// keys must be unique) so we can't have a hashtable with more than
/// 2^sizeof(key_type) elements.
#[inline]
pub unsafe fn MaxValidSizeForKeySize_8(key_size: usize) -> usize {
    if key_size < 8 {
        return 1usize.wrapping_shl(8usize.wrapping_mul(key_size) as u32);
    }
    usize::MAX
}

#[inline]
pub unsafe fn MaxValidSizeForSlotSize_8(slot_size: usize) -> usize {
    // For small slot sizes we are limited by HashtableStackData::kSizeBitCount.
    if slot_size < 1 << (64 - HashtableInlineData::kSizeBitCount) {
        return MaxStorableSize();
    }
    MaxSizeAtMaxValidCapacity_8(slot_size)
}

/// Returns the maximum valid size for a table, given the key size and slot size.
/// Template parameter is only used to enable testing.
#[inline]
pub unsafe fn MaxValidSize_8(key_size: usize, slot_size: usize) -> usize {
    MaxValidSizeForKeySize_8(key_size).min(MaxValidSizeForSlotSize_8(slot_size))
}

/// Returns the index of the SOO slot when growing from SOO to non-SOO in a
/// single group. See also InitializeSmallControlBytesAfterSoo(). It's important
/// to use index 1 so that when resizing from capacity 1 to 3, we can still have
/// random iteration order between the first two inserted elements.
/// I.e. it allows inserting the second element at either index 0 or 2.
#[inline]
pub unsafe fn SooSlotIndex() -> usize { 1 }

/// For trivially relocatable types we use memcpy directly. This allows us to
/// share the same function body for raw_hash_set instantiations that have the
/// same slot size as long as they are relocatable.
/// Separate function for relocating single slot cause significant binary bloat.
#[inline(never)]
pub unsafe fn TransferNRelocatable_8(p1: *mut rt::c_void, dst: *mut rt::c_void, src: *mut rt::c_void, count: usize) {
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
pub struct container_internal_raw_hash_set_60269<Policy> {
    /// `common_` must be the first member: type erased functions cast
    /// `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
    pub _of: std::marker::PhantomData<Policy>,
}

#[cfg(feature = "v8")]
pub type raw_hash_set_3842 =
    container_internal_raw_hash_set_60269<FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>>;

#[cfg(feature = "v8")]
pub type raw_hash_set_cc36 =
    container_internal_raw_hash_set_60269<FlatHashMapPolicy<*const HeapObjectHeader, CppGraphBuilderImpl_WrapperInfo>>;

#[cfg(feature = "v8")]
pub type raw_hash_set_4bd7 =
    container_internal_raw_hash_set_60269<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>;

#[cfg(feature = "redline")]
pub type raw_hash_set_3ce2 = container_internal_raw_hash_set_60269<FlatHashMapPolicy<*const Node, *mut Node>>;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_raw_hash_set_61e2b<Policy, Params0, Params1, Params2> {
    /// `common_` must be the first member: type erased functions cast
    /// `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
    pub alloc_: ZoneAllocator<i8>,
    pub _of: std::marker::PhantomData<(Policy, Params0, Params1, Params2)>,
}

#[cfg(feature = "v8")]
pub type raw_hash_set_6822 = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<*const AstRawString, i32>,
    HashEq_Hash<*const AstRawString>,
    HashEq_Eq<*const AstRawString>,
    ZoneAllocator_pair_const_AstRawString_ptr_i32,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_026a = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<*const Instruction, SourcePosition>,
    HashEq_Hash<*const Instruction>,
    HashEq_Eq<*const Instruction>,
    ZoneAllocator_3628,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_49ce = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<*const AllocateOp, *const AllocateOp>,
    HashEq_Hash<*const AllocateOp>,
    HashEq_Eq<*const AllocateOp>,
    ZoneAllocator_6e76,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_9335 = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<*const AllocateOp, u32>,
    HashEq_Hash<*const AllocateOp>,
    HashEq_Eq<*const AllocateOp>,
    ZoneAllocator_pair_const_AllocateOp_ptr_u32,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_5795 = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<*const BasicBlock, *const BasicBlock>,
    HashEq_Hash<*const BasicBlock>,
    HashEq_Eq<*const BasicBlock>,
    ZoneAllocator_4cc7,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8a71 =
    container_internal_raw_hash_set_60269<FlatHashMapPolicy<*const NodeBase, MaglevGraphLabeller_NodeInfo>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_raw_hash_set_5da91<Policy, Params0> {
    /// `common_` must be the first member: type erased functions cast
    /// `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
    pub _of: std::marker::PhantomData<(Policy, Params0)>,
}

#[cfg(feature = "v8")]
pub type raw_hash_set_1302 =
    container_internal_raw_hash_set_5da91<FlatHashMapPolicy<*mut BasePage, isize>, hash<*mut BasePage>>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_FlatHashMapPolicy_i32_i32 = container_internal_raw_hash_set_60269<FlatHashMapPolicy<i32, i32>>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_4579 = container_internal_raw_hash_set_60269<FlatHashMapPolicy<i32, vector_ASTNode_ptr>>;

#[cfg(feature = "v8")]
pub type raw_hash_set_78a6 = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy_i32_2a0c,
    Hash<i32>,
    __Cr_equal_to_7c429<i32>,
    ZoneAllocator<pair_const_i32_9ae8>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_3816 = container_internal_raw_hash_set_60269<FlatHashMapPolicy<i32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type raw_hash_set_7aac =
    container_internal_raw_hash_set_60269<FlatHashMapPolicy<i32, ParallelMoveResolver_Register_1_GapMoveTargets>>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_FlatHashMapPolicy_State_ptr_i32 =
    container_internal_raw_hash_set_60269<FlatHashMapPolicy<*mut DFA_State, i32>>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 =
    container_internal_raw_hash_set_60269<FlatHashMapPolicy<*mut Regexp, i32>>;

#[cfg(feature = "redline")]
pub type raw_hash_set_ae75 =
    container_internal_raw_hash_set_60269<FlatHashMapPolicy<*mut Scope, flat_hash_set_string_view_8258>>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8904 = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy_pair_OpIndex_i32_b5c0,
    Hash_pair_OpIndex_i32,
    equal_to_pair_OpIndex_i32,
    ZoneAllocator<pair_1028>,
>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_FlatHashMapPolicy_string_string =
    container_internal_raw_hash_set_60269<FlatHashMapPolicy<string, string>>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_79d1 = container_internal_raw_hash_set_60269<FlatHashMapPolicy<string, unique_ptr_MoveOnlyAny>>;

#[cfg(feature = "v8")]
pub type raw_hash_set_560e = container_internal_raw_hash_set_60269<FlatHashMapPolicy<string, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type raw_hash_set_c8d2 = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<u32, u32>,
    Hash<u32>,
    __Cr_equal_to_7c429<u32>,
    ZoneAllocator_pair_const_u32_u32,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_84ce = container_internal_raw_hash_set_60269<FlatHashMapPolicy<u32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type raw_hash_set_1ad9 =
    container_internal_raw_hash_set_60269<FlatHashMapPolicy<u32, RegallocBlockInfo_RegallocLoopInfo>>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_FlatHashMapPolicy_usize_i32 =
    container_internal_raw_hash_set_60269<FlatHashMapPolicy<usize, i32>>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_5a1e =
    container_internal_raw_hash_set_60269<FlatHashMapPolicy<SnapshotScopeId, *mut SnapshotSourceScopeData>>;

#[cfg(feature = "v8")]
pub type raw_hash_set_6dd8 =
    container_internal_raw_hash_set_60269<FlatHashMapPolicy<*mut Isolate, vector_PooledVirtualMemory>>;

#[cfg(feature = "v8")]
pub type raw_hash_set_1bc9 = container_internal_raw_hash_set_60269<FlatHashMapPolicy<*mut Isolate, vector_PooledPage>>;

#[cfg(feature = "v8")]
pub type raw_hash_set_2e8c = container_internal_raw_hash_set_5da91<
    FlatHashMapPolicy<*mut MutablePage, unique_ptr_TypedSlots>,
    hash_MutablePage_ptr,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_raw_hash_set_7fdff<Policy, Params0, Params1> {
    /// `common_` must be the first member: type erased functions cast
    /// `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
    pub _of: std::marker::PhantomData<(Policy, Params0, Params1)>,
}

#[cfg(feature = "v8")]
pub type raw_hash_set_3740 = container_internal_raw_hash_set_7fdff<
    FlatHashMapPolicy<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>,
    Object_Hasher,
    Object_KeyEqualSafe,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_acbb = container_internal_raw_hash_set_60269<FlatHashMapPolicy<WasmCodePointer, u32>>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8d60 = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
    HashEq_Hash<*mut Block>,
    HashEq_Eq<*mut Block>,
    ZoneAllocator_pair_const_Block_ptr_BlockPhis,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_567d = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy_BlockIndex_6995,
    Hash<BlockIndex>,
    __Cr_equal_to_7c429<BlockIndex>,
    ZoneAllocator<pair_const_BlockIndex_035c>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_795e = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>,
    Hash<MemoryAddress>,
    __Cr_equal_to_7c429<MemoryAddress>,
    ZoneAllocator_93c7,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_fec1 = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator<pair_const_OpIndex_ZoneVector_OpIndex>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_5e65 = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<OpIndex, BaseData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8f82 = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<OpIndex, BlockIndex>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_pair_const_OpIndex_BlockIndex,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_f65d = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey_bool_NoKeyData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_5e4d,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_6103 = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey_MapMaskAndOr_NoKeyData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_9cbb,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_66dd = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey_ValueType_NoKeyData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_6244,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_12a2 = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<OpIndex, *mut StringEscapeAnalysisReducer_6c3f_Deduplicator>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_3338,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_4d9d = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy_V_String__6c52,
    Hash<V<String_>>,
    __Cr_equal_to_7c429<V<String_>>,
    ZoneAllocator<pair_const_V_String__c781>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_ba4b = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<*mut BasicBlock, *mut ZoneVector_pair_Phi_ptr_Key>,
    HashEq_Hash<*mut BasicBlock>,
    HashEq_Eq<*mut BasicBlock>,
    ZoneAllocator_7189,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_0494 = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy_BasicBlock_ptr_MaybeSnapshot,
    HashEq_Hash<*mut BasicBlock>,
    HashEq_Eq<*mut BasicBlock>,
    ZoneAllocator<pair_BasicBlock_ptr_MaybeSnapshot>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_1ec0 = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<*mut BasicBlock, *mut BasicBlock>,
    HashEq_Hash<*mut BasicBlock>,
    HashEq_Eq<*mut BasicBlock>,
    ZoneAllocator_5449,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_687d = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32,
    HashEq_Hash<*mut DeoptFrame>,
    HashEq_Eq<*mut DeoptFrame>,
    ZoneAllocator<pair_DeoptFrame_ptr_pair_Register_i32>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_9513 = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<*mut InlinedAllocation, *mut BasicBlock>,
    HashEq_Hash<*mut InlinedAllocation>,
    HashEq_Eq<*mut InlinedAllocation>,
    ZoneAllocator_eebc,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_872d = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus>,
    HashEq_Hash<*mut InlinedAllocation>,
    HashEq_Eq<*mut InlinedAllocation>,
    ZoneAllocator_1b93,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_a668 = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<*mut LoadTaggedField, *mut ValueNode>,
    HashEq_Hash<*mut LoadTaggedField>,
    HashEq_Eq<*mut LoadTaggedField>,
    ZoneAllocator_2516,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_34eb = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy_NodeBase_ptr_Snapshot,
    HashEq_Hash<*mut NodeBase>,
    HashEq_Eq<*mut NodeBase>,
    ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_fabf = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<ObjectField, Key>,
    Hash<ObjectField>,
    __Cr_equal_to_7c429<ObjectField>,
    ZoneAllocator_pair_const_ObjectField_Key,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_9085 = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<*mut Phi, SnapshotTableKey_ValueNode_ptr_NoKeyData>,
    HashEq_Hash<*mut Phi>,
    HashEq_Eq<*mut Phi>,
    ZoneAllocator_f68d,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_20a8 = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<*mut Phi, *mut Phi>,
    HashEq_Hash<*mut Phi>,
    HashEq_Eq<*mut Phi>,
    ZoneAllocator_pair_const_Phi_ptr_Phi_ptr,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_f401 = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<*mut ValueNode, isize>,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator_pair_const_ValueNode_ptr_isize,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_b329 = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<*mut ValueNode, *mut BasicBlock>,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator_40c4,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8b9b = container_internal_raw_hash_set_61e2b<
    FlatHashMapPolicy<*mut ValueNode, *mut ValueNode>,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator_3672,
>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_2a54 = container_internal_raw_hash_set_60269<FlatHashSetPolicy<DictionaryEntry<string>>>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_9456 = container_internal_raw_hash_set_60269<FlatHashSetPolicy<DictionaryEntry<vector_i32>>>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_939e = container_internal_raw_hash_set_60269<FlatHashSetPolicy<DictionaryEntry<vector_JsType>>>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_ea0c = container_internal_raw_hash_set_60269<FlatHashSetPolicy<DictionaryEntry<vector_u16>>>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_3b56 =
    container_internal_raw_hash_set_7fdff<FlatHashSetPolicy<*mut DFA_State>, DFA_StateHash, DFA_StateEqual>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_dc7d = container_internal_raw_hash_set_7fdff<
    FlatHashSetPolicy<*mut Prefilter>,
    PrefilterTree_PrefilterHash,
    PrefilterTree_PrefilterEqual,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_1128 = container_internal_raw_hash_set_61e2b<
    FlatHashSetPolicy<u32>,
    Hash<u32>,
    __Cr_equal_to_7c429<u32>,
    ZoneAllocator<u32>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_2ab8 = container_internal_raw_hash_set_7fdff<
    FlatHashSetPolicy<internal_Tagged_c3d49<String_, Tagged_HeapObject>>,
    Object_Hasher,
    Object_KeyEqualSafe,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_9600 =
    container_internal_raw_hash_set_7fdff<FlatHashSetPolicy_f50e, Object_Hasher, Object_KeyEqualSafe>;

#[cfg(feature = "v8")]
pub type raw_hash_set_3a4d = container_internal_raw_hash_set_61e2b<
    FlatHashSetPolicy<V<None_>>,
    Hash<V<None_>>,
    __Cr_equal_to_7c429<V<None_>>,
    ZoneAllocator<V<None_>>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_4215 = container_internal_raw_hash_set_61e2b<
    FlatHashSetPolicy<*mut BasicBlock>,
    HashEq_Hash<*mut BasicBlock>,
    HashEq_Eq<*mut BasicBlock>,
    ZoneAllocator<*mut BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_4141 = container_internal_raw_hash_set_61e2b<
    FlatHashSetPolicy<*mut DeoptFrame>,
    HashEq_Hash<*mut DeoptFrame>,
    HashEq_Eq<*mut DeoptFrame>,
    ZoneAllocator<*mut DeoptFrame>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_7646 = container_internal_raw_hash_set_61e2b<
    FlatHashSetPolicy<*mut Phi>,
    HashEq_Hash<*mut Phi>,
    HashEq_Eq<*mut Phi>,
    ZoneAllocator<*mut Phi>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_80a2 = container_internal_raw_hash_set_61e2b<
    FlatHashSetPolicy<*mut ValueNode>,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator<*mut ValueNode>,
>;

#[cfg(feature = "torque_base")]
pub type raw_hash_set_NodeHashSetPolicy_Item_hash_Item =
    container_internal_raw_hash_set_5da91<NodeHashSetPolicy_Item, hash<Item>>;

impl<Policy: Copy> container_internal_raw_hash_set_60269<Policy> {
    #[inline]
    pub unsafe fn SooEnabled<T: Copy>() -> bool { FitsInSooSlot(size_of::<T>(), align_of::<T>()) }

    #[inline]
    pub unsafe fn DefaultCapacity<T: Copy>() -> usize { if Self::SooEnabled::<T>() { SooCapacity() } else { 0 } }

    /// Whether this table is in SOO mode or non-SOO mode.
    #[inline]
    pub unsafe fn is_soo<T: Copy>(this: *const Self) -> bool {
        Self::SooEnabled::<T>() && Self::maybe_invalid_capacity(this).is_small()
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
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn container_internal_new_24cad() -> Self {
        Self { common_: CommonFields::CreateDefault_0(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn container_internal_new_ce5b9() -> Self {
        Self { common_: CommonFields::CreateDefault_1(), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn container_internal_new_T_7680f<const N: bool, T: Copy, U: Copy, V: Copy>(that: *mut Self) -> Self {
        let this = Self {
            common_: if common_policy_traits::<Policy>::transfer_uses_memcpy::<N>() || !Self::is_full_soo::<T>(that) {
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
        *Self::common(that) = CommonFields::CreateDefault_0();
        this
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn container_internal_dtor_70871(this: *mut Self) {
        Self::container_internal_destructor_impl_85cd5(this);
    }

    #[inline]
    pub unsafe fn begin<T: Copy>(this: *mut Self) -> container_internal_raw_hash_set_iterator_4711d<Policy, T> {
        if Self::empty(this) {
            return Self::end::<T>(this);
        }
        if Self::is_small(this) {
            return Self::single_iterator::<T>(this);
        }
        let mut it = container_internal_raw_hash_set_iterator_4711d::<Policy, T>::new_ctrl_t_ptr(
            Self::control(this),
            Self::slot_array::<T>(this, Self::capacity(this)),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        );
        container_internal_raw_hash_set_iterator_4711d::<Policy, T>::skip_empty_or_deleted(&raw mut it);
        it
    }

    #[inline]
    pub unsafe fn end<T: Copy>(this: *mut Self) -> container_internal_raw_hash_set_iterator_4711d<Policy, T> {
        container_internal_raw_hash_set_iterator_4711d::<Policy, T>::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn begin_const<T: Copy>(
        this: *const Self,
    ) -> container_internal_raw_hash_set_const_iterator_3b3d9<Policy, T> {
        container_internal_raw_hash_set_const_iterator_3b3d9::<Policy, T>::new(Self::begin::<T>(this as *mut Self))
    }

    #[inline]
    pub unsafe fn end_const<T: Copy>(
        this: *const Self,
    ) -> container_internal_raw_hash_set_const_iterator_3b3d9<Policy, T> {
        container_internal_raw_hash_set_const_iterator_3b3d9::<Policy, T>::new(Self::end::<T>(this as *mut Self))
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

    /// This overload is necessary because otherwise erase<K>(const K&) would be
    /// a better match if non-const iterator is passed as an argument.
    #[inline]
    pub unsafe fn container_internal_erase_iterator_9df0f<T: Copy>(
        this: *mut Self,
        it: container_internal_raw_hash_set_iterator_4711d<Policy, T>,
    ) {
        container_internal_raw_hash_set_iterator_4711d::<Policy, T>::assert_is_full(&raw const it, c"erase()".as_ptr());
        Self::erase_meta_only::<T>(this, container_internal_raw_hash_set_const_iterator_3b3d9::<Policy, T>::new(it));
    }

    /// Returns true if the table needs to be sampled. This keeps track of whether
    /// sampling has already been evaluated and ensures that it can only return
    /// true on its first evaluation. All subsequent calls will return false.
    ///
    /// This should be called on insertion into an empty SOO table and in copy
    /// construction when the size can fit in SOO capacity.
    #[inline]
    pub unsafe fn should_sample_soo(this: *mut Self) -> bool { false }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn container_internal_destructor_impl_85cd5(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::container_internal_GetDtorPolicy_74e09());
    }

    /// Erases, but does not destroy, the value pointed to by `it`.
    ///
    /// This merely updates the pertinent control byte. This can be used in
    /// conjunction with Policy::transfer to move the object to another place.
    #[inline]
    pub unsafe fn erase_meta_only<T: Copy>(
        this: *mut Self,
        it: container_internal_raw_hash_set_const_iterator_3b3d9<Policy, T>,
    ) {
        if Self::is_small(this) {
            Self::erase_meta_only_small::<T>(this);
            return;
        }
        Self::erase_meta_only_large::<T>(this, it);
    }

    #[inline]
    pub unsafe fn erase_meta_only_small<T: Copy>(this: *mut Self) {
        EraseMetaOnlySmall(Self::common(this), Self::SooEnabled::<T>(), size_of::<T>());
    }

    #[inline]
    pub unsafe fn erase_meta_only_large<T: Copy>(
        this: *mut Self,
        it: container_internal_raw_hash_set_const_iterator_3b3d9<Policy, T>,
    ) {
        // `it` can be non-iterable iterator, so we can't use
        // it.control().
        EraseMetaOnlyLarge(
            Self::common(this),
            rt::ptr_diff(it.slot(), Self::slot_array::<T>(this, Self::capacity(this))) as usize,
            size_of::<T>(),
        );
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn container_internal_hash_of_T_const_3796_c7cc5<T: Copy>(this: *const Self, key: *const T) -> usize {
        HashElement::<HashEq_Hash<*const T>, true, 0>::container_internal_call_T_const_580_00277(
            &HashElement::<HashEq_Hash<*const T>, true, 0>::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<HashEq_Hash<*const T>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn container_internal_hash_of_T_const_3796_c4c1b<T: Copy, U: Copy>(
        this: *const Self,
        key: *mut T,
    ) -> usize {
        HashElement::<HashEq_Hash<U>, true, 0>::container_internal_call_T_const_580_1f193::<T>(
            &HashElement::<HashEq_Hash<U>, true, 0>::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<HashEq_Hash<U>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[cfg(feature = "redline")]
    #[inline(always)]
    pub unsafe fn hash_of_Identifier_ptr_ref(this: *const Self, key: *mut Identifier) -> usize {
        container_internal_HashElement_Hash_1_0_fd2cf::call_Identifier_ptr(
            &container_internal_HashElement_Hash_1_0_fd2cf::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<HashEq_Hash<*const Node>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn hash_of_i32_ref(this: *const Self, key: i32) -> usize {
        HashElement_Hash_i32_1_0::container_internal_call_i32_i32_ref_const_580_43acb(
            &HashElement_Hash_i32_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash<i32>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn hash_of_string_view_ref(this: *const Self, key: basic_string_view<i8, char_traits_i8>) -> usize {
        HashElement_StringHash_1_0::call_string_view(
            &HashElement_StringHash_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<StringHash>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn hash_of_u32_ref(this: *const Self, key: u32) -> usize {
        HashElement_Hash_u32_1_0::call_u32(
            &HashElement_Hash_u32_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash<u32>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    /// Casting directly from e.g. char* to slot_type* can cause compilation errors
    /// on objective-C. This function converts to void* first, avoiding the issue.
    #[inline(always)]
    pub unsafe fn to_slot<T: Copy>(buf: *mut rt::c_void) -> *mut T { buf as *mut T }

    /// Special iterator that can be returned by insert/emplace functions.
    /// It is non-iterable, meaning that std::next(it) always points to end().
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot<T: Copy>(
        this: *mut Self,
        slot: *mut T,
    ) -> container_internal_raw_hash_set_iterator_4711d<Policy, T> {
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
        container_internal_raw_hash_set_iterator_4711d::<Policy, T>::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn iterator_at_ptr<T: Copy>(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> container_internal_raw_hash_set_iterator_4711d<Policy, T> {
        container_internal_raw_hash_set_iterator_4711d::<Policy, T>::new_ctrl_t_ptr(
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
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }

    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }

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
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut T
    }

    #[inline]
    pub unsafe fn soo_slot<T: Copy>(this: *mut Self) -> *mut T { CommonFields::soo_data(Self::common(this)) as *mut T }

    #[inline]
    pub unsafe fn single_slot<T: Copy>(this: *mut Self) -> *mut T {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled::<T>() {
            Self::soo_slot::<T>(this)
        } else {
            Self::to_slot::<T>(Self::control(this) as *mut rt::c_void)
        }
    }

    #[inline]
    pub unsafe fn single_iterator<T: Copy>(
        this: *mut Self,
    ) -> container_internal_raw_hash_set_iterator_4711d<Policy, T> {
        container_internal_raw_hash_set_iterator_4711d::<Policy, T>::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot::<T>(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn hash_ref<T: Copy>(this: *mut Self) -> *mut T { this as *mut T }

    #[inline]
    pub unsafe fn hash_ref_const<T: Copy>(this: *const Self) -> *const T { this as *const T }

    #[inline]
    pub unsafe fn eq_ref<T: Copy>(this: *mut Self) -> *mut T { this as *mut T }

    #[inline]
    pub unsafe fn eq_ref_const<T: Copy>(this: *const Self) -> *const T { this as *const T }

    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator<i8> { this as *mut allocator<i8> }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn container_internal_get_dealloc_backing_array_fn_b87c3()
    -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(DeallocateBackingArray_4_allocator_i8)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn container_internal_GetDtorPolicy_74e09() -> *const DtorPolicy {
        DtorPolicy::GetTrivialDestructRef_16_8()
    }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy>
    container_internal_raw_hash_set_61e2b<Policy, Params0, Params1, ZoneAllocator<T>>
{
    #[inline]
    pub unsafe fn SooEnabled<U: Copy>() -> bool { FitsInSooSlot(size_of::<U>(), align_of::<U>()) }

    #[inline]
    pub unsafe fn DefaultCapacity<U: Copy>() -> usize { if Self::SooEnabled::<U>() { SooCapacity() } else { 0 } }

    #[inline]
    pub unsafe fn is_soo<U: Copy>(this: *const Self) -> bool {
        Self::SooEnabled::<U>() && Self::maybe_invalid_capacity(this).is_small()
    }

    #[inline]
    pub unsafe fn is_full_soo<U: Copy>(this: *const Self) -> bool {
        Self::is_soo::<U>(this) && !Self::empty_when_small(this)
    }

    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }

    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }

    #[inline(never)]
    pub unsafe fn new<U: Copy>(that: *mut Self) -> Self {
        let mut this = Self {
            common_: if common_policy_traits::<Policy>::transfer_uses_memcpy::<true>() || !Self::is_full_soo::<U>(that)
            {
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
        *Self::common(that) = CommonFields::CreateDefault_1();
        this
    }

    #[inline]
    pub unsafe fn begin<U: Copy>(
        this: *mut Self,
    ) -> container_internal_raw_hash_set_iterator_992f5<Policy, Params0, Params1, ZoneAllocator<T>, U> {
        if Self::empty(this) {
            return Self::end::<U>(this);
        }
        if Self::is_small(this) {
            return Self::single_iterator::<U>(this);
        }
        let mut it = container_internal_raw_hash_set_iterator_992f5::<Policy, Params0, Params1, ZoneAllocator<T>, U>::new_ctrl_t_ptr(Self::control(this), Self::slot_array::<U>(this, Self::capacity(this)), (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr());
        container_internal_raw_hash_set_iterator_992f5::<Policy, Params0, Params1, ZoneAllocator<T>, U>::skip_empty_or_deleted(&raw mut it);
        it
    }

    #[inline]
    pub unsafe fn end<U: Copy>(
        this: *mut Self,
    ) -> container_internal_raw_hash_set_iterator_992f5<Policy, Params0, Params1, ZoneAllocator<T>, U> {
        container_internal_raw_hash_set_iterator_992f5::<Policy, Params0, Params1, ZoneAllocator<T>, U>::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn end_const<U: Copy>(
        this: *const Self,
    ) -> container_internal_raw_hash_set_const_iterator_a3d47<Policy, Params0, Params1, ZoneAllocator<T>, U> {
        container_internal_raw_hash_set_const_iterator_a3d47::<Policy, Params0, Params1, ZoneAllocator<T>, U>::new(
            Self::end::<U>(this as *mut Self),
        )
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
    pub unsafe fn erase<U: Copy>(
        this: *mut Self,
        it: container_internal_raw_hash_set_iterator_992f5<Policy, Params0, Params1, ZoneAllocator<T>, U>,
    ) {
        container_internal_raw_hash_set_iterator_992f5::<Policy, Params0, Params1, ZoneAllocator<T>, U>::assert_is_full(
            &raw const it,
            c"erase()".as_ptr(),
        );
        Self::erase_meta_only::<U>(
            this,
            container_internal_raw_hash_set_const_iterator_a3d47::<Policy, Params0, Params1, ZoneAllocator<T>, U>::new(
                it,
            ),
        );
    }

    #[inline]
    pub unsafe fn should_sample_soo(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn erase_meta_only<U: Copy>(
        this: *mut Self,
        it: container_internal_raw_hash_set_const_iterator_a3d47<Policy, Params0, Params1, ZoneAllocator<T>, U>,
    ) {
        if Self::is_small(this) {
            Self::erase_meta_only_small::<U>(this);
            return;
        }
        Self::erase_meta_only_large::<U>(this, it);
    }

    #[inline]
    pub unsafe fn erase_meta_only_small<U: Copy>(this: *mut Self) {
        EraseMetaOnlySmall(Self::common(this), Self::SooEnabled::<U>(), size_of::<U>());
    }

    #[inline]
    pub unsafe fn erase_meta_only_large<U: Copy>(
        this: *mut Self,
        it: container_internal_raw_hash_set_const_iterator_a3d47<Policy, Params0, Params1, ZoneAllocator<T>, U>,
    ) {
        // `it` can be non-iterable iterator, so we can't use
        // it.control().
        EraseMetaOnlyLarge(
            Self::common(this),
            rt::ptr_diff(it.slot(), Self::slot_array::<U>(this, Self::capacity(this))) as usize,
            size_of::<U>(),
        );
    }

    #[inline(always)]
    pub unsafe fn to_slot<U: Copy>(buf: *mut rt::c_void) -> *mut U { buf as *mut U }

    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot<U: Copy>(
        this: *mut Self,
        slot: *mut U,
    ) -> container_internal_raw_hash_set_iterator_992f5<Policy, Params0, Params1, ZoneAllocator<T>, U> {
        container_internal_raw_hash_set_iterator_992f5::<Policy, Params0, Params1, ZoneAllocator<T>, U>::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn iterator_at_ptr<U: Copy>(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> container_internal_raw_hash_set_iterator_992f5<Policy, Params0, Params1, ZoneAllocator<T>, U> {
        container_internal_raw_hash_set_iterator_992f5::<Policy, Params0, Params1, ZoneAllocator<T>, U>::new_ctrl_t_ptr(
            ctrl,
            Self::to_slot::<U>(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) {}

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }

    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }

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
        (*Self::common_const(this)).slot_array_ctrl_t_ptr(Self::control(this), capacity) as *mut U
    }

    #[inline]
    pub unsafe fn soo_slot<U: Copy>(this: *mut Self) -> *mut U { CommonFields::soo_data(Self::common(this)) as *mut U }

    #[inline]
    pub unsafe fn single_slot<U: Copy>(this: *mut Self) -> *mut U {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled::<U>() {
            Self::soo_slot::<U>(this)
        } else {
            Self::to_slot::<U>(Self::control(this) as *mut rt::c_void)
        }
    }

    #[inline]
    pub unsafe fn single_iterator<U: Copy>(
        this: *mut Self,
    ) -> container_internal_raw_hash_set_iterator_992f5<Policy, Params0, Params1, ZoneAllocator<T>, U> {
        container_internal_raw_hash_set_iterator_992f5::<Policy, Params0, Params1, ZoneAllocator<T>, U>::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot::<U>(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut Params0 { this as *mut Params0 }

    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const Params0 { this as *const Params0 }

    #[inline]
    pub unsafe fn eq_ref(this: *mut Self) -> *mut Params1 { this as *mut Params1 }

    #[inline]
    pub unsafe fn eq_ref_const(this: *const Self) -> *const Params1 { this as *const Params1 }

    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut ZoneAllocator<i8> { &raw mut (*this).alloc_ }

    #[inline]
    pub unsafe fn container_internal_get_dealloc_backing_array_fn_042c3()
    -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(DeallocateBackingArray_8_ZoneAllocator_i8)
    }
}

impl<Policy: Copy, Params0: Copy> container_internal_raw_hash_set_5da91<Policy, Params0> {
    #[inline]
    pub unsafe fn SooEnabled<T: Copy>() -> bool { FitsInSooSlot(size_of::<T>(), align_of::<T>()) }

    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }

    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }

    #[inline]
    pub unsafe fn end<T: Copy>(this: *mut Self) -> container_internal_raw_hash_set_iterator_a4835<Policy, Params0, T> {
        container_internal_raw_hash_set_iterator_a4835::<Policy, Params0, T>::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline(always)]
    pub unsafe fn to_slot<T: Copy>(buf: *mut rt::c_void) -> *mut T { buf as *mut T }

    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot<T: Copy>(
        this: *mut Self,
        slot: *mut T,
    ) -> container_internal_raw_hash_set_iterator_a4835<Policy, Params0, T> {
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
        container_internal_raw_hash_set_iterator_a4835::<Policy, Params0, T>::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn iterator_at_ptr<T: Copy>(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> container_internal_raw_hash_set_iterator_a4835<Policy, Params0, T> {
        container_internal_raw_hash_set_iterator_a4835::<Policy, Params0, T>::new_ctrl_t_ptr(
            ctrl,
            Self::to_slot::<T>(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }

    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }

    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }

    #[inline]
    pub unsafe fn soo_slot<T: Copy>(this: *mut Self) -> *mut T { CommonFields::soo_data(Self::common(this)) as *mut T }

    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut Params0 { this as *mut Params0 }

    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const Params0 { this as *const Params0 }

    #[inline]
    pub unsafe fn eq_ref_const<T: Copy>(this: *const Self) -> *const T { this as *const T }

    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator<i8> { this as *mut allocator<i8> }
}

impl<Policy: Copy, Params0: Copy, Params1: Copy> container_internal_raw_hash_set_7fdff<Policy, Params0, Params1> {
    #[inline]
    pub unsafe fn SooEnabled<T: Copy>() -> bool { FitsInSooSlot(size_of::<T>(), align_of::<T>()) }

    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }

    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }

    #[inline]
    pub unsafe fn end<T: Copy>(
        this: *mut Self,
    ) -> container_internal_raw_hash_set_iterator_caa91<Policy, Params0, Params1, T> {
        container_internal_raw_hash_set_iterator_caa91::<Policy, Params0, Params1, T>::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        cap
    }

    #[inline(always)]
    pub unsafe fn to_slot<T: Copy>(buf: *mut rt::c_void) -> *mut T { buf as *mut T }

    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot<T: Copy>(
        this: *mut Self,
        slot: *mut T,
    ) -> container_internal_raw_hash_set_iterator_caa91<Policy, Params0, Params1, T> {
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
        container_internal_raw_hash_set_iterator_caa91::<Policy, Params0, Params1, T>::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn iterator_at_ptr<T: Copy>(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> container_internal_raw_hash_set_iterator_caa91<Policy, Params0, Params1, T> {
        container_internal_raw_hash_set_iterator_caa91::<Policy, Params0, Params1, T>::new_ctrl_t_ptr(
            ctrl,
            Self::to_slot::<T>(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this); }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }

    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }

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
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut T
    }

    #[inline]
    pub unsafe fn soo_slot<T: Copy>(this: *mut Self) -> *mut T { CommonFields::soo_data(Self::common(this)) as *mut T }

    #[inline]
    pub unsafe fn single_slot<T: Copy>(this: *mut Self) -> *mut T {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled::<T>() {
            Self::soo_slot::<T>(this)
        } else {
            Self::to_slot::<T>(Self::control(this) as *mut rt::c_void)
        }
    }

    #[inline]
    pub unsafe fn single_iterator<T: Copy>(
        this: *mut Self,
    ) -> container_internal_raw_hash_set_iterator_caa91<Policy, Params0, Params1, T> {
        container_internal_raw_hash_set_iterator_caa91::<Policy, Params0, Params1, T>::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot::<T>(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut Params0 { this as *mut Params0 }

    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const Params0 { this as *const Params0 }

    #[inline]
    pub unsafe fn eq_ref_const(this: *const Self) -> *const Params1 { this as *const Params1 }

    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator<i8> { this as *mut allocator<i8> }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_raw_hash_set_iterator_4711d<Policy, T> {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut T,
    pub _of: std::marker::PhantomData<Policy>,
}

#[cfg(feature = "v8")]
pub type raw_hash_set_3842_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>,
    map_slot_type<*const HeapObjectHeader, TraceDescriptor>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_cc36_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashMapPolicy<*const HeapObjectHeader, CppGraphBuilderImpl_WrapperInfo>,
    map_slot_type<*const HeapObjectHeader, CppGraphBuilderImpl_WrapperInfo>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_4bd7_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>,
    map_slot_type<*const HeapObjectHeader, *mut HeapEntry>,
>;

#[cfg(feature = "redline")]
pub type raw_hash_set_3ce2_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashMapPolicy<*const Node, *mut Node>,
    map_slot_type<*const Node, *mut Node>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_raw_hash_set_iterator_992f5<Policy, Params0, Params1, Params2, T> {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut T,
    pub _of: std::marker::PhantomData<(Policy, Params0, Params1, Params2)>,
}

#[cfg(feature = "v8")]
pub type raw_hash_set_6822_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<*const AstRawString, i32>,
    HashEq_Hash<*const AstRawString>,
    HashEq_Eq<*const AstRawString>,
    ZoneAllocator_pair_const_AstRawString_ptr_i32,
    map_slot_type<*const AstRawString, i32>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_026a_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<*const Instruction, SourcePosition>,
    HashEq_Hash<*const Instruction>,
    HashEq_Eq<*const Instruction>,
    ZoneAllocator_3628,
    map_slot_type<*const Instruction, SourcePosition>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_49ce_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<*const AllocateOp, *const AllocateOp>,
    HashEq_Hash<*const AllocateOp>,
    HashEq_Eq<*const AllocateOp>,
    ZoneAllocator_6e76,
    map_slot_type<*const AllocateOp, *const AllocateOp>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_9335_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<*const AllocateOp, u32>,
    HashEq_Hash<*const AllocateOp>,
    HashEq_Eq<*const AllocateOp>,
    ZoneAllocator_pair_const_AllocateOp_ptr_u32,
    map_slot_type<*const AllocateOp, u32>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_5795_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<*const BasicBlock, *const BasicBlock>,
    HashEq_Hash<*const BasicBlock>,
    HashEq_Eq<*const BasicBlock>,
    ZoneAllocator_4cc7,
    map_slot_type<*const BasicBlock, *const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8a71_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashMapPolicy<*const NodeBase, MaglevGraphLabeller_NodeInfo>,
    map_slot_type<*const NodeBase, MaglevGraphLabeller_NodeInfo>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_raw_hash_set_iterator_a4835<Policy, Params0, T> {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut T,
    pub _of: std::marker::PhantomData<(Policy, Params0)>,
}

#[cfg(feature = "v8")]
pub type raw_hash_set_1302_iterator = container_internal_raw_hash_set_iterator_a4835<
    FlatHashMapPolicy<*mut BasePage, isize>,
    hash<*mut BasePage>,
    map_slot_type<*mut BasePage, isize>,
>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_FlatHashMapPolicy_i32_i32_iterator =
    container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy<i32, i32>, map_slot_type<i32, i32>>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_4579_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashMapPolicy<i32, vector_ASTNode_ptr>,
    map_slot_type<i32, vector_ASTNode_ptr>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_78a6_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy_i32_2a0c,
    Hash<i32>,
    __Cr_equal_to_7c429<i32>,
    ZoneAllocator<pair_const_i32_9ae8>,
    map_slot_type_i32_ec83,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_3816_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashMapPolicy<i32, *mut HeapEntry>,
    map_slot_type<i32, *mut HeapEntry>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_7aac_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashMapPolicy<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
    map_slot_type<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashMapPolicy<*mut DFA_State, i32>,
    map_slot_type<*mut DFA_State, i32>,
>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashMapPolicy<*mut Regexp, i32>,
    map_slot_type<*mut Regexp, i32>,
>;

#[cfg(feature = "redline")]
pub type raw_hash_set_ae75_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashMapPolicy<*mut Scope, flat_hash_set_string_view_8258>,
    map_slot_type<*mut Scope, flat_hash_set_string_view_8258>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8904_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy_pair_OpIndex_i32_b5c0,
    Hash_pair_OpIndex_i32,
    equal_to_pair_OpIndex_i32,
    ZoneAllocator<pair_1028>,
    map_slot_type_pair_OpIndex_i32_36c9,
>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_FlatHashMapPolicy_string_string_iterator =
    container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy<string, string>, map_slot_type<string, string>>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_79d1_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashMapPolicy<string, unique_ptr_MoveOnlyAny>,
    map_slot_type<string, unique_ptr_MoveOnlyAny>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_560e_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashMapPolicy<string, *mut HeapEntry>,
    map_slot_type<string, *mut HeapEntry>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_c8d2_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<u32, u32>,
    Hash<u32>,
    __Cr_equal_to_7c429<u32>,
    ZoneAllocator_pair_const_u32_u32,
    map_slot_type<u32, u32>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_84ce_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashMapPolicy<u32, *mut HeapEntry>,
    map_slot_type<u32, *mut HeapEntry>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_1ad9_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashMapPolicy<u32, RegallocBlockInfo_RegallocLoopInfo>,
    map_slot_type<u32, RegallocBlockInfo_RegallocLoopInfo>,
>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_FlatHashMapPolicy_usize_i32_iterator =
    container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy<usize, i32>, map_slot_type<usize, i32>>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_5a1e_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashMapPolicy<SnapshotScopeId, *mut SnapshotSourceScopeData>,
    map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_6dd8_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashMapPolicy<*mut Isolate, vector_PooledVirtualMemory>,
    map_slot_type<*mut Isolate, vector_PooledVirtualMemory>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_1bc9_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashMapPolicy<*mut Isolate, vector_PooledPage>,
    map_slot_type<*mut Isolate, vector_PooledPage>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_2e8c_iterator = container_internal_raw_hash_set_iterator_a4835<
    FlatHashMapPolicy<*mut MutablePage, unique_ptr_TypedSlots>,
    hash_MutablePage_ptr,
    map_slot_type<*mut MutablePage, unique_ptr_TypedSlots>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_raw_hash_set_iterator_caa91<Policy, Params0, Params1, T> {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut T,
    pub _of: std::marker::PhantomData<(Policy, Params0, Params1)>,
}

#[cfg(feature = "v8")]
pub type raw_hash_set_3740_iterator = container_internal_raw_hash_set_iterator_caa91<
    FlatHashMapPolicy<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>,
    Object_Hasher,
    Object_KeyEqualSafe,
    map_slot_type<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_acbb_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashMapPolicy<WasmCodePointer, u32>,
    map_slot_type<WasmCodePointer, u32>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8d60_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
    HashEq_Hash<*mut Block>,
    HashEq_Eq<*mut Block>,
    ZoneAllocator_pair_const_Block_ptr_BlockPhis,
    map_slot_type<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_567d_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy_BlockIndex_6995,
    Hash<BlockIndex>,
    __Cr_equal_to_7c429<BlockIndex>,
    ZoneAllocator<pair_const_BlockIndex_035c>,
    map_slot_type_BlockIndex_f6c8,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_795e_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>,
    Hash<MemoryAddress>,
    __Cr_equal_to_7c429<MemoryAddress>,
    ZoneAllocator_93c7,
    map_slot_type<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_fec1_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator<pair_const_OpIndex_ZoneVector_OpIndex>,
    map_slot_type_OpIndex_ZoneVector_OpIndex,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_5e65_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<OpIndex, BaseData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
    map_slot_type<OpIndex, BaseData>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8f82_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<OpIndex, BlockIndex>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_pair_const_OpIndex_BlockIndex,
    map_slot_type<OpIndex, BlockIndex>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_f65d_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey_bool_NoKeyData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_5e4d,
    map_slot_type<OpIndex, SnapshotTableKey_bool_NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_6103_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey_MapMaskAndOr_NoKeyData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_9cbb,
    map_slot_type<OpIndex, SnapshotTableKey_MapMaskAndOr_NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_66dd_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey_ValueType_NoKeyData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_6244,
    map_slot_type<OpIndex, SnapshotTableKey_ValueType_NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_12a2_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<OpIndex, *mut StringEscapeAnalysisReducer_6c3f_Deduplicator>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_3338,
    map_slot_type<OpIndex, *mut StringEscapeAnalysisReducer_6c3f_Deduplicator>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_4d9d_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy_V_String__6c52,
    Hash<V<String_>>,
    __Cr_equal_to_7c429<V<String_>>,
    ZoneAllocator<pair_const_V_String__c781>,
    map_slot_type_V_String__7626,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_ba4b_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<*mut BasicBlock, *mut ZoneVector_pair_Phi_ptr_Key>,
    HashEq_Hash<*mut BasicBlock>,
    HashEq_Eq<*mut BasicBlock>,
    ZoneAllocator_7189,
    map_slot_type<*mut BasicBlock, *mut ZoneVector_pair_Phi_ptr_Key>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_0494_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy_BasicBlock_ptr_MaybeSnapshot,
    HashEq_Hash<*mut BasicBlock>,
    HashEq_Eq<*mut BasicBlock>,
    ZoneAllocator<pair_BasicBlock_ptr_MaybeSnapshot>,
    map_slot_type_BasicBlock_ptr_MaybeSnapshot,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_1ec0_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<*mut BasicBlock, *mut BasicBlock>,
    HashEq_Hash<*mut BasicBlock>,
    HashEq_Eq<*mut BasicBlock>,
    ZoneAllocator_5449,
    map_slot_type<*mut BasicBlock, *mut BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_687d_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32,
    HashEq_Hash<*mut DeoptFrame>,
    HashEq_Eq<*mut DeoptFrame>,
    ZoneAllocator<pair_DeoptFrame_ptr_pair_Register_i32>,
    map_slot_type_DeoptFrame_ptr_pair_Register_i32,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_9513_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<*mut InlinedAllocation, *mut BasicBlock>,
    HashEq_Hash<*mut InlinedAllocation>,
    HashEq_Eq<*mut InlinedAllocation>,
    ZoneAllocator_eebc,
    map_slot_type<*mut InlinedAllocation, *mut BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_872d_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus>,
    HashEq_Hash<*mut InlinedAllocation>,
    HashEq_Eq<*mut InlinedAllocation>,
    ZoneAllocator_1b93,
    map_slot_type<*mut InlinedAllocation, CandidateStatus>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_a668_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<*mut LoadTaggedField, *mut ValueNode>,
    HashEq_Hash<*mut LoadTaggedField>,
    HashEq_Eq<*mut LoadTaggedField>,
    ZoneAllocator_2516,
    map_slot_type<*mut LoadTaggedField, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_34eb_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy_NodeBase_ptr_Snapshot,
    HashEq_Hash<*mut NodeBase>,
    HashEq_Eq<*mut NodeBase>,
    ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
    map_slot_type_NodeBase_ptr_Snapshot,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_fabf_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<ObjectField, Key>,
    Hash<ObjectField>,
    __Cr_equal_to_7c429<ObjectField>,
    ZoneAllocator_pair_const_ObjectField_Key,
    map_slot_type<ObjectField, Key>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_9085_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<*mut Phi, SnapshotTableKey_ValueNode_ptr_NoKeyData>,
    HashEq_Hash<*mut Phi>,
    HashEq_Eq<*mut Phi>,
    ZoneAllocator_f68d,
    map_slot_type<*mut Phi, SnapshotTableKey_ValueNode_ptr_NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_20a8_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<*mut Phi, *mut Phi>,
    HashEq_Hash<*mut Phi>,
    HashEq_Eq<*mut Phi>,
    ZoneAllocator_pair_const_Phi_ptr_Phi_ptr,
    map_slot_type<*mut Phi, *mut Phi>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_f401_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<*mut ValueNode, isize>,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator_pair_const_ValueNode_ptr_isize,
    map_slot_type<*mut ValueNode, isize>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_b329_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<*mut ValueNode, *mut BasicBlock>,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator_40c4,
    map_slot_type<*mut ValueNode, *mut BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8b9b_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashMapPolicy<*mut ValueNode, *mut ValueNode>,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator_3672,
    map_slot_type<*mut ValueNode, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8795_iterator =
    container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<*const HeapObjectHeader>, *const HeapObjectHeader>;

#[cfg(feature = "redline")]
pub type raw_hash_set_f1e5_iterator =
    container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<*const Binding>, *const Binding>;

#[cfg(feature = "redline")]
pub type raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator =
    container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<*const Node>, *const Node>;

#[cfg(feature = "v8")]
pub type raw_hash_set_e1cd_iterator =
    container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<*const AstRawString>, *const AstRawString>;

#[cfg(feature = "v8")]
pub type raw_hash_set_2503_iterator =
    container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<*const PackNode>, *const PackNode>;

#[cfg(feature = "v8")]
pub type raw_hash_set_b627_iterator =
    container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<*mut HeapObjectHeader>, *mut HeapObjectHeader>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_2a54_iterator =
    container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<DictionaryEntry<string>>, DictionaryEntry<string>>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_9456_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashSetPolicy<DictionaryEntry<vector_i32>>,
    DictionaryEntry<vector_i32>,
>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_939e_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashSetPolicy<DictionaryEntry<vector_JsType>>,
    DictionaryEntry<vector_JsType>,
>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_ea0c_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashSetPolicy<DictionaryEntry<vector_u16>>,
    DictionaryEntry<vector_u16>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_FlatHashSetPolicy_i32_iterator =
    container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<i32>, i32>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_3b56_iterator = container_internal_raw_hash_set_iterator_caa91<
    FlatHashSetPolicy<*mut DFA_State>,
    DFA_StateHash,
    DFA_StateEqual,
    *mut DFA_State,
>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_dc7d_iterator = container_internal_raw_hash_set_iterator_caa91<
    FlatHashSetPolicy<*mut Prefilter>,
    PrefilterTree_PrefilterHash,
    PrefilterTree_PrefilterEqual,
    *mut Prefilter,
>;

#[cfg(feature = "redline")]
pub type raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator =
    container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<*mut Binding>, *mut Binding>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_FlatHashSetPolicy_string_iterator =
    container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<string>, string>;

#[cfg(feature = "redline")]
pub type raw_hash_set_FlatHashSetPolicy_string_view_iterator = container_internal_raw_hash_set_iterator_4711d<
    FlatHashSetPolicy_string_view,
    basic_string_view<i8, char_traits_i8>,
>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_FlatHashSetPolicy_u8_iterator =
    container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<u8>, u8>;

#[cfg(feature = "v8")]
pub type raw_hash_set_1128_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashSetPolicy<u32>,
    Hash<u32>,
    __Cr_equal_to_7c429<u32>,
    ZoneAllocator<u32>,
    u32,
>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_FlatHashSetPolicy_u32_iterator =
    container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<u32>, u32>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_FlatHashSetPolicy_u16_iterator =
    container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<u16>, u16>;

#[cfg(feature = "v8")]
pub type raw_hash_set_FlatHashSetPolicy_Isolate_ptr_iterator =
    container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<*mut Isolate>, *mut Isolate>;

#[cfg(feature = "v8")]
pub type raw_hash_set_FlatHashSetPolicy_NormalPage_ptr_iterator =
    container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<*mut NormalPage>, *mut NormalPage>;

#[cfg(feature = "v8")]
pub type raw_hash_set_2ab8_iterator = container_internal_raw_hash_set_iterator_caa91<
    FlatHashSetPolicy<internal_Tagged_c3d49<String_, Tagged_HeapObject>>,
    Object_Hasher,
    Object_KeyEqualSafe,
    internal_Tagged_c3d49<String_, Tagged_HeapObject>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_9600_iterator = container_internal_raw_hash_set_iterator_caa91<
    FlatHashSetPolicy_f50e,
    Object_Hasher,
    Object_KeyEqualSafe,
    internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_3a4d_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashSetPolicy<V<None_>>,
    Hash<V<None_>>,
    __Cr_equal_to_7c429<V<None_>>,
    ZoneAllocator<V<None_>>,
    V<None_>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_4215_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashSetPolicy<*mut BasicBlock>,
    HashEq_Hash<*mut BasicBlock>,
    HashEq_Eq<*mut BasicBlock>,
    ZoneAllocator<*mut BasicBlock>,
    *mut BasicBlock,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_4141_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashSetPolicy<*mut DeoptFrame>,
    HashEq_Hash<*mut DeoptFrame>,
    HashEq_Eq<*mut DeoptFrame>,
    ZoneAllocator<*mut DeoptFrame>,
    *mut DeoptFrame,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_7646_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashSetPolicy<*mut Phi>,
    HashEq_Hash<*mut Phi>,
    HashEq_Eq<*mut Phi>,
    ZoneAllocator<*mut Phi>,
    *mut Phi,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_80a2_iterator = container_internal_raw_hash_set_iterator_992f5<
    FlatHashSetPolicy<*mut ValueNode>,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator<*mut ValueNode>,
    *mut ValueNode,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8a44_iterator =
    container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<*mut VirtualObject>, *mut VirtualObject>;

#[cfg(feature = "torque_base")]
pub type raw_hash_set_e039_iterator =
    container_internal_raw_hash_set_iterator_a4835<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr, *mut pair_61bd>;

#[cfg(feature = "torque_base")]
pub type raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator =
    container_internal_raw_hash_set_iterator_a4835<NodeHashSetPolicy_Item, hash<Item>, *mut Item>;

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy<T, U>, map_slot_type<T, U>> {
    /// PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn container_internal_op_deref_const_d7557(this: *const Self) -> *mut pair<T, U> {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).container_internal_unchecked_deref_const_819f5()
    }

    /// PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair<T, U> {
        Self::assert_is_full(this, c"operator->".as_ptr());
        Self::container_internal_op_deref_const_d7557(this)
    }

    /// Dereferences the iterator without ABSL Hardening iterator invalidation
    /// checks.
    #[inline]
    pub unsafe fn container_internal_unchecked_deref_const_819f5(self) -> *mut pair<T, U> {
        common_policy_traits::<FlatHashMapPolicy<T, U>>::container_internal_element_T_85_aed8b(self.slot_)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Params0: Copy, Params1: Copy>
    container_internal_raw_hash_set_iterator_992f5<
        FlatHashMapPolicy<T, U>,
        Params0,
        Params1,
        ZoneAllocator<pair<T, U>>,
        map_slot_type<T, U>,
    >
{
    #[inline]
    pub unsafe fn container_internal_op_deref_const_30d7d(this: *const Self) -> *mut pair<T, U> {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).container_internal_unchecked_deref_const_e2db5()
    }

    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair<T, U> {
        Self::assert_is_full(this, c"operator->".as_ptr());
        Self::container_internal_op_deref_const_30d7d(this)
    }

    #[inline]
    pub unsafe fn container_internal_unchecked_deref_const_e2db5(self) -> *mut pair<T, U> {
        common_policy_traits::<FlatHashMapPolicy<T, U>>::container_internal_element_T_85_aed8b(self.slot_)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Params0: Copy>
    container_internal_raw_hash_set_iterator_a4835<FlatHashMapPolicy<*mut T, U>, Params0, map_slot_type<*mut T, U>>
{
    #[inline]
    pub unsafe fn container_internal_op_deref_const_9abcb(this: *const Self) -> *mut pair<*mut T, U> {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).container_internal_unchecked_deref_const_70de1()
    }

    #[inline]
    pub unsafe fn container_internal_op_arrow_const_9df9f(this: *const Self) -> *mut pair<*mut T, U> {
        Self::assert_is_full(this, c"operator->".as_ptr());
        Self::container_internal_op_deref_const_9abcb(this)
    }

    /// PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl_ = (*this).ctrl_.add(1);
        (*this).slot_ = (*this).slot_.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl_ == ctrl_t_::kSentinel {
            (*this).slot_ = std::ptr::null_mut::<map_slot_type<*mut T, U>>();
        }
        this
    }

    /// Fixes up `ctrl_` to point to a full or sentinel by advancing `ctrl_` and
    /// `slot_` until they reach one.
    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while IsEmptyOrDeleted(*(*this).ctrl_) {
            (*this).ctrl_ = (*this).ctrl_.add(1);
            (*this).slot_ = (*this).slot_.add(1);
        }
    }

    #[inline]
    pub unsafe fn container_internal_unchecked_deref_const_70de1(self) -> *mut pair<*mut T, U> {
        common_policy_traits::<FlatHashMapPolicy<*mut T, U>>::container_internal_element_T_85_aed8b(self.slot_)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<T>, T> {
    #[inline]
    pub unsafe fn container_internal_op_deref_const_e3293(this: *const Self) -> *const T {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).container_internal_unchecked_deref_const_669cb()
    }

    #[inline]
    pub unsafe fn container_internal_unchecked_deref_const_669cb(self) -> *const T {
        common_policy_traits::<FlatHashSetPolicy<T>>::container_internal_element_T_85_c9d7d(self.slot_)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, Params0: Copy, Params1: Copy>
    container_internal_raw_hash_set_iterator_caa91<FlatHashSetPolicy<T>, Params0, Params1, T>
{
    #[inline]
    pub unsafe fn container_internal_op_deref_const_bc31f(this: *const Self) -> *const T {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).container_internal_unchecked_deref_const_a3b4b()
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl_ = (*this).ctrl_.add(1);
        (*this).slot_ = (*this).slot_.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl_ == ctrl_t_::kSentinel {
            (*this).slot_ = std::ptr::null_mut::<T>();
        }
        this
    }

    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while IsEmptyOrDeleted(*(*this).ctrl_) {
            (*this).ctrl_ = (*this).ctrl_.add(1);
            (*this).slot_ = (*this).slot_.add(1);
        }
    }

    #[inline]
    pub unsafe fn container_internal_unchecked_deref_const_a3b4b(self) -> *const T {
        common_policy_traits::<FlatHashSetPolicy<T>>::container_internal_element_T_85_c9d7d(self.slot_)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    container_internal_raw_hash_set_iterator_992f5<
        FlatHashSetPolicy<*mut T>,
        HashEq_Hash<*mut T>,
        HashEq_Eq<*mut T>,
        ZoneAllocator<*mut T>,
        *mut T,
    >
{
    #[inline]
    pub unsafe fn container_internal_op_deref_const_38c7b(this: *const Self) -> *const *mut T {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).container_internal_unchecked_deref_const_aa96b()
    }

    #[inline]
    pub unsafe fn container_internal_unchecked_deref_const_aa96b(self) -> *const *mut T {
        common_policy_traits::<FlatHashSetPolicy<*mut T>>::container_internal_element_T_85_c9d7d(self.slot_)
    }
}

impl<Policy: Copy, T: Copy> container_internal_raw_hash_set_iterator_4711d<Policy, T> {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl_ = (*this).ctrl_.add(1);
        (*this).slot_ = (*this).slot_.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl_ == ctrl_t_::kSentinel {
            (*this).slot_ = std::ptr::null_mut::<T>();
        }
        this
    }

    #[inline]
    pub unsafe fn new_ctrl_t_ptr(ctrl: *mut ctrl_t, slot: *mut T, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        let this = Self { ctrl_: ctrl, slot_: slot, _of: std::marker::PhantomData };
        // This assumption helps the compiler know that any non-end iterator is
        // not equal to any end iterator.
        this
    }

    /// For end() iterators.
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<T>(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
            operation,
        );
    }

    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while IsEmptyOrDeleted(*(*this).ctrl_) {
            (*this).ctrl_ = (*this).ctrl_.add(1);
            (*this).slot_ = (*this).slot_.add(1);
        }
    }

    /// An equality check which skips ABSL Hardening iterator invalidation
    /// checks.
    /// Should be used when the lifetimes of the iterators are well-enough
    /// understood to prove that they cannot be invalid.
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }

    #[inline]
    pub unsafe fn slot(self) -> *mut T { self.slot_ }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy, U: Copy>
    container_internal_raw_hash_set_iterator_992f5<Policy, Params0, Params1, ZoneAllocator<T>, U>
{
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl_ = (*this).ctrl_.add(1);
        (*this).slot_ = (*this).slot_.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl_ == ctrl_t_::kSentinel {
            (*this).slot_ = std::ptr::null_mut::<U>();
        }
        this
    }

    #[inline]
    pub unsafe fn new_ctrl_t_ptr(ctrl: *mut ctrl_t, slot: *mut U, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        let this = Self { ctrl_: ctrl, slot_: slot, _of: std::marker::PhantomData };
        // This assumption helps the compiler know that any non-end iterator is
        // not equal to any end iterator.
        this
    }

    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<U>(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
            operation,
        );
    }

    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while IsEmptyOrDeleted(*(*this).ctrl_) {
            (*this).ctrl_ = (*this).ctrl_.add(1);
            (*this).slot_ = (*this).slot_.add(1);
        }
    }

    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }

    #[inline]
    pub unsafe fn slot(self) -> *mut U { self.slot_ }
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_09931<Policy: Copy, Params0: Copy, T: Copy>(
    a: *const container_internal_raw_hash_set_iterator_a4835<Policy, Params0, T>,
    b: *const container_internal_raw_hash_set_iterator_a4835<Policy, Params0, T>,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_929b3<
    Policy: Copy,
    Params0: Copy,
    Params1: Copy,
    T: Copy,
    U: Copy,
>(
    a: *const container_internal_raw_hash_set_iterator_992f5<Policy, Params0, Params1, ZoneAllocator<T>, U>,
    b: *const container_internal_raw_hash_set_iterator_992f5<Policy, Params0, Params1, ZoneAllocator<T>, U>,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_4462b<Policy: Copy, T: Copy>(
    a: *const container_internal_raw_hash_set_iterator_4711d<Policy, T>,
    b: *const container_internal_raw_hash_set_iterator_4711d<Policy, T>,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_f7ae9<
    Policy: Copy,
    Params0: Copy,
    Params1: Copy,
    T: Copy,
>(
    a: *const container_internal_raw_hash_set_iterator_caa91<Policy, Params0, Params1, T>,
    b: *const container_internal_raw_hash_set_iterator_caa91<Policy, Params0, Params1, T>,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
        HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_ne_iterator_ref_iterator_ref_79a49<Policy: Copy, Params0: Copy, T: Copy>(
    a: *const container_internal_raw_hash_set_iterator_a4835<Policy, Params0, T>,
    b: *const container_internal_raw_hash_set_iterator_a4835<Policy, Params0, T>,
) -> bool {
    !container_internal_op_eq_iterator_ref_iterator_ref_09931::<Policy, Params0, T>(a, b)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn container_internal_op_ne_iterator_ref_iterator_ref_258f9<
    Policy: Copy,
    Params0: Copy,
    Params1: Copy,
    T: Copy,
    U: Copy,
>(
    a: *const container_internal_raw_hash_set_iterator_992f5<Policy, Params0, Params1, ZoneAllocator<T>, U>,
    b: *const container_internal_raw_hash_set_iterator_992f5<Policy, Params0, Params1, ZoneAllocator<T>, U>,
) -> bool {
    !container_internal_op_eq_iterator_ref_iterator_ref_929b3::<Policy, Params0, Params1, T, U>(a, b)
}

#[inline]
pub unsafe fn container_internal_op_ne_iterator_ref_iterator_ref_2bc3d<Policy: Copy, T: Copy>(
    a: *const container_internal_raw_hash_set_iterator_4711d<Policy, T>,
    b: *const container_internal_raw_hash_set_iterator_4711d<Policy, T>,
) -> bool {
    !container_internal_op_eq_iterator_ref_iterator_ref_4462b::<Policy, T>(a, b)
}

#[inline]
pub unsafe fn container_internal_op_ne_iterator_ref_iterator_ref_c0f7f<
    Policy: Copy,
    Params0: Copy,
    Params1: Copy,
    T: Copy,
>(
    a: *const container_internal_raw_hash_set_iterator_caa91<Policy, Params0, Params1, T>,
    b: *const container_internal_raw_hash_set_iterator_caa91<Policy, Params0, Params1, T>,
) -> bool {
    !container_internal_op_eq_iterator_ref_iterator_ref_f7ae9::<Policy, Params0, Params1, T>(a, b)
}

impl<Policy: Copy, Params0: Copy, T: Copy> container_internal_raw_hash_set_iterator_a4835<Policy, Params0, T> {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(ctrl: *mut ctrl_t, slot: *mut T, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        let this = Self { ctrl_: ctrl, slot_: slot, _of: std::marker::PhantomData };
        // This assumption helps the compiler know that any non-end iterator is
        // not equal to any end iterator.
        this
    }

    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<T>(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
            operation,
        );
    }

    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }

    #[inline]
    pub unsafe fn slot(self) -> *mut T { self.slot_ }
}

impl<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy>
    container_internal_raw_hash_set_iterator_caa91<Policy, Params0, Params1, T>
{
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(ctrl: *mut ctrl_t, slot: *mut T, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        let this = Self { ctrl_: ctrl, slot_: slot, _of: std::marker::PhantomData };
        // This assumption helps the compiler know that any non-end iterator is
        // not equal to any end iterator.
        this
    }

    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<T>(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation(),
            HashSetIteratorGenerationInfoDisabled { _empty: 0 }.generation_ptr(),
            operation,
        );
    }

    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }

    #[inline]
    pub unsafe fn slot(self) -> *mut T { self.slot_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_raw_hash_set_const_iterator_3b3d9<Policy, T> {
    pub inner_: container_internal_raw_hash_set_iterator_4711d<Policy, T>,
    pub _of: std::marker::PhantomData<Policy>,
}

#[cfg(feature = "v8")]
pub type raw_hash_set_3842_const_iterator = container_internal_raw_hash_set_const_iterator_3b3d9<
    FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>,
    map_slot_type<*const HeapObjectHeader, TraceDescriptor>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_raw_hash_set_const_iterator_a3d47<Policy, Params0, Params1, Params2, T> {
    pub inner_: container_internal_raw_hash_set_iterator_992f5<Policy, Params0, Params1, Params2, T>,
    pub _of: std::marker::PhantomData<(Policy, Params0, Params1, Params2)>,
}

#[cfg(feature = "v8")]
pub type raw_hash_set_026a_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashMapPolicy<*const Instruction, SourcePosition>,
    HashEq_Hash<*const Instruction>,
    HashEq_Eq<*const Instruction>,
    ZoneAllocator_3628,
    map_slot_type<*const Instruction, SourcePosition>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_49ce_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashMapPolicy<*const AllocateOp, *const AllocateOp>,
    HashEq_Hash<*const AllocateOp>,
    HashEq_Eq<*const AllocateOp>,
    ZoneAllocator_6e76,
    map_slot_type<*const AllocateOp, *const AllocateOp>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_9335_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashMapPolicy<*const AllocateOp, u32>,
    HashEq_Hash<*const AllocateOp>,
    HashEq_Eq<*const AllocateOp>,
    ZoneAllocator_pair_const_AllocateOp_ptr_u32,
    map_slot_type<*const AllocateOp, u32>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_7aac_const_iterator = container_internal_raw_hash_set_const_iterator_3b3d9<
    FlatHashMapPolicy<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
    map_slot_type<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_const_iterator =
    container_internal_raw_hash_set_const_iterator_3b3d9<
        FlatHashMapPolicy<*mut Regexp, i32>,
        map_slot_type<*mut Regexp, i32>,
    >;

#[cfg(feature = "unittests")]
pub type raw_hash_set_FlatHashMapPolicy_string_string_const_iterator =
    container_internal_raw_hash_set_const_iterator_3b3d9<
        FlatHashMapPolicy<string, string>,
        map_slot_type<string, string>,
    >;

#[cfg(feature = "unittests")]
pub type raw_hash_set_FlatHashMapPolicy_usize_i32_const_iterator =
    container_internal_raw_hash_set_const_iterator_3b3d9<FlatHashMapPolicy<usize, i32>, map_slot_type<usize, i32>>;

#[cfg(feature = "v8")]
pub type raw_hash_set_6dd8_const_iterator = container_internal_raw_hash_set_const_iterator_3b3d9<
    FlatHashMapPolicy<*mut Isolate, vector_PooledVirtualMemory>,
    map_slot_type<*mut Isolate, vector_PooledVirtualMemory>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_1bc9_const_iterator = container_internal_raw_hash_set_const_iterator_3b3d9<
    FlatHashMapPolicy<*mut Isolate, vector_PooledPage>,
    map_slot_type<*mut Isolate, vector_PooledPage>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_raw_hash_set_const_iterator_96e03<Policy, Params0, Params1, T> {
    pub inner_: container_internal_raw_hash_set_iterator_caa91<Policy, Params0, Params1, T>,
    pub _of: std::marker::PhantomData<(Policy, Params0, Params1)>,
}

#[cfg(feature = "v8")]
pub type raw_hash_set_3740_const_iterator = container_internal_raw_hash_set_const_iterator_96e03<
    FlatHashMapPolicy<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>,
    Object_Hasher,
    Object_KeyEqualSafe,
    map_slot_type<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_acbb_const_iterator = container_internal_raw_hash_set_const_iterator_3b3d9<
    FlatHashMapPolicy<WasmCodePointer, u32>,
    map_slot_type<WasmCodePointer, u32>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8d60_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashMapPolicy<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
    HashEq_Hash<*mut Block>,
    HashEq_Eq<*mut Block>,
    ZoneAllocator_pair_const_Block_ptr_BlockPhis,
    map_slot_type<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8f82_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashMapPolicy<OpIndex, BlockIndex>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_pair_const_OpIndex_BlockIndex,
    map_slot_type<OpIndex, BlockIndex>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_f65d_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey_bool_NoKeyData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_5e4d,
    map_slot_type<OpIndex, SnapshotTableKey_bool_NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_6103_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey_MapMaskAndOr_NoKeyData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_9cbb,
    map_slot_type<OpIndex, SnapshotTableKey_MapMaskAndOr_NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_66dd_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey_ValueType_NoKeyData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_6244,
    map_slot_type<OpIndex, SnapshotTableKey_ValueType_NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_4d9d_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashMapPolicy_V_String__6c52,
    Hash<V<String_>>,
    __Cr_equal_to_7c429<V<String_>>,
    ZoneAllocator<pair_const_V_String__c781>,
    map_slot_type_V_String__7626,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_ba4b_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashMapPolicy<*mut BasicBlock, *mut ZoneVector_pair_Phi_ptr_Key>,
    HashEq_Hash<*mut BasicBlock>,
    HashEq_Eq<*mut BasicBlock>,
    ZoneAllocator_7189,
    map_slot_type<*mut BasicBlock, *mut ZoneVector_pair_Phi_ptr_Key>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_687d_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32,
    HashEq_Hash<*mut DeoptFrame>,
    HashEq_Eq<*mut DeoptFrame>,
    ZoneAllocator<pair_DeoptFrame_ptr_pair_Register_i32>,
    map_slot_type_DeoptFrame_ptr_pair_Register_i32,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_872d_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus>,
    HashEq_Hash<*mut InlinedAllocation>,
    HashEq_Eq<*mut InlinedAllocation>,
    ZoneAllocator_1b93,
    map_slot_type<*mut InlinedAllocation, CandidateStatus>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_34eb_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashMapPolicy_NodeBase_ptr_Snapshot,
    HashEq_Hash<*mut NodeBase>,
    HashEq_Eq<*mut NodeBase>,
    ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
    map_slot_type_NodeBase_ptr_Snapshot,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_fabf_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashMapPolicy<ObjectField, Key>,
    Hash<ObjectField>,
    __Cr_equal_to_7c429<ObjectField>,
    ZoneAllocator_pair_const_ObjectField_Key,
    map_slot_type<ObjectField, Key>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_9085_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashMapPolicy<*mut Phi, SnapshotTableKey_ValueNode_ptr_NoKeyData>,
    HashEq_Hash<*mut Phi>,
    HashEq_Eq<*mut Phi>,
    ZoneAllocator_f68d,
    map_slot_type<*mut Phi, SnapshotTableKey_ValueNode_ptr_NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_20a8_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashMapPolicy<*mut Phi, *mut Phi>,
    HashEq_Hash<*mut Phi>,
    HashEq_Eq<*mut Phi>,
    ZoneAllocator_pair_const_Phi_ptr_Phi_ptr,
    map_slot_type<*mut Phi, *mut Phi>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_f401_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashMapPolicy<*mut ValueNode, isize>,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator_pair_const_ValueNode_ptr_isize,
    map_slot_type<*mut ValueNode, isize>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8b9b_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashMapPolicy<*mut ValueNode, *mut ValueNode>,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator_3672,
    map_slot_type<*mut ValueNode, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8795_const_iterator = container_internal_raw_hash_set_const_iterator_3b3d9<
    FlatHashSetPolicy<*const HeapObjectHeader>,
    *const HeapObjectHeader,
>;

#[cfg(feature = "redline")]
pub type raw_hash_set_f1e5_const_iterator =
    container_internal_raw_hash_set_const_iterator_3b3d9<FlatHashSetPolicy<*const Binding>, *const Binding>;

#[cfg(feature = "redline")]
pub type raw_hash_set_FlatHashSetPolicy_const_Node_ptr_const_iterator =
    container_internal_raw_hash_set_const_iterator_3b3d9<FlatHashSetPolicy<*const Node>, *const Node>;

#[cfg(feature = "v8")]
pub type raw_hash_set_2503_const_iterator =
    container_internal_raw_hash_set_const_iterator_3b3d9<FlatHashSetPolicy<*const PackNode>, *const PackNode>;

#[cfg(feature = "v8")]
pub type raw_hash_set_b627_const_iterator = container_internal_raw_hash_set_const_iterator_3b3d9<
    FlatHashSetPolicy<*mut HeapObjectHeader>,
    *mut HeapObjectHeader,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_FlatHashSetPolicy_i32_const_iterator =
    container_internal_raw_hash_set_const_iterator_3b3d9<FlatHashSetPolicy<i32>, i32>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_dc7d_const_iterator = container_internal_raw_hash_set_const_iterator_96e03<
    FlatHashSetPolicy<*mut Prefilter>,
    PrefilterTree_PrefilterHash,
    PrefilterTree_PrefilterEqual,
    *mut Prefilter,
>;

#[cfg(feature = "redline")]
pub type raw_hash_set_FlatHashSetPolicy_Binding_ptr_const_iterator =
    container_internal_raw_hash_set_const_iterator_3b3d9<FlatHashSetPolicy<*mut Binding>, *mut Binding>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_FlatHashSetPolicy_string_const_iterator =
    container_internal_raw_hash_set_const_iterator_3b3d9<FlatHashSetPolicy<string>, string>;

#[cfg(feature = "redline")]
pub type raw_hash_set_FlatHashSetPolicy_string_view_const_iterator =
    container_internal_raw_hash_set_const_iterator_3b3d9<
        FlatHashSetPolicy_string_view,
        basic_string_view<i8, char_traits_i8>,
    >;

#[cfg(feature = "v8")]
pub type raw_hash_set_1128_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashSetPolicy<u32>,
    Hash<u32>,
    __Cr_equal_to_7c429<u32>,
    ZoneAllocator<u32>,
    u32,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_FlatHashSetPolicy_Isolate_ptr_const_iterator =
    container_internal_raw_hash_set_const_iterator_3b3d9<FlatHashSetPolicy<*mut Isolate>, *mut Isolate>;

#[cfg(feature = "v8")]
pub type raw_hash_set_2ab8_const_iterator = container_internal_raw_hash_set_const_iterator_96e03<
    FlatHashSetPolicy<internal_Tagged_c3d49<String_, Tagged_HeapObject>>,
    Object_Hasher,
    Object_KeyEqualSafe,
    internal_Tagged_c3d49<String_, Tagged_HeapObject>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_3a4d_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashSetPolicy<V<None_>>,
    Hash<V<None_>>,
    __Cr_equal_to_7c429<V<None_>>,
    ZoneAllocator<V<None_>>,
    V<None_>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_4215_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashSetPolicy<*mut BasicBlock>,
    HashEq_Hash<*mut BasicBlock>,
    HashEq_Eq<*mut BasicBlock>,
    ZoneAllocator<*mut BasicBlock>,
    *mut BasicBlock,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_4141_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashSetPolicy<*mut DeoptFrame>,
    HashEq_Hash<*mut DeoptFrame>,
    HashEq_Eq<*mut DeoptFrame>,
    ZoneAllocator<*mut DeoptFrame>,
    *mut DeoptFrame,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_7646_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashSetPolicy<*mut Phi>,
    HashEq_Hash<*mut Phi>,
    HashEq_Eq<*mut Phi>,
    ZoneAllocator<*mut Phi>,
    *mut Phi,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_80a2_const_iterator = container_internal_raw_hash_set_const_iterator_a3d47<
    FlatHashSetPolicy<*mut ValueNode>,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator<*mut ValueNode>,
    *mut ValueNode,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8a44_const_iterator =
    container_internal_raw_hash_set_const_iterator_3b3d9<FlatHashSetPolicy<*mut VirtualObject>, *mut VirtualObject>;

impl<Policy: Copy, T: Copy> container_internal_raw_hash_set_const_iterator_3b3d9<Policy, T> {
    /// Implicit construction from iterator.
    /// NOLINT
    #[inline]
    pub unsafe fn new(i: container_internal_raw_hash_set_iterator_4711d<Policy, T>) -> Self {
        Self { inner_: i, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        container_internal_raw_hash_set_iterator_4711d::<Policy, T>::op_inc(&raw mut (*this).inner_);
        this
    }

    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.inner_.unchecked_equals(b.inner_) }

    #[inline]
    pub unsafe fn slot(self) -> *mut T { self.inner_.slot() }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy, U: Copy>
    container_internal_raw_hash_set_const_iterator_a3d47<Policy, Params0, Params1, ZoneAllocator<T>, U>
{
    #[inline]
    pub unsafe fn new(
        i: container_internal_raw_hash_set_iterator_992f5<Policy, Params0, Params1, ZoneAllocator<T>, U>,
    ) -> Self {
        Self { inner_: i, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.inner_.unchecked_equals(b.inner_) }

    #[inline]
    pub unsafe fn slot(self) -> *mut U { self.inner_.slot() }
}

impl<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy>
    container_internal_raw_hash_set_const_iterator_96e03<Policy, Params0, Params1, T>
{
    #[inline]
    pub unsafe fn new(i: container_internal_raw_hash_set_iterator_caa91<Policy, Params0, Params1, T>) -> Self {
        Self { inner_: i, _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    container_internal_raw_hash_set_const_iterator_3b3d9<FlatHashMapPolicy<T, U>, map_slot_type<T, U>>
{
    #[inline]
    pub unsafe fn container_internal_op_deref_const_bf147(this: *const Self) -> *const pair<T, U> {
        container_internal_raw_hash_set_iterator_4711d::<FlatHashMapPolicy<T, U>, map_slot_type<T, U>>::container_internal_op_deref_const_d7557(&raw const (*this).inner_)
    }

    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair<T, U> {
        container_internal_raw_hash_set_iterator_4711d::<FlatHashMapPolicy<T, U>, map_slot_type<T, U>>::op_arrow(
            &raw const (*this).inner_,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    container_internal_raw_hash_set_const_iterator_a3d47<
        FlatHashMapPolicy<*mut T, U>,
        HashEq_Hash<*mut T>,
        HashEq_Eq<*mut T>,
        ZoneAllocator<pair<*mut T, U>>,
        map_slot_type<*mut T, U>,
    >
{
    #[inline]
    pub unsafe fn container_internal_op_deref_const_8bf47(this: *const Self) -> *const pair<*mut T, U> {
        container_internal_raw_hash_set_iterator_992f5::<
            FlatHashMapPolicy<*mut T, U>,
            HashEq_Hash<*mut T>,
            HashEq_Eq<*mut T>,
            ZoneAllocator<pair<*mut T, U>>,
            map_slot_type<*mut T, U>,
        >::container_internal_op_deref_const_30d7d(&raw const (*this).inner_)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    container_internal_raw_hash_set_const_iterator_a3d47<
        FlatHashSetPolicy<*mut T>,
        HashEq_Hash<*mut T>,
        HashEq_Eq<*mut T>,
        ZoneAllocator<*mut T>,
        *mut T,
    >
{
    #[inline]
    pub unsafe fn container_internal_op_deref_const_c9eb9(this: *const Self) -> *const *mut T {
        container_internal_raw_hash_set_iterator_992f5::<
            FlatHashSetPolicy<*mut T>,
            HashEq_Hash<*mut T>,
            HashEq_Eq<*mut T>,
            ZoneAllocator<*mut T>,
            *mut T,
        >::container_internal_op_deref_const_38c7b(&raw const (*this).inner_)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Params0: Copy, Params1: Copy>
    container_internal_raw_hash_set_const_iterator_a3d47<
        FlatHashMapPolicy<T, U>,
        Params0,
        Params1,
        ZoneAllocator<pair<T, U>>,
        map_slot_type<T, U>,
    >
{
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair<T, U> {
        container_internal_raw_hash_set_iterator_992f5::<
            FlatHashMapPolicy<T, U>,
            Params0,
            Params1,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >::op_arrow(&raw const (*this).inner_)
    }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, T: Copy, U: Copy, V: Copy>
    container_internal_raw_hash_set_const_iterator_a3d47<
        Policy,
        HashEq_Hash<*mut T>,
        HashEq_Eq<*mut T>,
        ZoneAllocator<U>,
        V,
    >
{
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        container_internal_raw_hash_set_iterator_992f5::<
            Policy,
            HashEq_Hash<*mut T>,
            HashEq_Eq<*mut T>,
            ZoneAllocator<U>,
            V,
        >::op_inc(&raw mut (*this).inner_);
        this
    }
}

#[inline]
pub unsafe fn container_internal_op_eq_const_iterator_ref_const_iterator_ref_1f01f<Policy: Copy, T: Copy>(
    a: *const container_internal_raw_hash_set_const_iterator_3b3d9<Policy, T>,
    b: *const container_internal_raw_hash_set_const_iterator_3b3d9<Policy, T>,
) -> bool {
    container_internal_op_eq_iterator_ref_iterator_ref_4462b::<Policy, T>(
        &raw const (*a).inner_,
        &raw const (*b).inner_,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn container_internal_op_eq_const_iterator_ref_const_iterator_ref_67755<
    Policy: Copy,
    Params0: Copy,
    Params1: Copy,
    T: Copy,
    U: Copy,
>(
    a: *const container_internal_raw_hash_set_const_iterator_a3d47<Policy, Params0, Params1, ZoneAllocator<T>, U>,
    b: *const container_internal_raw_hash_set_const_iterator_a3d47<Policy, Params0, Params1, ZoneAllocator<T>, U>,
) -> bool {
    container_internal_op_eq_iterator_ref_iterator_ref_929b3::<Policy, Params0, Params1, T, U>(
        &raw const (*a).inner_,
        &raw const (*b).inner_,
    )
}

#[inline]
pub unsafe fn container_internal_op_ne_const_iterator_ref_const_iterator_ref_2711f<Policy: Copy, T: Copy>(
    a: *const container_internal_raw_hash_set_const_iterator_3b3d9<Policy, T>,
    b: *const container_internal_raw_hash_set_const_iterator_3b3d9<Policy, T>,
) -> bool {
    !container_internal_op_eq_const_iterator_ref_const_iterator_ref_1f01f::<Policy, T>(a, b)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn container_internal_op_ne_const_iterator_ref_const_iterator_ref_646c5<
    Policy: Copy,
    Params0: Copy,
    Params1: Copy,
    T: Copy,
    U: Copy,
>(
    a: *const container_internal_raw_hash_set_const_iterator_a3d47<Policy, Params0, Params1, ZoneAllocator<T>, U>,
    b: *const container_internal_raw_hash_set_const_iterator_a3d47<Policy, Params0, Params1, ZoneAllocator<T>, U>,
) -> bool {
    !container_internal_op_eq_const_iterator_ref_const_iterator_ref_67755::<Policy, Params0, Params1, T, U>(a, b)
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Params0: Copy> container_internal_raw_hash_set_5da91<FlatHashMapPolicy<*mut T, U>, Params0> {
    #[inline]
    pub unsafe fn container_internal_new_9b3e7() -> Self {
        Self { common_: CommonFields::CreateDefault_0(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn begin(
        this: *mut Self,
    ) -> container_internal_raw_hash_set_iterator_a4835<FlatHashMapPolicy<*mut T, U>, Params0, map_slot_type<*mut T, U>>
    {
        if Self::empty(this) {
            return Self::end::<map_slot_type<*mut T, U>>(this);
        }
        if Self::is_small(this) {
            return Self::container_internal_single_iterator_75def(this);
        }
        let mut it = container_internal_raw_hash_set_iterator_a4835::<
            FlatHashMapPolicy<*mut T, U>,
            Params0,
            map_slot_type<*mut T, U>,
        >::new_ctrl_t_ptr(
            Self::container_internal_control_const_a01af(this),
            Self::container_internal_slot_array_usize_const_ed6f7(
                this,
                Self::container_internal_capacity_const_4992d(this),
            ),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        );
        container_internal_raw_hash_set_iterator_a4835::<FlatHashMapPolicy<*mut T, U>, Params0, map_slot_type<*mut T, U>>::skip_empty_or_deleted(&raw mut it);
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
    pub unsafe fn container_internal_capacity_const_4992d(this: *const Self) -> usize {
        let cap = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        cap
    }

    /// TODO(b/289225379): consider having a helper class that has the impls for
    /// SOO functionality.
    #[inline(always)]
    pub unsafe fn find_small(
        this: *mut Self,
        key: *const *mut T,
    ) -> container_internal_raw_hash_set_iterator_a4835<FlatHashMapPolicy<*mut T, U>, Params0, map_slot_type<*mut T, U>>
    {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::container_internal_single_slot_6f003(this);
                Self::equal_to(this, *key, a_2)
            }
        {
            Self::end::<map_slot_type<*mut T, U>>(this)
        } else {
            Self::container_internal_single_iterator_75def(this)
        }
    }

    #[inline(always)]
    pub unsafe fn equal_to(this: *const Self, key: *mut T, slot: *mut map_slot_type<*mut T, U>) -> bool {
        hash_policy_traits::<FlatHashMapPolicy<*mut T, U>>::container_internal_apply_T_T_130_9522d::<T>(
            &mut {
                let mut v_1 = rt::room::<EqualElement<*mut T, HashEq_Eq<*mut T>, *mut T>>();
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<HashEq_Eq<*mut T>>(this);
                v_1
            },
            common_policy_traits::<FlatHashMapPolicy<*mut T, U>>::container_internal_element_T_85_aed8b(slot),
        )
    }

    #[inline]
    pub unsafe fn container_internal_prefetch_heap_block_const_9b26f(this: *const Self) {
        Self::container_internal_control_const_a01af(this);
    }

    #[inline]
    pub unsafe fn container_internal_control_const_a01af(this: *const Self) -> *mut ctrl_t {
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
    pub unsafe fn container_internal_slot_array_usize_const_ed6f7(
        this: *const Self,
        capacity: usize,
    ) -> *mut map_slot_type<*mut T, U> {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::container_internal_control_const_a01af(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut map_slot_type<*mut T, U>
    }

    #[inline]
    pub unsafe fn container_internal_single_slot_6f003(this: *mut Self) -> *mut map_slot_type<*mut T, U> {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled::<map_slot_type<*mut T, U>>() {
            Self::soo_slot::<map_slot_type<*mut T, U>>(this)
        } else {
            Self::to_slot::<map_slot_type<*mut T, U>>(
                Self::container_internal_control_const_a01af(this) as *mut rt::c_void
            )
        }
    }

    #[inline]
    pub unsafe fn container_internal_single_iterator_75def(
        this: *mut Self,
    ) -> container_internal_raw_hash_set_iterator_a4835<FlatHashMapPolicy<*mut T, U>, Params0, map_slot_type<*mut T, U>>
    {
        container_internal_raw_hash_set_iterator_a4835::<FlatHashMapPolicy<*mut T, U>, Params0, map_slot_type<*mut T, U>>::new_ctrl_t_ptr(SooControl(), Self::container_internal_single_slot_6f003(this), (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr())
    }

    #[inline]
    pub unsafe fn GetAllocPolicy() -> *const AllocPolicy { AllocPolicy::GetNormalRef_16_8_8_16() }
}

#[cfg(feature = "v8")]
impl<T: Copy, Params0: Copy, Params1: Copy>
    container_internal_raw_hash_set_7fdff<FlatHashSetPolicy<T>, Params0, Params1>
{
    #[inline]
    pub unsafe fn container_internal_new_9fc2b() -> Self {
        Self { common_: CommonFields::CreateDefault_1(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn container_internal_dtor_59397(this: *mut Self) {
        Self::container_internal_destructor_impl_4a665(this);
    }

    #[inline]
    pub unsafe fn begin(
        this: *mut Self,
    ) -> container_internal_raw_hash_set_iterator_caa91<FlatHashSetPolicy<T>, Params0, Params1, T> {
        if Self::empty(this) {
            return Self::end::<T>(this);
        }
        if Self::is_small(this) {
            return Self::single_iterator::<T>(this);
        }
        let mut it =
            container_internal_raw_hash_set_iterator_caa91::<FlatHashSetPolicy<T>, Params0, Params1, T>::new_ctrl_t_ptr(
                Self::control(this),
                Self::slot_array::<T>(this, Self::capacity(this)),
                (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
            );
        container_internal_raw_hash_set_iterator_caa91::<FlatHashSetPolicy<T>, Params0, Params1, T>::skip_empty_or_deleted(&raw mut it);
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
    pub unsafe fn construct(this: *mut Self, slot: *mut T, args: T) {
        let mut alloc_ = allocator::<T>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<T>>::container_internal_construct_T_T_T_52_a276b(
            &raw mut alloc_,
            slot,
            args,
        );
    }

    #[inline]
    pub unsafe fn should_sample_soo(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn container_internal_destructor_impl_4a665(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits::<FlatHashSetPolicy<T>>::destroy_is_trivial::<true>()
                || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1(Self::common(this), Self::container_internal_GetDtorPolicy_60fa7());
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
    pub unsafe fn emplace_at(this: *mut Self, slot: *mut T, args: T) {
        Self::construct(this, slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn container_internal_GetDtorPolicy_60fa7() -> *const DtorPolicy {
        DtorPolicy::GetTrivialDestructRef_8_8()
    }
}

impl<Policy: Copy, T: Copy> container_internal_raw_hash_set_5da91<Policy, hash<T>> {
    #[inline]
    pub unsafe fn container_internal_new_53b1d() -> Self {
        Self { common_: CommonFields::CreateDefault_1(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn container_internal_capacity_const_aa49f(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        cap
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn transfer<U: Copy>(this: *mut Self, to: *mut *mut U, from: *mut *mut U) {
        let mut alloc_: allocator<U> = allocator::<U>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<Policy>::container_internal_transfer_T_T_T_76_208ed::<U>(&raw mut alloc_, to, from);
    }

    #[inline]
    pub unsafe fn should_sample_soo(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn container_internal_prefetch_heap_block_const_66b13(this: *const Self) {
        Self::container_internal_control_const_7c38f(this);
    }

    #[inline]
    pub unsafe fn container_internal_control_const_7c38f(this: *const Self) -> *mut ctrl_t {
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

    #[inline]
    pub unsafe fn container_internal_slot_array_usize_const_060f1<U: Copy>(
        this: *const Self,
        capacity: usize,
    ) -> *mut *mut U {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::container_internal_control_const_7c38f(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut *mut U
    }

    #[inline]
    pub unsafe fn container_internal_single_slot_33dcb<U: Copy>(this: *mut Self) -> *mut *mut U {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled::<*mut U>() {
            Self::soo_slot::<*mut U>(this)
        } else {
            Self::to_slot::<*mut U>(Self::container_internal_control_const_7c38f(this) as *mut rt::c_void)
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> container_internal_raw_hash_set_60269<FlatHashSetPolicy<T>> {
    #[inline(never)]
    pub unsafe fn container_internal_new_T_35851<U: Copy, V: Copy>(that: *mut Self) -> Self {
        let this = Self {
            common_: if common_policy_traits::<FlatHashSetPolicy<T>>::transfer_uses_memcpy::<true>()
                || !Self::is_full_soo::<T>(that)
            {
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
        *Self::common(that) = CommonFields::CreateDefault_1();
        this
    }

    #[inline]
    pub unsafe fn container_internal_dtor_366d5(this: *mut Self) {
        Self::container_internal_destructor_impl_208cf(this);
    }

    #[inline]
    pub unsafe fn container_internal_dtor_08121(this: *mut Self) {
        Self::container_internal_destructor_impl_4572f(this);
    }

    #[inline]
    pub unsafe fn container_internal_construct_T_T_3650_3f96d(this: *mut Self, slot: *mut T, args: T) {
        let mut alloc_ = allocator::<T>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<T>>::container_internal_construct_T_T_T_52_a276b(
            &raw mut alloc_,
            slot,
            args,
        );
    }

    #[inline]
    pub unsafe fn container_internal_transfer_T_T_5d301(this: *mut Self, to: *mut T, from: *mut T) {
        let mut alloc_ = allocator::<T>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<T>>::container_internal_transfer_T_T_T_76_8141f::<allocator<T>>(
            &raw mut alloc_,
            to,
            from,
        );
    }

    #[inline]
    pub unsafe fn container_internal_destructor_impl_208cf(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits::<FlatHashSetPolicy<T>>::destroy_is_trivial::<true>()
                || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1(Self::common(this), Self::container_internal_GetDtorPolicy_53919());
    }

    #[inline]
    pub unsafe fn container_internal_destructor_impl_4572f(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits::<FlatHashSetPolicy<T>>::destroy_is_trivial::<true>()
                || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1_CommonFields_ref_DtorPolicy_ref_fn_1022(
            Self::common(this),
            Self::container_internal_GetDtorPolicy_96d61(),
            Self::container_internal_get_dealloc_backing_array_fn_b87c3(),
        );
    }

    #[inline]
    pub unsafe fn container_internal_emplace_at_T_T_4063_d08eb(this: *mut Self, slot: *mut T, args: T) {
        Self::container_internal_construct_T_T_3650_3f96d(this, slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn container_internal_GetDtorPolicy_53919() -> *const DtorPolicy {
        DtorPolicy::GetTrivialDestructRef_8_8()
    }

    #[inline]
    pub unsafe fn container_internal_GetDtorPolicy_96d61() -> *const DtorPolicy {
        DtorPolicy::GetTrivialDestructRef_4_4()
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> container_internal_raw_hash_set_60269<FlatHashMapPolicy<T, U>> {
    #[inline]
    pub unsafe fn container_internal_dtor_e8eed(this: *mut Self) {
        Self::container_internal_destructor_impl_19aa3(this);
    }

    #[inline]
    pub unsafe fn container_internal_dtor_66f8d(this: *mut Self) {
        Self::container_internal_destructor_impl_d1949(this);
    }

    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_3650_648f3(
        this: *mut Self,
        slot: *mut map_slot_type<T, U>,
        args: *mut T,
        args_3: *mut U,
    ) {
        let mut alloc_ = allocator::<pair<T, U>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, U>>::container_internal_construct_T_T_T_T_52_c250f(
            &raw mut alloc_,
            slot,
            args,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn container_internal_transfer_T_T_8fc0f(
        this: *mut Self,
        to: *mut map_slot_type<T, U>,
        from: *mut map_slot_type<T, U>,
    ) {
        let mut alloc_ = allocator::<pair<T, U>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, U>>::container_internal_transfer_T_T_T_76_fdca7(
            &raw mut alloc_,
            to,
            from,
        );
    }

    #[inline]
    pub unsafe fn container_internal_destructor_impl_19aa3(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::container_internal_GetDtorPolicy_40fa1());
    }

    #[inline]
    pub unsafe fn container_internal_destructor_impl_d1949(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits::<FlatHashMapPolicy<T, U>>::destroy_is_trivial::<true>()
                || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1_CommonFields_ref_DtorPolicy_ref_fn_1022(
            Self::common(this),
            Self::container_internal_GetDtorPolicy_fafcd(),
            Self::container_internal_get_dealloc_backing_array_fn_b87c3(),
        );
    }

    #[inline]
    pub unsafe fn container_internal_emplace_at_T_T_T_4063_5a73b(
        this: *mut Self,
        slot: *mut map_slot_type<T, U>,
        args: *mut T,
        args_3: *mut U,
    ) {
        Self::container_internal_construct_T_T_T_3650_648f3(this, slot, args, args_3);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    /// For use in raw_hash_map and friend functions.
    #[inline]
    pub unsafe fn unchecked_deref(
        it: container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy<T, U>, map_slot_type<T, U>>,
    ) -> *mut pair<T, U> {
        it.container_internal_unchecked_deref_const_819f5()
    }

    #[inline]
    pub unsafe fn container_internal_GetDtorPolicy_40fa1() -> *const DtorPolicy {
        DtorPolicy::GetTrivialDestructRef_24_8()
    }

    #[inline]
    pub unsafe fn container_internal_GetDtorPolicy_fafcd() -> *const DtorPolicy {
        DtorPolicy::GetTrivialDestructRef_8_4()
    }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, T: Copy, U: Copy>
    container_internal_raw_hash_set_61e2b<Policy, HashEq_Hash<*mut T>, HashEq_Eq<*mut T>, ZoneAllocator<U>>
{
    #[inline]
    pub unsafe fn begin_const<V: Copy>(
        this: *const Self,
    ) -> container_internal_raw_hash_set_const_iterator_a3d47<
        Policy,
        HashEq_Hash<*mut T>,
        HashEq_Eq<*mut T>,
        ZoneAllocator<U>,
        V,
    > {
        container_internal_raw_hash_set_const_iterator_a3d47::<
            Policy,
            HashEq_Hash<*mut T>,
            HashEq_Eq<*mut T>,
            ZoneAllocator<U>,
            V,
        >::new(Self::begin::<V>(this as *mut Self))
    }

    #[inline(always)]
    pub unsafe fn container_internal_hash_of_T_const_3796_7a571(this: *const Self, key: *mut T) -> usize {
        HashElement::<HashEq_Hash<*mut T>, true, 0>::container_internal_call_T_const_580_1f193::<T>(
            &HashElement::<HashEq_Hash<*mut T>, true, 0>::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_hash_of_T_const_3796_a18ad<V: Copy>(this: *const Self, key: *mut V) -> usize {
        HashElement::<HashEq_Hash<*mut T>, true, 0>::container_internal_call_T_const_580_6fd07::<V>(
            &HashElement::<HashEq_Hash<*mut T>, true, 0>::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    container_internal_raw_hash_set_61e2b<
        FlatHashMapPolicy<*const AllocateOp, T>,
        HashEq_Hash<*const AllocateOp>,
        HashEq_Eq<*const AllocateOp>,
        ZoneAllocator<pair<*const AllocateOp, T>>,
    >
{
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
    pub unsafe fn erase_AllocateOp_ptr_ref(this: *mut Self, key: *const *const AllocateOp) -> usize {
        let it = Self::container_internal_find_T_3509_c3cd3(this, key);
        if it.unchecked_equals(Self::end::<map_slot_type<*const AllocateOp, T>>(this)) {
            return 0;
        }
        Self::erase::<map_slot_type<*const AllocateOp, T>>(this, it);
        1
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> container_internal_raw_hash_set_60269<FlatHashSetPolicy<*mut T>> {
    #[inline]
    pub unsafe fn erase_T(this: *mut Self, key: *const *mut T) -> usize {
        let it = Self::container_internal_find_T_3509_8cf2b(this, key);
        if it.unchecked_equals(Self::end::<*mut T>(this)) {
            return 0;
        }
        Self::container_internal_erase_iterator_9df0f::<*mut T>(this, it);
        1
    }

    /// The API of find() has one extension: the type of the key argument doesn't
    /// have to be key_type. This is so called heterogeneous key support.
    #[inline]
    pub unsafe fn container_internal_find_T_3509_8cf2b(
        this: *mut Self,
        key: *const *mut T,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<*mut T>, *mut T> {
        if Self::is_small(this) {
            return Self::container_internal_find_small_T_3669_0a761(this, key);
        }
        Self::container_internal_find_large_T_3676_88787(this, *key)
    }

    #[inline]
    pub unsafe fn container_internal_find_T_const_3522_6b451(
        this: *const Self,
        key: *const *mut T,
    ) -> container_internal_raw_hash_set_const_iterator_3b3d9<FlatHashSetPolicy<*mut T>, *mut T> {
        container_internal_raw_hash_set_const_iterator_3b3d9::<FlatHashSetPolicy<*mut T>, *mut T>::new(
            Self::container_internal_find_T_3509_8cf2b(this as *mut Self, key),
        )
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, key: *const *mut T) -> bool {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::container_internal_find_T_const_3522_6b451(this, key).unchecked_equals(Self::end_const::<*mut T>(this))
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_small_T_3669_0a761(
        this: *mut Self,
        key: *const *mut T,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<*mut T>, *mut T> {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot::<*mut T>(this);
                Self::container_internal_equal_to_T_T_const_3790_a89af(this, *key, a_2)
            }
        {
            Self::end::<*mut T>(this)
        } else {
            Self::single_iterator::<*mut T>(this)
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_large_T_3676_88787(
        this: *mut Self,
        key: *mut T,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<*mut T>, *mut T> {
        Self::prefetch_heap_block(this);
        let hash = Self::container_internal_hash_of_T_const_3796_c4c1b::<T, *mut T>(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<*mut T>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    );
                    if Self::container_internal_equal_to_T_T_const_3790_a89af(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<*mut T>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end::<*mut T>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn container_internal_equal_to_T_T_const_3790_a89af(
        this: *const Self,
        key: *mut T,
        slot: *mut *mut T,
    ) -> bool {
        hash_policy_traits::<FlatHashSetPolicy<*mut T>>::container_internal_apply_T_T_130_e3761::<T>(
            &mut {
                let mut v_1 = rt::room::<EqualElement<*mut T, HashEq_Eq<*mut T>, *mut T>>();
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<HashEq_Eq<*mut T>>(this);
                v_1
            },
            common_policy_traits::<FlatHashSetPolicy<*mut T>>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_hash_of_T_const_a3657(this: *const Self, slot: *mut *mut T) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<*mut T>>::container_internal_apply_HashElement_Hash_1_0_ref_T_130_c985d(
            &mut HashElement::<HashEq_Hash<*mut T>, true, 0>::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<HashEq_Hash<*mut T>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicy<*mut T>>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline]
    pub unsafe fn container_internal_GetAllocPolicy_3762b() -> *const AllocPolicy {
        AllocPolicy::GetNormalRef_8_8_8_8()
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> container_internal_raw_hash_set_60269<FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>> {
    #[inline]
    pub unsafe fn container_internal_extract_const_iterator_b0261(
        ret: *mut node_handle<
            FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>,
            allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        >,
        this: *mut Self,
        position: container_internal_raw_hash_set_const_iterator_3b3d9<
            FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>,
            map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
        >,
    ) where
        node_handle<
            FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>,
            allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        >: rt::Destroy,
    {
        container_internal_raw_hash_set_iterator_4711d::<
            FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>,
            map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
        >::assert_is_full(&raw const position.inner_, c"extract()".as_ptr());
        let alloc_ =
            allocator::<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>::new::<i8>(*Self::char_alloc_ref(this));
        CommonAccess::Transfer::<T>(ret, alloc_, position.slot());
        let _node = rt::guard(ret);
        Self::erase_meta_only::<map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>>(this, position);
        core::mem::forget(_node);
    }

    #[inline]
    pub unsafe fn extract_i32_ref(
        ret: *mut node_handle<
            FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>,
            allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        >,
        this: *mut Self,
        key: *const i32,
    ) where
        node_handle<
            FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>,
            allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        >: rt::Destroy,
    {
        let it = Self::find_i32_ref(this, key);
        if it.unchecked_equals(Self::end::<map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>>(this)) {
            *ret = node_handle::<
                FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>,
                allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
            >::new();
        } else {
            Self::container_internal_extract_const_iterator_b0261(
                ret,
                this,
                container_internal_raw_hash_set_const_iterator_3b3d9::<
                    FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>,
                    map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
                >::new(it),
            );
        }
    }

    #[inline]
    pub unsafe fn construct_map_slot_type_i32_GapMoveTargets_ptr(
        this: *mut Self,
        slot: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_39ed7<*const i32>,
        args_4: *mut __Cr_tuple_ae173,
    ) {
        let mut alloc_ =
            allocator::<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>>::construct_allocator_pair_const_i32_GapMoveTargets_ptr(&raw mut alloc_, slot, args, args_3, args_4);
    }

    #[inline]
    pub unsafe fn container_internal_destroy_map_slot_type_i32_GapMoveTargets_ptr_62307(
        this: *mut Self,
        slot: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
    ) {
        let mut alloc_ =
            allocator::<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>>::destroy_allocator_pair_const_i32_GapMoveTargets_ptr(&raw mut alloc_, slot);
    }

    #[inline]
    pub unsafe fn container_internal_transfer_map_slot_type_i32_GapMoveTargets_ptr_map_slot_t_c531f(
        this: *mut Self,
        to: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
        from: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
    ) {
        let mut alloc_ =
            allocator::<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>>::transfer_allocator_pair_const_i32_GapMoveTargets_ptr(&raw mut alloc_, to, from);
    }

    #[inline]
    pub unsafe fn emplace_at_map_slot_type_i32_GapMoveTargets_ptr(
        this: *mut Self,
        slot: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_39ed7<*const i32>,
        args_4: *mut __Cr_tuple_ae173,
    ) {
        Self::construct_map_slot_type_i32_GapMoveTargets_ptr(this, slot, args, args_3, args_4);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> container_internal_raw_hash_set_60269<FlatHashMapPolicy<*const T, U>> {
    #[inline]
    pub unsafe fn container_internal_find_T_3509_5b999(
        this: *mut Self,
        key: *const *const T,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy<*const T, U>, map_slot_type<*const T, U>>
    {
        if Self::is_small(this) {
            return Self::container_internal_find_small_T_3669_a133d(this, key);
        }
        Self::container_internal_find_large_T_3676_c1c5b(this, *key)
    }

    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_3650_926a9(
        this: *mut Self,
        slot: *mut map_slot_type<*const T, U>,
        args: *mut *const T,
        args_3: *mut U,
    ) {
        let mut alloc_ = allocator::<pair<*const T, U>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<*const T, U>>::container_internal_construct_T_T_T_T_52_34e85(
            &raw mut alloc_,
            slot,
            args,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn container_internal_transfer_T_T_e6c2b(
        this: *mut Self,
        to: *mut map_slot_type<*const T, U>,
        from: *mut map_slot_type<*const T, U>,
    ) {
        let mut alloc_ = allocator::<pair<*const T, U>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<*const T, U>>::container_internal_transfer_T_T_T_76_72f81(
            &raw mut alloc_,
            to,
            from,
        );
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_small_T_3669_a133d(
        this: *mut Self,
        key: *const *const T,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy<*const T, U>, map_slot_type<*const T, U>>
    {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot::<map_slot_type<*const T, U>>(this);
                Self::container_internal_equal_to_T_T_const_3790_eac07(this, *key, a_2)
            }
        {
            Self::end::<map_slot_type<*const T, U>>(this)
        } else {
            Self::single_iterator::<map_slot_type<*const T, U>>(this)
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_large_T_3676_c1c5b(
        this: *mut Self,
        key: *const T,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy<*const T, U>, map_slot_type<*const T, U>>
    {
        Self::prefetch_heap_block(this);
        let hash = Self::container_internal_hash_of_T_const_3796_c7cc5::<T>(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<map_slot_type<*const T, U>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    );
                    if Self::container_internal_equal_to_T_T_const_3790_eac07(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<map_slot_type<*const T, U>>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end::<map_slot_type<*const T, U>>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn container_internal_equal_to_T_T_const_3790_eac07(
        this: *const Self,
        key: *const T,
        slot: *mut map_slot_type<*const T, U>,
    ) -> bool {
        hash_policy_traits::<FlatHashMapPolicy<*const T, U>>::container_internal_apply_T_T_130_6cb1b(
            &mut {
                let mut v_1 = rt::room::<EqualElement<*const T, HashEq_Eq<*const T>, *const T>>();
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<HashEq_Eq<*const T>>(this);
                v_1
            },
            common_policy_traits::<FlatHashMapPolicy<*const T, U>>::container_internal_element_T_85_aed8b(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_equal_to_T_T_const_3790_a8c05(
        this: *const Self,
        key: *mut T,
        slot: *mut map_slot_type<*const T, U>,
    ) -> bool {
        hash_policy_traits::<FlatHashMapPolicy<*const T, U>>::container_internal_apply_T_T_130_90293(
            &mut {
                let mut v_1 = rt::room::<EqualElement<*mut T, HashEq_Eq<*const T>, *mut T>>();
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<HashEq_Eq<*const T>>(this);
                v_1
            },
            common_policy_traits::<FlatHashMapPolicy<*const T, U>>::container_internal_element_T_85_aed8b(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_hash_of_T_const_9c1c9(
        this: *const Self,
        slot: *mut map_slot_type<*const T, U>,
    ) -> usize {
        hash_policy_traits::<FlatHashMapPolicy<*const T, U>>::container_internal_apply_HashElement_Hash_1_0_ref_T_130_a234f(&mut HashElement::<HashEq_Hash<*const T>, true, 0>::container_internal_new_T_usize_0268f(*Self::hash_ref_const::<HashEq_Hash<*const T>>(this), (*Self::common_const(this)).seed().seed()), common_policy_traits::<FlatHashMapPolicy<*const T, U>>::container_internal_element_T_85_aed8b(slot))
    }

    #[inline]
    pub unsafe fn container_internal_emplace_at_T_T_T_4063_3d0a9(
        this: *mut Self,
        slot: *mut map_slot_type<*const T, U>,
        args: *mut *const T,
        args_3: *mut U,
    ) {
        Self::container_internal_construct_T_T_T_3650_926a9(this, slot, args, args_3);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    container_internal_raw_hash_set_61e2b<
        FlatHashMapPolicy<*const T, U>,
        HashEq_Hash<*const T>,
        HashEq_Eq<*const T>,
        ZoneAllocator<pair<*const T, U>>,
    >
{
    #[inline]
    pub unsafe fn container_internal_find_T_3509_c3cd3(
        this: *mut Self,
        key: *const *const T,
    ) -> container_internal_raw_hash_set_iterator_992f5<
        FlatHashMapPolicy<*const T, U>,
        HashEq_Hash<*const T>,
        HashEq_Eq<*const T>,
        ZoneAllocator<pair<*const T, U>>,
        map_slot_type<*const T, U>,
    > {
        if Self::is_small(this) {
            return Self::container_internal_find_small_T_3669_49bd5(this, key);
        }
        Self::container_internal_find_large_T_3676_d8e79(this, *key)
    }

    #[inline]
    pub unsafe fn container_internal_find_T_const_3522_352d9(
        this: *const Self,
        key: *const *const T,
    ) -> container_internal_raw_hash_set_const_iterator_a3d47<
        FlatHashMapPolicy<*const T, U>,
        HashEq_Hash<*const T>,
        HashEq_Eq<*const T>,
        ZoneAllocator<pair<*const T, U>>,
        map_slot_type<*const T, U>,
    > {
        container_internal_raw_hash_set_const_iterator_a3d47::<
            FlatHashMapPolicy<*const T, U>,
            HashEq_Hash<*const T>,
            HashEq_Eq<*const T>,
            ZoneAllocator<pair<*const T, U>>,
            map_slot_type<*const T, U>,
        >::new(Self::container_internal_find_T_3509_c3cd3(this as *mut Self, key))
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_small_T_3669_49bd5(
        this: *mut Self,
        key: *const *const T,
    ) -> container_internal_raw_hash_set_iterator_992f5<
        FlatHashMapPolicy<*const T, U>,
        HashEq_Hash<*const T>,
        HashEq_Eq<*const T>,
        ZoneAllocator<pair<*const T, U>>,
        map_slot_type<*const T, U>,
    > {
        if Self::empty_when_small(this)
            || !Self::container_internal_equal_to_T_T_const_3790_f9e6b(
                this,
                *key,
                Self::single_slot::<map_slot_type<*const T, U>>(this),
            )
        {
            Self::end::<map_slot_type<*const T, U>>(this)
        } else {
            Self::single_iterator::<map_slot_type<*const T, U>>(this)
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_large_T_3676_d8e79(
        this: *mut Self,
        key: *const T,
    ) -> container_internal_raw_hash_set_iterator_992f5<
        FlatHashMapPolicy<*const T, U>,
        HashEq_Hash<*const T>,
        HashEq_Eq<*const T>,
        ZoneAllocator<pair<*const T, U>>,
        map_slot_type<*const T, U>,
    > {
        Self::prefetch_heap_block(this);
        let hash = Self::container_internal_hash_of_T_const_3796_81a8f(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<map_slot_type<*const T, U>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    );
                    if Self::container_internal_equal_to_T_T_const_3790_f9e6b(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<map_slot_type<*const T, U>>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end::<map_slot_type<*const T, U>>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn container_internal_equal_to_T_T_const_3790_f9e6b(
        this: *const Self,
        key: *const T,
        slot: *mut map_slot_type<*const T, U>,
    ) -> bool {
        hash_policy_traits::<FlatHashMapPolicy<*const T, U>>::container_internal_apply_T_T_130_6cb1b(
            &mut {
                let mut v_1 = rt::room::<EqualElement<*const T, HashEq_Eq<*const T>, *const T>>();
                v_1.rhs = key;
                _ = *Self::eq_ref_const(this);
                v_1
            },
            common_policy_traits::<FlatHashMapPolicy<*const T, U>>::container_internal_element_T_85_aed8b(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_hash_of_T_const_3796_81a8f(this: *const Self, key: *const T) -> usize {
        HashElement::<HashEq_Hash<*const T>, true, 0>::container_internal_call_T_const_580_00277(
            &HashElement::<HashEq_Hash<*const T>, true, 0>::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_hash_of_T_const_59ff5(
        this: *const Self,
        slot: *mut map_slot_type<*const T, U>,
    ) -> usize {
        hash_policy_traits::<FlatHashMapPolicy<*const T, U>>::container_internal_apply_HashElement_Hash_1_0_ref_T_130_a234f(&mut HashElement::<HashEq_Hash<*const T>, true, 0>::container_internal_new_T_usize_0268f(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()), common_policy_traits::<FlatHashMapPolicy<*const T, U>>::container_internal_element_T_85_aed8b(slot))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> container_internal_raw_hash_set_60269<FlatHashMapPolicy<i32, T>> {
    #[inline]
    pub unsafe fn find_i32_ref(
        this: *mut Self,
        key: *const i32,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy<i32, T>, map_slot_type<i32, T>> {
        if Self::is_small(this) {
            return Self::find_small_i32_ref(this, key);
        }
        Self::find_large_i32(this, *key)
    }

    #[inline(always)]
    pub unsafe fn find_small_i32_ref(
        this: *mut Self,
        key: *const i32,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy<i32, T>, map_slot_type<i32, T>> {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot::<map_slot_type<i32, T>>(this);
                Self::equal_to_i32_ref(this, *key, a_2)
            }
        {
            Self::end::<map_slot_type<i32, T>>(this)
        } else {
            Self::single_iterator::<map_slot_type<i32, T>>(this)
        }
    }

    #[inline]
    pub unsafe fn find_large_i32(
        this: *mut Self,
        key: i32,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy<i32, T>, map_slot_type<i32, T>> {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_i32_ref(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<map_slot_type<i32, T>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    );
                    if Self::equal_to_i32_ref(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<map_slot_type<i32, T>>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end::<map_slot_type<i32, T>>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn equal_to_i32_ref(this: *const Self, key: i32, slot: *mut map_slot_type<i32, T>) -> bool {
        hash_policy_traits::<FlatHashMapPolicy<i32, T>>::apply_EqualElement_i32_equal_to_i32_ref(
            &mut {
                let mut v_1 = rt::room!(EqualElement_i32_equal_to_i32);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<__Cr_equal_to_7c429<i32>>(this);
                v_1
            },
            common_policy_traits::<FlatHashMapPolicy<i32, T>>::container_internal_element_T_85_aed8b(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_hash_of_T_const_a7a13(
        this: *const Self,
        slot: *mut map_slot_type<i32, T>,
    ) -> usize {
        hash_policy_traits::<FlatHashMapPolicy<i32, T>>::apply_HashElement_Hash_i32_1_0_ref(
            &mut HashElement_Hash_i32_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash<i32>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashMapPolicy<i32, T>>::container_internal_element_T_85_aed8b(slot),
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> container_internal_raw_hash_set_60269<FlatHashMapPolicy<*mut T, U>> {
    #[inline]
    pub unsafe fn container_internal_find_T_3509_5921d(
        this: *mut Self,
        key: *const *mut T,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy<*mut T, U>, map_slot_type<*mut T, U>> {
        if Self::is_small(this) {
            return Self::container_internal_find_small_T_3669_f4497(this, key);
        }
        Self::container_internal_find_large_T_3676_aca15(this, *key)
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_small_T_3669_f4497(
        this: *mut Self,
        key: *const *mut T,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy<*mut T, U>, map_slot_type<*mut T, U>> {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot::<map_slot_type<*mut T, U>>(this);
                Self::container_internal_equal_to_T_T_const_3790_5bf5b(this, *key, a_2)
            }
        {
            Self::end::<map_slot_type<*mut T, U>>(this)
        } else {
            Self::single_iterator::<map_slot_type<*mut T, U>>(this)
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_large_T_3676_aca15(
        this: *mut Self,
        key: *mut T,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy<*mut T, U>, map_slot_type<*mut T, U>> {
        Self::prefetch_heap_block(this);
        let hash = Self::container_internal_hash_of_T_const_3796_c4c1b::<T, *mut T>(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<map_slot_type<*mut T, U>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    );
                    if Self::container_internal_equal_to_T_T_const_3790_5bf5b(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<map_slot_type<*mut T, U>>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end::<map_slot_type<*mut T, U>>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn container_internal_equal_to_T_T_const_3790_5bf5b(
        this: *const Self,
        key: *mut T,
        slot: *mut map_slot_type<*mut T, U>,
    ) -> bool {
        hash_policy_traits::<FlatHashMapPolicy<*mut T, U>>::container_internal_apply_T_T_130_9522d::<T>(
            &mut {
                let mut v_1 = rt::room::<EqualElement<*mut T, HashEq_Eq<*mut T>, *mut T>>();
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<HashEq_Eq<*mut T>>(this);
                v_1
            },
            common_policy_traits::<FlatHashMapPolicy<*mut T, U>>::container_internal_element_T_85_aed8b(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_hash_of_T_const_3fc6f(
        this: *const Self,
        slot: *mut map_slot_type<*mut T, U>,
    ) -> usize {
        hash_policy_traits::<FlatHashMapPolicy<*mut T, U>>::container_internal_apply_HashElement_Hash_1_0_ref_T_130_a5fc7(&mut HashElement::<HashEq_Hash<*mut T>, true, 0>::container_internal_new_T_usize_0268f(*Self::hash_ref_const::<HashEq_Hash<*mut T>>(this), (*Self::common_const(this)).seed().seed()), common_policy_traits::<FlatHashMapPolicy<*mut T, U>>::container_internal_element_T_85_aed8b(slot))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> container_internal_raw_hash_set_60269<FlatHashMapPolicy<u32, T>> {
    #[inline]
    pub unsafe fn find_u32_ref(
        this: *mut Self,
        key: *const u32,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy<u32, T>, map_slot_type<u32, T>> {
        if Self::is_small(this) {
            return Self::find_small_u32_ref(this, key);
        }
        Self::find_large_u32(this, *key)
    }

    #[inline(always)]
    pub unsafe fn find_small_u32_ref(
        this: *mut Self,
        key: *const u32,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy<u32, T>, map_slot_type<u32, T>> {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot::<map_slot_type<u32, T>>(this);
                Self::equal_to_u32_ref(this, *key, a_2)
            }
        {
            Self::end::<map_slot_type<u32, T>>(this)
        } else {
            Self::single_iterator::<map_slot_type<u32, T>>(this)
        }
    }

    #[inline]
    pub unsafe fn find_large_u32(
        this: *mut Self,
        key: u32,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy<u32, T>, map_slot_type<u32, T>> {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_u32_ref(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<map_slot_type<u32, T>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    );
                    if Self::equal_to_u32_ref(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<map_slot_type<u32, T>>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end::<map_slot_type<u32, T>>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn equal_to_u32_ref(this: *const Self, key: u32, slot: *mut map_slot_type<u32, T>) -> bool {
        hash_policy_traits::<FlatHashMapPolicy<u32, T>>::apply_EqualElement_u32_equal_to_u32_ref(
            &mut {
                let mut v_1 = rt::room!(EqualElement_u32_equal_to_u32);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<__Cr_equal_to_7c429<u32>>(this);
                v_1
            },
            common_policy_traits::<FlatHashMapPolicy<u32, T>>::container_internal_element_T_85_aed8b(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_hash_of_T_const_d7053(
        this: *const Self,
        slot: *mut map_slot_type<u32, T>,
    ) -> usize {
        hash_policy_traits::<FlatHashMapPolicy<u32, T>>::apply_HashElement_Hash_u32_1_0_ref(
            &mut HashElement_Hash_u32_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash<u32>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashMapPolicy<u32, T>>::container_internal_element_T_85_aed8b(slot),
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> container_internal_raw_hash_set_60269<FlatHashMapPolicy<usize, T>> {
    #[inline]
    pub unsafe fn find_usize_ref(
        this: *mut Self,
        key: *const usize,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy<usize, T>, map_slot_type<usize, T>> {
        if Self::is_small(this) {
            return Self::find_small_usize_ref(this, key);
        }
        Self::find_large_usize(this, *key)
    }

    #[inline(always)]
    pub unsafe fn find_small_usize_ref(
        this: *mut Self,
        key: *const usize,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy<usize, T>, map_slot_type<usize, T>> {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot::<map_slot_type<usize, T>>(this);
                Self::equal_to_usize_ref(this, *key, a_2)
            }
        {
            Self::end::<map_slot_type<usize, T>>(this)
        } else {
            Self::single_iterator::<map_slot_type<usize, T>>(this)
        }
    }

    #[inline]
    pub unsafe fn find_large_usize(
        this: *mut Self,
        key: usize,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy<usize, T>, map_slot_type<usize, T>> {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_usize_ref(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<map_slot_type<usize, T>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    );
                    if Self::equal_to_usize_ref(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<map_slot_type<usize, T>>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end::<map_slot_type<usize, T>>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn equal_to_usize_ref(this: *const Self, key: usize, slot: *mut map_slot_type<usize, T>) -> bool {
        hash_policy_traits::<FlatHashMapPolicy<usize, T>>::apply_EqualElement_usize_equal_to_usize_ref(
            &mut {
                let mut v_1 = rt::room!(EqualElement_usize_equal_to_usize);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<__Cr_equal_to_7c429<usize>>(this);
                v_1
            },
            common_policy_traits::<FlatHashMapPolicy<usize, T>>::container_internal_element_T_85_aed8b(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_usize_ref(this: *const Self, key: usize) -> usize {
        HashElement_Hash_usize_1_0::call_usize(
            &HashElement_Hash_usize_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash<usize>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_hash_of_T_const_7e8ed(
        this: *const Self,
        slot: *mut map_slot_type<usize, T>,
    ) -> usize {
        hash_policy_traits::<FlatHashMapPolicy<usize, T>>::apply_HashElement_Hash_usize_1_0_ref(
            &mut HashElement_Hash_usize_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash<usize>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashMapPolicy<usize, T>>::container_internal_element_T_85_aed8b(slot),
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    container_internal_raw_hash_set_60269<FlatHashMapPolicy<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>>
{
    #[inline]
    pub unsafe fn find_mutrtcvoid_ref(
        this: *mut Self,
        key: *const *mut rt::c_void,
    ) -> container_internal_raw_hash_set_iterator_4711d<
        FlatHashMapPolicy<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>,
        map_slot_type<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>,
    > {
        if Self::is_small(this) {
            return Self::find_small_mutrtcvoid_ref(this, key);
        }
        Self::find_large_mutrtcvoid(this, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn construct_Isolate_ptr_ref(
        this: *mut Self,
        slot: *mut map_slot_type<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>,
        args: *const *mut Isolate,
        args_3: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) {
        let mut alloc_ =
            allocator::<pair<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>>::construct_Isolate_ptr_ref(&raw mut alloc_, slot, args, args_3);
    }

    #[inline(always)]
    pub unsafe fn find_small_mutrtcvoid_ref(
        this: *mut Self,
        key: *const *mut rt::c_void,
    ) -> container_internal_raw_hash_set_iterator_4711d<
        FlatHashMapPolicy<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>,
        map_slot_type<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>,
    > {
        if Self::empty_when_small(this)
            || !Self::equal_to_mutrtcvoid_ref(
                this,
                key,
                Self::single_slot::<map_slot_type<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>>(this),
            )
        {
            Self::end::<map_slot_type<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>>(this)
        } else {
            Self::single_iterator::<map_slot_type<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>>(this)
        }
    }

    #[inline]
    pub unsafe fn find_large_mutrtcvoid(
        this: *mut Self,
        key: *mut rt::c_void,
    ) -> container_internal_raw_hash_set_iterator_4711d<
        FlatHashMapPolicy<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>,
        map_slot_type<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>,
    > {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_mutrtcvoid_ref(this, &raw const key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<map_slot_type<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    );
                    if Self::equal_to_mutrtcvoid_ref(this, &raw const key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<map_slot_type<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end::<map_slot_type<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn equal_to_mutrtcvoid_ref(
        this: *const Self,
        key: *const *mut rt::c_void,
        slot: *mut map_slot_type<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>,
    ) -> bool {
        hash_policy_traits::<FlatHashMapPolicy<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>>::apply_EqualElement_mutrtcvoid_Eq_ref(&mut {
            let mut v_1 = rt::room!(EqualElement_mutrtcvoid_Eq);
            v_1.rhs = std::ptr::null_mut::<rt::c_void>();
            _ = *Self::eq_ref_const::<HashEq_Eq<*mut Isolate>>(this);
            v_1
        }, common_policy_traits::<FlatHashMapPolicy<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>>::container_internal_element_T_85_aed8b(slot))
    }

    #[inline(always)]
    pub unsafe fn hash_of_mutrtcvoid_ref(this: *const Self, key: *const *mut rt::c_void) -> usize {
        container_internal_HashElement_Hash_1_0_bc3d7::call_mutrtcvoid(
            &container_internal_HashElement_Hash_1_0_bc3d7::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<HashEq_Hash<*mut Isolate>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline]
    pub unsafe fn emplace_at_Isolate_ptr_ref(
        this: *mut Self,
        slot: *mut map_slot_type<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>,
        args: *const *mut Isolate,
        args_3: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) {
        Self::construct_Isolate_ptr_ref(this, slot, args, args_3);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn container_internal_GetAllocPolicy_3c96b() -> *const AllocPolicy {
        AllocPolicy::GetNormalRef_32_8_8_32()
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    container_internal_raw_hash_set_61e2b<
        FlatHashMapPolicy<*mut T, U>,
        HashEq_Hash<*mut T>,
        HashEq_Eq<*mut T>,
        ZoneAllocator<pair<*mut T, U>>,
    >
{
    #[inline]
    pub unsafe fn container_internal_find_T_3509_929b7(
        this: *mut Self,
        key: *const *mut T,
    ) -> container_internal_raw_hash_set_iterator_992f5<
        FlatHashMapPolicy<*mut T, U>,
        HashEq_Hash<*mut T>,
        HashEq_Eq<*mut T>,
        ZoneAllocator<pair<*mut T, U>>,
        map_slot_type<*mut T, U>,
    > {
        if Self::is_small(this) {
            return Self::container_internal_find_small_T_3669_7f9df::<T>(this, key);
        }
        Self::container_internal_find_large_T_3676_6c5c7(this, *key)
    }

    #[inline]
    pub unsafe fn container_internal_find_T_const_3522_104d1(
        this: *const Self,
        key: *const *mut T,
    ) -> container_internal_raw_hash_set_const_iterator_a3d47<
        FlatHashMapPolicy<*mut T, U>,
        HashEq_Hash<*mut T>,
        HashEq_Eq<*mut T>,
        ZoneAllocator<pair<*mut T, U>>,
        map_slot_type<*mut T, U>,
    > {
        container_internal_raw_hash_set_const_iterator_a3d47::<
            FlatHashMapPolicy<*mut T, U>,
            HashEq_Hash<*mut T>,
            HashEq_Eq<*mut T>,
            ZoneAllocator<pair<*mut T, U>>,
            map_slot_type<*mut T, U>,
        >::new(Self::container_internal_find_T_3509_929b7(this as *mut Self, key))
    }

    #[inline]
    pub unsafe fn container_internal_contains_T_const_3528_22b05(this: *const Self, key: *const *mut T) -> bool {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::container_internal_find_T_const_3522_104d1(this, key)
            .unchecked_equals(Self::end_const::<map_slot_type<*mut T, U>>(this))
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_small_T_3669_7f9df<V: Copy>(
        this: *mut Self,
        key: *const *mut V,
    ) -> container_internal_raw_hash_set_iterator_992f5<
        FlatHashMapPolicy<*mut T, U>,
        HashEq_Hash<*mut T>,
        HashEq_Eq<*mut T>,
        ZoneAllocator<pair<*mut T, U>>,
        map_slot_type<*mut T, U>,
    > {
        if Self::empty_when_small(this)
            || !Self::container_internal_equal_to_T_T_const_3790_6eb1f::<V>(
                this,
                *key,
                Self::single_slot::<map_slot_type<*mut T, U>>(this),
            )
        {
            Self::end::<map_slot_type<*mut T, U>>(this)
        } else {
            Self::single_iterator::<map_slot_type<*mut T, U>>(this)
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_large_T_3676_6c5c7(
        this: *mut Self,
        key: *mut T,
    ) -> container_internal_raw_hash_set_iterator_992f5<
        FlatHashMapPolicy<*mut T, U>,
        HashEq_Hash<*mut T>,
        HashEq_Eq<*mut T>,
        ZoneAllocator<pair<*mut T, U>>,
        map_slot_type<*mut T, U>,
    > {
        Self::prefetch_heap_block(this);
        let hash = Self::container_internal_hash_of_T_const_3796_7a571(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<map_slot_type<*mut T, U>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    );
                    if Self::container_internal_equal_to_T_T_const_3790_6eb1f::<T>(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<map_slot_type<*mut T, U>>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end::<map_slot_type<*mut T, U>>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn container_internal_equal_to_T_T_const_3790_6eb1f<V: Copy>(
        this: *const Self,
        key: *mut V,
        slot: *mut map_slot_type<*mut T, U>,
    ) -> bool {
        hash_policy_traits::<FlatHashMapPolicy<*mut T, U>>::container_internal_apply_T_T_130_9522d::<V>(
            &mut {
                let mut v_1 = rt::room::<EqualElement<*mut V, HashEq_Eq<*mut T>, *mut V>>();
                v_1.rhs = key;
                _ = *Self::eq_ref_const(this);
                v_1
            },
            common_policy_traits::<FlatHashMapPolicy<*mut T, U>>::container_internal_element_T_85_aed8b(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_hash_of_T_const_23913(
        this: *const Self,
        slot: *mut map_slot_type<*mut T, U>,
    ) -> usize {
        hash_policy_traits::<FlatHashMapPolicy<*mut T, U>>::container_internal_apply_HashElement_Hash_1_0_ref_T_130_a5fc7(&mut HashElement::<HashEq_Hash<*mut T>, true, 0>::container_internal_new_T_usize_0268f(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()), common_policy_traits::<FlatHashMapPolicy<*mut T, U>>::container_internal_element_T_85_aed8b(slot))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    container_internal_raw_hash_set_61e2b<
        FlatHashMapPolicy<OpIndex, T>,
        Hash<OpIndex>,
        __Cr_equal_to_7c429<OpIndex>,
        ZoneAllocator<pair<OpIndex, T>>,
    >
{
    #[inline]
    pub unsafe fn find_OpIndex_ref_3509(
        this: *mut Self,
        key: *const OpIndex,
    ) -> container_internal_raw_hash_set_iterator_992f5<
        FlatHashMapPolicy<OpIndex, T>,
        Hash<OpIndex>,
        __Cr_equal_to_7c429<OpIndex>,
        ZoneAllocator<pair<OpIndex, T>>,
        map_slot_type<OpIndex, T>,
    > {
        if Self::is_small(this) {
            return Self::find_small_OpIndex_ref(this, key);
        }
        Self::find_large_OpIndex(this, *key)
    }

    #[inline]
    pub unsafe fn find_OpIndex_ref_const_3522(
        this: *const Self,
        key: *const OpIndex,
    ) -> container_internal_raw_hash_set_const_iterator_a3d47<
        FlatHashMapPolicy<OpIndex, T>,
        Hash<OpIndex>,
        __Cr_equal_to_7c429<OpIndex>,
        ZoneAllocator<pair<OpIndex, T>>,
        map_slot_type<OpIndex, T>,
    > {
        container_internal_raw_hash_set_const_iterator_a3d47::<
            FlatHashMapPolicy<OpIndex, T>,
            Hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
            ZoneAllocator<pair<OpIndex, T>>,
            map_slot_type<OpIndex, T>,
        >::new(Self::find_OpIndex_ref_3509(this as *mut Self, key))
    }

    #[inline(always)]
    pub unsafe fn find_small_OpIndex_ref(
        this: *mut Self,
        key: *const OpIndex,
    ) -> container_internal_raw_hash_set_iterator_992f5<
        FlatHashMapPolicy<OpIndex, T>,
        Hash<OpIndex>,
        __Cr_equal_to_7c429<OpIndex>,
        ZoneAllocator<pair<OpIndex, T>>,
        map_slot_type<OpIndex, T>,
    > {
        if Self::empty_when_small(this)
            || !Self::equal_to_OpIndex_ref(this, *key, Self::single_slot::<map_slot_type<OpIndex, T>>(this))
        {
            Self::end::<map_slot_type<OpIndex, T>>(this)
        } else {
            Self::single_iterator::<map_slot_type<OpIndex, T>>(this)
        }
    }

    #[inline]
    pub unsafe fn find_large_OpIndex(
        this: *mut Self,
        key: OpIndex,
    ) -> container_internal_raw_hash_set_iterator_992f5<
        FlatHashMapPolicy<OpIndex, T>,
        Hash<OpIndex>,
        __Cr_equal_to_7c429<OpIndex>,
        ZoneAllocator<pair<OpIndex, T>>,
        map_slot_type<OpIndex, T>,
    > {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_OpIndex_ref(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<map_slot_type<OpIndex, T>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    );
                    if Self::equal_to_OpIndex_ref(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<map_slot_type<OpIndex, T>>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end::<map_slot_type<OpIndex, T>>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn equal_to_OpIndex_ref(this: *const Self, key: OpIndex, slot: *mut map_slot_type<OpIndex, T>) -> bool {
        hash_policy_traits::<FlatHashMapPolicy<OpIndex, T>>::apply_EqualElement_OpIndex_equal_to_OpIndex_ref(
            &mut {
                let mut v_1 = rt::room!(EqualElement_OpIndex_equal_to_OpIndex);
                v_1.rhs = key;
                _ = *Self::eq_ref_const(this);
                v_1
            },
            common_policy_traits::<FlatHashMapPolicy<OpIndex, T>>::container_internal_element_T_85_aed8b(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_OpIndex_ref(this: *const Self, key: OpIndex) -> usize {
        HashElement_Hash_OpIndex_1_0::call_OpIndex(
            &HashElement_Hash_OpIndex_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_hash_of_T_const_78805(
        this: *const Self,
        slot: *mut map_slot_type<OpIndex, T>,
    ) -> usize {
        hash_policy_traits::<FlatHashMapPolicy<OpIndex, T>>::apply_HashElement_Hash_OpIndex_1_0_ref(
            &mut HashElement_Hash_OpIndex_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashMapPolicy<OpIndex, T>>::container_internal_element_T_85_aed8b(slot),
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> container_internal_raw_hash_set_60269<FlatHashSetPolicy<*const T>> {
    #[inline]
    pub unsafe fn container_internal_find_T_3509_115fd(
        this: *mut Self,
        key: *const *const T,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<*const T>, *const T> {
        if Self::is_small(this) {
            return Self::container_internal_find_small_T_3669_a0469(this, key);
        }
        Self::container_internal_find_large_T_3676_992b9(this, *key)
    }

    #[inline]
    pub unsafe fn container_internal_find_T_3509_8d6e1(
        this: *mut Self,
        key: *const *mut T,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<*const T>, *const T> {
        if Self::is_small(this) {
            return Self::container_internal_find_small_T_3669_c732d(this, key);
        }
        Self::container_internal_find_large_T_3676_4b121(this, *key)
    }

    #[inline]
    pub unsafe fn container_internal_find_T_const_3522_c943d(
        this: *const Self,
        key: *const *const T,
    ) -> container_internal_raw_hash_set_const_iterator_3b3d9<FlatHashSetPolicy<*const T>, *const T> {
        container_internal_raw_hash_set_const_iterator_3b3d9::<FlatHashSetPolicy<*const T>, *const T>::new(
            Self::container_internal_find_T_3509_115fd(this as *mut Self, key),
        )
    }

    #[inline]
    pub unsafe fn container_internal_construct_T_T_3650_f19c3(this: *mut Self, slot: *mut *const T, args: *mut T) {
        let mut alloc_ = allocator::<*const T>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<*const T>>::container_internal_construct_T_T_T_52_5e711(
            &raw mut alloc_,
            slot,
            args,
        );
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_small_T_3669_a0469(
        this: *mut Self,
        key: *const *const T,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<*const T>, *const T> {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot::<*const T>(this);
                Self::container_internal_equal_to_T_T_const_3790_126b3(this, *key, a_2)
            }
        {
            Self::end::<*const T>(this)
        } else {
            Self::single_iterator::<*const T>(this)
        }
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_small_T_3669_c732d(
        this: *mut Self,
        key: *const *mut T,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<*const T>, *const T> {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot::<*const T>(this);
                Self::container_internal_equal_to_T_T_const_3790_cf8cd(this, *key, a_2)
            }
        {
            Self::end::<*const T>(this)
        } else {
            Self::single_iterator::<*const T>(this)
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_large_T_3676_992b9(
        this: *mut Self,
        key: *const T,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<*const T>, *const T> {
        Self::prefetch_heap_block(this);
        let hash = Self::container_internal_hash_of_T_const_3796_c7cc5::<T>(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<*const T>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    );
                    if Self::container_internal_equal_to_T_T_const_3790_126b3(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<*const T>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end::<*const T>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_large_T_3676_4b121(
        this: *mut Self,
        key: *mut T,
    ) -> container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<*const T>, *const T> {
        Self::prefetch_heap_block(this);
        let hash = Self::container_internal_hash_of_T_const_3796_c4c1b::<T, *const T>(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<*const T>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    );
                    if Self::container_internal_equal_to_T_T_const_3790_cf8cd(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<*const T>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end::<*const T>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn container_internal_equal_to_T_T_const_3790_126b3(
        this: *const Self,
        key: *const T,
        slot: *mut *const T,
    ) -> bool {
        hash_policy_traits::<FlatHashSetPolicy<*const T>>::container_internal_apply_T_T_130_c9657(
            &mut {
                let mut v_1 = rt::room::<EqualElement<*const T, HashEq_Eq<*const T>, *const T>>();
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<HashEq_Eq<*const T>>(this);
                v_1
            },
            common_policy_traits::<FlatHashSetPolicy<*const T>>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_equal_to_T_T_const_3790_cf8cd(
        this: *const Self,
        key: *mut T,
        slot: *mut *const T,
    ) -> bool {
        hash_policy_traits::<FlatHashSetPolicy<*const T>>::container_internal_apply_T_T_130_218a7(
            &mut {
                let mut v_1 = rt::room::<EqualElement<*mut T, HashEq_Eq<*const T>, *mut T>>();
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<HashEq_Eq<*const T>>(this);
                v_1
            },
            common_policy_traits::<FlatHashSetPolicy<*const T>>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_hash_of_T_const_5054d(this: *const Self, slot: *mut *const T) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<*const T>>::container_internal_apply_HashElement_Hash_1_0_ref_T_130_67ee9(
            &mut HashElement::<HashEq_Hash<*const T>, true, 0>::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<HashEq_Hash<*const T>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicy<*const T>>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline]
    pub unsafe fn container_internal_emplace_at_T_T_4063_318f5(this: *mut Self, slot: *mut *const T, args: *mut T) {
        Self::container_internal_construct_T_T_3650_f19c3(this, slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    container_internal_raw_hash_set_61e2b<
        FlatHashSetPolicy<*mut T>,
        HashEq_Hash<*mut T>,
        HashEq_Eq<*mut T>,
        ZoneAllocator<*mut T>,
    >
{
    #[inline]
    pub unsafe fn container_internal_find_T_3509_d5f53(
        this: *mut Self,
        key: *const *mut T,
    ) -> container_internal_raw_hash_set_iterator_992f5<
        FlatHashSetPolicy<*mut T>,
        HashEq_Hash<*mut T>,
        HashEq_Eq<*mut T>,
        ZoneAllocator<*mut T>,
        *mut T,
    > {
        if Self::is_small(this) {
            return Self::container_internal_find_small_T_3669_13fd1(this, key);
        }
        Self::container_internal_find_large_T_3676_72f5f(this, *key)
    }

    #[inline]
    pub unsafe fn container_internal_find_T_const_3522_5a515(
        this: *const Self,
        key: *const *mut T,
    ) -> container_internal_raw_hash_set_const_iterator_a3d47<
        FlatHashSetPolicy<*mut T>,
        HashEq_Hash<*mut T>,
        HashEq_Eq<*mut T>,
        ZoneAllocator<*mut T>,
        *mut T,
    > {
        container_internal_raw_hash_set_const_iterator_a3d47::<
            FlatHashSetPolicy<*mut T>,
            HashEq_Hash<*mut T>,
            HashEq_Eq<*mut T>,
            ZoneAllocator<*mut T>,
            *mut T,
        >::new(Self::container_internal_find_T_3509_d5f53(this as *mut Self, key))
    }

    #[inline]
    pub unsafe fn container_internal_contains_T_const_3528_f9af7(this: *const Self, key: *const *mut T) -> bool {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::container_internal_find_T_const_3522_5a515(this, key).unchecked_equals(Self::end_const::<*mut T>(this))
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_small_T_3669_13fd1(
        this: *mut Self,
        key: *const *mut T,
    ) -> container_internal_raw_hash_set_iterator_992f5<
        FlatHashSetPolicy<*mut T>,
        HashEq_Hash<*mut T>,
        HashEq_Eq<*mut T>,
        ZoneAllocator<*mut T>,
        *mut T,
    > {
        if Self::empty_when_small(this)
            || !Self::container_internal_equal_to_T_T_const_3790_d42bd::<T>(
                this,
                *key,
                Self::single_slot::<*mut T>(this),
            )
        {
            Self::end::<*mut T>(this)
        } else {
            Self::single_iterator::<*mut T>(this)
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_large_T_3676_72f5f(
        this: *mut Self,
        key: *mut T,
    ) -> container_internal_raw_hash_set_iterator_992f5<
        FlatHashSetPolicy<*mut T>,
        HashEq_Hash<*mut T>,
        HashEq_Eq<*mut T>,
        ZoneAllocator<*mut T>,
        *mut T,
    > {
        Self::prefetch_heap_block(this);
        let hash = Self::container_internal_hash_of_T_const_3796_7a571(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<*mut T>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    );
                    if Self::container_internal_equal_to_T_T_const_3790_d42bd::<T>(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<*mut T>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end::<*mut T>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn container_internal_equal_to_T_T_const_3790_d42bd<U: Copy>(
        this: *const Self,
        key: *mut U,
        slot: *mut *mut T,
    ) -> bool {
        hash_policy_traits::<FlatHashSetPolicy<*mut T>>::container_internal_apply_T_T_130_e3761::<U>(
            &mut {
                let mut v_1 = rt::room::<EqualElement<*mut U, HashEq_Eq<*mut T>, *mut U>>();
                v_1.rhs = key;
                _ = *Self::eq_ref_const(this);
                v_1
            },
            common_policy_traits::<FlatHashSetPolicy<*mut T>>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_hash_of_T_const_043b9(this: *const Self, slot: *mut *mut T) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<*mut T>>::container_internal_apply_HashElement_Hash_1_0_ref_T_130_c985d(
            &mut HashElement::<HashEq_Hash<*mut T>, true, 0>::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicy<*mut T>>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline]
    pub unsafe fn container_internal_GetAllocPolicy_b3e4d() -> *const AllocPolicy { AllocPolicy::GetRef() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_raw_hash_set_EmplaceDecomposable_fa565<Policy> {
    pub s: *mut container_internal_raw_hash_set_60269<Policy>,
    pub _of: std::marker::PhantomData<Policy>,
}

#[cfg(feature = "v8")]
pub type raw_hash_set_3842_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_fa565<
    FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_cc36_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_fa565<
    FlatHashMapPolicy<*const HeapObjectHeader, CppGraphBuilderImpl_WrapperInfo>,
>;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_raw_hash_set_EmplaceDecomposable_ae273<Policy, Params0, Params1, Params2> {
    pub s: *mut container_internal_raw_hash_set_61e2b<Policy, Params0, Params1, Params2>,
    pub _of: std::marker::PhantomData<(Policy, Params0, Params1, Params2)>,
}

#[cfg(feature = "v8")]
pub type raw_hash_set_6822_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashMapPolicy<*const AstRawString, i32>,
    HashEq_Hash<*const AstRawString>,
    HashEq_Eq<*const AstRawString>,
    ZoneAllocator_pair_const_AstRawString_ptr_i32,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_026a_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashMapPolicy<*const Instruction, SourcePosition>,
    HashEq_Hash<*const Instruction>,
    HashEq_Eq<*const Instruction>,
    ZoneAllocator_3628,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8a71_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_fa565<
    FlatHashMapPolicy<*const NodeBase, MaglevGraphLabeller_NodeInfo>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_raw_hash_set_EmplaceDecomposable_08abf<Policy, Params0> {
    pub s: *mut container_internal_raw_hash_set_5da91<Policy, Params0>,
    pub _of: std::marker::PhantomData<(Policy, Params0)>,
}

#[cfg(feature = "v8")]
pub type raw_hash_set_1302_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_08abf<
    FlatHashMapPolicy<*mut BasePage, isize>,
    hash<*mut BasePage>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_78a6_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashMapPolicy_i32_2a0c,
    Hash<i32>,
    __Cr_equal_to_7c429<i32>,
    ZoneAllocator<pair_const_i32_9ae8>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_3816_EmplaceDecomposable =
    container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashMapPolicy<i32, *mut HeapEntry>>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable =
    container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashMapPolicy<*mut DFA_State, i32>>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8904_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashMapPolicy_pair_OpIndex_i32_b5c0,
    Hash_pair_OpIndex_i32,
    equal_to_pair_OpIndex_i32,
    ZoneAllocator<pair_1028>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_c8d2_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashMapPolicy<u32, u32>,
    Hash<u32>,
    __Cr_equal_to_7c429<u32>,
    ZoneAllocator_pair_const_u32_u32,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_84ce_EmplaceDecomposable =
    container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashMapPolicy<u32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type raw_hash_set_1ad9_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_fa565<
    FlatHashMapPolicy<u32, RegallocBlockInfo_RegallocLoopInfo>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_6dd8_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_fa565<
    FlatHashMapPolicy<*mut Isolate, vector_PooledVirtualMemory>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_1bc9_EmplaceDecomposable =
    container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashMapPolicy<*mut Isolate, vector_PooledPage>>;

#[cfg(feature = "v8")]
pub type raw_hash_set_2e8c_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_08abf<
    FlatHashMapPolicy<*mut MutablePage, unique_ptr_TypedSlots>,
    hash_MutablePage_ptr,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_acbb_EmplaceDecomposable =
    container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashMapPolicy<WasmCodePointer, u32>>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8d60_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashMapPolicy<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
    HashEq_Hash<*mut Block>,
    HashEq_Eq<*mut Block>,
    ZoneAllocator_pair_const_Block_ptr_BlockPhis,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_795e_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashMapPolicy<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>,
    Hash<MemoryAddress>,
    __Cr_equal_to_7c429<MemoryAddress>,
    ZoneAllocator_93c7,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_5e65_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashMapPolicy<OpIndex, BaseData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_8f82_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashMapPolicy<OpIndex, BlockIndex>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_pair_const_OpIndex_BlockIndex,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_f65d_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey_bool_NoKeyData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_5e4d,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_6103_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey_MapMaskAndOr_NoKeyData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_9cbb,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_66dd_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey_ValueType_NoKeyData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_6244,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_4d9d_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashMapPolicy_V_String__6c52,
    Hash<V<String_>>,
    __Cr_equal_to_7c429<V<String_>>,
    ZoneAllocator<pair_const_V_String__c781>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_687d_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32,
    HashEq_Hash<*mut DeoptFrame>,
    HashEq_Eq<*mut DeoptFrame>,
    ZoneAllocator<pair_DeoptFrame_ptr_pair_Register_i32>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_872d_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus>,
    HashEq_Hash<*mut InlinedAllocation>,
    HashEq_Eq<*mut InlinedAllocation>,
    ZoneAllocator_1b93,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_fabf_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashMapPolicy<ObjectField, Key>,
    Hash<ObjectField>,
    __Cr_equal_to_7c429<ObjectField>,
    ZoneAllocator_pair_const_ObjectField_Key,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_f401_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashMapPolicy<*mut ValueNode, isize>,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator_pair_const_ValueNode_ptr_isize,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_b329_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashMapPolicy<*mut ValueNode, *mut BasicBlock>,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator_40c4,
>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_2a54_EmplaceDecomposable =
    container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<DictionaryEntry<string>>>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_9456_EmplaceDecomposable =
    container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<DictionaryEntry<vector_i32>>>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_939e_EmplaceDecomposable =
    container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<DictionaryEntry<vector_JsType>>>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_ea0c_EmplaceDecomposable =
    container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<DictionaryEntry<vector_u16>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_raw_hash_set_EmplaceDecomposable_88c13<Policy, Params0, Params1> {
    pub s: *mut container_internal_raw_hash_set_7fdff<Policy, Params0, Params1>,
    pub _of: std::marker::PhantomData<(Policy, Params0, Params1)>,
}

#[cfg(feature = "unittests")]
pub type raw_hash_set_3b56_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_88c13<
    FlatHashSetPolicy<*mut DFA_State>,
    DFA_StateHash,
    DFA_StateEqual,
>;

#[cfg(feature = "unittests")]
pub type raw_hash_set_dc7d_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_88c13<
    FlatHashSetPolicy<*mut Prefilter>,
    PrefilterTree_PrefilterHash,
    PrefilterTree_PrefilterEqual,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_1128_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashSetPolicy<u32>,
    Hash<u32>,
    __Cr_equal_to_7c429<u32>,
    ZoneAllocator<u32>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_2ab8_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_88c13<
    FlatHashSetPolicy<internal_Tagged_c3d49<String_, Tagged_HeapObject>>,
    Object_Hasher,
    Object_KeyEqualSafe,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_9600_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_88c13<
    FlatHashSetPolicy_f50e,
    Object_Hasher,
    Object_KeyEqualSafe,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_3a4d_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashSetPolicy<V<None_>>,
    Hash<V<None_>>,
    __Cr_equal_to_7c429<V<None_>>,
    ZoneAllocator<V<None_>>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_4215_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashSetPolicy<*mut BasicBlock>,
    HashEq_Hash<*mut BasicBlock>,
    HashEq_Eq<*mut BasicBlock>,
    ZoneAllocator<*mut BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_4141_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashSetPolicy<*mut DeoptFrame>,
    HashEq_Hash<*mut DeoptFrame>,
    HashEq_Eq<*mut DeoptFrame>,
    ZoneAllocator<*mut DeoptFrame>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_7646_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashSetPolicy<*mut Phi>,
    HashEq_Hash<*mut Phi>,
    HashEq_Eq<*mut Phi>,
    ZoneAllocator<*mut Phi>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_set_80a2_EmplaceDecomposable = container_internal_raw_hash_set_EmplaceDecomposable_ae273<
    FlatHashSetPolicy<*mut ValueNode>,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator<*mut ValueNode>,
>;

#[cfg(feature = "torque_base")]
pub type raw_hash_set_NodeHashSetPolicy_Item_hash_Item_EmplaceDecomposable =
    container_internal_raw_hash_set_EmplaceDecomposable_08abf<NodeHashSetPolicy_Item, hash<Item>>;

#[cfg(feature = "v8")]
impl<T: Copy, Args1: Copy> container_internal_raw_hash_set_60269<FlatHashMapPolicy<T, Args1>> {
    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_3650_10f45(
        this: *mut Self,
        slot: *mut map_slot_type<T, Args1>,
        args: *const T,
        args_3: *mut Args1,
    ) {
        let mut alloc_ = allocator::<pair<T, Args1>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, Args1>>::container_internal_construct_T_T_T_T_52_139b9(
            &raw mut alloc_,
            slot,
            args,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn container_internal_emplace_at_T_T_T_4063_619b5(
        this: *mut Self,
        slot: *mut map_slot_type<T, Args1>,
        args: *const T,
        args_3: *mut Args1,
    ) {
        Self::container_internal_construct_T_T_T_3650_10f45(this, slot, args, args_3);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Params0: Copy, Params1: Copy>
    container_internal_raw_hash_set_61e2b<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>
{
    #[inline]
    pub unsafe fn construct_T(this: *mut Self, slot: *mut map_slot_type<T, U>, args: *mut T, args_3: *mut U) {
        let mut alloc_ = ZoneAllocator::<pair<T, U>>::new_T::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, U>>::container_internal_construct_T_T_T_T_52_6323d(
            &raw mut alloc_,
            slot,
            args,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn container_internal_transfer_T_T_ce0eb<const N: bool>(
        this: *mut Self,
        to: *mut map_slot_type<T, U>,
        from: *mut map_slot_type<T, U>,
    ) {
        let mut alloc_ = ZoneAllocator::<pair<T, U>>::new_T::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, U>>::container_internal_transfer_T_T_T_76_f04e5::<pair<T, U>, N>(
            &raw mut alloc_,
            to,
            from,
        );
    }

    #[inline]
    pub unsafe fn emplace_at_T(this: *mut Self, slot: *mut map_slot_type<T, U>, args: *mut T, args_3: *mut U) {
        Self::construct_T(this, slot, args, args_3);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn unchecked_deref(
        it: container_internal_raw_hash_set_iterator_992f5<
            FlatHashMapPolicy<T, U>,
            Params0,
            Params1,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
    ) -> *mut pair<T, U> {
        it.container_internal_unchecked_deref_const_e2db5()
    }

    #[inline]
    pub unsafe fn unchecked_equals(
        a: container_internal_raw_hash_set_iterator_992f5<
            FlatHashMapPolicy<T, U>,
            Params0,
            Params1,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
        b: container_internal_raw_hash_set_iterator_992f5<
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

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> container_internal_raw_hash_set_60269<FlatHashMapPolicy<T, __Cr_vector_a38e9<U, allocator<U>>>> {
    #[inline]
    pub unsafe fn construct_piecewise_construct_t_ref(
        this: *mut Self,
        slot: *mut map_slot_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_39ed7<*const T>,
        args_4: *mut __Cr_tuple_ae173,
    ) {
        let mut alloc_ =
            allocator::<pair<T, __Cr_vector_a38e9<U, allocator<U>>>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, __Cr_vector_a38e9<U, allocator<U>>>>::container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_52_4255f(&raw mut alloc_, slot, args, args_3, args_4);
    }

    #[inline]
    pub unsafe fn emplace_at_piecewise_construct_t_ref(
        this: *mut Self,
        slot: *mut map_slot_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_39ed7<*const T>,
        args_4: *mut __Cr_tuple_ae173,
    ) {
        Self::construct_piecewise_construct_t_ref(this, slot, args, args_3, args_4);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Params0: Copy, Params1: Copy>
    container_internal_raw_hash_set_61e2b<
        FlatHashMapPolicy<T, *mut U>,
        Params0,
        Params1,
        ZoneAllocator<pair<T, *mut U>>,
    >
{
    #[inline]
    pub unsafe fn container_internal_construct_T_piecewise_construct_t_ref_T_tuple_ref_3650_f71c3(
        this: *mut Self,
        slot: *mut map_slot_type<T, *mut U>,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_39ed7<*const T>,
        args_4: *mut __Cr_tuple_ae173,
    ) {
        let mut alloc_ = ZoneAllocator::<pair<T, *mut U>>::new_T::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, *mut U>>::container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_52_f109f(&raw mut alloc_, slot, args, args_3, args_4);
    }

    #[inline]
    pub unsafe fn container_internal_emplace_at_T_piecewise_construct_t_ref_T_tuple_ref_4063_ce0d7(
        this: *mut Self,
        slot: *mut map_slot_type<T, *mut U>,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_39ed7<*const T>,
        args_4: *mut __Cr_tuple_ae173,
    ) {
        Self::container_internal_construct_T_piecewise_construct_t_ref_T_tuple_ref_3650_f71c3(
            this, slot, args, args_3, args_4,
        );
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    container_internal_raw_hash_set_61e2b<
        FlatHashMapPolicy<*mut T, *mut U>,
        HashEq_Hash<*mut T>,
        HashEq_Eq<*mut T>,
        ZoneAllocator<pair<*mut T, *mut U>>,
    >
{
    #[inline]
    pub unsafe fn container_internal_construct_T_piecewise_construct_t_ref_T_tuple_ref_3650_7dbe1(
        this: *mut Self,
        slot: *mut map_slot_type<*mut T, *mut U>,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_39ed7<*mut *mut T>,
        args_4: *mut __Cr_tuple_ae173,
    ) {
        let mut alloc_ = ZoneAllocator::<pair<*mut T, *mut U>>::new_T::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<*mut T, *mut U>>::container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_52_5d8e5(&raw mut alloc_, slot, args, args_3, args_4);
    }

    #[inline]
    pub unsafe fn container_internal_emplace_at_T_piecewise_construct_t_ref_T_tuple_ref_4063_62897(
        this: *mut Self,
        slot: *mut map_slot_type<*mut T, *mut U>,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_39ed7<*mut *mut T>,
        args_4: *mut __Cr_tuple_ae173,
    ) {
        Self::container_internal_construct_T_piecewise_construct_t_ref_T_tuple_ref_3650_7dbe1(
            this, slot, args, args_3, args_4,
        );
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    container_internal_raw_hash_set_60269<FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>
{
    #[inline]
    pub unsafe fn container_internal_construct_T_T_3650_627bd(
        this: *mut Self,
        slot: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        args: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        let mut alloc_ =
            allocator::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::container_internal_construct_T_T_T_52_6cad7(&raw mut alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self, slot: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>) {
        let mut alloc_ =
            allocator::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::destroy(
            &raw mut alloc_,
            slot,
        );
    }

    #[inline]
    pub unsafe fn container_internal_transfer_T_T_2667b(
        this: *mut Self,
        to: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        from: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) {
        let mut alloc_ =
            allocator::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::container_internal_transfer_T_T_T_76_ea635(&raw mut alloc_, to, from);
    }

    #[inline(always)]
    pub unsafe fn container_internal_equal_to_T_T_const_3790_7bca9(
        this: *const Self,
        key: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        slot: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> bool {
        hash_policy_traits::<FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::container_internal_apply_T_T_130_e1f67(&mut {
            let mut v_1 = rt::room::<EqualElement<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>, __Cr_equal_to_7c429<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>, *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>();
            v_1.rhs = key;
            _ = *Self::eq_ref_const::<__Cr_equal_to_7c429<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>(this);
            v_1
        }, common_policy_traits::<FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::container_internal_element_T_85_c9d7d(slot))
    }

    #[inline(always)]
    pub unsafe fn container_internal_hash_of_T_const_3796_f860f(
        this: *const Self,
        key: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> usize {
        HashElement::<Hash<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>, true, 0>::container_internal_call_T_const_580_84855(&HashElement::<Hash<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>, true, 0>::container_internal_new_T_usize_0268f(*Self::hash_ref_const::<Hash<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>(this), (*Self::common_const(this)).seed().seed()), key)
    }

    #[inline(always)]
    pub unsafe fn container_internal_hash_of_T_const_4b563(
        this: *const Self,
        slot: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::container_internal_apply_T_T_130_d1dcf(&mut HashElement::<Hash<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>, true, 0>::container_internal_new_T_usize_0268f(*Self::hash_ref_const::<Hash<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>(this), (*Self::common_const(this)).seed().seed()), common_policy_traits::<FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::container_internal_element_T_85_c9d7d(slot))
    }

    #[inline]
    pub unsafe fn container_internal_emplace_at_T_T_4063_4a321(
        this: *mut Self,
        slot: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        args: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        Self::container_internal_construct_T_T_3650_627bd(this, slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, Params0: Copy, Params1: Copy>
    container_internal_raw_hash_set_61e2b<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>>
{
    #[inline]
    pub unsafe fn construct(this: *mut Self, slot: *mut T, args: T) {
        let mut alloc_ = ZoneAllocator::<T>::new_T::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<T>>::container_internal_construct_T_T_T_52_093e5(
            &raw mut alloc_,
            slot,
            args,
        );
    }

    #[inline]
    pub unsafe fn container_internal_transfer_T_T_8364f(this: *mut Self, to: *mut T, from: *mut T) {
        let mut alloc_ = ZoneAllocator::<T>::new_T::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<T>>::container_internal_transfer_T_T_T_76_8141f::<ZoneAllocator<T>>(
            &raw mut alloc_,
            to,
            from,
        );
    }

    #[inline]
    pub unsafe fn emplace_at(this: *mut Self, slot: *mut T, args: T) {
        Self::construct(this, slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

#[cfg(feature = "v8")]
impl raw_hash_set_9600 {
    #[inline]
    pub unsafe fn construct_Tagged_ea67_ptr<T: Copy>(
        this: *mut Self,
        slot: *mut internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>,
        args: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    ) {
        let mut alloc_ = allocator_9bdd::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy_f50e>::construct_allocator_9bdd_ptr::<T>(&raw mut alloc_, slot, args);
    }

    #[inline(always)]
    pub unsafe fn equal_to<T: Copy>(
        this: *const Self,
        key: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        slot: *mut internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>,
    ) -> bool {
        hash_policy_traits::<FlatHashSetPolicy_f50e>::apply_Tagged_ea67_ref::<T>(
            {
                let mut v_1 = rt::room::<
                    EqualElement<
                        internal_Tagged_c3d49<T, Tagged_HeapObject>,
                        Object_KeyEqualSafe,
                        internal_Tagged_c3d49<T, Tagged_HeapObject>,
                    >,
                >();
                v_1.rhs = key;
                _ = *Self::eq_ref_const(this);
                v_1
            },
            common_policy_traits::<FlatHashSetPolicy_f50e>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline]
    pub unsafe fn emplace_at_Tagged_ea67_ptr<T: Copy>(
        this: *mut Self,
        slot: *mut internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>,
        args: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    ) {
        Self::construct_Tagged_ea67_ptr::<T>(this, slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> container_internal_raw_hash_set_60269<FlatHashMapPolicy<string, T>> {
    #[inline]
    pub unsafe fn container_internal_transfer_T_T_318a5(
        this: *mut Self,
        to: *mut map_slot_type<string, T>,
        from: *mut map_slot_type<string, T>,
    ) {
        let mut alloc_ = allocator::<pair<string, T>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<string, T>>::container_internal_transfer_T_T_T_76_f43a1(
            &raw mut alloc_,
            to,
            from,
        );
    }

    #[inline(always)]
    pub unsafe fn equal_to_string_view_ref(
        this: *const Self,
        key: basic_string_view<i8, char_traits_i8>,
        slot: *mut map_slot_type<string, T>,
    ) -> bool {
        hash_policy_traits::<FlatHashMapPolicy<string, T>>::apply_EqualElement_string_view_StringEq_ref(
            {
                let mut v_1 = rt::room!(EqualElement_string_view_StringEq);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<StringEq>(this);
                v_1
            },
            common_policy_traits::<FlatHashMapPolicy<string, T>>::container_internal_element_T_85_aed8b(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_hash_of_T_const_894cd(
        this: *const Self,
        slot: *mut map_slot_type<string, T>,
    ) -> usize {
        hash_policy_traits::<FlatHashMapPolicy<string, T>>::apply_HashElement_StringHash_1_0_ref(
            &mut HashElement_StringHash_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<StringHash>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashMapPolicy<string, T>>::container_internal_element_T_85_aed8b(slot),
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    container_internal_raw_hash_set_61e2b<
        FlatHashMapPolicy<T, U>,
        Hash<T>,
        __Cr_equal_to_7c429<T>,
        ZoneAllocator<pair<T, U>>,
    >
{
    #[inline]
    pub unsafe fn container_internal_transfer_T_T_91d2d<const N: bool>(
        this: *mut Self,
        to: *mut map_slot_type<T, U>,
        from: *mut map_slot_type<T, U>,
    ) {
        let mut alloc_ = ZoneAllocator::<pair<T, U>>::new_T::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy<T, U>>::container_internal_transfer_T_T_T_76_fd835::<N>(
            &raw mut alloc_,
            to,
            from,
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, Params0: Copy, Params1: Copy>
    container_internal_raw_hash_set_7fdff<FlatHashSetPolicy<*mut T>, Params0, Params1>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn container_internal_transfer_T_T_f3779(this: *mut Self, to: *mut *mut T, from: *mut *mut T) {
        let mut alloc_ = allocator::<*mut T>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<*mut T>>::container_internal_transfer_T_T_T_76_8141f::<
            allocator<*mut T>,
        >(&raw mut alloc_, to, from);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> container_internal_raw_hash_set_7fdff<FlatHashSetPolicy<T>, Object_Hasher, Object_KeyEqualSafe> {
    #[inline]
    pub unsafe fn container_internal_transfer_T_T_a8323(this: *mut Self, to: *mut T, from: *mut T) {
        let mut alloc_ = allocator::<T>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<T>>::container_internal_transfer_T_T_T_76_2a9c9::<allocator<T>>(
            &raw mut alloc_,
            to,
            from,
        );
    }

    #[inline(always)]
    pub unsafe fn hash_of_T<U: Copy>(this: *const Self, key: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> usize {
        HashElement_Hasher_0_8::container_internal_new_T_usize_42673(
            *Self::hash_ref_const(this),
            (*Self::common_const(this)).seed().seed(),
        )
        .container_internal_call_T_const_580_75adb::<U>(key)
    }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, T: Copy>
    container_internal_raw_hash_set_61e2b<Policy, Hash<u32>, __Cr_equal_to_7c429<u32>, ZoneAllocator<T>>
{
    #[inline(always)]
    pub unsafe fn hash_of_u32_ref(this: *const Self, key: u32) -> usize {
        HashElement_Hash_u32_1_0::call_u32(
            &HashElement_Hash_u32_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, T: Copy, U: Copy>
    container_internal_raw_hash_set_61e2b<Policy, Hash<V<T>>, __Cr_equal_to_7c429<V<T>>, ZoneAllocator<U>>
{
    #[inline(always)]
    pub unsafe fn container_internal_hash_of_T_const_3796_bce1b(this: *const Self, key: V<T>) -> usize {
        HashElement::<Hash<V<T>>, true, 0>::container_internal_call_T_const_580_fb1d7(
            &HashElement::<Hash<V<T>>, true, 0>::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }
}

#[cfg(feature = "v8")]
impl<Policy: Copy, T: Copy, U: Copy>
    container_internal_raw_hash_set_61e2b<Policy, Hash<T>, __Cr_equal_to_7c429<T>, ZoneAllocator<U>>
{
    #[inline]
    pub unsafe fn container_internal_get_dealloc_backing_array_fn_0f265()
    -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(DeallocateBackingArray_4_ZoneAllocator_i8)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> container_internal_raw_hash_set_60269<FlatHashMapPolicy<T, i32>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn container_internal_GetAllocPolicy_66427() -> *const AllocPolicy {
        AllocPolicy::GetNormalRef_16_8_8_16()
    }
}

/// Friend access for free functions in raw_hash_set.h.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashtableFreeFunctionsAccess {
    pub _empty: u8,
}
