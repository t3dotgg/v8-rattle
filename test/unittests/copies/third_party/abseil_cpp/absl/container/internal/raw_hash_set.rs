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

use crate::lib::__functional::operations::equal_to_usize;
use crate::lib::__iterator::distance::distance___wrap_iter_string_ptr;
use crate::lib::__iterator::wrap_iter::__wrap_iter_string_ptr;
use crate::lib::__memory::allocator::{allocator_i8, allocator_string};
use crate::lib::__type_traits::integral_constant::true_type;
use crate::lib::__type_traits::is_convertible::is_convertible_6011;
use crate::lib::__utility::pair::{pair_const_string_string, pair_string_ptr_bool};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::third_party::abseil_cpp::absl::base::prefetch::PrefetchToLocalCache;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_280ac;
use crate::lib::tuple::{__Cr_tuple_string_ref_7c4f5, tuple};
use crate::src::copies::lib::__functional::operations::{equal_to_i32, equal_to_u32};
use crate::src::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_string_ptr_ref;
use crate::src::copies::lib::__memory::allocator::{__Cr_allocator_u16_52d2b, allocator_u32, allocator_u8};
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_ZoneAllocator_u32;
use crate::src::copies::lib::__utility::pair::{
    pair_const_i32_i32, pair_const_usize_i32, pair_u16_ptr_bool, pair_u32_ptr_bool, pair_u8_ptr_bool,
};
use crate::src::copies::lib::tuple::{__Cr_tuple_i32_ref_42602, tuple_string_view_ref};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::common_policy_traits::common_policy_traits_FlatHashSetPolicy_u32;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_i32_equal_to_i32, EqualElement_string_StringEq, EqualElement_string_view_StringEq,
    EqualElement_u32_equal_to_u32, EqualElement_usize_equal_to_usize, HashElement_Hash_i32_1_0,
    HashElement_Hash_u32_1_0, HashElement_Hash_usize_1_0, HashElement_StringHash_1_0, HashKey_Hash_i32_i32_1_0,
    HashKey_Hash_u32_u32_1_0, HashKey_Hash_usize_usize_1_0, HashKey_StringHash_string_view_1_0,
    TypeErasedApplyToSlotFn_Hash_i32_i32_1_0, TypeErasedApplyToSlotFn_Hash_u32_u32_1_0,
    TypeErasedApplyToSlotFn_Hash_usize_usize_1_0, TypeErasedApplyToSlotFn_StringHash_string_1_0, map_slot_type_d038,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::hash_policy_traits_FlatHashSetPolicy_u32;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    AllocPolicy_P_16_8_8_16_kP_, AllocPolicy_P_32_8_24_32_kP_, AllocPolicy_P_8_8_8_8_kP_,
    AllocateBackingArray_4_allocator_i8, DeallocateBackingArray_4_ZoneAllocator_i8,
    DeallocateBackingArray_4_allocator_i8, DeallocateBackingArray_8_ZoneAllocator_i8, TransferNRelocatable_16,
    TransferNRelocatable_4, raw_hash_set_026a, raw_hash_set_1128,
};
use crate::src::copies::third_party::abseil_cpp::absl::hash::internal::hash::{Hash_u32, Hash_usize};
use crate::src::zone::zone_allocator::{ZoneAllocator_i8, ZoneAllocator_u32};
use crate::test_::unittests::copies::lib::__functional::operations::{
    equal_to_DictionaryEntry_string, equal_to_DictionaryEntry_vector_i32, equal_to_DictionaryEntry_vector_u16,
    equal_to_DictionaryEntry_vector_u8, equal_to_FastTypeIdType, equal_to_SnapshotScopeId, equal_to_u16, equal_to_u8,
};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_37a1, __wrap_iter_761e, __wrap_iter_85cb, __wrap_iter_const_DictionaryEntry_string_ptr,
    op_eq___wrap_iter_37a1_ref, op_eq___wrap_iter_761e_ref, op_eq___wrap_iter_85cb_ref,
    op_eq___wrap_iter_const_DictionaryEntry_string_ptr_ref,
};
use crate::test_::unittests::copies::lib::__memory::allocator::{
    allocator_2d65, allocator_8405, allocator_84fc, allocator_DictionaryEntry_string,
    allocator_DictionaryEntry_vector_i32, allocator_DictionaryEntry_vector_u16, allocator_DictionaryEntry_vector_u8,
    allocator_Prefilter_ptr, allocator_State_ptr, allocator_pair_const_FastTypeIdType_fn,
    allocator_pair_const_Regexp_ptr_i32, allocator_pair_const_State_ptr_i32, allocator_pair_const_i32_i32,
    allocator_pair_const_string_pair_fn_fn, allocator_pair_const_usize_i32,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    __Cr_pair_iterator_bool_065a6, __Cr_pair_iterator_bool_1aaec, __Cr_pair_iterator_bool_2fbb2,
    __Cr_pair_iterator_bool_37e7a, __Cr_pair_iterator_bool_3db24, __Cr_pair_iterator_bool_573c0,
    __Cr_pair_iterator_bool_6c0d3, __Cr_pair_iterator_bool_8a149, __Cr_pair_iterator_bool_9a77d,
    __Cr_pair_iterator_bool_e8c7d, __Cr_pair_iterator_bool_ea733, pair_1434, pair_1e18, pair_1fdf, pair_601e,
    pair_6328, pair_78a7, pair_7eef, pair_7fba, pair_DictionaryEntry_string_ptr_bool, pair_Prefilter_ptr_ptr_bool,
    pair_State_ptr_ptr_bool, pair_const_FastTypeIdType_fn, pair_const_Regexp_ptr_i32, pair_const_State_ptr_i32,
    pair_const_i32_vector_ASTNode_ptr, pair_const_string_f1fd, pair_const_string_pair_fn_fn, pair_f535, pair_f942,
    pair_fec9, pair_map_slot_type_i32_i32_ptr_bool, pair_map_slot_type_usize_i32_ptr_bool,
};
use crate::test_::unittests::copies::lib::tuple::tuple_fn_ref_fn_ref;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    common_policy_traits_161d, common_policy_traits_2cc3, common_policy_traits_32d7, common_policy_traits_45f0,
    common_policy_traits_602a, common_policy_traits_9307, common_policy_traits_9972,
    common_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32, common_policy_traits_FlatHashMapPolicy_State_ptr_i32,
    common_policy_traits_FlatHashMapPolicy_i32_i32, common_policy_traits_FlatHashMapPolicy_string_string,
    common_policy_traits_FlatHashMapPolicy_usize_i32, common_policy_traits_FlatHashSetPolicy_Prefilter_ptr,
    common_policy_traits_FlatHashSetPolicy_State_ptr, common_policy_traits_FlatHashSetPolicy_string,
    common_policy_traits_FlatHashSetPolicy_u16, common_policy_traits_FlatHashSetPolicy_u8, common_policy_traits_d02b,
    common_policy_traits_da82,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    Allocate_1_allocator_i8, Allocate_2_allocator_i8, Deallocate_1_allocator_i8, Deallocate_2_allocator_i8,
    EqualElement_0d02, EqualElement_106c, EqualElement_5e64, EqualElement_FastTypeIdType_9acc,
    EqualElement_Prefilter_ptr_PrefilterEqual, EqualElement_Regexp_ptr_Eq, EqualElement_SnapshotScopeId_b327,
    EqualElement_State_ptr_Eq, EqualElement_State_ptr_StateEqual, EqualElement_c743, EqualElement_i32_equal_to_u32,
    EqualElement_i8_equal_to_u8, EqualElement_u16_equal_to_u16, EqualElement_u8_equal_to_u8, HashElement_583b,
    HashElement_586e, HashElement_9783, HashElement_Hash_DictionaryEntry_string_1_0,
    HashElement_Hash_FastTypeIdType_1_0, HashElement_Hash_SnapshotScopeId_1_0, HashElement_Hash_u16_1_0,
    HashElement_Hash_u8_1_0, HashElement_PrefilterHash_0_8, HashElement_StateHash_0_8, HashKey_20ff, HashKey_7208,
    HashKey_864a, HashKey_Hash_Regexp_ptr_1_0, HashKey_Hash_State_ptr_1_0, HashKey_Hash_u16_u16_1_0,
    HashKey_Hash_u32_i32_1_0, HashKey_Hash_u8_i8_1_0, HashKey_Hash_u8_u8_1_0, HashKey_PrefilterHash_Prefilter_ptr_0_8,
    HashKey_StateHash_State_ptr_0_8, HashKey_StringHash_string_1_0, HashKey_d8e6, HashKey_e643, HashKey_ef0b,
    TypeErasedApplyToSlotFn_1419, TypeErasedApplyToSlotFn_16c0, TypeErasedApplyToSlotFn_2213,
    TypeErasedApplyToSlotFn_Hash_Regexp_ptr_1_0, TypeErasedApplyToSlotFn_Hash_State_ptr_1_0,
    TypeErasedApplyToSlotFn_Hash_u16_u16_1_0, TypeErasedApplyToSlotFn_Hash_u8_u8_1_0,
    TypeErasedApplyToSlotFn_PrefilterHash_Prefilter_ptr_0_8, TypeErasedApplyToSlotFn_StateHash_State_ptr_0_8,
    TypeErasedApplyToSlotFn_a497, TypeErasedApplyToSlotFn_bbe5, TypeErasedApplyToSlotFn_f815,
    container_internal_HashElement_Hash_1_0_46bd6, container_internal_HashElement_Hash_1_0_8d4a9,
    map_slot_type_FastTypeIdType_fn, map_slot_type_Regexp_ptr_i32, map_slot_type_SnapshotScopeId_9cc0,
    map_slot_type_State_ptr_i32, map_slot_type_i32_i32, map_slot_type_i32_vector_ASTNode_ptr,
    map_slot_type_string_pair_fn_fn, map_slot_type_string_string, map_slot_type_string_unique_ptr_MoveOnlyAny,
    map_slot_type_usize_i32,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEq_Regexp_ptr_Eq, HashEq_Regexp_ptr_Hash, HashEq_State_ptr_Eq, HashEq_State_ptr_Hash,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::{
    hash_policy_traits_0297, hash_policy_traits_0bb6, hash_policy_traits_0f75, hash_policy_traits_357f,
    hash_policy_traits_5e09, hash_policy_traits_5e0d, hash_policy_traits_9e87, hash_policy_traits_9e95,
    hash_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32, hash_policy_traits_FlatHashMapPolicy_State_ptr_i32,
    hash_policy_traits_FlatHashMapPolicy_i32_i32, hash_policy_traits_FlatHashMapPolicy_usize_i32,
    hash_policy_traits_FlatHashSetPolicy_Prefilter_ptr, hash_policy_traits_FlatHashSetPolicy_State_ptr,
    hash_policy_traits_FlatHashSetPolicy_string, hash_policy_traits_FlatHashSetPolicy_u16,
    hash_policy_traits_FlatHashSetPolicy_u8, hash_policy_traits_b286,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::hash::internal::hash::{
    Hash_DictionaryEntry_string, Hash_DictionaryEntry_vector_i32, Hash_DictionaryEntry_vector_u16,
    Hash_DictionaryEntry_vector_u8, Hash_FastTypeIdType, Hash_SnapshotScopeId, Hash_u16, Hash_u8,
};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::HashtableTypeInfo;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{StringEq, StringHash};
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::{
    BitMask_u32_16, GroupSse2Impl, IsEmptyOrDeleted, NonIterableBitMask_u32_16, ctrl_t, ctrl_t_, op_ne,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    AllocPolicy, AssertIsFull_void, AssertIsValidForComparison_void, AssertSameContainer_void, Clear_0, Clear_1,
    CommonFields, CommonFieldsGenerationInfoDisabled, Copy_, CustomAllocPolicy, Destruct_0,
    Destruct_0_CommonFields_ref_DtorPolicy_ref_fn_void_ptr_101, Destruct_1,
    Destruct_1_CommonFields_ref_DtorPolicy_ref_fn_1022, Destruct_1_CommonFields_ref_DtorPolicy_ref_fn_void_ptr_101,
    DtorPolicy, EraseMetaOnlyLarge, EraseMetaOnlySmall, FitsInSooSlot, GrowSooTableToNextCapacityAndPrepareInsert_1_1,
    GrowSooTableToNextCapacityAndPrepareInsert_4_1, GrowSooTableToNextCapacityAndPrepareInsert_8_1, H2,
    HashSetIteratorGenerationInfoDisabled, HashtableCapacity, InsertIteratorControl, IsValidCapacity, NextCapacity,
    PolicyFunctions, PrepareInsertLarge, PrepareInsertLargeGenerationsEnabled, PrepareInsertSmallNonSoo, ProbeCapacity,
    ReserveTableToFitNewSize, SooCapacity, SooControl, SwisstableGenerationsEnabled, TransferNRelocatable_8,
    TryFindNewIndexWithoutProbing_void, full_soo_tag_t, kProbedElementIndexSentinel, probe, probe_seq_16,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash_i32;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
};
use crate::third_party::re2::src::re2::dfa::{DFA_State, DFA_StateEqual, DFA_StateHash};
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prefilter_tree::{PrefilterTree_PrefilterEqual, PrefilterTree_PrefilterHash};
use crate::third_party::re2::src::re2::regexp::Regexp;

pub unsafe fn SelectReservationSizeForIterRange___wrap_iter_string_ptr(
    first: __wrap_iter_string_ptr,
    last: __wrap_iter_string_ptr,
    reservation_size: usize,
) -> usize {
    if reservation_size != 0 {
        return reservation_size;
    }
    if (*(&mut rt::zeroed!(is_convertible_6011) as *mut is_convertible_6011 as *const true_type))
        .__Cr_to_bool_const_2a3e1()
    {
        return distance___wrap_iter_string_ptr(first, last) as usize;
    }
    0
}

// Allocates `n` bytes for a backing array.
pub unsafe fn AllocateBackingArray_1_allocator_i8(alloc_: *mut rt::c_void, n: usize) -> *mut rt::c_void {
    Allocate_1_allocator_i8(alloc_ as *mut allocator_i8, n)
}

pub unsafe fn AllocateBackingArray_2_allocator_i8(alloc_: *mut rt::c_void, n: usize) -> *mut rt::c_void {
    Allocate_2_allocator_i8(alloc_ as *mut allocator_i8, n)
}

pub unsafe fn DeallocateBackingArray_1_allocator_i8(alloc_: *mut rt::c_void, backing_array: *mut rt::c_void, n: usize) {
    Deallocate_1_allocator_i8(alloc_ as *mut allocator_i8, backing_array, n);
}

pub unsafe fn DeallocateBackingArray_2_allocator_i8(alloc_: *mut rt::c_void, backing_array: *mut rt::c_void, n: usize) {
    Deallocate_2_allocator_i8(alloc_ as *mut allocator_i8, backing_array, n);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocPolicy_P_24_8_24_24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocPolicy_P_32_8_4_32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocPolicy_P_40_8_24_40 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocPolicy_P_40_8_40_40 {
    pub _empty: u8,
}

impl AllocPolicy_P_24_8_24_24 {
    pub const kP: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 24,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 0,
            key_size: 24,
            value_size: 24,
        },
    };
}

pub static AllocPolicy_P_24_8_24_24_kP_: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicy_P_24_8_24_24::kP);

impl AllocPolicy_P_32_8_4_32 {
    pub const kP: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 32,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 0,
            key_size: 4,
            value_size: 32,
        },
    };
}

pub static AllocPolicy_P_32_8_4_32_kP_: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicy_P_32_8_4_32::kP);

impl AllocPolicy_P_40_8_24_40 {
    pub const kP: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 40,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 0,
            key_size: 24,
            value_size: 40,
        },
    };
}

pub static AllocPolicy_P_40_8_24_40_kP_: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicy_P_40_8_24_40::kP);

impl AllocPolicy_P_40_8_40_40 {
    pub const kP: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 40,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 0,
            key_size: 40,
            value_size: 40,
        },
    };
}

pub static AllocPolicy_P_40_8_40_40_kP_: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicy_P_40_8_40_40::kP);

pub static AllocPolicy_S_4d14_kP: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_: Some(AllocateBackingArray_4_allocator_i8),
    dealloc: Some(DeallocateBackingArray_4_allocator_i8),
});

pub static AllocPolicy_S_7f09_kP: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
    base: AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 1,
            slot_align_mask: 0,
            soo_enabled: true,
            bits: 2,
            key_size: 1,
            value_size: 1,
        },
    },
    alloc_offset: 0,
    alloc_: Some(AllocateBackingArray_1_allocator_i8),
    dealloc: Some(DeallocateBackingArray_1_allocator_i8),
});

pub static AllocPolicy_S_86ca_kP: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_: Some(AllocateBackingArray_4_allocator_i8),
    dealloc: Some(DeallocateBackingArray_4_allocator_i8),
});

pub static AllocPolicy_S_5d2b_kP: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
    base: AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 2,
            slot_align_mask: 1,
            soo_enabled: true,
            bits: 2,
            key_size: 2,
            value_size: 2,
        },
    },
    alloc_offset: 0,
    alloc_: Some(AllocateBackingArray_2_allocator_i8),
    dealloc: Some(DeallocateBackingArray_2_allocator_i8),
});

impl DtorPolicy {
    #[inline]
    pub unsafe fn GetTrivialDestructRef_1_1() -> *const Self { Self::R_1_1() }

    #[inline]
    pub unsafe fn GetTrivialDestructRef_2_2() -> *const Self { Self::R_2_2() }

    #[inline]
    pub unsafe fn GetRef_309b() -> *const Self { Self::R_f663() }

    #[inline]
    pub unsafe fn GetRef_791a() -> *const Self { Self::R_438c() }

    #[inline]
    pub unsafe fn GetRef_8e26() -> *const Self { Self::R_ab29() }

    #[inline]
    pub unsafe fn GetRef_75e3() -> *const Self { Self::R_9835() }

    #[inline]
    pub unsafe fn GetRef_8e4c() -> *const Self { Self::R_0304() }

    #[inline]
    pub unsafe fn GetRef_4a99() -> *const Self { Self::R_3fd1() }

    #[inline]
    pub unsafe fn GetRef_6eb0() -> *const Self { Self::R_1146() }

    #[inline]
    pub unsafe fn GetRef_24d0() -> *const Self { Self::R_169d() }

    #[inline]
    pub unsafe fn GetRef_7b04() -> *const Self { Self::R_a5a2() }

    // Code below is aimed to optimize linker input size. Destructors are being
    // instantiated way more often than other functions, so we make a small effort
    // to minimize the name length of static variables.
    #[inline]
    pub unsafe fn R_1_1() -> *const Self { DtorPolicy_R_1_1_p.p() }

    #[inline]
    pub unsafe fn R_2_2() -> *const Self { DtorPolicy_R_2_2_p.p() }
}

pub static DtorPolicy_R_1_1_p: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy { slot_size: 1, slot_align_mask: 1 - 1, destroy_slot: None });

pub static DtorPolicy_R_2_2_p: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy { slot_size: 2, slot_align_mask: 2 - 1, destroy_slot: None });

impl DtorPolicy {
    #[inline]
    pub unsafe fn R_f663() -> *const Self { DtorPolicy_R_f663_p.p() }

    #[inline]
    pub unsafe fn R_438c() -> *const Self { DtorPolicy_R_438c_p.p() }

    #[inline]
    pub unsafe fn R_ab29() -> *const Self { DtorPolicy_R_ab29_p.p() }

    #[inline]
    pub unsafe fn R_9835() -> *const Self { DtorPolicy_R_9835_p.p() }

    #[inline]
    pub unsafe fn R_0304() -> *const Self { DtorPolicy_R_0304_p.p() }

    #[inline]
    pub unsafe fn R_3fd1() -> *const Self { DtorPolicy_R_3fd1_p.p() }

    #[inline]
    pub unsafe fn R_1146() -> *const Self { DtorPolicy_R_1146_p.p() }

    #[inline]
    pub unsafe fn R_169d() -> *const Self { DtorPolicy_R_169d_p.p() }

    #[inline]
    pub unsafe fn R_a5a2() -> *const Self { DtorPolicy_R_a5a2_p.p() }
}

pub static DtorPolicy_R_3fd1_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<DictionaryEntry_vector_u8>() as u32,
    slot_align_mask: (align_of::<DictionaryEntry_vector_u8>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_939e::destroy_slot_fn_impl),
});

pub static DtorPolicy_R_438c_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type_i32_vector_ASTNode_ptr>() as u32,
    slot_align_mask: (align_of::<map_slot_type_i32_vector_ASTNode_ptr>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_4579::destroy_slot_fn_impl),
});

pub static DtorPolicy_R_f663_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type_d038>() as u32,
    slot_align_mask: (align_of::<map_slot_type_d038>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_026a::destroy_slot_fn_impl),
});

pub static DtorPolicy_R_0304_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<DictionaryEntry_vector_i32>() as u32,
    slot_align_mask: (align_of::<DictionaryEntry_vector_i32>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_9456::destroy_slot_fn_impl),
});

pub static DtorPolicy_R_169d_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<string>() as u32,
    slot_align_mask: (align_of::<string>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_FlatHashSetPolicy_string::destroy_slot_fn_impl),
});

pub static DtorPolicy_R_1146_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<DictionaryEntry_vector_u16>() as u32,
    slot_align_mask: (align_of::<DictionaryEntry_vector_u16>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_ea0c::destroy_slot_fn_impl),
});

pub static DtorPolicy_R_9835_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<DictionaryEntry_string>() as u32,
    slot_align_mask: (align_of::<DictionaryEntry_string>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2a54::destroy_slot_fn_impl),
});

pub static DtorPolicy_R_ab29_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type_string_unique_ptr_MoveOnlyAny>() as u32,
    slot_align_mask: (align_of::<map_slot_type_string_unique_ptr_MoveOnlyAny>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_79d1::destroy_slot_fn_impl),
});

pub static DtorPolicy_R_a5a2_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<u32>() as u32,
    slot_align_mask: (align_of::<u32>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_1128::destroy_slot_fn_impl),
});

// For trivially relocatable types we use memcpy directly. This allows us to
// share the same function body for raw_hash_set instantiations that have the
// same slot size as long as they are relocatable.
// Separate function for relocating single slot cause significant binary bloat.
#[inline(never)]
pub unsafe fn TransferNRelocatable_1(p1: *mut rt::c_void, dst: *mut rt::c_void, src: *mut rt::c_void, count: usize) {
    // TODO(b/382423690): Experiment with making specialization for power of 2 and
    // non power of 2. This would require passing the size of the slot.
    rt::memcpy(dst, src, 1usize.wrapping_mul(count));
}

#[inline(never)]
pub unsafe fn TransferNRelocatable_2(p1: *mut rt::c_void, dst: *mut rt::c_void, src: *mut rt::c_void, count: usize) {
    // TODO(b/382423690): Experiment with making specialization for power of 2 and
    // non power of 2. This would require passing the size of the slot.
    rt::memcpy(dst, src, 2usize.wrapping_mul(count));
}

// A SwissTable.
//
// Policy: a policy defines how to perform different operations on
// the slots of the hashtable (see hash_policy_traits.h for the full interface
// of policy).
//
// Params...: a variadic list of parameters that allows us to omit default
//            types. This reduces the mangled name of the class and the size of
//            debug strings like __PRETTY_FUNCTION__. Default types do not give
//            any new information.
//
// Hash: a (possibly polymorphic) functor that hashes keys of the hashtable. The
// functor should accept a key and return size_t as hash. For best performance
// it is important that the hash function provides high entropy across all bits
// of the hash.
// This is the first element in `Params...` if it exists, or Policy::DefaultHash
// otherwise.
//
// Eq: a (possibly polymorphic) functor that compares two keys for equality. It
// should accept two (of possibly different type) keys and return a bool: true
// if they are equal, false if they are not. If two keys compare equal, then
// their hash values as defined by Hash MUST be equal.
// This is the second element in `Params...` if it exists, or Policy::DefaultEq
// otherwise.
//
// Allocator: an Allocator
// [https://en.cppreference.com/w/cpp/named_req/Allocator] with which
// the storage of the hashtable will be allocated and the elements will be
// constructed and destroyed.
// This is the third element in `Params...` if it exists, or
// Policy::DefaultAlloc otherwise.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_2414 {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashMapPolicy_i32_i32 {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_4579 {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_e872 {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashMapPolicy_string_string {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_79d1 {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashMapPolicy_usize_i32 {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_5a1e {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_2a54 {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_9456 {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_939e {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_ea0c {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_3b56 {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_dc7d {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_string {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_u8 {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_u32 {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_u16 {
    // `common_` must be the first member: type erased functions cast
    // `CommonFields*` to `raw_hash_set*`.
    pub common_: CommonFields,
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn SooEnabled() -> bool {
        FitsInSooSlot(size_of::<map_slot_type_FastTypeIdType_fn>(), align_of::<map_slot_type_FastTypeIdType_fn>())
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn SooEnabled() -> bool {
        FitsInSooSlot(size_of::<map_slot_type_i32_i32>(), align_of::<map_slot_type_i32_i32>())
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn SooEnabled() -> bool {
        FitsInSooSlot(
            size_of::<map_slot_type_i32_vector_ASTNode_ptr>(),
            align_of::<map_slot_type_i32_vector_ASTNode_ptr>(),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn SooEnabled() -> bool {
        FitsInSooSlot(size_of::<map_slot_type_State_ptr_i32>(), align_of::<map_slot_type_State_ptr_i32>())
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn SooEnabled() -> bool {
        FitsInSooSlot(size_of::<map_slot_type_Regexp_ptr_i32>(), align_of::<map_slot_type_Regexp_ptr_i32>())
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn SooEnabled() -> bool {
        FitsInSooSlot(size_of::<map_slot_type_string_pair_fn_fn>(), align_of::<map_slot_type_string_pair_fn_fn>())
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string {
    #[inline]
    pub unsafe fn SooEnabled() -> bool {
        FitsInSooSlot(size_of::<map_slot_type_string_string>(), align_of::<map_slot_type_string_string>())
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn SooEnabled() -> bool {
        FitsInSooSlot(
            size_of::<map_slot_type_string_unique_ptr_MoveOnlyAny>(),
            align_of::<map_slot_type_string_unique_ptr_MoveOnlyAny>(),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn SooEnabled() -> bool {
        FitsInSooSlot(size_of::<map_slot_type_usize_i32>(), align_of::<map_slot_type_usize_i32>())
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn SooEnabled() -> bool {
        FitsInSooSlot(size_of::<map_slot_type_SnapshotScopeId_9cc0>(), align_of::<map_slot_type_SnapshotScopeId_9cc0>())
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn SooEnabled() -> bool {
        FitsInSooSlot(size_of::<DictionaryEntry_string>(), align_of::<DictionaryEntry_string>())
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn SooEnabled() -> bool {
        FitsInSooSlot(size_of::<DictionaryEntry_vector_i32>(), align_of::<DictionaryEntry_vector_i32>())
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn SooEnabled() -> bool {
        FitsInSooSlot(size_of::<DictionaryEntry_vector_u8>(), align_of::<DictionaryEntry_vector_u8>())
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn SooEnabled() -> bool {
        FitsInSooSlot(size_of::<DictionaryEntry_vector_u16>(), align_of::<DictionaryEntry_vector_u16>())
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn SooEnabled() -> bool { FitsInSooSlot(size_of::<*mut DFA_State>(), align_of::<*mut DFA_State>()) }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn SooEnabled() -> bool { FitsInSooSlot(size_of::<*mut Prefilter>(), align_of::<*mut Prefilter>()) }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn SooEnabled() -> bool { FitsInSooSlot(size_of::<string>(), align_of::<string>()) }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn SooEnabled() -> bool { FitsInSooSlot(size_of::<u8>(), align_of::<u8>()) }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn SooEnabled() -> bool { FitsInSooSlot(size_of::<u32>(), align_of::<u32>()) }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn SooEnabled() -> bool { FitsInSooSlot(size_of::<u16>(), align_of::<u16>()) }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn DefaultCapacity() -> usize { if Self::SooEnabled() { SooCapacity() } else { 0 } }
}

impl raw_hash_set_2414 {
    // Whether this table is in SOO mode or non-SOO mode.
    #[inline]
    pub unsafe fn is_soo(this: *const Self) -> bool {
        Self::SooEnabled() && Self::maybe_invalid_capacity(this).is_small()
    }

    #[inline]
    pub unsafe fn is_full_soo(this: *const Self) -> bool { Self::is_soo(this) && !Self::empty_when_small(this) }

    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_FlatHashMapPolicy_string_string {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn is_small(this: *const Self) -> bool { (*Self::common_const(this)).is_small() }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn empty_when_small(this: *const Self) -> bool { (*Self::common_const(this)).empty_when_small() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_2414_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut map_slot_type_FastTypeIdType_fn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashMapPolicy_i32_i32_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut map_slot_type_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_4579_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut map_slot_type_i32_vector_ASTNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut map_slot_type_State_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut map_slot_type_Regexp_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_e872_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut map_slot_type_string_pair_fn_fn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashMapPolicy_string_string_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut map_slot_type_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_79d1_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashMapPolicy_usize_i32_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut map_slot_type_usize_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_5a1e_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut map_slot_type_SnapshotScopeId_9cc0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_2a54_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut DictionaryEntry_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_9456_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut DictionaryEntry_vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_939e_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut DictionaryEntry_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_ea0c_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut DictionaryEntry_vector_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_3b56_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut *mut DFA_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_dc7d_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut *mut Prefilter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_string_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_u8_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_u32_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_u16_iterator {
    pub ctrl_: *mut ctrl_t,
    pub slot_: *mut u16,
}

impl raw_hash_set_2414_iterator {
    // PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_FastTypeIdType_fn {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }
}

impl raw_hash_set_4579_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_i32_vector_ASTNode_ptr {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }
}

impl raw_hash_set_e872_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_pair_fn_fn {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_string {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }
}

impl raw_hash_set_79d1_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_f1fd {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_usize_i32 {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }
}

impl raw_hash_set_5a1e_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_7fba {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }
}

impl raw_hash_set_2a54_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const DictionaryEntry_string {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }
}

impl raw_hash_set_9456_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const DictionaryEntry_vector_i32 {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }
}

impl raw_hash_set_939e_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const DictionaryEntry_vector_u8 {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }
}

impl raw_hash_set_ea0c_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const DictionaryEntry_vector_u16 {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }
}

impl raw_hash_set_3b56_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const *mut DFA_State {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }
}

impl raw_hash_set_dc7d_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const *mut Prefilter {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const u8 {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const u32 {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const u16 {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref()
    }
}

impl raw_hash_set_2414_iterator {
    // PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_FastTypeIdType_fn {
        Self::assert_is_full(this, c"operator->".as_ptr());
        Self::op_deref(this)
    }
}

impl raw_hash_set_e872_iterator {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_pair_fn_fn {
        Self::assert_is_full(this, c"operator->".as_ptr());
        Self::op_deref(this)
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32_iterator {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_usize_i32 {
        Self::assert_is_full(this, c"operator->".as_ptr());
        Self::op_deref(this)
    }
}

impl raw_hash_set_5a1e_iterator {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_7fba {
        Self::assert_is_full(this, c"operator->".as_ptr());
        Self::op_deref(this)
    }
}

impl raw_hash_set_4579_iterator {
    // PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl_ = (*this).ctrl_.add(1);
        (*this).slot_ = (*this).slot_.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl_ == ctrl_t_::kSentinel {
            (*this).slot_ = std::ptr::null_mut::<map_slot_type_i32_vector_ASTNode_ptr>();
        }
        this
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl_ = (*this).ctrl_.add(1);
        (*this).slot_ = (*this).slot_.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl_ == ctrl_t_::kSentinel {
            (*this).slot_ = std::ptr::null_mut::<map_slot_type_string_string>();
        }
        this
    }
}

impl raw_hash_set_79d1_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl_ = (*this).ctrl_.add(1);
        (*this).slot_ = (*this).slot_.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl_ == ctrl_t_::kSentinel {
            (*this).slot_ = std::ptr::null_mut::<map_slot_type_string_unique_ptr_MoveOnlyAny>();
        }
        this
    }
}

impl raw_hash_set_2a54_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl_ = (*this).ctrl_.add(1);
        (*this).slot_ = (*this).slot_.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl_ == ctrl_t_::kSentinel {
            (*this).slot_ = std::ptr::null_mut::<DictionaryEntry_string>();
        }
        this
    }
}

impl raw_hash_set_9456_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl_ = (*this).ctrl_.add(1);
        (*this).slot_ = (*this).slot_.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl_ == ctrl_t_::kSentinel {
            (*this).slot_ = std::ptr::null_mut::<DictionaryEntry_vector_i32>();
        }
        this
    }
}

impl raw_hash_set_939e_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl_ = (*this).ctrl_.add(1);
        (*this).slot_ = (*this).slot_.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl_ == ctrl_t_::kSentinel {
            (*this).slot_ = std::ptr::null_mut::<DictionaryEntry_vector_u8>();
        }
        this
    }
}

impl raw_hash_set_ea0c_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl_ = (*this).ctrl_.add(1);
        (*this).slot_ = (*this).slot_.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl_ == ctrl_t_::kSentinel {
            (*this).slot_ = std::ptr::null_mut::<DictionaryEntry_vector_u16>();
        }
        this
    }
}

impl raw_hash_set_3b56_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl_ = (*this).ctrl_.add(1);
        (*this).slot_ = (*this).slot_.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl_ == ctrl_t_::kSentinel {
            (*this).slot_ = std::ptr::null_mut::<*mut DFA_State>();
        }
        this
    }
}

impl raw_hash_set_dc7d_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl_ = (*this).ctrl_.add(1);
        (*this).slot_ = (*this).slot_.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl_ == ctrl_t_::kSentinel {
            (*this).slot_ = std::ptr::null_mut::<*mut Prefilter>();
        }
        this
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl_ = (*this).ctrl_.add(1);
        (*this).slot_ = (*this).slot_.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl_ == ctrl_t_::kSentinel {
            (*this).slot_ = std::ptr::null_mut::<u8>();
        }
        this
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl_ = (*this).ctrl_.add(1);
        (*this).slot_ = (*this).slot_.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl_ == ctrl_t_::kSentinel {
            (*this).slot_ = std::ptr::null_mut::<u32>();
        }
        this
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Self::assert_is_full(this, c"operator++".as_ptr());
        (*this).ctrl_ = (*this).ctrl_.add(1);
        (*this).slot_ = (*this).slot_.add(1);
        Self::skip_empty_or_deleted(this);
        if *(*this).ctrl_ == ctrl_t_::kSentinel {
            (*this).slot_ = std::ptr::null_mut::<u16>();
        }
        this
    }
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_ec1b2(
    a: *const raw_hash_set_FlatHashSetPolicy_u8_iterator,
    b: *const raw_hash_set_FlatHashSetPolicy_u8_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_96edf(
    a: *const raw_hash_set_2414_iterator,
    b: *const raw_hash_set_2414_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_15fbe(
    a: *const raw_hash_set_FlatHashMapPolicy_string_string_iterator,
    b: *const raw_hash_set_FlatHashMapPolicy_string_string_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_6920a(
    a: *const raw_hash_set_2a54_iterator,
    b: *const raw_hash_set_2a54_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_ed426(
    a: *const raw_hash_set_939e_iterator,
    b: *const raw_hash_set_939e_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_46a8b(
    a: *const raw_hash_set_9456_iterator,
    b: *const raw_hash_set_9456_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_824f9(
    a: *const raw_hash_set_79d1_iterator,
    b: *const raw_hash_set_79d1_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_7e09f(
    a: *const raw_hash_set_4579_iterator,
    b: *const raw_hash_set_4579_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_11e85(
    a: *const raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator,
    b: *const raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_adc8b(
    a: *const raw_hash_set_5a1e_iterator,
    b: *const raw_hash_set_5a1e_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_86e1f(
    a: *const raw_hash_set_ea0c_iterator,
    b: *const raw_hash_set_ea0c_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_cd5f6(
    a: *const raw_hash_set_dc7d_iterator,
    b: *const raw_hash_set_dc7d_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_6d81f(
    a: *const raw_hash_set_FlatHashSetPolicy_u32_iterator,
    b: *const raw_hash_set_FlatHashSetPolicy_u32_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_3b486(
    a: *const raw_hash_set_3b56_iterator,
    b: *const raw_hash_set_3b56_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_569ef(
    a: *const raw_hash_set_e872_iterator,
    b: *const raw_hash_set_e872_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_6a941(
    a: *const raw_hash_set_FlatHashSetPolicy_u16_iterator,
    b: *const raw_hash_set_FlatHashSetPolicy_u16_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_eq_iterator_ref_iterator_ref_ab982(
    a: *const raw_hash_set_FlatHashMapPolicy_usize_i32_iterator,
    b: *const raw_hash_set_FlatHashMapPolicy_usize_i32_iterator,
) -> bool {
    AssertIsValidForComparison_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertIsValidForComparison_void(
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*b).slot_ as *const rt::c_void,
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    AssertSameContainer_void(
        &raw const (*a).ctrl_ as *const *const ctrl_t,
        &raw const (*b).ctrl_ as *const *const ctrl_t,
        (*a).slot_ as *const rt::c_void,
        (*b).slot_ as *const rt::c_void,
        (*(a as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
        (*(b as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
    );
    (*a).unchecked_equals(*b)
}

#[inline]
pub unsafe fn container_internal_op_ne_iterator_ref_iterator_ref_ed889(
    a: *const raw_hash_set_FlatHashSetPolicy_u8_iterator,
    b: *const raw_hash_set_FlatHashSetPolicy_u8_iterator,
) -> bool {
    !container_internal_op_eq_iterator_ref_iterator_ref_ec1b2(a, b)
}

#[inline]
pub unsafe fn container_internal_op_ne_iterator_ref_iterator_ref_9c171(
    a: *const raw_hash_set_2a54_iterator,
    b: *const raw_hash_set_2a54_iterator,
) -> bool {
    !container_internal_op_eq_iterator_ref_iterator_ref_6920a(a, b)
}

#[inline]
pub unsafe fn container_internal_op_ne_iterator_ref_iterator_ref_93539(
    a: *const raw_hash_set_939e_iterator,
    b: *const raw_hash_set_939e_iterator,
) -> bool {
    !container_internal_op_eq_iterator_ref_iterator_ref_ed426(a, b)
}

#[inline]
pub unsafe fn container_internal_op_ne_iterator_ref_iterator_ref_89a4f(
    a: *const raw_hash_set_9456_iterator,
    b: *const raw_hash_set_9456_iterator,
) -> bool {
    !container_internal_op_eq_iterator_ref_iterator_ref_46a8b(a, b)
}

#[inline]
pub unsafe fn container_internal_op_ne_iterator_ref_iterator_ref_6d12a(
    a: *const raw_hash_set_79d1_iterator,
    b: *const raw_hash_set_79d1_iterator,
) -> bool {
    !container_internal_op_eq_iterator_ref_iterator_ref_824f9(a, b)
}

#[inline]
pub unsafe fn container_internal_op_ne_iterator_ref_iterator_ref_09571(
    a: *const raw_hash_set_4579_iterator,
    b: *const raw_hash_set_4579_iterator,
) -> bool {
    !container_internal_op_eq_iterator_ref_iterator_ref_7e09f(a, b)
}

#[inline]
pub unsafe fn container_internal_op_ne_iterator_ref_iterator_ref_966e6(
    a: *const raw_hash_set_5a1e_iterator,
    b: *const raw_hash_set_5a1e_iterator,
) -> bool {
    !container_internal_op_eq_iterator_ref_iterator_ref_adc8b(a, b)
}

#[inline]
pub unsafe fn container_internal_op_ne_iterator_ref_iterator_ref_8989f(
    a: *const raw_hash_set_ea0c_iterator,
    b: *const raw_hash_set_ea0c_iterator,
) -> bool {
    !container_internal_op_eq_iterator_ref_iterator_ref_86e1f(a, b)
}

#[inline]
pub unsafe fn container_internal_op_ne_iterator_ref_iterator_ref_13617(
    a: *const raw_hash_set_FlatHashSetPolicy_u32_iterator,
    b: *const raw_hash_set_FlatHashSetPolicy_u32_iterator,
) -> bool {
    !container_internal_op_eq_iterator_ref_iterator_ref_6d81f(a, b)
}

#[inline]
pub unsafe fn container_internal_op_ne_iterator_ref_iterator_ref_522b3(
    a: *const raw_hash_set_3b56_iterator,
    b: *const raw_hash_set_3b56_iterator,
) -> bool {
    !container_internal_op_eq_iterator_ref_iterator_ref_3b486(a, b)
}

#[inline]
pub unsafe fn container_internal_op_ne_iterator_ref_iterator_ref_470e3(
    a: *const raw_hash_set_e872_iterator,
    b: *const raw_hash_set_e872_iterator,
) -> bool {
    !container_internal_op_eq_iterator_ref_iterator_ref_569ef(a, b)
}

#[inline]
pub unsafe fn container_internal_op_ne_iterator_ref_iterator_ref_2b836(
    a: *const raw_hash_set_FlatHashSetPolicy_u16_iterator,
    b: *const raw_hash_set_FlatHashSetPolicy_u16_iterator,
) -> bool {
    !container_internal_op_eq_iterator_ref_iterator_ref_6a941(a, b)
}

#[inline]
pub unsafe fn container_internal_op_ne_iterator_ref_iterator_ref_70aff(
    a: *const raw_hash_set_FlatHashMapPolicy_usize_i32_iterator,
    b: *const raw_hash_set_FlatHashMapPolicy_usize_i32_iterator,
) -> bool {
    !container_internal_op_eq_iterator_ref_iterator_ref_ab982(a, b)
}

impl raw_hash_set_2414_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(
        ctrl: *mut ctrl_t,
        slot: *mut map_slot_type_FastTypeIdType_fn,
        generation_ptr: *const u8,
    ) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32_iterator {
    #[inline]
    pub unsafe fn new(ctrl: *mut ctrl_t, slot: *mut map_slot_type_i32_i32, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_4579_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(
        ctrl: *mut ctrl_t,
        slot: *mut map_slot_type_i32_vector_ASTNode_ptr,
        generation_ptr: *const u8,
    ) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(
        ctrl: *mut ctrl_t,
        slot: *mut map_slot_type_State_ptr_i32,
        generation_ptr: *const u8,
    ) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(
        ctrl: *mut ctrl_t,
        slot: *mut map_slot_type_Regexp_ptr_i32,
        generation_ptr: *const u8,
    ) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_e872_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(
        ctrl: *mut ctrl_t,
        slot: *mut map_slot_type_string_pair_fn_fn,
        generation_ptr: *const u8,
    ) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(
        ctrl: *mut ctrl_t,
        slot: *mut map_slot_type_string_string,
        generation_ptr: *const u8,
    ) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_79d1_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(
        ctrl: *mut ctrl_t,
        slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        generation_ptr: *const u8,
    ) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(
        ctrl: *mut ctrl_t,
        slot: *mut map_slot_type_usize_i32,
        generation_ptr: *const u8,
    ) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_5a1e_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(
        ctrl: *mut ctrl_t,
        slot: *mut map_slot_type_SnapshotScopeId_9cc0,
        generation_ptr: *const u8,
    ) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_2a54_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(
        ctrl: *mut ctrl_t,
        slot: *mut DictionaryEntry_string,
        generation_ptr: *const u8,
    ) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_9456_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(
        ctrl: *mut ctrl_t,
        slot: *mut DictionaryEntry_vector_i32,
        generation_ptr: *const u8,
    ) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_939e_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(
        ctrl: *mut ctrl_t,
        slot: *mut DictionaryEntry_vector_u8,
        generation_ptr: *const u8,
    ) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_ea0c_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(
        ctrl: *mut ctrl_t,
        slot: *mut DictionaryEntry_vector_u16,
        generation_ptr: *const u8,
    ) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_3b56_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(ctrl: *mut ctrl_t, slot: *mut *mut DFA_State, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_dc7d_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(ctrl: *mut ctrl_t, slot: *mut *mut Prefilter, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(ctrl: *mut ctrl_t, slot: *mut string, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(ctrl: *mut ctrl_t, slot: *mut u8, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(ctrl: *mut ctrl_t, slot: *mut u32, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16_iterator {
    #[inline]
    pub unsafe fn new_ctrl_t_ptr(ctrl: *mut ctrl_t, slot: *mut u16, generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: ctrl, slot_: slot }
    }
}

impl raw_hash_set_2414_iterator {
    // For end() iterators.
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<map_slot_type_FastTypeIdType_fn>() }
    }
}

impl raw_hash_set_4579_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self {
            ctrl_: std::ptr::null_mut::<ctrl_t>(),
            slot_: std::ptr::null_mut::<map_slot_type_i32_vector_ASTNode_ptr>(),
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<map_slot_type_State_ptr_i32>() }
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<map_slot_type_Regexp_ptr_i32>() }
    }
}

impl raw_hash_set_e872_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<map_slot_type_string_pair_fn_fn>() }
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<map_slot_type_string_string>() }
    }
}

impl raw_hash_set_79d1_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self {
            ctrl_: std::ptr::null_mut::<ctrl_t>(),
            slot_: std::ptr::null_mut::<map_slot_type_string_unique_ptr_MoveOnlyAny>(),
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<map_slot_type_usize_i32>() }
    }
}

impl raw_hash_set_5a1e_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self {
            ctrl_: std::ptr::null_mut::<ctrl_t>(),
            slot_: std::ptr::null_mut::<map_slot_type_SnapshotScopeId_9cc0>(),
        }
    }
}

impl raw_hash_set_2a54_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<DictionaryEntry_string>() }
    }
}

impl raw_hash_set_9456_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<DictionaryEntry_vector_i32>() }
    }
}

impl raw_hash_set_939e_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<DictionaryEntry_vector_u8>() }
    }
}

impl raw_hash_set_ea0c_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<DictionaryEntry_vector_u16>() }
    }
}

impl raw_hash_set_3b56_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<*mut DFA_State>() }
    }
}

impl raw_hash_set_dc7d_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<*mut Prefilter>() }
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<string>() }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<u8>() }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<u32>() }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16_iterator {
    #[inline]
    pub unsafe fn new(generation_ptr: *const u8) -> Self {
        _ = HashSetIteratorGenerationInfoDisabled::new(generation_ptr);
        Self { ctrl_: std::ptr::null_mut::<ctrl_t>(), slot_: std::ptr::null_mut::<u16>() }
    }
}

impl raw_hash_set_2414_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }
}

impl raw_hash_set_4579_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }
}

impl raw_hash_set_e872_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }
}

impl raw_hash_set_79d1_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }
}

impl raw_hash_set_5a1e_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }
}

impl raw_hash_set_2a54_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }
}

impl raw_hash_set_9456_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }
}

impl raw_hash_set_939e_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }
}

impl raw_hash_set_ea0c_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }
}

impl raw_hash_set_3b56_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }
}

impl raw_hash_set_dc7d_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16_iterator {
    #[inline]
    pub unsafe fn assert_is_full(this: *const Self, operation: *const i8) {
        AssertIsFull_void(
            &raw const (*this).ctrl_ as *const *const ctrl_t,
            (*this).slot_ as *const rt::c_void,
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation(),
            (*(this as *const HashSetIteratorGenerationInfoDisabled)).generation_ptr(),
            operation,
        );
    }
}

impl raw_hash_set_4579_iterator {
    // Fixes up `ctrl_` to point to a full or sentinel by advancing `ctrl_` and
    // `slot_` until they reach one.
    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while IsEmptyOrDeleted(*(*this).ctrl_) {
            (*this).ctrl_ = (*this).ctrl_.add(1);
            (*this).slot_ = (*this).slot_.add(1);
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string_iterator {
    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while IsEmptyOrDeleted(*(*this).ctrl_) {
            (*this).ctrl_ = (*this).ctrl_.add(1);
            (*this).slot_ = (*this).slot_.add(1);
        }
    }
}

impl raw_hash_set_79d1_iterator {
    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while IsEmptyOrDeleted(*(*this).ctrl_) {
            (*this).ctrl_ = (*this).ctrl_.add(1);
            (*this).slot_ = (*this).slot_.add(1);
        }
    }
}

impl raw_hash_set_2a54_iterator {
    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while IsEmptyOrDeleted(*(*this).ctrl_) {
            (*this).ctrl_ = (*this).ctrl_.add(1);
            (*this).slot_ = (*this).slot_.add(1);
        }
    }
}

impl raw_hash_set_9456_iterator {
    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while IsEmptyOrDeleted(*(*this).ctrl_) {
            (*this).ctrl_ = (*this).ctrl_.add(1);
            (*this).slot_ = (*this).slot_.add(1);
        }
    }
}

impl raw_hash_set_939e_iterator {
    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while IsEmptyOrDeleted(*(*this).ctrl_) {
            (*this).ctrl_ = (*this).ctrl_.add(1);
            (*this).slot_ = (*this).slot_.add(1);
        }
    }
}

impl raw_hash_set_ea0c_iterator {
    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while IsEmptyOrDeleted(*(*this).ctrl_) {
            (*this).ctrl_ = (*this).ctrl_.add(1);
            (*this).slot_ = (*this).slot_.add(1);
        }
    }
}

impl raw_hash_set_3b56_iterator {
    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while IsEmptyOrDeleted(*(*this).ctrl_) {
            (*this).ctrl_ = (*this).ctrl_.add(1);
            (*this).slot_ = (*this).slot_.add(1);
        }
    }
}

impl raw_hash_set_dc7d_iterator {
    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while IsEmptyOrDeleted(*(*this).ctrl_) {
            (*this).ctrl_ = (*this).ctrl_.add(1);
            (*this).slot_ = (*this).slot_.add(1);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8_iterator {
    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while IsEmptyOrDeleted(*(*this).ctrl_) {
            (*this).ctrl_ = (*this).ctrl_.add(1);
            (*this).slot_ = (*this).slot_.add(1);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32_iterator {
    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while IsEmptyOrDeleted(*(*this).ctrl_) {
            (*this).ctrl_ = (*this).ctrl_.add(1);
            (*this).slot_ = (*this).slot_.add(1);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16_iterator {
    #[inline]
    pub unsafe fn skip_empty_or_deleted(this: *mut Self) {
        while IsEmptyOrDeleted(*(*this).ctrl_) {
            (*this).ctrl_ = (*this).ctrl_.add(1);
            (*this).slot_ = (*this).slot_.add(1);
        }
    }
}

impl raw_hash_set_2414_iterator {
    // An equality check which skips ABSL Hardening iterator invalidation
    // checks.
    // Should be used when the lifetimes of the iterators are well-enough
    // understood to prove that they cannot be invalid.
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_4579_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_e872_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_FlatHashMapPolicy_string_string_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_79d1_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_5a1e_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_2a54_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_9456_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_939e_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_ea0c_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_3b56_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_dc7d_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_FlatHashSetPolicy_string_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_FlatHashSetPolicy_u8_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_FlatHashSetPolicy_u32_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_FlatHashSetPolicy_u16_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.slot_ == b.slot() }
}

impl raw_hash_set_2414_iterator {
    // Dereferences the iterator without ABSL Hardening iterator invalidation
    // checks.
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *mut pair_const_FastTypeIdType_fn {
        common_policy_traits_32d7::element_523a(self.slot_)
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *mut pair_const_i32_i32 {
        common_policy_traits_FlatHashMapPolicy_i32_i32::element_FlatHashMapPolicy_i32_i32(self.slot_)
    }
}

impl raw_hash_set_4579_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *mut pair_const_i32_vector_ASTNode_ptr {
        common_policy_traits_602a::element_53bd(self.slot_)
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *mut pair_const_State_ptr_i32 {
        common_policy_traits_FlatHashMapPolicy_State_ptr_i32::element_FlatHashMapPolicy_State_ptr_i32(self.slot_)
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *mut pair_const_Regexp_ptr_i32 {
        common_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32::element_FlatHashMapPolicy_Regexp_ptr_i32(self.slot_)
    }
}

impl raw_hash_set_e872_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *mut pair_const_string_pair_fn_fn {
        common_policy_traits_161d::element_7e4b(self.slot_)
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *mut pair_const_string_string {
        common_policy_traits_FlatHashMapPolicy_string_string::element_FlatHashMapPolicy_string_string(self.slot_)
    }
}

impl raw_hash_set_79d1_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *mut pair_const_string_f1fd {
        common_policy_traits_45f0::element_3715(self.slot_)
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *mut pair_const_usize_i32 {
        common_policy_traits_FlatHashMapPolicy_usize_i32::element_FlatHashMapPolicy_usize_i32(self.slot_)
    }
}

impl raw_hash_set_5a1e_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *mut pair_7fba { common_policy_traits_2cc3::element_20dc(self.slot_) }
}

impl raw_hash_set_2a54_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *const DictionaryEntry_string {
        common_policy_traits_d02b::element_e2a7(self.slot_)
    }
}

impl raw_hash_set_9456_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *const DictionaryEntry_vector_i32 {
        common_policy_traits_9972::element_cdd4(self.slot_)
    }
}

impl raw_hash_set_939e_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *const DictionaryEntry_vector_u8 {
        common_policy_traits_9307::element_f92d(self.slot_)
    }
}

impl raw_hash_set_ea0c_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *const DictionaryEntry_vector_u16 {
        common_policy_traits_da82::element_bfb9(self.slot_)
    }
}

impl raw_hash_set_3b56_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *const *mut DFA_State {
        common_policy_traits_FlatHashSetPolicy_State_ptr::element_FlatHashSetPolicy_State_ptr(self.slot_)
    }
}

impl raw_hash_set_dc7d_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *const *mut Prefilter {
        common_policy_traits_FlatHashSetPolicy_Prefilter_ptr::element_FlatHashSetPolicy_Prefilter_ptr(self.slot_)
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *const u8 {
        common_policy_traits_FlatHashSetPolicy_u8::element_FlatHashSetPolicy_u8(self.slot_)
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *const u32 {
        common_policy_traits_FlatHashSetPolicy_u32::element_FlatHashSetPolicy_u32(self.slot_)
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16_iterator {
    #[inline]
    pub unsafe fn unchecked_deref(self) -> *const u16 {
        common_policy_traits_FlatHashSetPolicy_u16::element_FlatHashSetPolicy_u16(self.slot_)
    }
}

impl raw_hash_set_2414_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut map_slot_type_FastTypeIdType_fn { self.slot_ }
}

impl raw_hash_set_4579_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut map_slot_type_i32_vector_ASTNode_ptr { self.slot_ }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut map_slot_type_State_ptr_i32 { self.slot_ }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut map_slot_type_Regexp_ptr_i32 { self.slot_ }
}

impl raw_hash_set_e872_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut map_slot_type_string_pair_fn_fn { self.slot_ }
}

impl raw_hash_set_FlatHashMapPolicy_string_string_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut map_slot_type_string_string { self.slot_ }
}

impl raw_hash_set_79d1_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut map_slot_type_string_unique_ptr_MoveOnlyAny { self.slot_ }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut map_slot_type_usize_i32 { self.slot_ }
}

impl raw_hash_set_5a1e_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut map_slot_type_SnapshotScopeId_9cc0 { self.slot_ }
}

impl raw_hash_set_2a54_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut DictionaryEntry_string { self.slot_ }
}

impl raw_hash_set_9456_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut DictionaryEntry_vector_i32 { self.slot_ }
}

impl raw_hash_set_939e_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut DictionaryEntry_vector_u8 { self.slot_ }
}

impl raw_hash_set_ea0c_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut DictionaryEntry_vector_u16 { self.slot_ }
}

impl raw_hash_set_3b56_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut *mut DFA_State { self.slot_ }
}

impl raw_hash_set_dc7d_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut *mut Prefilter { self.slot_ }
}

impl raw_hash_set_FlatHashSetPolicy_string_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut string { self.slot_ }
}

impl raw_hash_set_FlatHashSetPolicy_u8_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut u8 { self.slot_ }
}

impl raw_hash_set_FlatHashSetPolicy_u32_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut u32 { self.slot_ }
}

impl raw_hash_set_FlatHashSetPolicy_u16_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut u16 { self.slot_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_2414_const_iterator {
    pub inner_: raw_hash_set_2414_iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_const_iterator {
    pub inner_: raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashMapPolicy_string_string_const_iterator {
    pub inner_: raw_hash_set_FlatHashMapPolicy_string_string_iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashMapPolicy_usize_i32_const_iterator {
    pub inner_: raw_hash_set_FlatHashMapPolicy_usize_i32_iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_dc7d_const_iterator {
    pub inner_: raw_hash_set_dc7d_iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_string_const_iterator {
    pub inner_: raw_hash_set_FlatHashSetPolicy_string_iterator,
}

impl raw_hash_set_2414_const_iterator {
    // Implicit construction from iterator.
    #[inline]
    pub unsafe fn new(i: raw_hash_set_2414_iterator) -> Self { Self { inner_: i } }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_const_iterator {
    #[inline]
    pub unsafe fn new(i: raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator) -> Self { Self { inner_: i } }
}

impl raw_hash_set_FlatHashMapPolicy_string_string_const_iterator {
    #[inline]
    pub unsafe fn new(i: raw_hash_set_FlatHashMapPolicy_string_string_iterator) -> Self { Self { inner_: i } }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32_const_iterator {
    #[inline]
    pub unsafe fn new(i: raw_hash_set_FlatHashMapPolicy_usize_i32_iterator) -> Self { Self { inner_: i } }
}

impl raw_hash_set_dc7d_const_iterator {
    #[inline]
    pub unsafe fn new(i: raw_hash_set_dc7d_iterator) -> Self { Self { inner_: i } }
}

impl raw_hash_set_FlatHashSetPolicy_string_const_iterator {
    #[inline]
    pub unsafe fn new(i: raw_hash_set_FlatHashSetPolicy_string_iterator) -> Self { Self { inner_: i } }
}

impl raw_hash_set_FlatHashMapPolicy_string_string_const_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_string {
        raw_hash_set_FlatHashMapPolicy_string_string_iterator::op_deref(&raw const (*this).inner_)
    }
}

impl raw_hash_set_dc7d_const_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const *mut Prefilter {
        raw_hash_set_dc7d_iterator::op_deref(&raw const (*this).inner_)
    }
}

impl raw_hash_set_2414_const_iterator {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_FastTypeIdType_fn {
        raw_hash_set_2414_iterator::op_arrow(&raw const (*this).inner_)
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32_const_iterator {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_usize_i32 {
        raw_hash_set_FlatHashMapPolicy_usize_i32_iterator::op_arrow(&raw const (*this).inner_)
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string_const_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        raw_hash_set_FlatHashMapPolicy_string_string_iterator::op_inc(&raw mut (*this).inner_);
        this
    }
}

impl raw_hash_set_dc7d_const_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        raw_hash_set_dc7d_iterator::op_inc(&raw mut (*this).inner_);
        this
    }
}

#[inline]
pub unsafe fn container_internal_op_eq_const_iterator_ref_const_iterator_ref_b8c88(
    a: *const raw_hash_set_2414_const_iterator,
    b: *const raw_hash_set_2414_const_iterator,
) -> bool {
    container_internal_op_eq_iterator_ref_iterator_ref_96edf(&raw const (*a).inner_, &raw const (*b).inner_)
}

#[inline]
pub unsafe fn container_internal_op_eq_const_iterator_ref_const_iterator_ref_33047(
    a: *const raw_hash_set_FlatHashMapPolicy_usize_i32_const_iterator,
    b: *const raw_hash_set_FlatHashMapPolicy_usize_i32_const_iterator,
) -> bool {
    container_internal_op_eq_iterator_ref_iterator_ref_ab982(&raw const (*a).inner_, &raw const (*b).inner_)
}

#[inline]
pub unsafe fn container_internal_op_eq_const_iterator_ref_const_iterator_ref_c8454(
    a: *const raw_hash_set_dc7d_const_iterator,
    b: *const raw_hash_set_dc7d_const_iterator,
) -> bool {
    container_internal_op_eq_iterator_ref_iterator_ref_cd5f6(&raw const (*a).inner_, &raw const (*b).inner_)
}

#[inline]
pub unsafe fn container_internal_op_eq_const_iterator_ref_const_iterator_ref_2eeac(
    a: *const raw_hash_set_FlatHashMapPolicy_string_string_const_iterator,
    b: *const raw_hash_set_FlatHashMapPolicy_string_string_const_iterator,
) -> bool {
    container_internal_op_eq_iterator_ref_iterator_ref_15fbe(&raw const (*a).inner_, &raw const (*b).inner_)
}

#[inline]
pub unsafe fn container_internal_op_ne_const_iterator_ref_const_iterator_ref_7fc7f(
    a: *const raw_hash_set_FlatHashMapPolicy_usize_i32_const_iterator,
    b: *const raw_hash_set_FlatHashMapPolicy_usize_i32_const_iterator,
) -> bool {
    !container_internal_op_eq_const_iterator_ref_const_iterator_ref_33047(a, b)
}

#[inline]
pub unsafe fn container_internal_op_ne_const_iterator_ref_const_iterator_ref_61061(
    a: *const raw_hash_set_dc7d_const_iterator,
    b: *const raw_hash_set_dc7d_const_iterator,
) -> bool {
    !container_internal_op_eq_const_iterator_ref_const_iterator_ref_c8454(a, b)
}

#[inline]
pub unsafe fn container_internal_op_ne_const_iterator_ref_const_iterator_ref_a7a3d(
    a: *const raw_hash_set_FlatHashMapPolicy_string_string_const_iterator,
    b: *const raw_hash_set_FlatHashMapPolicy_string_string_const_iterator,
) -> bool {
    !container_internal_op_eq_const_iterator_ref_const_iterator_ref_2eeac(a, b)
}

impl raw_hash_set_FlatHashSetPolicy_string_const_iterator {
    #[inline]
    pub unsafe fn unchecked_equals(self, b: Self) -> bool { self.inner_.unchecked_equals(b.inner_) }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_const_iterator {
    #[inline]
    pub unsafe fn slot(self) -> *mut map_slot_type_Regexp_ptr_i32 { self.inner_.slot() }
}

impl raw_hash_set_2414 {
    // Note: can't use `= default` due to non-default noexcept (causes
    // problems for some compilers). NOLINTNEXTLINE
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_0() } }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_1() } }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_0() } }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_0() } }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_0() } }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_0() } }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_0() } }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_0() } }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_0() } }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_0() } }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_0() } }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_0() } }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_0() } }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_1() } }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_1() } }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_1() } }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_1() } }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn new() -> Self { Self { common_: CommonFields::CreateDefault_1() } }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        reservation_size: usize,
        hash: StringHash,
        eq: StringEq,
        alloc_: allocator_string,
    ) {
        (*this).common_ = CommonFields::CreateDefault_0();
        _ = allocator_i8::new_string(alloc_);
        if reservation_size > Self::DefaultCapacity() {
            ReserveTableToFitNewSize(Self::common(this), Self::GetPolicyFunctions(), reservation_size);
        }
    }

    #[inline]
    pub unsafe fn ctor___wrap_iter_string_ptr(
        this: *mut Self,
        first: __wrap_iter_string_ptr,
        last: __wrap_iter_string_ptr,
        reservation_size: usize,
        hash: StringHash,
        eq: StringEq,
        alloc_: allocator_string,
    ) {
        Self::ctor(
            this,
            SelectReservationSizeForIterRange___wrap_iter_string_ptr(first, last, reservation_size),
            hash,
            eq,
            alloc_,
        );
        Self::insert___wrap_iter_string_ptr(this, first, last);
    }
}

impl raw_hash_set_1128 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, that: *const Self) {
        Self::ctor_ZoneAllocator_u32_ref(
            this,
            that,
            allocator_traits_ZoneAllocator_u32::select_on_container_copy_construction_ZoneAllocator_u32_0(
                ZoneAllocator_u32::new_i8(*Self::char_alloc_ref_const(that)),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor_ZoneAllocator_u32_ref(this: *mut Self, that: *const Self, a: ZoneAllocator_u32) {
        Self::ctor_usize(this, 0, *Self::hash_ref_const(that), *Self::eq_ref(that), a);
        Copy_(Self::common(this), Self::GetPolicyFunctions(), Self::common_const(that), Some(Self::copy_slot_fn));
    }
}

impl raw_hash_set_2414 {
    #[inline(never)]
    pub unsafe fn new_raw_hash_set_2414_ref(that: *mut Self) -> Self {
        let this = Self {
            common_: if common_policy_traits_32d7::transfer_uses_memcpy() || !Self::is_full_soo(that) {
                *Self::common(that)
            } else {
                CommonFields::new_full_soo_tag_t(
                    full_soo_tag_t { _empty: 0 },
                    (*Self::common(that)).soo_has_tried_sampling(),
                )
            },
        };
        _ = *Self::hash_ref(that);
        _ = *Self::eq_ref(that);
        _ = *Self::char_alloc_ref(that);
        *Self::common(that) = CommonFields::CreateDefault_0();
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_026a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_1128 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destructor_impl(this); }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> raw_hash_set_4579_iterator {
        if Self::empty(this) {
            return Self::end(this);
        }
        if Self::is_small(this) {
            return Self::single_iterator(this);
        }
        let mut it = raw_hash_set_4579_iterator::new_ctrl_t_ptr(
            Self::control(this),
            Self::slot_array(this, Self::capacity(this)),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        );
        raw_hash_set_4579_iterator::skip_empty_or_deleted(&raw mut it);
        it
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> raw_hash_set_FlatHashMapPolicy_string_string_iterator {
        if Self::empty(this) {
            return Self::end(this);
        }
        if Self::is_small(this) {
            return Self::single_iterator(this);
        }
        let mut it = raw_hash_set_FlatHashMapPolicy_string_string_iterator::new_ctrl_t_ptr(
            Self::control(this),
            Self::slot_array(this, Self::capacity(this)),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        );
        raw_hash_set_FlatHashMapPolicy_string_string_iterator::skip_empty_or_deleted(&raw mut it);
        it
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> raw_hash_set_79d1_iterator {
        if Self::empty(this) {
            return Self::end(this);
        }
        if Self::is_small(this) {
            return Self::single_iterator(this);
        }
        let mut it = raw_hash_set_79d1_iterator::new_ctrl_t_ptr(
            Self::control(this),
            Self::slot_array(this, Self::capacity(this)),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        );
        raw_hash_set_79d1_iterator::skip_empty_or_deleted(&raw mut it);
        it
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> raw_hash_set_2a54_iterator {
        if Self::empty(this) {
            return Self::end(this);
        }
        if Self::is_small(this) {
            return Self::single_iterator(this);
        }
        let mut it = raw_hash_set_2a54_iterator::new_ctrl_t_ptr(
            Self::control(this),
            Self::slot_array(this, Self::capacity(this)),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        );
        raw_hash_set_2a54_iterator::skip_empty_or_deleted(&raw mut it);
        it
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> raw_hash_set_9456_iterator {
        if Self::empty(this) {
            return Self::end(this);
        }
        if Self::is_small(this) {
            return Self::single_iterator(this);
        }
        let mut it = raw_hash_set_9456_iterator::new_ctrl_t_ptr(
            Self::control(this),
            Self::slot_array(this, Self::capacity(this)),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        );
        raw_hash_set_9456_iterator::skip_empty_or_deleted(&raw mut it);
        it
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> raw_hash_set_939e_iterator {
        if Self::empty(this) {
            return Self::end(this);
        }
        if Self::is_small(this) {
            return Self::single_iterator(this);
        }
        let mut it = raw_hash_set_939e_iterator::new_ctrl_t_ptr(
            Self::control(this),
            Self::slot_array(this, Self::capacity(this)),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        );
        raw_hash_set_939e_iterator::skip_empty_or_deleted(&raw mut it);
        it
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> raw_hash_set_ea0c_iterator {
        if Self::empty(this) {
            return Self::end(this);
        }
        if Self::is_small(this) {
            return Self::single_iterator(this);
        }
        let mut it = raw_hash_set_ea0c_iterator::new_ctrl_t_ptr(
            Self::control(this),
            Self::slot_array(this, Self::capacity(this)),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        );
        raw_hash_set_ea0c_iterator::skip_empty_or_deleted(&raw mut it);
        it
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> raw_hash_set_3b56_iterator {
        if Self::empty(this) {
            return Self::end(this);
        }
        if Self::is_small(this) {
            return Self::single_iterator(this);
        }
        let mut it = raw_hash_set_3b56_iterator::new_ctrl_t_ptr(
            Self::control(this),
            Self::slot_array(this, Self::capacity(this)),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        );
        raw_hash_set_3b56_iterator::skip_empty_or_deleted(&raw mut it);
        it
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> raw_hash_set_dc7d_iterator {
        if Self::empty(this) {
            return Self::end(this);
        }
        if Self::is_small(this) {
            return Self::single_iterator(this);
        }
        let mut it = raw_hash_set_dc7d_iterator::new_ctrl_t_ptr(
            Self::control(this),
            Self::slot_array(this, Self::capacity(this)),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        );
        raw_hash_set_dc7d_iterator::skip_empty_or_deleted(&raw mut it);
        it
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> raw_hash_set_FlatHashSetPolicy_u8_iterator {
        if Self::empty(this) {
            return Self::end(this);
        }
        if Self::is_small(this) {
            return Self::single_iterator(this);
        }
        let mut it = raw_hash_set_FlatHashSetPolicy_u8_iterator::new_ctrl_t_ptr(
            Self::control(this),
            Self::slot_array(this, Self::capacity(this)),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        );
        raw_hash_set_FlatHashSetPolicy_u8_iterator::skip_empty_or_deleted(&raw mut it);
        it
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> raw_hash_set_FlatHashSetPolicy_u32_iterator {
        if Self::empty(this) {
            return Self::end(this);
        }
        if Self::is_small(this) {
            return Self::single_iterator(this);
        }
        let mut it = raw_hash_set_FlatHashSetPolicy_u32_iterator::new_ctrl_t_ptr(
            Self::control(this),
            Self::slot_array(this, Self::capacity(this)),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        );
        raw_hash_set_FlatHashSetPolicy_u32_iterator::skip_empty_or_deleted(&raw mut it);
        it
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> raw_hash_set_FlatHashSetPolicy_u16_iterator {
        if Self::empty(this) {
            return Self::end(this);
        }
        if Self::is_small(this) {
            return Self::single_iterator(this);
        }
        let mut it = raw_hash_set_FlatHashSetPolicy_u16_iterator::new_ctrl_t_ptr(
            Self::control(this),
            Self::slot_array(this, Self::capacity(this)),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        );
        raw_hash_set_FlatHashSetPolicy_u16_iterator::skip_empty_or_deleted(&raw mut it);
        it
    }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_2414_iterator {
        raw_hash_set_2414_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_4579_iterator {
        raw_hash_set_4579_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator {
        raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator {
        raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_e872_iterator {
        raw_hash_set_e872_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_FlatHashMapPolicy_string_string_iterator {
        raw_hash_set_FlatHashMapPolicy_string_string_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_79d1_iterator {
        raw_hash_set_79d1_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_FlatHashMapPolicy_usize_i32_iterator {
        raw_hash_set_FlatHashMapPolicy_usize_i32_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_5a1e_iterator {
        raw_hash_set_5a1e_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_2a54_iterator {
        raw_hash_set_2a54_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_9456_iterator {
        raw_hash_set_9456_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_939e_iterator {
        raw_hash_set_939e_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_ea0c_iterator {
        raw_hash_set_ea0c_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_3b56_iterator {
        raw_hash_set_3b56_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_dc7d_iterator {
        raw_hash_set_dc7d_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_FlatHashSetPolicy_string_iterator {
        raw_hash_set_FlatHashSetPolicy_string_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_FlatHashSetPolicy_u8_iterator {
        raw_hash_set_FlatHashSetPolicy_u8_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_FlatHashSetPolicy_u32_iterator {
        raw_hash_set_FlatHashSetPolicy_u32_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_FlatHashSetPolicy_u16_iterator {
        raw_hash_set_FlatHashSetPolicy_u16_iterator::new(
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> raw_hash_set_FlatHashMapPolicy_string_string_const_iterator {
        raw_hash_set_FlatHashMapPolicy_string_string_const_iterator::new(Self::begin(this as *mut Self))
    }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> raw_hash_set_2414_const_iterator {
        raw_hash_set_2414_const_iterator::new(Self::end(this as *mut Self))
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> raw_hash_set_FlatHashMapPolicy_string_string_const_iterator {
        raw_hash_set_FlatHashMapPolicy_string_string_const_iterator::new(Self::end(this as *mut Self))
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> raw_hash_set_FlatHashSetPolicy_string_const_iterator {
        raw_hash_set_FlatHashSetPolicy_string_const_iterator::new(Self::end(this as *mut Self))
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl raw_hash_set_FlatHashMapPolicy_string_string {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let size: usize = (*Self::common_const(this)).size();
        size
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let size: usize = (*Self::common_const(this)).size();
        size
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let size: usize = (*Self::common_const(this)).size();
        size
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let size: usize = (*Self::common_const(this)).size();
        size
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let size: usize = (*Self::common_const(this)).size();
        size
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let size: usize = (*Self::common_const(this)).size();
        size
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let size: usize = (*Self::common_const(this)).size();
        size
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let size: usize = (*Self::common_const(this)).size();
        size
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let size: usize = (*Self::common_const(this)).size();
        size
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let size: usize = (*Self::common_const(this)).size();
        size
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let size: usize = (*Self::common_const(this)).size();
        size
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let size: usize = (*Self::common_const(this)).size();
        size
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let size: usize = (*Self::common_const(this)).size();
        size
    }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let cap: usize = (*Self::common_const(this)).capacity();
        // Compiler complains when using functions in ASSUME so use local variables.
        let kIsValid = IsValidCapacity(cap);
        cap
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Clear_0(Self::common(this), Self::GetAllocPolicy(), Self::get_destroy_slot_fn());
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Clear_0(Self::common(this), Self::GetAllocPolicy(), Self::get_destroy_slot_fn());
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Clear_1(Self::common(this), Self::GetAllocPolicy(), Self::get_destroy_slot_fn());
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    // This overload kicks in when the argument is a bitfield or an lvalue of
    // insertable and decomposable type.
    //
    //   union { int n : 1; };
    //   flat_hash_set<int> s;
    //   s.insert(n);
    //
    //   flat_hash_set<std::string> s;
    //   const char* p = "hello";
    //   s.insert(p);
    //
    #[inline]
    pub unsafe fn insert_i8_0(this: *mut Self, value: *const i8) -> __Cr_pair_iterator_bool_6c0d3 {
        Self::emplace_i8_ref_0(this, value)
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn insert_i32_0(this: *mut Self, value: *const i32) -> __Cr_pair_iterator_bool_065a6 {
        Self::emplace_i32_ref_0(this, value)
    }
}

impl raw_hash_set_3b56 {
    // This overload kicks in when the argument is an rvalue of init_type. Its
    // purpose is to handle brace-init-list arguments.
    //
    //   flat_hash_map<std::string, int> s;
    //   s.insert({"abc", 42});
    #[inline]
    pub unsafe fn insert(this: *mut Self, mut value: *mut DFA_State) -> __Cr_pair_iterator_bool_3db24 {
        Self::emplace_State_ptr_0(this, &raw mut value)
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, mut value: u8) -> __Cr_pair_iterator_bool_6c0d3 {
        Self::emplace_u8_0(this, &raw mut value)
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, mut value: u32) -> __Cr_pair_iterator_bool_065a6 {
        Self::emplace_u32_0(this, &raw mut value)
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, mut value: u16) -> __Cr_pair_iterator_bool_573c0 {
        Self::emplace_u16_0(this, &raw mut value)
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn insert_3749(
        this: *mut Self,
        first: __wrap_iter_const_DictionaryEntry_string_ptr,
        last: __wrap_iter_const_DictionaryEntry_string_ptr,
    ) {
        Self::insert_range_2618(this, first, last);
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn insert_5997(this: *mut Self, first: __wrap_iter_761e, last: __wrap_iter_761e) {
        Self::insert_range_a43b(this, first, last);
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn insert_0ab4(this: *mut Self, first: __wrap_iter_37a1, last: __wrap_iter_37a1) {
        Self::insert_range_dc0e(this, first, last);
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn insert_8917(this: *mut Self, first: __wrap_iter_85cb, last: __wrap_iter_85cb) {
        Self::insert_range_c54e(this, first, last);
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn insert___wrap_iter_string_ptr(
        this: *mut Self,
        first: __wrap_iter_string_ptr,
        last: __wrap_iter_string_ptr,
    ) {
        Self::insert_range___wrap_iter_string_ptr(this, first, last);
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    // This overload kicks in if we can deduce the key from args. This enables us
    // to avoid constructing value_type if an entry with the same key already
    // exists.
    //
    // For example:
    //
    //   flat_hash_map<std::string, std::string> m = {{"abc", "def"}};
    //   // Creates no std::string copies and makes no heap allocations.
    //   m.emplace("abc", "xyz");
    #[inline]
    pub unsafe fn emplace_State_ptr_ref_i32_0(
        this: *mut Self,
        args: *mut *mut DFA_State,
        args_2: *mut i32,
    ) -> __Cr_pair_iterator_bool_e8c7d {
        hash_policy_traits_FlatHashMapPolicy_State_ptr_i32::apply_b0b9(
            &mut raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable { s: this },
            args,
            args_2,
        )
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn emplace_DictionaryEntry_string_ref_0(
        this: *mut Self,
        args: *const DictionaryEntry_string,
    ) -> __Cr_pair_iterator_bool_ea733 {
        hash_policy_traits_5e0d::apply_a19b(&mut raw_hash_set_2a54_EmplaceDecomposable { s: this }, args)
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn emplace_DictionaryEntry_vector_i32_ref_0(
        this: *mut Self,
        args: *const DictionaryEntry_vector_i32,
    ) -> __Cr_pair_iterator_bool_8a149 {
        hash_policy_traits_0297::apply_67d6(&mut raw_hash_set_9456_EmplaceDecomposable { s: this }, args)
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn emplace_DictionaryEntry_vector_u8_ref_0(
        this: *mut Self,
        args: *const DictionaryEntry_vector_u8,
    ) -> __Cr_pair_iterator_bool_37e7a {
        hash_policy_traits_9e87::apply_705f(&mut raw_hash_set_939e_EmplaceDecomposable { s: this }, args)
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn emplace_DictionaryEntry_vector_u16_ref_0(
        this: *mut Self,
        args: *const DictionaryEntry_vector_u16,
    ) -> __Cr_pair_iterator_bool_2fbb2 {
        hash_policy_traits_0bb6::apply_b635(&mut raw_hash_set_ea0c_EmplaceDecomposable { s: this }, args)
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn emplace_State_ptr_0(this: *mut Self, args: *mut *mut DFA_State) -> __Cr_pair_iterator_bool_3db24 {
        hash_policy_traits_FlatHashSetPolicy_State_ptr::apply_9c8b(
            &mut raw_hash_set_3b56_EmplaceDecomposable { s: this },
            args,
        )
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn emplace_Prefilter_ptr_ref_0(
        this: *mut Self,
        args: *mut *mut Prefilter,
    ) -> __Cr_pair_iterator_bool_1aaec {
        hash_policy_traits_FlatHashSetPolicy_Prefilter_ptr::apply_d284(
            &mut raw_hash_set_dc7d_EmplaceDecomposable { s: this },
            args,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn emplace_string_ref_0(this: *mut Self, args: *mut string) -> __Cr_pair_iterator_bool_9a77d {
        hash_policy_traits_FlatHashSetPolicy_string::apply_f361(
            &mut raw_hash_set_FlatHashSetPolicy_string_EmplaceDecomposable { s: this },
            args,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn emplace_i8_ref_0(this: *mut Self, args: *const i8) -> __Cr_pair_iterator_bool_6c0d3 {
        hash_policy_traits_FlatHashSetPolicy_u8::apply_7214(
            &mut raw_hash_set_FlatHashSetPolicy_u8_EmplaceDecomposable { s: this },
            args,
        )
    }

    #[inline]
    pub unsafe fn emplace_u8_0(this: *mut Self, args: *mut u8) -> __Cr_pair_iterator_bool_6c0d3 {
        hash_policy_traits_FlatHashSetPolicy_u8::apply_ba1a(
            &mut raw_hash_set_FlatHashSetPolicy_u8_EmplaceDecomposable { s: this },
            args,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn emplace_i32_ref_0(this: *mut Self, args: *const i32) -> __Cr_pair_iterator_bool_065a6 {
        hash_policy_traits_FlatHashSetPolicy_u32::apply_5f1b(
            &mut raw_hash_set_FlatHashSetPolicy_u32_EmplaceDecomposable { s: this },
            args,
        )
    }

    #[inline]
    pub unsafe fn emplace_u32_0(this: *mut Self, args: *mut u32) -> __Cr_pair_iterator_bool_065a6 {
        hash_policy_traits_FlatHashSetPolicy_u32::apply_fa0f(
            &mut raw_hash_set_FlatHashSetPolicy_u32_EmplaceDecomposable { s: this },
            args,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn emplace_u16_0(this: *mut Self, args: *mut u16) -> __Cr_pair_iterator_bool_573c0 {
        hash_policy_traits_FlatHashSetPolicy_u16::apply_99a1(
            &mut raw_hash_set_FlatHashSetPolicy_u16_EmplaceDecomposable { s: this },
            args,
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    // Extension API: support for heterogeneous keys.
    //
    //   std::unordered_set<std::string> s;
    //   // Turns "abc" into std::string.
    //   s.erase("abc");
    //
    //   flat_hash_set<std::string> s;
    //   // Uses "abc" directly without copying it into std::string.
    //   s.erase("abc");
    #[inline]
    pub unsafe fn erase_Regexp_ptr(this: *mut Self, key: *const *mut Regexp) -> usize {
        let it = Self::find_Regexp_ptr(this, key);
        if it.unchecked_equals(Self::end(this)) {
            return 0;
        }
        Self::erase(this, it);
        1
    }

    // This overload is necessary because otherwise erase<K>(const K&) would be
    // a better match if non-const iterator is passed as an argument.
    #[inline]
    pub unsafe fn erase(this: *mut Self, it: raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator) {
        raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator::assert_is_full(&raw const it, c"erase()".as_ptr());
        Self::erase_meta_only(this, raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_const_iterator::new(it));
    }
}

impl raw_hash_set_2414 {
    // The API of find() has one extension: the type of the key argument doesn't
    // have to be key_type. This is so called heterogeneous key support.
    #[inline]
    pub unsafe fn find_FastTypeIdType(this: *mut Self, key: *const FastTypeIdType) -> raw_hash_set_2414_iterator {
        if Self::is_small(this) {
            return Self::find_small_FastTypeIdType(this, key);
        }
        Self::find_large_FastTypeIdType(this, *key)
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn find_State_ptr(
        this: *mut Self,
        key: *const *mut DFA_State,
    ) -> raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator {
        if Self::is_small(this) {
            return Self::find_small_State_ptr(this, key);
        }
        Self::find_large_State_ptr(this, *key)
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn find_Regexp_ptr(
        this: *mut Self,
        key: *const *mut Regexp,
    ) -> raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator {
        if Self::is_small(this) {
            return Self::find_small_Regexp_ptr(this, key);
        }
        Self::find_large_Regexp_ptr(this, *key)
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn find_string(this: *mut Self, key: *const string) -> raw_hash_set_e872_iterator {
        if Self::is_small(this) {
            return Self::find_small_string(this, key);
        }
        Self::find_large_string_view(this, string::to_string_view(key))
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn find_usize(this: *mut Self, key: *const usize) -> raw_hash_set_FlatHashMapPolicy_usize_i32_iterator {
        if Self::is_small(this) {
            return Self::find_small_usize(this, key);
        }
        Self::find_large_usize(this, *key)
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn find_SnapshotScopeId(this: *mut Self, key: *const SnapshotScopeId) -> raw_hash_set_5a1e_iterator {
        if Self::is_small(this) {
            return Self::find_small_SnapshotScopeId(this, key);
        }
        Self::find_large_SnapshotScopeId(this, *key)
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn find_State_ptr(this: *mut Self, key: *const *mut DFA_State) -> raw_hash_set_3b56_iterator {
        if Self::is_small(this) {
            return Self::find_small_State_ptr(this, key);
        }
        Self::find_large_State_ptr(this, *key)
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn find_Prefilter_ptr(this: *mut Self, key: *const *mut Prefilter) -> raw_hash_set_dc7d_iterator {
        if Self::is_small(this) {
            return Self::find_small_Prefilter_ptr(this, key);
        }
        Self::find_large_Prefilter_ptr(this, *key)
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn find_string(this: *mut Self, key: *const string) -> raw_hash_set_FlatHashSetPolicy_string_iterator {
        if Self::is_small(this) {
            return Self::find_small_string(this, key);
        }
        Self::find_large_string_view(this, string::to_string_view(key))
    }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn find_FastTypeIdType_const(
        this: *const Self,
        key: *const FastTypeIdType,
    ) -> raw_hash_set_2414_const_iterator {
        raw_hash_set_2414_const_iterator::new(Self::find_FastTypeIdType(this as *mut Self, key))
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn find_string_const(
        this: *const Self,
        key: *const string,
    ) -> raw_hash_set_FlatHashSetPolicy_string_const_iterator {
        raw_hash_set_FlatHashSetPolicy_string_const_iterator::new(Self::find_string(this as *mut Self, key))
    }

    #[inline]
    pub unsafe fn contains_string(this: *const Self, key: *const string) -> bool {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::find_string_const(this, key).unchecked_equals(Self::end_const(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable {
    pub s: *mut raw_hash_set_FlatHashMapPolicy_State_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_2a54_EmplaceDecomposable {
    pub s: *mut raw_hash_set_2a54,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_9456_EmplaceDecomposable {
    pub s: *mut raw_hash_set_9456,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_939e_EmplaceDecomposable {
    pub s: *mut raw_hash_set_939e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_ea0c_EmplaceDecomposable {
    pub s: *mut raw_hash_set_ea0c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_3b56_EmplaceDecomposable {
    pub s: *mut raw_hash_set_3b56,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_dc7d_EmplaceDecomposable {
    pub s: *mut raw_hash_set_dc7d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_string_EmplaceDecomposable {
    pub s: *mut raw_hash_set_FlatHashSetPolicy_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_u8_EmplaceDecomposable {
    pub s: *mut raw_hash_set_FlatHashSetPolicy_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_u32_EmplaceDecomposable {
    pub s: *mut raw_hash_set_FlatHashSetPolicy_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_set_FlatHashSetPolicy_u16_EmplaceDecomposable {
    pub s: *mut raw_hash_set_FlatHashSetPolicy_u16,
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_State_ptr_State_ptr_ref_i32(
        this: *const Self,
        key: *const *mut DFA_State,
        args: *mut *mut DFA_State,
        args_3: *mut i32,
    ) -> __Cr_pair_iterator_bool_e8c7d {
        let res = raw_hash_set_FlatHashMapPolicy_State_ptr_i32::find_or_prepare_insert_State_ptr((*this).s, key);
        if res.second {
            raw_hash_set_FlatHashMapPolicy_State_ptr_i32::container_internal_emplace_at_State_ptr_ref_i32_map_slot_type_State_ptr_i32_ptr_State_ptr_ref_i_b85c7((*this).s, res.first, args, args_3);
        }
        __Cr_pair_iterator_bool_e8c7d::new_iterator_bool_ref_0(
            raw_hash_set_FlatHashMapPolicy_State_ptr_i32::non_iterable_iterator_at_slot((*this).s, res.first),
            res.second,
        )
    }
}

impl raw_hash_set_2a54_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_8eac(
        this: *const Self,
        key: *const DictionaryEntry_string,
        args: *const DictionaryEntry_string,
    ) -> __Cr_pair_iterator_bool_ea733 {
        let res = raw_hash_set_2a54::find_or_prepare_insert_DictionaryEntry_string((*this).s, key);
        if res.second {
            raw_hash_set_2a54::emplace_at_DictionaryEntry_string_ref((*this).s, res.first, args);
        }
        __Cr_pair_iterator_bool_ea733::new_iterator_bool_ref_0(
            raw_hash_set_2a54::non_iterable_iterator_at_slot((*this).s, res.first),
            res.second,
        )
    }
}

impl raw_hash_set_9456_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_d2a3(
        this: *const Self,
        key: *const DictionaryEntry_vector_i32,
        args: *const DictionaryEntry_vector_i32,
    ) -> __Cr_pair_iterator_bool_8a149 {
        let res = raw_hash_set_9456::find_or_prepare_insert_DictionaryEntry_vector_i32((*this).s, key);
        if res.second {
            raw_hash_set_9456::emplace_at_DictionaryEntry_vector_i32_ref((*this).s, res.first, args);
        }
        __Cr_pair_iterator_bool_8a149::new_iterator_bool_ref_0(
            raw_hash_set_9456::non_iterable_iterator_at_slot((*this).s, res.first),
            res.second,
        )
    }
}

impl raw_hash_set_939e_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_442d(
        this: *const Self,
        key: *const DictionaryEntry_vector_u8,
        args: *const DictionaryEntry_vector_u8,
    ) -> __Cr_pair_iterator_bool_37e7a {
        let res = raw_hash_set_939e::find_or_prepare_insert_DictionaryEntry_vector_u8((*this).s, key);
        if res.second {
            raw_hash_set_939e::emplace_at_DictionaryEntry_vector_u8_ref((*this).s, res.first, args);
        }
        __Cr_pair_iterator_bool_37e7a::new_iterator_bool_ref_0(
            raw_hash_set_939e::non_iterable_iterator_at_slot((*this).s, res.first),
            res.second,
        )
    }
}

impl raw_hash_set_ea0c_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_e3df(
        this: *const Self,
        key: *const DictionaryEntry_vector_u16,
        args: *const DictionaryEntry_vector_u16,
    ) -> __Cr_pair_iterator_bool_2fbb2 {
        let res = raw_hash_set_ea0c::find_or_prepare_insert_DictionaryEntry_vector_u16((*this).s, key);
        if res.second {
            raw_hash_set_ea0c::emplace_at_DictionaryEntry_vector_u16_ref((*this).s, res.first, args);
        }
        __Cr_pair_iterator_bool_2fbb2::new_iterator_bool_ref_0(
            raw_hash_set_ea0c::non_iterable_iterator_at_slot((*this).s, res.first),
            res.second,
        )
    }
}

impl raw_hash_set_3b56_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_State_ptr_State_ptr(
        this: *const Self,
        key: *const *mut DFA_State,
        args: *mut *mut DFA_State,
    ) -> __Cr_pair_iterator_bool_3db24 {
        let res = raw_hash_set_3b56::find_or_prepare_insert_State_ptr((*this).s, key);
        if res.second {
            raw_hash_set_3b56::emplace_at_State_ptr((*this).s, res.first, *args);
        }
        __Cr_pair_iterator_bool_3db24::new_iterator_bool_ref_0(
            raw_hash_set_3b56::non_iterable_iterator_at_slot((*this).s, res.first),
            res.second,
        )
    }
}

impl raw_hash_set_dc7d_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_Prefilter_ptr_Prefilter_ptr_ref(
        this: *const Self,
        key: *const *mut Prefilter,
        args: *mut *mut Prefilter,
    ) -> __Cr_pair_iterator_bool_1aaec {
        let res = raw_hash_set_dc7d::find_or_prepare_insert_Prefilter_ptr((*this).s, key);
        if res.second {
            raw_hash_set_dc7d::emplace_at_Prefilter_ptr_ref((*this).s, res.first, *args);
        }
        __Cr_pair_iterator_bool_1aaec::new_iterator_bool_ref_0(
            raw_hash_set_dc7d::non_iterable_iterator_at_slot((*this).s, res.first),
            res.second,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_string_string_ref(
        this: *const Self,
        key: *const string,
        args: *mut string,
    ) -> __Cr_pair_iterator_bool_9a77d {
        let res = raw_hash_set_FlatHashSetPolicy_string::find_or_prepare_insert_string((*this).s, key);
        if res.second {
            raw_hash_set_FlatHashSetPolicy_string::emplace_at_string_ref((*this).s, res.first, args);
        }
        __Cr_pair_iterator_bool_9a77d::new_iterator_bool_ref_0(
            raw_hash_set_FlatHashSetPolicy_string::non_iterable_iterator_at_slot((*this).s, res.first),
            res.second,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_i8_i8_ref(this: *const Self, key: *const i8, args: *const i8) -> __Cr_pair_iterator_bool_6c0d3 {
        let res = raw_hash_set_FlatHashSetPolicy_u8::find_or_prepare_insert_i8((*this).s, key);
        if res.second {
            raw_hash_set_FlatHashSetPolicy_u8::emplace_at_i8_ref((*this).s, res.first, *args);
        }
        __Cr_pair_iterator_bool_6c0d3::new_iterator_bool_ref_0(
            raw_hash_set_FlatHashSetPolicy_u8::non_iterable_iterator_at_slot((*this).s, res.first),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn call_u8_u8(this: *const Self, key: *const u8, args: *mut u8) -> __Cr_pair_iterator_bool_6c0d3 {
        let res = raw_hash_set_FlatHashSetPolicy_u8::find_or_prepare_insert_u8((*this).s, key);
        if res.second {
            raw_hash_set_FlatHashSetPolicy_u8::emplace_at_u8((*this).s, res.first, *args);
        }
        __Cr_pair_iterator_bool_6c0d3::new_iterator_bool_ref_0(
            raw_hash_set_FlatHashSetPolicy_u8::non_iterable_iterator_at_slot((*this).s, res.first),
            res.second,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_i32_i32_ref(
        this: *const Self,
        key: *const i32,
        args: *const i32,
    ) -> __Cr_pair_iterator_bool_065a6 {
        let res = raw_hash_set_FlatHashSetPolicy_u32::find_or_prepare_insert_i32((*this).s, key);
        if res.second {
            raw_hash_set_FlatHashSetPolicy_u32::emplace_at_i32_ref((*this).s, res.first, *args);
        }
        __Cr_pair_iterator_bool_065a6::new_iterator_bool_ref_0(
            raw_hash_set_FlatHashSetPolicy_u32::non_iterable_iterator_at_slot((*this).s, res.first),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn call_u32_u32(this: *const Self, key: *const u32, args: *mut u32) -> __Cr_pair_iterator_bool_065a6 {
        let res = raw_hash_set_FlatHashSetPolicy_u32::find_or_prepare_insert_u32((*this).s, key);
        if res.second {
            raw_hash_set_FlatHashSetPolicy_u32::emplace_at_u32((*this).s, res.first, *args);
        }
        __Cr_pair_iterator_bool_065a6::new_iterator_bool_ref_0(
            raw_hash_set_FlatHashSetPolicy_u32::non_iterable_iterator_at_slot((*this).s, res.first),
            res.second,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_u16_u16(this: *const Self, key: *const u16, args: *mut u16) -> __Cr_pair_iterator_bool_573c0 {
        let res = raw_hash_set_FlatHashSetPolicy_u16::find_or_prepare_insert_u16((*this).s, key);
        if res.second {
            raw_hash_set_FlatHashSetPolicy_u16::emplace_at_u16((*this).s, res.first, *args);
        }
        __Cr_pair_iterator_bool_573c0::new_iterator_bool_ref_0(
            raw_hash_set_FlatHashSetPolicy_u16::non_iterable_iterator_at_slot((*this).s, res.first),
            res.second,
        )
    }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn construct_FastTypeIdType_ref_fn(
        this: *mut Self,
        slot: *mut map_slot_type_FastTypeIdType_fn,
        args: *const FastTypeIdType,
        args_3: *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    ) {
        let mut alloc_ = allocator_pair_const_FastTypeIdType_fn::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_32d7::construct_ca80(&raw mut alloc_, slot, args, args_3);
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn construct_i32_ref_i32(
        this: *mut Self,
        slot: *mut map_slot_type_i32_i32,
        args: *const i32,
        args_3: *mut i32,
    ) {
        let mut alloc_ = allocator_pair_const_i32_i32::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashMapPolicy_i32_i32::construct_3de8(&raw mut alloc_, slot, args, args_3);
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn construct_48b4(
        this: *mut Self,
        slot: *mut map_slot_type_i32_vector_ASTNode_ptr,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_i32_ref_42602,
        args_4: *mut tuple,
    ) {
        let mut alloc_ = allocator_84fc::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_602a::construct_401b(&raw mut alloc_, slot, args, args_3, args_4);
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn container_internal_construct_State_ptr_ref_i32_map_slot_type_State_ptr_i32_ptr_State_ptr_ref_i_79b13(
        this: *mut Self,
        slot: *mut map_slot_type_State_ptr_i32,
        args: *mut *mut DFA_State,
        args_3: *mut i32,
    ) {
        let mut alloc_ = allocator_pair_const_State_ptr_i32::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashMapPolicy_State_ptr_i32::construct_5897(&raw mut alloc_, slot, args, args_3);
    }

    #[inline]
    pub unsafe fn container_internal_construct_State_ptr_ref_i32_map_slot_type_State_ptr_i32_ptr_State_ptr_ref_i_c8523(
        this: *mut Self,
        slot: *mut map_slot_type_State_ptr_i32,
        args: *const *mut DFA_State,
        args_3: *mut i32,
    ) {
        let mut alloc_ = allocator_pair_const_State_ptr_i32::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashMapPolicy_State_ptr_i32::construct_0a29(&raw mut alloc_, slot, args, args_3);
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn construct_Regexp_ptr_i32(
        this: *mut Self,
        slot: *mut map_slot_type_Regexp_ptr_i32,
        args: *mut *mut Regexp,
        args_3: *mut i32,
    ) {
        let mut alloc_ = allocator_pair_const_Regexp_ptr_i32::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32::construct_5c2f(&raw mut alloc_, slot, args, args_3);
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn construct_91e6(
        this: *mut Self,
        slot: *mut map_slot_type_string_pair_fn_fn,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_string_ref_7c4f5,
        args_4: *mut tuple_fn_ref_fn_ref,
    ) {
        let mut alloc_ = allocator_pair_const_string_pair_fn_fn::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_161d::construct_5272(&raw mut alloc_, slot, args, args_3, args_4);
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn construct_84f5(
        this: *mut Self,
        slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        args: *const piecewise_construct_t,
        args_3: *mut tuple_string_view_ref,
        args_4: *mut tuple,
    ) {
        let mut alloc_ = allocator_8405::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_45f0::construct_6a0a(&raw mut alloc_, slot, args, args_3, args_4);
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn construct_usize_ref_i32(
        this: *mut Self,
        slot: *mut map_slot_type_usize_i32,
        args: *const usize,
        args_3: *mut i32,
    ) {
        let mut alloc_ = allocator_pair_const_usize_i32::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashMapPolicy_usize_i32::construct_8d76(&raw mut alloc_, slot, args, args_3);
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn construct_3ecb(
        this: *mut Self,
        slot: *mut map_slot_type_SnapshotScopeId_9cc0,
        args: *const SnapshotScopeId,
        args_3: *mut *mut SnapshotSourceScopeData,
    ) {
        let mut alloc_ = allocator_2d65::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_2cc3::construct_cf77(&raw mut alloc_, slot, args, args_3);
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn construct_DictionaryEntry_string_ref(
        this: *mut Self,
        slot: *mut DictionaryEntry_string,
        args: *const DictionaryEntry_string,
    ) {
        let mut alloc_ = allocator_DictionaryEntry_string::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_d02b::construct_9018(&raw mut alloc_, slot, args);
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn construct_DictionaryEntry_vector_i32_ref(
        this: *mut Self,
        slot: *mut DictionaryEntry_vector_i32,
        args: *const DictionaryEntry_vector_i32,
    ) {
        let mut alloc_ = allocator_DictionaryEntry_vector_i32::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_9972::construct_251f(&raw mut alloc_, slot, args);
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn construct_DictionaryEntry_vector_u8_ref(
        this: *mut Self,
        slot: *mut DictionaryEntry_vector_u8,
        args: *const DictionaryEntry_vector_u8,
    ) {
        let mut alloc_ = allocator_DictionaryEntry_vector_u8::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_9307::construct_2720(&raw mut alloc_, slot, args);
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn construct_DictionaryEntry_vector_u16_ref(
        this: *mut Self,
        slot: *mut DictionaryEntry_vector_u16,
        args: *const DictionaryEntry_vector_u16,
    ) {
        let mut alloc_ = allocator_DictionaryEntry_vector_u16::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_da82::construct_2859(&raw mut alloc_, slot, args);
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn construct_State_ptr(this: *mut Self, slot: *mut *mut DFA_State, args: *mut DFA_State) {
        let mut alloc_ = allocator_State_ptr::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_State_ptr::construct_allocator_State_ptr_State_ptr(
            &raw mut alloc_,
            slot,
            args,
        );
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn construct_Prefilter_ptr_ref(this: *mut Self, slot: *mut *mut Prefilter, args: *mut Prefilter) {
        let mut alloc_ = allocator_Prefilter_ptr::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_Prefilter_ptr::construct_814b(&raw mut alloc_, slot, args);
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn construct_string_ref(this: *mut Self, slot: *mut string, args: *mut string) {
        let mut alloc_ = allocator_string::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_string::construct_allocator_string_string_ref(
            &raw mut alloc_,
            slot,
            args,
        );
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn construct_i8_ref(this: *mut Self, slot: *mut u8, args: i8) {
        let mut alloc_ = allocator_u8::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_u8::construct_allocator_u8_i8_ref(&raw mut alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_u8(this: *mut Self, slot: *mut u8, args: u8) {
        let mut alloc_ = allocator_u8::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_u8::construct_allocator_u8_u8(&raw mut alloc_, slot, args);
    }
}

impl raw_hash_set_1128 {
    #[inline]
    pub unsafe fn construct_u32_ref(this: *mut Self, slot: *mut u32, args: u32) {
        let mut alloc_ = ZoneAllocator_u32::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_u32::construct_ZoneAllocator_u32_u32_ref(&raw mut alloc_, slot, args);
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn construct_i32_ref(this: *mut Self, slot: *mut u32, args: i32) {
        let mut alloc_ = allocator_u32::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_u32::construct_allocator_u32_i32_ref(&raw mut alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_u32(this: *mut Self, slot: *mut u32, args: u32) {
        let mut alloc_ = allocator_u32::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_u32::construct_allocator_u32_u32(&raw mut alloc_, slot, args);
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn construct_u16(this: *mut Self, slot: *mut u16, args: u16) {
        let mut alloc_ = __Cr_allocator_u16_52d2b::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_u16::construct_allocator_u16_u16(&raw mut alloc_, slot, args);
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, slot: *mut map_slot_type_i32_vector_ASTNode_ptr) {
        let mut alloc_ = allocator_84fc::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_602a::destroy_2aac(&raw mut alloc_, slot);
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny) {
        let mut alloc_ = allocator_8405::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_45f0::destroy_c579(&raw mut alloc_, slot);
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, slot: *mut DictionaryEntry_string) {
        let mut alloc_ = allocator_DictionaryEntry_string::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_d02b::destroy_allocator_DictionaryEntry_string(&raw mut alloc_, slot);
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, slot: *mut DictionaryEntry_vector_i32) {
        let mut alloc_ = allocator_DictionaryEntry_vector_i32::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_9972::destroy_85d9(&raw mut alloc_, slot);
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, slot: *mut DictionaryEntry_vector_u8) {
        let mut alloc_ = allocator_DictionaryEntry_vector_u8::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_9307::destroy_524f(&raw mut alloc_, slot);
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, slot: *mut DictionaryEntry_vector_u16) {
        let mut alloc_ = allocator_DictionaryEntry_vector_u16::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_da82::destroy_3161(&raw mut alloc_, slot);
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, slot: *mut string) {
        let mut alloc_ = allocator_string::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_string::destroy_allocator_string(&raw mut alloc_, slot);
    }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn transfer(
        this: *mut Self,
        to: *mut map_slot_type_FastTypeIdType_fn,
        from: *mut map_slot_type_FastTypeIdType_fn,
    ) {
        let mut alloc_ = allocator_pair_const_FastTypeIdType_fn::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_32d7::transfer_0b0d(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn transfer(this: *mut Self, to: *mut map_slot_type_i32_i32, from: *mut map_slot_type_i32_i32) {
        let mut alloc_ = allocator_pair_const_i32_i32::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashMapPolicy_i32_i32::transfer_allocator_pair_const_i32_i32(
            &raw mut alloc_,
            to,
            from,
        );
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn transfer(
        this: *mut Self,
        to: *mut map_slot_type_i32_vector_ASTNode_ptr,
        from: *mut map_slot_type_i32_vector_ASTNode_ptr,
    ) {
        let mut alloc_ = allocator_84fc::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_602a::transfer_730b(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn transfer(
        this: *mut Self,
        to: *mut map_slot_type_State_ptr_i32,
        from: *mut map_slot_type_State_ptr_i32,
    ) {
        let mut alloc_ = allocator_pair_const_State_ptr_i32::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashMapPolicy_State_ptr_i32::transfer_a63e(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn transfer(
        this: *mut Self,
        to: *mut map_slot_type_Regexp_ptr_i32,
        from: *mut map_slot_type_Regexp_ptr_i32,
    ) {
        let mut alloc_ = allocator_pair_const_Regexp_ptr_i32::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32::transfer_5e64(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn transfer(
        this: *mut Self,
        to: *mut map_slot_type_string_pair_fn_fn,
        from: *mut map_slot_type_string_pair_fn_fn,
    ) {
        let mut alloc_ = allocator_pair_const_string_pair_fn_fn::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_161d::transfer_df72(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn transfer(
        this: *mut Self,
        to: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        from: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
    ) {
        let mut alloc_ = allocator_8405::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_45f0::transfer_ba49(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn transfer(this: *mut Self, to: *mut map_slot_type_usize_i32, from: *mut map_slot_type_usize_i32) {
        let mut alloc_ = allocator_pair_const_usize_i32::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashMapPolicy_usize_i32::transfer_allocator_pair_const_usize_i32(
            &raw mut alloc_,
            to,
            from,
        );
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn transfer(
        this: *mut Self,
        to: *mut map_slot_type_SnapshotScopeId_9cc0,
        from: *mut map_slot_type_SnapshotScopeId_9cc0,
    ) {
        let mut alloc_ = allocator_2d65::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_2cc3::transfer_fcca(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn transfer(this: *mut Self, to: *mut DictionaryEntry_string, from: *mut DictionaryEntry_string) {
        let mut alloc_ = allocator_DictionaryEntry_string::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_d02b::transfer_allocator_DictionaryEntry_string(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn transfer(
        this: *mut Self,
        to: *mut DictionaryEntry_vector_i32,
        from: *mut DictionaryEntry_vector_i32,
    ) {
        let mut alloc_ = allocator_DictionaryEntry_vector_i32::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_9972::transfer_672d(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn transfer(this: *mut Self, to: *mut DictionaryEntry_vector_u8, from: *mut DictionaryEntry_vector_u8) {
        let mut alloc_ = allocator_DictionaryEntry_vector_u8::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_9307::transfer_b3d2(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn transfer(
        this: *mut Self,
        to: *mut DictionaryEntry_vector_u16,
        from: *mut DictionaryEntry_vector_u16,
    ) {
        let mut alloc_ = allocator_DictionaryEntry_vector_u16::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_da82::transfer_5b3e(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn transfer(this: *mut Self, to: *mut *mut DFA_State, from: *mut *mut DFA_State) {
        let mut alloc_ = allocator_State_ptr::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_State_ptr::transfer_allocator_State_ptr(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn transfer(this: *mut Self, to: *mut *mut Prefilter, from: *mut *mut Prefilter) {
        let mut alloc_ = allocator_Prefilter_ptr::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_Prefilter_ptr::transfer_allocator_Prefilter_ptr(
            &raw mut alloc_,
            to,
            from,
        );
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn transfer(this: *mut Self, to: *mut string, from: *mut string) {
        let mut alloc_ = allocator_string::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_string::transfer_allocator_string(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn transfer(this: *mut Self, to: *mut u8, from: *mut u8) {
        let mut alloc_ = allocator_u8::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_u8::transfer_allocator_u8(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn transfer(this: *mut Self, to: *mut u32, from: *mut u32) {
        let mut alloc_ = allocator_u32::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_u32::transfer_allocator_u32(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn transfer(this: *mut Self, to: *mut u16, from: *mut u16) {
        let mut alloc_ = __Cr_allocator_u16_52d2b::new_i8(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_u16::transfer_allocator_u16(&raw mut alloc_, to, from);
    }
}

impl raw_hash_set_2414 {
    // TODO(b/289225379): consider having a helper class that has the impls for
    // SOO functionality.
    #[inline(always)]
    pub unsafe fn find_small_FastTypeIdType(this: *mut Self, key: *const FastTypeIdType) -> raw_hash_set_2414_iterator {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot(this);
                Self::equal_to_FastTypeIdType(this, *key, a_2)
            }
        {
            Self::end(this)
        } else {
            Self::single_iterator(this)
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline(always)]
    pub unsafe fn find_small_State_ptr(
        this: *mut Self,
        key: *const *mut DFA_State,
    ) -> raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot(this);
                Self::equal_to_State_ptr(this, *key, a_2)
            }
        {
            Self::end(this)
        } else {
            Self::single_iterator(this)
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline(always)]
    pub unsafe fn find_small_Regexp_ptr(
        this: *mut Self,
        key: *const *mut Regexp,
    ) -> raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot(this);
                Self::equal_to_Regexp_ptr(this, *key, a_2)
            }
        {
            Self::end(this)
        } else {
            Self::single_iterator(this)
        }
    }
}

impl raw_hash_set_e872 {
    #[inline(always)]
    pub unsafe fn find_small_string(this: *mut Self, key: *const string) -> raw_hash_set_e872_iterator {
        if Self::empty_when_small(this) || !Self::equal_to_string(this, key, Self::single_slot(this)) {
            Self::end(this)
        } else {
            Self::single_iterator(this)
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline(always)]
    pub unsafe fn find_small_usize(
        this: *mut Self,
        key: *const usize,
    ) -> raw_hash_set_FlatHashMapPolicy_usize_i32_iterator {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot(this);
                Self::equal_to_usize(this, *key, a_2)
            }
        {
            Self::end(this)
        } else {
            Self::single_iterator(this)
        }
    }
}

impl raw_hash_set_5a1e {
    #[inline(always)]
    pub unsafe fn find_small_SnapshotScopeId(
        this: *mut Self,
        key: *const SnapshotScopeId,
    ) -> raw_hash_set_5a1e_iterator {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot(this);
                Self::equal_to_SnapshotScopeId(this, *key, a_2)
            }
        {
            Self::end(this)
        } else {
            Self::single_iterator(this)
        }
    }
}

impl raw_hash_set_3b56 {
    #[inline(always)]
    pub unsafe fn find_small_State_ptr(this: *mut Self, key: *const *mut DFA_State) -> raw_hash_set_3b56_iterator {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot(this);
                Self::equal_to_State_ptr(this, *key, a_2)
            }
        {
            Self::end(this)
        } else {
            Self::single_iterator(this)
        }
    }
}

impl raw_hash_set_dc7d {
    #[inline(always)]
    pub unsafe fn find_small_Prefilter_ptr(this: *mut Self, key: *const *mut Prefilter) -> raw_hash_set_dc7d_iterator {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot(this);
                Self::equal_to_Prefilter_ptr(this, *key, a_2)
            }
        {
            Self::end(this)
        } else {
            Self::single_iterator(this)
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline(always)]
    pub unsafe fn find_small_string(
        this: *mut Self,
        key: *const string,
    ) -> raw_hash_set_FlatHashSetPolicy_string_iterator {
        if Self::empty_when_small(this) || !Self::equal_to_string(this, key, Self::single_slot(this)) {
            Self::end(this)
        } else {
            Self::single_iterator(this)
        }
    }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn find_large_FastTypeIdType(this: *mut Self, key: FastTypeIdType) -> raw_hash_set_2414_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_FastTypeIdType(this, key);
        let cap: usize = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize);
                    if Self::equal_to_FastTypeIdType(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn find_large_State_ptr(
        this: *mut Self,
        key: *mut DFA_State,
    ) -> raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_State_ptr(this, key);
        let cap: usize = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize);
                    if Self::equal_to_State_ptr(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn find_large_Regexp_ptr(
        this: *mut Self,
        key: *mut Regexp,
    ) -> raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_Regexp_ptr(this, key);
        let cap: usize = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize);
                    if Self::equal_to_Regexp_ptr(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn find_large_string_view(this: *mut Self, key: string_view) -> raw_hash_set_e872_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_string_view(this, key);
        let cap: usize = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize);
                    if Self::equal_to_string_view(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn find_large_usize(this: *mut Self, key: usize) -> raw_hash_set_FlatHashMapPolicy_usize_i32_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_usize(this, key);
        let cap: usize = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize);
                    if Self::equal_to_usize(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn find_large_SnapshotScopeId(this: *mut Self, key: SnapshotScopeId) -> raw_hash_set_5a1e_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_SnapshotScopeId(this, key);
        let cap: usize = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize);
                    if Self::equal_to_SnapshotScopeId(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn find_large_State_ptr(this: *mut Self, key: *mut DFA_State) -> raw_hash_set_3b56_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_State_ptr(this, key);
        let cap: usize = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize);
                    if Self::equal_to_State_ptr(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn find_large_Prefilter_ptr(this: *mut Self, key: *mut Prefilter) -> raw_hash_set_dc7d_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_Prefilter_ptr(this, key);
        let cap: usize = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize);
                    if Self::equal_to_Prefilter_ptr(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn find_large_string_view(
        this: *mut Self,
        key: string_view,
    ) -> raw_hash_set_FlatHashSetPolicy_string_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_string_view(this, key);
        let cap: usize = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize);
                    if Self::equal_to_string_view(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    // Returns true if the table needs to be sampled. This keeps track of whether
    // sampling has already been evaluated and ensures that it can only return
    // true on its first evaluation. All subsequent calls will return false.
    //
    // This should be called on insertion into an empty SOO table and in copy
    // construction when the size can fit in SOO capacity.
    #[inline]
    pub unsafe fn should_sample_soo(this: *mut Self) -> bool { false }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn should_sample_soo(this: *mut Self) -> bool { false }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn should_sample_soo(this: *mut Self) -> bool { false }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn should_sample_soo(this: *mut Self) -> bool { false }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn should_sample_soo(this: *mut Self) -> bool { false }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn should_sample_soo(this: *mut Self) -> bool { false }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_026a {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0_CommonFields_ref_DtorPolicy_ref_fn_void_ptr_101(
            Self::common(this),
            Self::GetDtorPolicy(),
            Self::get_dealloc_backing_array_fn(),
            Self::char_alloc_ref(this) as *mut rt::c_void,
        );
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits_FlatHashMapPolicy_i32_i32::destroy_is_trivial_allocator_pair_const_i32_i32()
                || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1_CommonFields_ref_DtorPolicy_ref_fn_1022(
            Self::common(this),
            Self::GetDtorPolicy(),
            Self::get_dealloc_backing_array_fn(),
        );
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits_FlatHashSetPolicy_State_ptr::destroy_is_trivial_allocator_State_ptr()
                || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits_FlatHashSetPolicy_Prefilter_ptr::destroy_is_trivial_allocator_Prefilter_ptr()
                || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::GetDtorPolicy());
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits_FlatHashSetPolicy_u8::destroy_is_trivial_allocator_u8()
                || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1_CommonFields_ref_DtorPolicy_ref_fn_1022(
            Self::common(this),
            Self::GetDtorPolicy(),
            Self::get_dealloc_backing_array_fn(),
        );
    }
}

impl raw_hash_set_1128 {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits_FlatHashSetPolicy_u32::destroy_is_trivial_ZoneAllocator_u32()
                || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1_CommonFields_ref_DtorPolicy_ref_fn_void_ptr_101(
            Self::common(this),
            Self::GetDtorPolicy(),
            Self::get_dealloc_backing_array_fn(),
            Self::char_alloc_ref(this) as *mut rt::c_void,
        );
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits_FlatHashSetPolicy_u32::destroy_is_trivial_allocator_u32()
                || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1_CommonFields_ref_DtorPolicy_ref_fn_1022(
            Self::common(this),
            Self::GetDtorPolicy(),
            Self::get_dealloc_backing_array_fn(),
        );
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn destructor_impl(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits_FlatHashSetPolicy_u16::destroy_is_trivial_allocator_u16()
                || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1_CommonFields_ref_DtorPolicy_ref_fn_1022(
            Self::common(this),
            Self::GetDtorPolicy(),
            Self::get_dealloc_backing_array_fn(),
        );
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    // Erases, but does not destroy, the value pointed to by `it`.
    //
    // This merely updates the pertinent control byte. This can be used in
    // conjunction with Policy::transfer to move the object to another place.
    #[inline]
    pub unsafe fn erase_meta_only(this: *mut Self, it: raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_const_iterator) {
        if Self::is_small(this) {
            Self::erase_meta_only_small(this);
            return;
        }
        Self::erase_meta_only_large(this, it);
    }

    #[inline]
    pub unsafe fn erase_meta_only_small(this: *mut Self) {
        EraseMetaOnlySmall(Self::common(this), Self::SooEnabled(), size_of::<map_slot_type_Regexp_ptr_i32>());
    }

    #[inline]
    pub unsafe fn erase_meta_only_large(
        this: *mut Self,
        it: raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_const_iterator,
    ) {
        EraseMetaOnlyLarge(
            Self::common(this),
            rt::ptr_diff(it.slot(), Self::slot_array(this, Self::capacity(this))) as usize,
            size_of::<map_slot_type_Regexp_ptr_i32>(),
        );
    }
}

impl raw_hash_set_2414 {
    #[inline(always)]
    pub unsafe fn equal_to_FastTypeIdType(
        this: *const Self,
        key: FastTypeIdType,
        slot: *mut map_slot_type_FastTypeIdType_fn,
    ) -> bool {
        hash_policy_traits_5e09::apply_0510(
            &mut {
                let mut v_1 = rt::room!(EqualElement_FastTypeIdType_9acc);
                v_1.rhs = key;
                _ = *Self::eq_ref_const(this);
                v_1
            },
            common_policy_traits_32d7::element_523a(slot),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline(always)]
    pub unsafe fn equal_to_i32(this: *const Self, key: i32, slot: *mut map_slot_type_i32_i32) -> bool {
        hash_policy_traits_FlatHashMapPolicy_i32_i32::apply_25b2(
            &mut {
                let mut v_1 = rt::room!(EqualElement_i32_equal_to_i32);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_FlatHashMapPolicy_i32_i32::element_FlatHashMapPolicy_i32_i32(slot),
        )
    }
}

impl raw_hash_set_4579 {
    #[inline(always)]
    pub unsafe fn equal_to_i32(this: *const Self, key: i32, slot: *mut map_slot_type_i32_vector_ASTNode_ptr) -> bool {
        hash_policy_traits_0f75::apply_551d(
            &mut {
                let mut v_1 = rt::room!(EqualElement_i32_equal_to_i32);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_602a::element_53bd(slot),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline(always)]
    pub unsafe fn equal_to_State_ptr(
        this: *const Self,
        key: *mut DFA_State,
        slot: *mut map_slot_type_State_ptr_i32,
    ) -> bool {
        hash_policy_traits_FlatHashMapPolicy_State_ptr_i32::apply_c39c(
            &mut {
                let mut v_1 = rt::room!(EqualElement_State_ptr_Eq);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_FlatHashMapPolicy_State_ptr_i32::element_FlatHashMapPolicy_State_ptr_i32(slot),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline(always)]
    pub unsafe fn equal_to_Regexp_ptr(
        this: *const Self,
        key: *mut Regexp,
        slot: *mut map_slot_type_Regexp_ptr_i32,
    ) -> bool {
        hash_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32::apply_45c0(
            &mut {
                let mut v_1 = rt::room!(EqualElement_Regexp_ptr_Eq);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32::element_FlatHashMapPolicy_Regexp_ptr_i32(slot),
        )
    }
}

impl raw_hash_set_e872 {
    #[inline(always)]
    pub unsafe fn equal_to_string(
        this: *const Self,
        key: *const string,
        slot: *mut map_slot_type_string_pair_fn_fn,
    ) -> bool {
        hash_policy_traits_b286::apply_abb3(
            &mut {
                let mut v_1 = rt::room!(EqualElement_string_StringEq);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_161d::element_7e4b(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn equal_to_string_view(
        this: *const Self,
        key: string_view,
        slot: *mut map_slot_type_string_pair_fn_fn,
    ) -> bool {
        hash_policy_traits_b286::apply_b940(
            &mut {
                let mut v_1 = rt::room!(EqualElement_string_view_StringEq);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_161d::element_7e4b(slot),
        )
    }
}

impl raw_hash_set_79d1 {
    #[inline(always)]
    pub unsafe fn equal_to_string_view(
        this: *const Self,
        key: string_view,
        slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
    ) -> bool {
        hash_policy_traits_9e95::apply_1d33(
            &mut {
                let mut v_1 = rt::room!(EqualElement_string_view_StringEq);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_45f0::element_3715(slot),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline(always)]
    pub unsafe fn equal_to_usize(this: *const Self, key: usize, slot: *mut map_slot_type_usize_i32) -> bool {
        hash_policy_traits_FlatHashMapPolicy_usize_i32::apply_ee7d(
            &mut {
                let mut v_1 = rt::room!(EqualElement_usize_equal_to_usize);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_FlatHashMapPolicy_usize_i32::element_FlatHashMapPolicy_usize_i32(slot),
        )
    }
}

impl raw_hash_set_5a1e {
    #[inline(always)]
    pub unsafe fn equal_to_SnapshotScopeId(
        this: *const Self,
        key: SnapshotScopeId,
        slot: *mut map_slot_type_SnapshotScopeId_9cc0,
    ) -> bool {
        hash_policy_traits_357f::apply_bdd3(
            &mut {
                let mut v_1 = rt::room!(EqualElement_SnapshotScopeId_b327);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_2cc3::element_20dc(slot),
        )
    }
}

impl raw_hash_set_2a54 {
    #[inline(always)]
    pub unsafe fn equal_to_DictionaryEntry_string(
        this: *const Self,
        key: *const DictionaryEntry_string,
        slot: *mut DictionaryEntry_string,
    ) -> bool {
        hash_policy_traits_5e0d::apply_aa01(
            &mut {
                let mut v_1 = rt::room!(EqualElement_5e64);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_d02b::element_e2a7(slot),
        )
    }
}

impl raw_hash_set_9456 {
    #[inline(always)]
    pub unsafe fn equal_to_DictionaryEntry_vector_i32(
        this: *const Self,
        key: *const DictionaryEntry_vector_i32,
        slot: *mut DictionaryEntry_vector_i32,
    ) -> bool {
        hash_policy_traits_0297::apply_987e(
            &mut {
                let mut v_1 = rt::room!(EqualElement_c743);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_9972::element_cdd4(slot),
        )
    }
}

impl raw_hash_set_939e {
    #[inline(always)]
    pub unsafe fn equal_to_DictionaryEntry_vector_u8(
        this: *const Self,
        key: *const DictionaryEntry_vector_u8,
        slot: *mut DictionaryEntry_vector_u8,
    ) -> bool {
        hash_policy_traits_9e87::apply_d9f4(
            &mut {
                let mut v_1 = rt::room!(EqualElement_0d02);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_9307::element_f92d(slot),
        )
    }
}

impl raw_hash_set_ea0c {
    #[inline(always)]
    pub unsafe fn equal_to_DictionaryEntry_vector_u16(
        this: *const Self,
        key: *const DictionaryEntry_vector_u16,
        slot: *mut DictionaryEntry_vector_u16,
    ) -> bool {
        hash_policy_traits_0bb6::apply_cf1e(
            &mut {
                let mut v_1 = rt::room!(EqualElement_106c);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_da82::element_bfb9(slot),
        )
    }
}

impl raw_hash_set_3b56 {
    #[inline(always)]
    pub unsafe fn equal_to_State_ptr(this: *const Self, key: *mut DFA_State, slot: *mut *mut DFA_State) -> bool {
        hash_policy_traits_FlatHashSetPolicy_State_ptr::apply_251c(
            {
                let mut v_1 = rt::room!(EqualElement_State_ptr_StateEqual);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_FlatHashSetPolicy_State_ptr::element_FlatHashSetPolicy_State_ptr(slot),
        )
    }
}

impl raw_hash_set_dc7d {
    #[inline(always)]
    pub unsafe fn equal_to_Prefilter_ptr(this: *const Self, key: *mut Prefilter, slot: *mut *mut Prefilter) -> bool {
        hash_policy_traits_FlatHashSetPolicy_Prefilter_ptr::apply_e9f2(
            {
                let mut v_1 = rt::room!(EqualElement_Prefilter_ptr_PrefilterEqual);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_FlatHashSetPolicy_Prefilter_ptr::element_FlatHashSetPolicy_Prefilter_ptr(slot),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline(always)]
    pub unsafe fn equal_to_string(this: *const Self, key: *const string, slot: *mut string) -> bool {
        hash_policy_traits_FlatHashSetPolicy_string::apply_bbaf(
            &mut {
                let mut v_1 = rt::room!(EqualElement_string_StringEq);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_FlatHashSetPolicy_string::element_FlatHashSetPolicy_string(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn equal_to_string_view(this: *const Self, key: string_view, slot: *mut string) -> bool {
        hash_policy_traits_FlatHashSetPolicy_string::apply_f64c(
            &mut {
                let mut v_1 = rt::room!(EqualElement_string_view_StringEq);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_FlatHashSetPolicy_string::element_FlatHashSetPolicy_string(slot),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline(always)]
    pub unsafe fn equal_to_i8(this: *const Self, key: i8, slot: *mut u8) -> bool {
        hash_policy_traits_FlatHashSetPolicy_u8::apply_008f(
            {
                let mut v_1 = rt::room!(EqualElement_i8_equal_to_u8);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_FlatHashSetPolicy_u8::element_FlatHashSetPolicy_u8(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn equal_to_u8(this: *const Self, key: u8, slot: *mut u8) -> bool {
        hash_policy_traits_FlatHashSetPolicy_u8::apply_753d(
            &mut {
                let mut v_1 = rt::room!(EqualElement_u8_equal_to_u8);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_FlatHashSetPolicy_u8::element_FlatHashSetPolicy_u8(slot),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline(always)]
    pub unsafe fn equal_to_i32(this: *const Self, key: i32, slot: *mut u32) -> bool {
        hash_policy_traits_FlatHashSetPolicy_u32::apply_ef6a(
            {
                let mut v_1 = rt::room!(EqualElement_i32_equal_to_u32);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_FlatHashSetPolicy_u32::element_FlatHashSetPolicy_u32(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn equal_to_u32(this: *const Self, key: u32, slot: *mut u32) -> bool {
        hash_policy_traits_FlatHashSetPolicy_u32::apply_d260(
            &mut {
                let mut v_1 = rt::room!(EqualElement_u32_equal_to_u32);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_FlatHashSetPolicy_u32::element_FlatHashSetPolicy_u32(slot),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline(always)]
    pub unsafe fn equal_to_u16(this: *const Self, key: u16, slot: *mut u16) -> bool {
        hash_policy_traits_FlatHashSetPolicy_u16::apply_657f(
            &mut {
                let mut v_1 = rt::room!(EqualElement_u16_equal_to_u16);
                v_1.rhs = key;
                _ = *Self::eq_ref(this);
                v_1
            },
            common_policy_traits_FlatHashSetPolicy_u16::element_FlatHashSetPolicy_u16(slot),
        )
    }
}

impl raw_hash_set_2414 {
    #[inline(always)]
    pub unsafe fn hash_of_FastTypeIdType(this: *const Self, key: FastTypeIdType) -> usize {
        HashElement_Hash_FastTypeIdType_1_0::call_FastTypeIdType(
            &HashElement_Hash_FastTypeIdType_1_0::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline(always)]
    pub unsafe fn hash_of_i32(this: *const Self, key: i32) -> usize {
        HashElement_Hash_i32_1_0::call_i32(
            &HashElement_Hash_i32_1_0::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            key,
        )
    }
}

impl raw_hash_set_4579 {
    #[inline(always)]
    pub unsafe fn hash_of_i32(this: *const Self, key: i32) -> usize {
        HashElement_Hash_i32_1_0::call_i32(
            &HashElement_Hash_i32_1_0::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            key,
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline(always)]
    pub unsafe fn hash_of_State_ptr(this: *const Self, key: *mut DFA_State) -> usize {
        container_internal_HashElement_Hash_1_0_46bd6::call_State_ptr(
            &container_internal_HashElement_Hash_1_0_46bd6::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline(always)]
    pub unsafe fn hash_of_Regexp_ptr(this: *const Self, key: *mut Regexp) -> usize {
        container_internal_HashElement_Hash_1_0_8d4a9::call_Regexp_ptr(
            &container_internal_HashElement_Hash_1_0_8d4a9::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }
}

impl raw_hash_set_e872 {
    #[inline(always)]
    pub unsafe fn hash_of_string_view(this: *const Self, key: string_view) -> usize {
        HashElement_StringHash_1_0::call_string_view(
            &HashElement_StringHash_1_0::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            key,
        )
    }
}

impl raw_hash_set_79d1 {
    #[inline(always)]
    pub unsafe fn hash_of_string_view(this: *const Self, key: string_view) -> usize {
        HashElement_StringHash_1_0::call_string_view(
            &HashElement_StringHash_1_0::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            key,
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline(always)]
    pub unsafe fn hash_of_usize(this: *const Self, key: usize) -> usize {
        HashElement_Hash_usize_1_0::call_usize(
            &HashElement_Hash_usize_1_0::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            key,
        )
    }
}

impl raw_hash_set_5a1e {
    #[inline(always)]
    pub unsafe fn hash_of_SnapshotScopeId(this: *const Self, key: SnapshotScopeId) -> usize {
        HashElement_Hash_SnapshotScopeId_1_0::call_SnapshotScopeId(
            &HashElement_Hash_SnapshotScopeId_1_0::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }
}

impl raw_hash_set_2a54 {
    #[inline(always)]
    pub unsafe fn hash_of_DictionaryEntry_string(this: *const Self, key: *const DictionaryEntry_string) -> usize {
        HashElement_Hash_DictionaryEntry_string_1_0::call_DictionaryEntry_string(
            &HashElement_Hash_DictionaryEntry_string_1_0::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }
}

impl raw_hash_set_9456 {
    #[inline(always)]
    pub unsafe fn hash_of_DictionaryEntry_vector_i32(
        this: *const Self,
        key: *const DictionaryEntry_vector_i32,
    ) -> usize {
        HashElement_9783::call_DictionaryEntry_vector_i32(
            &HashElement_9783::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            key,
        )
    }
}

impl raw_hash_set_939e {
    #[inline(always)]
    pub unsafe fn hash_of_DictionaryEntry_vector_u8(this: *const Self, key: *const DictionaryEntry_vector_u8) -> usize {
        HashElement_583b::call_DictionaryEntry_vector_u8(
            &HashElement_583b::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            key,
        )
    }
}

impl raw_hash_set_ea0c {
    #[inline(always)]
    pub unsafe fn hash_of_DictionaryEntry_vector_u16(
        this: *const Self,
        key: *const DictionaryEntry_vector_u16,
    ) -> usize {
        HashElement_586e::call_DictionaryEntry_vector_u16(
            &HashElement_586e::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            key,
        )
    }
}

impl raw_hash_set_3b56 {
    #[inline(always)]
    pub unsafe fn hash_of_State_ptr(this: *const Self, key: *mut DFA_State) -> usize {
        HashElement_StateHash_0_8::call_State_ptr(
            &HashElement_StateHash_0_8::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            key,
        )
    }
}

impl raw_hash_set_dc7d {
    #[inline(always)]
    pub unsafe fn hash_of_Prefilter_ptr(this: *const Self, key: *mut Prefilter) -> usize {
        HashElement_PrefilterHash_0_8::call_Prefilter_ptr(
            &HashElement_PrefilterHash_0_8::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            key,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline(always)]
    pub unsafe fn hash_of_string_view(this: *const Self, key: string_view) -> usize {
        HashElement_StringHash_1_0::call_string_view(
            &HashElement_StringHash_1_0::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            key,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline(always)]
    pub unsafe fn hash_of_i8(this: *const Self, key: i8) -> usize {
        HashElement_Hash_u8_1_0::call_i8(
            &HashElement_Hash_u8_1_0::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_u8(this: *const Self, key: u8) -> usize {
        HashElement_Hash_u8_1_0::call_u8(
            &HashElement_Hash_u8_1_0::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            key,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline(always)]
    pub unsafe fn hash_of_i32(this: *const Self, key: i32) -> usize {
        HashElement_Hash_u32_1_0::call_i32(
            &HashElement_Hash_u32_1_0::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_u32(this: *const Self, key: u32) -> usize {
        HashElement_Hash_u32_1_0::call_u32(
            &HashElement_Hash_u32_1_0::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            key,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline(always)]
    pub unsafe fn hash_of_u16(this: *const Self, key: u16) -> usize {
        HashElement_Hash_u16_1_0::call_u16(
            &HashElement_Hash_u16_1_0::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            key,
        )
    }
}

impl raw_hash_set_2414 {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut map_slot_type_FastTypeIdType_fn) -> usize {
        hash_policy_traits_5e09::apply_73de(
            &mut HashElement_Hash_FastTypeIdType_1_0::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_32d7::element_523a(slot),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut map_slot_type_i32_i32) -> usize {
        hash_policy_traits_FlatHashMapPolicy_i32_i32::apply_3efb(
            &mut HashElement_Hash_i32_1_0::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            common_policy_traits_FlatHashMapPolicy_i32_i32::element_FlatHashMapPolicy_i32_i32(slot),
        )
    }
}

impl raw_hash_set_4579 {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut map_slot_type_i32_vector_ASTNode_ptr) -> usize {
        hash_policy_traits_0f75::apply_495a(
            &mut HashElement_Hash_i32_1_0::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            common_policy_traits_602a::element_53bd(slot),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut map_slot_type_State_ptr_i32) -> usize {
        hash_policy_traits_FlatHashMapPolicy_State_ptr_i32::apply_1f19(
            &mut container_internal_HashElement_Hash_1_0_46bd6::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_FlatHashMapPolicy_State_ptr_i32::element_FlatHashMapPolicy_State_ptr_i32(slot),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut map_slot_type_Regexp_ptr_i32) -> usize {
        hash_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32::apply_a8f5(
            &mut container_internal_HashElement_Hash_1_0_8d4a9::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32::element_FlatHashMapPolicy_Regexp_ptr_i32(slot),
        )
    }
}

impl raw_hash_set_e872 {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut map_slot_type_string_pair_fn_fn) -> usize {
        hash_policy_traits_b286::apply_0468(
            &mut HashElement_StringHash_1_0::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_161d::element_7e4b(slot),
        )
    }
}

impl raw_hash_set_79d1 {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny) -> usize {
        hash_policy_traits_9e95::apply_b048(
            &mut HashElement_StringHash_1_0::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_45f0::element_3715(slot),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut map_slot_type_usize_i32) -> usize {
        hash_policy_traits_FlatHashMapPolicy_usize_i32::apply_f953(
            &mut HashElement_Hash_usize_1_0::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_FlatHashMapPolicy_usize_i32::element_FlatHashMapPolicy_usize_i32(slot),
        )
    }
}

impl raw_hash_set_5a1e {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut map_slot_type_SnapshotScopeId_9cc0) -> usize {
        hash_policy_traits_357f::apply_2f2a(
            &mut HashElement_Hash_SnapshotScopeId_1_0::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_2cc3::element_20dc(slot),
        )
    }
}

impl raw_hash_set_2a54 {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut DictionaryEntry_string) -> usize {
        hash_policy_traits_5e0d::apply_979e(
            &mut HashElement_Hash_DictionaryEntry_string_1_0::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_d02b::element_e2a7(slot),
        )
    }
}

impl raw_hash_set_9456 {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut DictionaryEntry_vector_i32) -> usize {
        hash_policy_traits_0297::apply_87c6(
            &mut HashElement_9783::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            common_policy_traits_9972::element_cdd4(slot),
        )
    }
}

impl raw_hash_set_939e {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut DictionaryEntry_vector_u8) -> usize {
        hash_policy_traits_9e87::apply_4c89(
            &mut HashElement_583b::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            common_policy_traits_9307::element_f92d(slot),
        )
    }
}

impl raw_hash_set_ea0c {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut DictionaryEntry_vector_u16) -> usize {
        hash_policy_traits_0bb6::apply_a618(
            &mut HashElement_586e::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            common_policy_traits_da82::element_bfb9(slot),
        )
    }
}

impl raw_hash_set_3b56 {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut *mut DFA_State) -> usize {
        hash_policy_traits_FlatHashSetPolicy_State_ptr::apply_36f7(
            &mut HashElement_StateHash_0_8::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            common_policy_traits_FlatHashSetPolicy_State_ptr::element_FlatHashSetPolicy_State_ptr(slot),
        )
    }
}

impl raw_hash_set_dc7d {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut *mut Prefilter) -> usize {
        hash_policy_traits_FlatHashSetPolicy_Prefilter_ptr::apply_422c(
            &mut HashElement_PrefilterHash_0_8::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_FlatHashSetPolicy_Prefilter_ptr::element_FlatHashSetPolicy_Prefilter_ptr(slot),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut string) -> usize {
        hash_policy_traits_FlatHashSetPolicy_string::apply_bcd7(
            &mut HashElement_StringHash_1_0::new(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_FlatHashSetPolicy_string::element_FlatHashSetPolicy_string(slot),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut u8) -> usize {
        hash_policy_traits_FlatHashSetPolicy_u8::apply_2885(
            &mut HashElement_Hash_u8_1_0::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            common_policy_traits_FlatHashSetPolicy_u8::element_FlatHashSetPolicy_u8(slot),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut u32) -> usize {
        hash_policy_traits_FlatHashSetPolicy_u32::apply_f9d3(
            &mut HashElement_Hash_u32_1_0::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            common_policy_traits_FlatHashSetPolicy_u32::element_FlatHashSetPolicy_u32(slot),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut u16) -> usize {
        hash_policy_traits_FlatHashSetPolicy_u16::apply_d74f(
            &mut HashElement_Hash_u16_1_0::new(*Self::hash_ref_const(this), (*Self::common_const(this)).seed().seed()),
            common_policy_traits_FlatHashSetPolicy_u16::element_FlatHashSetPolicy_u16(slot),
        )
    }
}

impl raw_hash_set_2414 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type_FastTypeIdType_fn {
        buf as *mut map_slot_type_FastTypeIdType_fn
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type_i32_i32 { buf as *mut map_slot_type_i32_i32 }
}

impl raw_hash_set_4579 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type_i32_vector_ASTNode_ptr {
        buf as *mut map_slot_type_i32_vector_ASTNode_ptr
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type_State_ptr_i32 {
        buf as *mut map_slot_type_State_ptr_i32
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type_Regexp_ptr_i32 {
        buf as *mut map_slot_type_Regexp_ptr_i32
    }
}

impl raw_hash_set_e872 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type_string_pair_fn_fn {
        buf as *mut map_slot_type_string_pair_fn_fn
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type_string_string {
        buf as *mut map_slot_type_string_string
    }
}

impl raw_hash_set_79d1 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type_string_unique_ptr_MoveOnlyAny {
        buf as *mut map_slot_type_string_unique_ptr_MoveOnlyAny
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type_usize_i32 { buf as *mut map_slot_type_usize_i32 }
}

impl raw_hash_set_5a1e {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut map_slot_type_SnapshotScopeId_9cc0 {
        buf as *mut map_slot_type_SnapshotScopeId_9cc0
    }
}

impl raw_hash_set_2a54 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut DictionaryEntry_string { buf as *mut DictionaryEntry_string }
}

impl raw_hash_set_9456 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut DictionaryEntry_vector_i32 {
        buf as *mut DictionaryEntry_vector_i32
    }
}

impl raw_hash_set_939e {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut DictionaryEntry_vector_u8 {
        buf as *mut DictionaryEntry_vector_u8
    }
}

impl raw_hash_set_ea0c {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut DictionaryEntry_vector_u16 {
        buf as *mut DictionaryEntry_vector_u16
    }
}

impl raw_hash_set_3b56 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut *mut DFA_State { buf as *mut *mut DFA_State }
}

impl raw_hash_set_dc7d {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut *mut Prefilter { buf as *mut *mut Prefilter }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut string { buf as *mut string }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut u8 { buf as *mut u8 }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut u32 { buf as *mut u32 }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline(always)]
    pub unsafe fn to_slot(buf: *mut rt::c_void) -> *mut u16 { buf as *mut u16 }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_i32(
        this: *mut Self,
        key: *const i32,
    ) -> pair_map_slot_type_i32_i32_ptr_bool {
        let mut force_sampling = false;
        let mut slot = Self::single_slot(this);
        if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair_map_slot_type_i32_i32_ptr_bool::new_f61a(slot, true);
            }
            force_sampling = true;
        } else if Self::equal_to_i32(this, *key, slot) {
            return pair_map_slot_type_i32_i32_ptr_bool::new_f61a(slot, false);
        } else {
            force_sampling = false;
        }
        let mut hash_key: HashKey_Hash_i32_i32_1_0 = {
            let mut v_1 = rt::room!(HashKey_Hash_i32_i32_1_0);
            _ = *Self::hash_ref(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot(GrowSooTableToNextCapacityAndPrepareInsert_8_1(
            Self::common(this),
            Self::GetPolicyFunctions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_Hash_i32_i32_1_0::GetHash),
            force_sampling,
        ));
        pair_map_slot_type_i32_i32_ptr_bool::new_f61a(slot, true)
    }
}

impl raw_hash_set_3b56 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_State_ptr(
        this: *mut Self,
        key: *const *mut DFA_State,
    ) -> pair_State_ptr_ptr_bool {
        let mut force_sampling = false;
        let mut slot = Self::single_slot(this);
        if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair_State_ptr_ptr_bool::new_State_ptr_ptr_ref_bool_0(slot, true);
            }
            force_sampling = true;
        } else if Self::equal_to_State_ptr(this, *key, slot) {
            return pair_State_ptr_ptr_bool::new_State_ptr_ptr_ref_bool_0(slot, false);
        } else {
            force_sampling = false;
        }
        let mut hash_key: HashKey_StateHash_State_ptr_0_8 = {
            let mut v_1 = rt::room!(HashKey_StateHash_State_ptr_0_8);
            _ = *Self::hash_ref(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot(GrowSooTableToNextCapacityAndPrepareInsert_8_1(
            Self::common(this),
            Self::GetPolicyFunctions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_StateHash_State_ptr_0_8::GetHash),
            force_sampling,
        ));
        pair_State_ptr_ptr_bool::new_State_ptr_ptr_ref_bool_0(slot, true)
    }
}

impl raw_hash_set_dc7d {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_Prefilter_ptr(
        this: *mut Self,
        key: *const *mut Prefilter,
    ) -> pair_Prefilter_ptr_ptr_bool {
        let mut force_sampling = false;
        let mut slot = Self::single_slot(this);
        if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair_Prefilter_ptr_ptr_bool::new_Prefilter_ptr_ptr_ref_bool_0(slot, true);
            }
            force_sampling = true;
        } else if Self::equal_to_Prefilter_ptr(this, *key, slot) {
            return pair_Prefilter_ptr_ptr_bool::new_Prefilter_ptr_ptr_ref_bool_0(slot, false);
        } else {
            force_sampling = false;
        }
        let mut hash_key: HashKey_PrefilterHash_Prefilter_ptr_0_8 = {
            let mut v_1 = rt::room!(HashKey_PrefilterHash_Prefilter_ptr_0_8);
            _ = *Self::hash_ref(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot(GrowSooTableToNextCapacityAndPrepareInsert_8_1(
            Self::common(this),
            Self::GetPolicyFunctions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_PrefilterHash_Prefilter_ptr_0_8::GetHash),
            force_sampling,
        ));
        pair_Prefilter_ptr_ptr_bool::new_Prefilter_ptr_ptr_ref_bool_0(slot, true)
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_i8(this: *mut Self, key: *const i8) -> pair_u8_ptr_bool {
        let mut force_sampling = false;
        let mut slot = Self::single_slot(this);
        if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair_u8_ptr_bool::new_u8_ptr_ref_bool_0(slot, true);
            }
            force_sampling = true;
        } else if Self::equal_to_i8(this, *key, slot) {
            return pair_u8_ptr_bool::new_u8_ptr_ref_bool_0(slot, false);
        } else {
            force_sampling = false;
        }
        let mut hash_key: HashKey_Hash_u8_i8_1_0 = {
            let mut v_1 = rt::room!(HashKey_Hash_u8_i8_1_0);
            _ = *Self::hash_ref(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot(GrowSooTableToNextCapacityAndPrepareInsert_1_1(
            Self::common(this),
            Self::GetPolicyFunctions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_Hash_u8_i8_1_0::GetHash),
            force_sampling,
        ));
        pair_u8_ptr_bool::new_u8_ptr_ref_bool_0(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_u8(this: *mut Self, key: *const u8) -> pair_u8_ptr_bool {
        let mut force_sampling = false;
        let mut slot = Self::single_slot(this);
        if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair_u8_ptr_bool::new_u8_ptr_ref_bool_0(slot, true);
            }
            force_sampling = true;
        } else if Self::equal_to_u8(this, *key, slot) {
            return pair_u8_ptr_bool::new_u8_ptr_ref_bool_0(slot, false);
        } else {
            force_sampling = false;
        }
        let mut hash_key: HashKey_Hash_u8_u8_1_0 = {
            let mut v_1 = rt::room!(HashKey_Hash_u8_u8_1_0);
            _ = *Self::hash_ref(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot(GrowSooTableToNextCapacityAndPrepareInsert_1_1(
            Self::common(this),
            Self::GetPolicyFunctions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_Hash_u8_u8_1_0::GetHash),
            force_sampling,
        ));
        pair_u8_ptr_bool::new_u8_ptr_ref_bool_0(slot, true)
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_i32(this: *mut Self, key: *const i32) -> pair_u32_ptr_bool {
        let mut force_sampling = false;
        let mut slot = Self::single_slot(this);
        if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair_u32_ptr_bool::new_u32_ptr_ref_bool_0(slot, true);
            }
            force_sampling = true;
        } else if Self::equal_to_i32(this, *key, slot) {
            return pair_u32_ptr_bool::new_u32_ptr_ref_bool_0(slot, false);
        } else {
            force_sampling = false;
        }
        let mut hash_key: HashKey_Hash_u32_i32_1_0 = {
            let mut v_1 = rt::room!(HashKey_Hash_u32_i32_1_0);
            _ = *Self::hash_ref(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot(GrowSooTableToNextCapacityAndPrepareInsert_8_1(
            Self::common(this),
            Self::GetPolicyFunctions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_Hash_u32_i32_1_0::GetHash),
            force_sampling,
        ));
        pair_u32_ptr_bool::new_u32_ptr_ref_bool_0(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_u32(this: *mut Self, key: *const u32) -> pair_u32_ptr_bool {
        let mut force_sampling = false;
        let mut slot = Self::single_slot(this);
        if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair_u32_ptr_bool::new_u32_ptr_ref_bool_0(slot, true);
            }
            force_sampling = true;
        } else if Self::equal_to_u32(this, *key, slot) {
            return pair_u32_ptr_bool::new_u32_ptr_ref_bool_0(slot, false);
        } else {
            force_sampling = false;
        }
        let mut hash_key: HashKey_Hash_u32_u32_1_0 = {
            let mut v_1 = rt::room!(HashKey_Hash_u32_u32_1_0);
            _ = *Self::hash_ref(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot(GrowSooTableToNextCapacityAndPrepareInsert_8_1(
            Self::common(this),
            Self::GetPolicyFunctions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_Hash_u32_u32_1_0::GetHash),
            force_sampling,
        ));
        pair_u32_ptr_bool::new_u32_ptr_ref_bool_0(slot, true)
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_u16(this: *mut Self, key: *const u16) -> pair_u16_ptr_bool {
        let mut force_sampling = false;
        let mut slot = Self::single_slot(this);
        if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair_u16_ptr_bool::new_u16_ptr_ref_bool_0(slot, true);
            }
            force_sampling = true;
        } else if Self::equal_to_u16(this, *key, slot) {
            return pair_u16_ptr_bool::new_u16_ptr_ref_bool_0(slot, false);
        } else {
            force_sampling = false;
        }
        let mut hash_key: HashKey_Hash_u16_u16_1_0 = {
            let mut v_1 = rt::room!(HashKey_Hash_u16_u16_1_0);
            _ = *Self::hash_ref(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot(GrowSooTableToNextCapacityAndPrepareInsert_4_1(
            Self::common(this),
            Self::GetPolicyFunctions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_Hash_u16_u16_1_0::GetHash),
            force_sampling,
        ));
        pair_u16_ptr_bool::new_u16_ptr_ref_bool_0(slot, true)
    }
}

impl raw_hash_set_2414 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_FastTypeIdType(
        this: *mut Self,
        key: *const FastTypeIdType,
    ) -> pair_78a7 {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot(this);
            if Self::equal_to_FastTypeIdType(this, *key, a_2) {
                return pair_78a7::new_42cd(Self::single_slot(this), false);
            }
        }
        let mut hash_key: HashKey_e643 = {
            let mut v_3 = rt::room!(HashKey_e643);
            _ = *Self::hash_ref(this);
            v_3.key = *key;
            v_3
        };
        pair_78a7::new_42cd(
            Self::to_slot(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::GetPolicyFunctions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_e643::GetHash),
            )),
            true,
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_i32(
        this: *mut Self,
        key: *const i32,
    ) -> pair_map_slot_type_i32_i32_ptr_bool {
        Self::find_or_prepare_insert_soo_i32(this, key)
    }
}

impl raw_hash_set_4579 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_i32(this: *mut Self, key: *const i32) -> pair_fec9 {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot(this);
            if Self::equal_to_i32(this, *key, a_2) {
                return pair_fec9::new_d976(Self::single_slot(this), false);
            }
        }
        let mut hash_key: HashKey_Hash_i32_i32_1_0 = {
            let mut v_3 = rt::room!(HashKey_Hash_i32_i32_1_0);
            _ = *Self::hash_ref(this);
            v_3.key = *key;
            v_3
        };
        pair_fec9::new_d976(
            Self::to_slot(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::GetPolicyFunctions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_Hash_i32_i32_1_0::GetHash),
            )),
            true,
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_State_ptr(this: *mut Self, key: *const *mut DFA_State) -> pair_1434 {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot(this);
            if Self::equal_to_State_ptr(this, *key, a_2) {
                return pair_1434::new_3204(Self::single_slot(this), false);
            }
        }
        let mut hash_key: HashKey_Hash_State_ptr_1_0 = {
            let mut v_3 = rt::room!(HashKey_Hash_State_ptr_1_0);
            _ = *Self::hash_ref(this);
            v_3.key = *key;
            v_3
        };
        pair_1434::new_3204(
            Self::to_slot(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::GetPolicyFunctions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_Hash_State_ptr_1_0::GetHash),
            )),
            true,
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_Regexp_ptr(this: *mut Self, key: *const *mut Regexp) -> pair_f535 {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot(this);
            if Self::equal_to_Regexp_ptr(this, *key, a_2) {
                return pair_f535::new_b0b8(Self::single_slot(this), false);
            }
        }
        let mut hash_key: HashKey_Hash_Regexp_ptr_1_0 = {
            let mut v_3 = rt::room!(HashKey_Hash_Regexp_ptr_1_0);
            _ = *Self::hash_ref(this);
            v_3.key = *key;
            v_3
        };
        pair_f535::new_b0b8(
            Self::to_slot(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::GetPolicyFunctions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_Hash_Regexp_ptr_1_0::GetHash),
            )),
            true,
        )
    }
}

impl raw_hash_set_e872 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string(this: *mut Self, key: *const string) -> pair_7eef {
        if !Self::empty_when_small(this) {
            if Self::equal_to_string(this, key, Self::single_slot(this)) {
                return pair_7eef::new_fe52(Self::single_slot(this), false);
            }
        }
        let mut hash_key: HashKey_StringHash_string_1_0 = {
            let mut v_1 = rt::room!(HashKey_StringHash_string_1_0);
            _ = *Self::hash_ref(this);
            v_1.key = key;
            v_1
        };
        pair_7eef::new_fe52(
            Self::to_slot(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::GetPolicyFunctions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_StringHash_string_1_0::GetHash),
            )),
            true,
        )
    }
}

impl raw_hash_set_79d1 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_view(this: *mut Self, key: *const string_view) -> pair_6328 {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot(this);
            if Self::equal_to_string_view(this, *key, a_2) {
                return pair_6328::new_486d(Self::single_slot(this), false);
            }
        }
        let mut hash_key: HashKey_StringHash_string_view_1_0 = {
            let mut v_3 = rt::room!(HashKey_StringHash_string_view_1_0);
            _ = *Self::hash_ref(this);
            v_3.key = *key;
            v_3
        };
        pair_6328::new_486d(
            Self::to_slot(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::GetPolicyFunctions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_StringHash_string_view_1_0::GetHash),
            )),
            true,
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_usize(
        this: *mut Self,
        key: *const usize,
    ) -> pair_map_slot_type_usize_i32_ptr_bool {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot(this);
            if Self::equal_to_usize(this, *key, a_2) {
                return pair_map_slot_type_usize_i32_ptr_bool::new_5fa7(Self::single_slot(this), false);
            }
        }
        let mut hash_key: HashKey_Hash_usize_usize_1_0 = {
            let mut v_3 = rt::room!(HashKey_Hash_usize_usize_1_0);
            _ = *Self::hash_ref(this);
            v_3.key = *key;
            v_3
        };
        pair_map_slot_type_usize_i32_ptr_bool::new_5fa7(
            Self::to_slot(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::GetPolicyFunctions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_Hash_usize_usize_1_0::GetHash),
            )),
            true,
        )
    }
}

impl raw_hash_set_5a1e {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_SnapshotScopeId(
        this: *mut Self,
        key: *const SnapshotScopeId,
    ) -> pair_f942 {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot(this);
            if Self::equal_to_SnapshotScopeId(this, *key, a_2) {
                return pair_f942::new_8642(Self::single_slot(this), false);
            }
        }
        let mut hash_key: HashKey_ef0b = {
            let mut v_3 = rt::room!(HashKey_ef0b);
            _ = *Self::hash_ref(this);
            v_3.key = *key;
            v_3
        };
        pair_f942::new_8642(
            Self::to_slot(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::GetPolicyFunctions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_ef0b::GetHash),
            )),
            true,
        )
    }
}

impl raw_hash_set_2a54 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_DictionaryEntry_string(
        this: *mut Self,
        key: *const DictionaryEntry_string,
    ) -> pair_DictionaryEntry_string_ptr_bool {
        if !Self::empty_when_small(this) {
            if Self::equal_to_DictionaryEntry_string(this, key, Self::single_slot(this)) {
                return pair_DictionaryEntry_string_ptr_bool::new_70d3(Self::single_slot(this), false);
            }
        }
        let mut hash_key: HashKey_864a = {
            let mut v_1 = rt::room!(HashKey_864a);
            _ = *Self::hash_ref(this);
            v_1.key = key;
            v_1
        };
        pair_DictionaryEntry_string_ptr_bool::new_70d3(
            Self::to_slot(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::GetPolicyFunctions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_864a::GetHash),
            )),
            true,
        )
    }
}

impl raw_hash_set_9456 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_DictionaryEntry_vector_i32(
        this: *mut Self,
        key: *const DictionaryEntry_vector_i32,
    ) -> pair_1e18 {
        if !Self::empty_when_small(this) {
            if Self::equal_to_DictionaryEntry_vector_i32(this, key, Self::single_slot(this)) {
                return pair_1e18::new_d3c7(Self::single_slot(this), false);
            }
        }
        let mut hash_key: HashKey_20ff = {
            let mut v_1 = rt::room!(HashKey_20ff);
            _ = *Self::hash_ref(this);
            v_1.key = key;
            v_1
        };
        pair_1e18::new_d3c7(
            Self::to_slot(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::GetPolicyFunctions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_20ff::GetHash),
            )),
            true,
        )
    }
}

impl raw_hash_set_939e {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_DictionaryEntry_vector_u8(
        this: *mut Self,
        key: *const DictionaryEntry_vector_u8,
    ) -> pair_1fdf {
        if !Self::empty_when_small(this) {
            if Self::equal_to_DictionaryEntry_vector_u8(this, key, Self::single_slot(this)) {
                return pair_1fdf::new_c4d1(Self::single_slot(this), false);
            }
        }
        let mut hash_key: HashKey_d8e6 = {
            let mut v_1 = rt::room!(HashKey_d8e6);
            _ = *Self::hash_ref(this);
            v_1.key = key;
            v_1
        };
        pair_1fdf::new_c4d1(
            Self::to_slot(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::GetPolicyFunctions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_d8e6::GetHash),
            )),
            true,
        )
    }
}

impl raw_hash_set_ea0c {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_DictionaryEntry_vector_u16(
        this: *mut Self,
        key: *const DictionaryEntry_vector_u16,
    ) -> pair_601e {
        if !Self::empty_when_small(this) {
            if Self::equal_to_DictionaryEntry_vector_u16(this, key, Self::single_slot(this)) {
                return pair_601e::new_2a8a(Self::single_slot(this), false);
            }
        }
        let mut hash_key: HashKey_7208 = {
            let mut v_1 = rt::room!(HashKey_7208);
            _ = *Self::hash_ref(this);
            v_1.key = key;
            v_1
        };
        pair_601e::new_2a8a(
            Self::to_slot(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::GetPolicyFunctions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_7208::GetHash),
            )),
            true,
        )
    }
}

impl raw_hash_set_3b56 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_State_ptr(
        this: *mut Self,
        key: *const *mut DFA_State,
    ) -> pair_State_ptr_ptr_bool {
        Self::find_or_prepare_insert_soo_State_ptr(this, key)
    }
}

impl raw_hash_set_dc7d {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_Prefilter_ptr(
        this: *mut Self,
        key: *const *mut Prefilter,
    ) -> pair_Prefilter_ptr_ptr_bool {
        Self::find_or_prepare_insert_soo_Prefilter_ptr(this, key)
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string(this: *mut Self, key: *const string) -> pair_string_ptr_bool {
        if !Self::empty_when_small(this) {
            if Self::equal_to_string(this, key, Self::single_slot(this)) {
                return pair_string_ptr_bool::new_string_ptr_bool_0(Self::single_slot(this), false);
            }
        }
        let mut hash_key: HashKey_StringHash_string_1_0 = {
            let mut v_1 = rt::room!(HashKey_StringHash_string_1_0);
            _ = *Self::hash_ref(this);
            v_1.key = key;
            v_1
        };
        pair_string_ptr_bool::new_string_ptr_bool_0(
            Self::to_slot(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::GetPolicyFunctions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_StringHash_string_1_0::GetHash),
            )),
            true,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_i8(this: *mut Self, key: *const i8) -> pair_u8_ptr_bool {
        Self::find_or_prepare_insert_soo_i8(this, key)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_u8(this: *mut Self, key: *const u8) -> pair_u8_ptr_bool {
        Self::find_or_prepare_insert_soo_u8(this, key)
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_i32(this: *mut Self, key: *const i32) -> pair_u32_ptr_bool {
        Self::find_or_prepare_insert_soo_i32(this, key)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_u32(this: *mut Self, key: *const u32) -> pair_u32_ptr_bool {
        Self::find_or_prepare_insert_soo_u32(this, key)
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_u16(this: *mut Self, key: *const u16) -> pair_u16_ptr_bool {
        Self::find_or_prepare_insert_soo_u16(this, key)
    }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_FastTypeIdType(this: *mut Self, key: FastTypeIdType) -> pair_78a7 {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_FastTypeIdType(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut map_slot_type_FastTypeIdType_fn =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_FastTypeIdType(this, key, slot) {
                        return pair_78a7::new_f57f(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_f771(&mut {
                            let mut v_1 = rt::room!(HashKey_e643);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_78a7::new_42cd(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_i32(this: *mut Self, key: i32) -> pair_map_slot_type_i32_i32_ptr_bool {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_i32(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut map_slot_type_i32_i32 =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_i32(this, key, slot) {
                        return pair_map_slot_type_i32_i32_ptr_bool::new_f61a(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_i32_i32_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_i32_i32_1_0);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_map_slot_type_i32_i32_ptr_bool::new_map_slot_type_i32_i32_ptr_bool_0(
                    Self::to_slot(slot),
                    true,
                );
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_i32(this: *mut Self, key: i32) -> pair_fec9 {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_i32(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut map_slot_type_i32_vector_ASTNode_ptr =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_i32(this, key, slot) {
                        return pair_fec9::new_6d4d(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_i32_i32_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_i32_i32_1_0);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_fec9::new_d976(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_State_ptr(this: *mut Self, key: *mut DFA_State) -> pair_1434 {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_State_ptr(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut map_slot_type_State_ptr_i32 =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_State_ptr(this, key, slot) {
                        return pair_1434::new_0286(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_State_ptr_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_State_ptr_1_0);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_1434::new_3204(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_Regexp_ptr(this: *mut Self, key: *mut Regexp) -> pair_f535 {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_Regexp_ptr(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut map_slot_type_Regexp_ptr_i32 =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_Regexp_ptr(this, key, slot) {
                        return pair_f535::new_70e9(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_Regexp_ptr_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_Regexp_ptr_1_0);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_f535::new_b0b8(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_string_view(this: *mut Self, key: string_view) -> pair_7eef {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_string_view(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut map_slot_type_string_pair_fn_fn =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_string_view(this, key, slot) {
                        return pair_7eef::new_8fce(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_434d(&mut {
                            let mut v_1 = rt::room!(HashKey_StringHash_string_view_1_0);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_7eef::new_fe52(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_string_view(this: *mut Self, key: string_view) -> pair_6328 {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_string_view(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_string_view(this, key, slot) {
                        return pair_6328::new_431a(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_434d(&mut {
                            let mut v_1 = rt::room!(HashKey_StringHash_string_view_1_0);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_6328::new_486d(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_usize(
        this: *mut Self,
        key: usize,
    ) -> pair_map_slot_type_usize_i32_ptr_bool {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_usize(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut map_slot_type_usize_i32 =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_usize(this, key, slot) {
                        return pair_map_slot_type_usize_i32_ptr_bool::new_fb10(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_5c92(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_usize_usize_1_0);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_map_slot_type_usize_i32_ptr_bool::new_5fa7(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_SnapshotScopeId(this: *mut Self, key: SnapshotScopeId) -> pair_f942 {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_SnapshotScopeId(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut map_slot_type_SnapshotScopeId_9cc0 =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_SnapshotScopeId(this, key, slot) {
                        return pair_f942::new_569c(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_f616(&mut {
                            let mut v_1 = rt::room!(HashKey_ef0b);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_f942::new_8642(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_DictionaryEntry_string_ref(
        this: *mut Self,
        key: *const DictionaryEntry_string,
    ) -> pair_DictionaryEntry_string_ptr_bool {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_DictionaryEntry_string(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut DictionaryEntry_string =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_DictionaryEntry_string(this, key, slot) {
                        return pair_DictionaryEntry_string_ptr_bool::new_c1be(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_dd69(&mut {
                            let mut v_1 = rt::room!(HashKey_864a);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_DictionaryEntry_string_ptr_bool::new_70d3(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_DictionaryEntry_vector_i32_ref(
        this: *mut Self,
        key: *const DictionaryEntry_vector_i32,
    ) -> pair_1e18 {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_DictionaryEntry_vector_i32(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut DictionaryEntry_vector_i32 =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_DictionaryEntry_vector_i32(this, key, slot) {
                        return pair_1e18::new_ccb2(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_c985(&mut {
                            let mut v_1 = rt::room!(HashKey_20ff);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_1e18::new_d3c7(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_DictionaryEntry_vector_u8_ref(
        this: *mut Self,
        key: *const DictionaryEntry_vector_u8,
    ) -> pair_1fdf {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_DictionaryEntry_vector_u8(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut DictionaryEntry_vector_u8 =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_DictionaryEntry_vector_u8(this, key, slot) {
                        return pair_1fdf::new_ea9d(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_e0ae(&mut {
                            let mut v_1 = rt::room!(HashKey_d8e6);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_1fdf::new_c4d1(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_DictionaryEntry_vector_u16_ref(
        this: *mut Self,
        key: *const DictionaryEntry_vector_u16,
    ) -> pair_601e {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_DictionaryEntry_vector_u16(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut DictionaryEntry_vector_u16 =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_DictionaryEntry_vector_u16(this, key, slot) {
                        return pair_601e::new_46cc(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_9679(&mut {
                            let mut v_1 = rt::room!(HashKey_7208);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_601e::new_2a8a(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_State_ptr(
        this: *mut Self,
        key: *mut DFA_State,
    ) -> pair_State_ptr_ptr_bool {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_State_ptr(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut *mut DFA_State =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_State_ptr(this, key, slot) {
                        return pair_State_ptr_ptr_bool::new_State_ptr_ptr_ref_bool_0(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_8029(&mut {
                            let mut v_1 = rt::room!(HashKey_StateHash_State_ptr_0_8);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_State_ptr_ptr_bool::new_State_ptr_ptr_bool_0(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_Prefilter_ptr(
        this: *mut Self,
        key: *mut Prefilter,
    ) -> pair_Prefilter_ptr_ptr_bool {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_Prefilter_ptr(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut *mut Prefilter =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_Prefilter_ptr(this, key, slot) {
                        return pair_Prefilter_ptr_ptr_bool::new_Prefilter_ptr_ptr_ref_bool_0(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_aa64(&mut {
                            let mut v_1 = rt::room!(HashKey_PrefilterHash_Prefilter_ptr_0_8);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_Prefilter_ptr_ptr_bool::new_Prefilter_ptr_ptr_bool_0(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_string_view(this: *mut Self, key: string_view) -> pair_string_ptr_bool {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_string_view(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut string =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_string_view(this, key, slot) {
                        return pair_string_ptr_bool::new_string_ptr_ref_bool_0(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_434d(&mut {
                            let mut v_1 = rt::room!(HashKey_StringHash_string_view_1_0);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_string_ptr_bool::new_string_ptr_bool_0(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_i8(this: *mut Self, key: i8) -> pair_u8_ptr_bool {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_i8(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut u8 =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_i8(this, key, slot) {
                        return pair_u8_ptr_bool::new_u8_ptr_ref_bool_0(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_u8_i8_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_u8_i8_1_0);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_u8_ptr_bool::new_u8_ptr_bool_0(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_u8(this: *mut Self, key: u8) -> pair_u8_ptr_bool {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_u8(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut u8 =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_u8(this, key, slot) {
                        return pair_u8_ptr_bool::new_u8_ptr_ref_bool_0(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_u8_u8_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_u8_u8_1_0);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_u8_ptr_bool::new_u8_ptr_bool_0(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_i32(this: *mut Self, key: i32) -> pair_u32_ptr_bool {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_i32(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut u32 =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_i32(this, key, slot) {
                        return pair_u32_ptr_bool::new_u32_ptr_ref_bool_0(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_u32_i32_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_u32_i32_1_0);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_u32_ptr_bool::new_u32_ptr_bool_0(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_u32(this: *mut Self, key: u32) -> pair_u32_ptr_bool {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_u32(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut u32 =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_u32(this, key, slot) {
                        return pair_u32_ptr_bool::new_u32_ptr_ref_bool_0(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_u32_u32_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_u32_u32_1_0);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_u32_ptr_bool::new_u32_ptr_bool_0(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_large_u16(this: *mut Self, key: u16) -> pair_u16_ptr_bool {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_u16(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask_u32_16 = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot: *mut u16 =
                        slot_array.add(probe_seq_16::offset_usize(&raw const seq, match_.op_deref() as usize));
                    if Self::equal_to_u16(this, key, slot) {
                        return pair_u16_ptr_bool::new_u16_ptr_ref_bool_0(slot, false);
                    }
                    if !(*BitMask_u32_16::op_inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask_u32_16 = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_u16_u16_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_u16_u16_1_0);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::GetPolicyFunctions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_u16_ptr_bool::new_u16_ptr_bool_0(Self::to_slot(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn insert_range_2618(
        this: *mut Self,
        mut first: __wrap_iter_const_DictionaryEntry_string_ptr,
        last: __wrap_iter_const_DictionaryEntry_string_ptr,
    ) {
        while !op_eq___wrap_iter_const_DictionaryEntry_string_ptr_ref(first, last) {
            Self::emplace_DictionaryEntry_string_ref_0(this, first.op_deref());
            __wrap_iter_const_DictionaryEntry_string_ptr::op_inc(&raw mut first);
        }
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn insert_range_a43b(this: *mut Self, mut first: __wrap_iter_761e, last: __wrap_iter_761e) {
        while !op_eq___wrap_iter_761e_ref(first, last) {
            Self::emplace_DictionaryEntry_vector_i32_ref_0(this, first.op_deref());
            __wrap_iter_761e::op_inc(&raw mut first);
        }
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn insert_range_dc0e(this: *mut Self, mut first: __wrap_iter_37a1, last: __wrap_iter_37a1) {
        while !op_eq___wrap_iter_37a1_ref(first, last) {
            Self::emplace_DictionaryEntry_vector_u8_ref_0(this, first.op_deref());
            __wrap_iter_37a1::op_inc(&raw mut first);
        }
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn insert_range_c54e(this: *mut Self, mut first: __wrap_iter_85cb, last: __wrap_iter_85cb) {
        while !op_eq___wrap_iter_85cb_ref(first, last) {
            Self::emplace_DictionaryEntry_vector_u16_ref_0(this, first.op_deref());
            __wrap_iter_85cb::op_inc(&raw mut first);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn insert_range___wrap_iter_string_ptr(
        this: *mut Self,
        mut first: __wrap_iter_string_ptr,
        last: __wrap_iter_string_ptr,
    ) {
        while !op_eq___wrap_iter_string_ptr_ref(first, last) {
            Self::emplace_string_ref_0(this, first.__Cr_op_deref_const_52dff());
            __wrap_iter_string_ptr::__Cr_op_inc_949d8(&raw mut first);
        }
    }
}

impl raw_hash_set_2414 {
    // Attempts to find `key` in the table; if it isn't found, returns an iterator
    // where the value can be inserted into, with the control byte already set to
    // `key`'s H2. Returns a bool indicating whether an insertion can take place.
    #[inline]
    pub unsafe fn find_or_prepare_insert_FastTypeIdType(this: *mut Self, key: *const FastTypeIdType) -> pair_78a7 {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_FastTypeIdType(this, key)
        } else {
            Self::find_or_prepare_insert_large_FastTypeIdType(this, *key)
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_i32(this: *mut Self, key: *const i32) -> pair_map_slot_type_i32_i32_ptr_bool {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_i32(this, key)
        } else {
            Self::find_or_prepare_insert_large_i32(this, *key)
        }
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_i32(this: *mut Self, key: *const i32) -> pair_fec9 {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_i32(this, key)
        } else {
            Self::find_or_prepare_insert_large_i32(this, *key)
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_State_ptr(this: *mut Self, key: *const *mut DFA_State) -> pair_1434 {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_State_ptr(this, key)
        } else {
            Self::find_or_prepare_insert_large_State_ptr(this, *key)
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_Regexp_ptr(this: *mut Self, key: *const *mut Regexp) -> pair_f535 {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_Regexp_ptr(this, key)
        } else {
            Self::find_or_prepare_insert_large_Regexp_ptr(this, *key)
        }
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_string(this: *mut Self, key: *const string) -> pair_7eef {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_string(this, key)
        } else {
            Self::find_or_prepare_insert_large_string_view(this, string::to_string_view(key))
        }
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_string_view(this: *mut Self, key: *const string_view) -> pair_6328 {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_string_view(this, key)
        } else {
            Self::find_or_prepare_insert_large_string_view(this, *key)
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_usize(
        this: *mut Self,
        key: *const usize,
    ) -> pair_map_slot_type_usize_i32_ptr_bool {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_usize(this, key)
        } else {
            Self::find_or_prepare_insert_large_usize(this, *key)
        }
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn find_or_prepare_insert_SnapshotScopeId(this: *mut Self, key: *const SnapshotScopeId) -> pair_f942 {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_SnapshotScopeId(this, key)
        } else {
            Self::find_or_prepare_insert_large_SnapshotScopeId(this, *key)
        }
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_DictionaryEntry_string(
        this: *mut Self,
        key: *const DictionaryEntry_string,
    ) -> pair_DictionaryEntry_string_ptr_bool {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_DictionaryEntry_string(this, key)
        } else {
            Self::find_or_prepare_insert_large_DictionaryEntry_string_ref(this, key)
        }
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_DictionaryEntry_vector_i32(
        this: *mut Self,
        key: *const DictionaryEntry_vector_i32,
    ) -> pair_1e18 {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_DictionaryEntry_vector_i32(this, key)
        } else {
            Self::find_or_prepare_insert_large_DictionaryEntry_vector_i32_ref(this, key)
        }
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn find_or_prepare_insert_DictionaryEntry_vector_u8(
        this: *mut Self,
        key: *const DictionaryEntry_vector_u8,
    ) -> pair_1fdf {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_DictionaryEntry_vector_u8(this, key)
        } else {
            Self::find_or_prepare_insert_large_DictionaryEntry_vector_u8_ref(this, key)
        }
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn find_or_prepare_insert_DictionaryEntry_vector_u16(
        this: *mut Self,
        key: *const DictionaryEntry_vector_u16,
    ) -> pair_601e {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_DictionaryEntry_vector_u16(this, key)
        } else {
            Self::find_or_prepare_insert_large_DictionaryEntry_vector_u16_ref(this, key)
        }
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_State_ptr(
        this: *mut Self,
        key: *const *mut DFA_State,
    ) -> pair_State_ptr_ptr_bool {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_State_ptr(this, key)
        } else {
            Self::find_or_prepare_insert_large_State_ptr(this, *key)
        }
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn find_or_prepare_insert_Prefilter_ptr(
        this: *mut Self,
        key: *const *mut Prefilter,
    ) -> pair_Prefilter_ptr_ptr_bool {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_Prefilter_ptr(this, key)
        } else {
            Self::find_or_prepare_insert_large_Prefilter_ptr(this, *key)
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn find_or_prepare_insert_string(this: *mut Self, key: *const string) -> pair_string_ptr_bool {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_string(this, key)
        } else {
            Self::find_or_prepare_insert_large_string_view(this, string::to_string_view(key))
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_i8(this: *mut Self, key: *const i8) -> pair_u8_ptr_bool {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_i8(this, key)
        } else {
            Self::find_or_prepare_insert_large_i8(this, *key)
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_u8(this: *mut Self, key: *const u8) -> pair_u8_ptr_bool {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_u8(this, key)
        } else {
            Self::find_or_prepare_insert_large_u8(this, *key)
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_i32(this: *mut Self, key: *const i32) -> pair_u32_ptr_bool {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_i32(this, key)
        } else {
            Self::find_or_prepare_insert_large_i32(this, *key)
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_u32(this: *mut Self, key: *const u32) -> pair_u32_ptr_bool {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_u32(this, key)
        } else {
            Self::find_or_prepare_insert_large_u32(this, *key)
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn find_or_prepare_insert_u16(this: *mut Self, key: *const u16) -> pair_u16_ptr_bool {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_u16(this, key)
        } else {
            Self::find_or_prepare_insert_large_u16(this, *key)
        }
    }
}

impl raw_hash_set_2414 {
    // Constructs the value in the space pointed by the iterator. This only works
    // after an unsuccessful find_or_prepare_insert() and before any other
    // modifications happen in the raw_hash_set.
    //
    // PRECONDITION: iter was returned from find_or_prepare_insert(k), where k is
    // the key decomposed from `forward<Args>(args)...`, and the bool returned by
    // find_or_prepare_insert(k) was true.
    // POSTCONDITION: *m.iterator_at(i) == value_type(forward<Args>(args)...).
    #[inline]
    pub unsafe fn emplace_at_FastTypeIdType_ref_fn(
        this: *mut Self,
        slot: *mut map_slot_type_FastTypeIdType_fn,
        args: *const FastTypeIdType,
        args_3: *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    ) {
        Self::construct_FastTypeIdType_ref_fn(this, slot, args, args_3);
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn emplace_at_i32_ref_i32(
        this: *mut Self,
        slot: *mut map_slot_type_i32_i32,
        args: *const i32,
        args_3: *mut i32,
    ) {
        Self::construct_i32_ref_i32(this, slot, args, args_3);
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn emplace_at_ff6c(
        this: *mut Self,
        slot: *mut map_slot_type_i32_vector_ASTNode_ptr,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_i32_ref_42602,
        args_4: *mut tuple,
    ) {
        Self::construct_48b4(this, slot, args, args_3, args_4);
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn container_internal_emplace_at_State_ptr_ref_i32_map_slot_type_State_ptr_i32_ptr_State_ptr_ref_i_b85c7(
        this: *mut Self,
        slot: *mut map_slot_type_State_ptr_i32,
        args: *mut *mut DFA_State,
        args_3: *mut i32,
    ) {
        Self::container_internal_construct_State_ptr_ref_i32_map_slot_type_State_ptr_i32_ptr_State_ptr_ref_i_79b13(
            this, slot, args, args_3,
        );
    }

    #[inline]
    pub unsafe fn container_internal_emplace_at_State_ptr_ref_i32_map_slot_type_State_ptr_i32_ptr_State_ptr_ref_i_a0eda(
        this: *mut Self,
        slot: *mut map_slot_type_State_ptr_i32,
        args: *const *mut DFA_State,
        args_3: *mut i32,
    ) {
        Self::container_internal_construct_State_ptr_ref_i32_map_slot_type_State_ptr_i32_ptr_State_ptr_ref_i_c8523(
            this, slot, args, args_3,
        );
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn emplace_at_Regexp_ptr_i32(
        this: *mut Self,
        slot: *mut map_slot_type_Regexp_ptr_i32,
        args: *mut *mut Regexp,
        args_3: *mut i32,
    ) {
        Self::construct_Regexp_ptr_i32(this, slot, args, args_3);
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn emplace_at_5045(
        this: *mut Self,
        slot: *mut map_slot_type_string_pair_fn_fn,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_string_ref_7c4f5,
        args_4: *mut tuple_fn_ref_fn_ref,
    ) {
        Self::construct_91e6(this, slot, args, args_3, args_4);
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn emplace_at_2132(
        this: *mut Self,
        slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        args: *const piecewise_construct_t,
        args_3: *mut tuple_string_view_ref,
        args_4: *mut tuple,
    ) {
        Self::construct_84f5(this, slot, args, args_3, args_4);
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn emplace_at_usize_ref_i32(
        this: *mut Self,
        slot: *mut map_slot_type_usize_i32,
        args: *const usize,
        args_3: *mut i32,
    ) {
        Self::construct_usize_ref_i32(this, slot, args, args_3);
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn emplace_at_ef88(
        this: *mut Self,
        slot: *mut map_slot_type_SnapshotScopeId_9cc0,
        args: *const SnapshotScopeId,
        args_3: *mut *mut SnapshotSourceScopeData,
    ) {
        Self::construct_3ecb(this, slot, args, args_3);
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn emplace_at_DictionaryEntry_string_ref(
        this: *mut Self,
        slot: *mut DictionaryEntry_string,
        args: *const DictionaryEntry_string,
    ) {
        Self::construct_DictionaryEntry_string_ref(this, slot, args);
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn emplace_at_DictionaryEntry_vector_i32_ref(
        this: *mut Self,
        slot: *mut DictionaryEntry_vector_i32,
        args: *const DictionaryEntry_vector_i32,
    ) {
        Self::construct_DictionaryEntry_vector_i32_ref(this, slot, args);
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn emplace_at_DictionaryEntry_vector_u8_ref(
        this: *mut Self,
        slot: *mut DictionaryEntry_vector_u8,
        args: *const DictionaryEntry_vector_u8,
    ) {
        Self::construct_DictionaryEntry_vector_u8_ref(this, slot, args);
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn emplace_at_DictionaryEntry_vector_u16_ref(
        this: *mut Self,
        slot: *mut DictionaryEntry_vector_u16,
        args: *const DictionaryEntry_vector_u16,
    ) {
        Self::construct_DictionaryEntry_vector_u16_ref(this, slot, args);
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn emplace_at_State_ptr(this: *mut Self, slot: *mut *mut DFA_State, args: *mut DFA_State) {
        Self::construct_State_ptr(this, slot, args);
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn emplace_at_Prefilter_ptr_ref(this: *mut Self, slot: *mut *mut Prefilter, args: *mut Prefilter) {
        Self::construct_Prefilter_ptr_ref(this, slot, args);
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn emplace_at_string_ref(this: *mut Self, slot: *mut string, args: *mut string) {
        Self::construct_string_ref(this, slot, args);
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn emplace_at_i8_ref(this: *mut Self, slot: *mut u8, args: i8) {
        Self::construct_i8_ref(this, slot, args);
    }

    #[inline]
    pub unsafe fn emplace_at_u8(this: *mut Self, slot: *mut u8, args: u8) { Self::construct_u8(this, slot, args); }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn emplace_at_i32_ref(this: *mut Self, slot: *mut u32, args: i32) {
        Self::construct_i32_ref(this, slot, args);
    }

    #[inline]
    pub unsafe fn emplace_at_u32(this: *mut Self, slot: *mut u32, args: u32) { Self::construct_u32(this, slot, args); }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn emplace_at_u16(this: *mut Self, slot: *mut u16, args: u16) { Self::construct_u16(this, slot, args); }
}

impl raw_hash_set_2414 {
    // Special iterator that can be returned by insert/emplace functions.
    // It is non-iterable, meaning that std::next(it) always points to end().
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut map_slot_type_FastTypeIdType_fn,
    ) -> raw_hash_set_2414_iterator {
        raw_hash_set_2414_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut map_slot_type_i32_i32,
    ) -> raw_hash_set_FlatHashMapPolicy_i32_i32_iterator {
        raw_hash_set_FlatHashMapPolicy_i32_i32_iterator::new(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut map_slot_type_i32_vector_ASTNode_ptr,
    ) -> raw_hash_set_4579_iterator {
        raw_hash_set_4579_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut map_slot_type_State_ptr_i32,
    ) -> raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator {
        raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut map_slot_type_Regexp_ptr_i32,
    ) -> raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator {
        raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut map_slot_type_string_pair_fn_fn,
    ) -> raw_hash_set_e872_iterator {
        raw_hash_set_e872_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
    ) -> raw_hash_set_79d1_iterator {
        raw_hash_set_79d1_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut map_slot_type_usize_i32,
    ) -> raw_hash_set_FlatHashMapPolicy_usize_i32_iterator {
        raw_hash_set_FlatHashMapPolicy_usize_i32_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut map_slot_type_SnapshotScopeId_9cc0,
    ) -> raw_hash_set_5a1e_iterator {
        raw_hash_set_5a1e_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut DictionaryEntry_string,
    ) -> raw_hash_set_2a54_iterator {
        raw_hash_set_2a54_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut DictionaryEntry_vector_i32,
    ) -> raw_hash_set_9456_iterator {
        raw_hash_set_9456_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut DictionaryEntry_vector_u8,
    ) -> raw_hash_set_939e_iterator {
        raw_hash_set_939e_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut DictionaryEntry_vector_u16,
    ) -> raw_hash_set_ea0c_iterator {
        raw_hash_set_ea0c_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut *mut DFA_State,
    ) -> raw_hash_set_3b56_iterator {
        raw_hash_set_3b56_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut *mut Prefilter,
    ) -> raw_hash_set_dc7d_iterator {
        raw_hash_set_dc7d_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut string,
    ) -> raw_hash_set_FlatHashSetPolicy_string_iterator {
        raw_hash_set_FlatHashSetPolicy_string_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut u8,
    ) -> raw_hash_set_FlatHashSetPolicy_u8_iterator {
        raw_hash_set_FlatHashSetPolicy_u8_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut u32,
    ) -> raw_hash_set_FlatHashSetPolicy_u32_iterator {
        raw_hash_set_FlatHashSetPolicy_u32_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn non_iterable_iterator_at_slot(
        this: *mut Self,
        slot: *mut u16,
    ) -> raw_hash_set_FlatHashSetPolicy_u16_iterator {
        raw_hash_set_FlatHashSetPolicy_u16_iterator::new_ctrl_t_ptr(
            InsertIteratorControl(),
            slot,
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn iterator_at_ptr(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> raw_hash_set_2414_iterator {
        raw_hash_set_2414_iterator::new_ctrl_t_ptr(
            ctrl,
            Self::to_slot(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn iterator_at_ptr(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator {
        raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator::new_ctrl_t_ptr(
            ctrl,
            Self::to_slot(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn iterator_at_ptr(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator {
        raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator::new_ctrl_t_ptr(
            ctrl,
            Self::to_slot(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn iterator_at_ptr(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> raw_hash_set_e872_iterator {
        raw_hash_set_e872_iterator::new_ctrl_t_ptr(
            ctrl,
            Self::to_slot(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn iterator_at_ptr(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> raw_hash_set_FlatHashMapPolicy_usize_i32_iterator {
        raw_hash_set_FlatHashMapPolicy_usize_i32_iterator::new_ctrl_t_ptr(
            ctrl,
            Self::to_slot(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn iterator_at_ptr(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> raw_hash_set_5a1e_iterator {
        raw_hash_set_5a1e_iterator::new_ctrl_t_ptr(
            ctrl,
            Self::to_slot(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn iterator_at_ptr(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> raw_hash_set_3b56_iterator {
        raw_hash_set_3b56_iterator::new_ctrl_t_ptr(
            ctrl,
            Self::to_slot(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn iterator_at_ptr(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> raw_hash_set_dc7d_iterator {
        raw_hash_set_dc7d_iterator::new_ctrl_t_ptr(
            ctrl,
            Self::to_slot(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn iterator_at_ptr(
        this: *mut Self,
        ctrl: *mut ctrl_t,
        slot: *mut rt::c_void,
    ) -> raw_hash_set_FlatHashSetPolicy_string_iterator {
        raw_hash_set_FlatHashSetPolicy_string_iterator::new_ctrl_t_ptr(
            ctrl,
            Self::to_slot(slot),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_2414 {
    // For use in raw_hash_map and friend functions.
    #[inline]
    pub unsafe fn unchecked_deref(it: raw_hash_set_2414_iterator) -> *mut pair_const_FastTypeIdType_fn {
        it.unchecked_deref()
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn unchecked_deref(it: raw_hash_set_FlatHashMapPolicy_i32_i32_iterator) -> *mut pair_const_i32_i32 {
        it.unchecked_deref()
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn unchecked_deref(it: raw_hash_set_4579_iterator) -> *mut pair_const_i32_vector_ASTNode_ptr {
        it.unchecked_deref()
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn unchecked_deref(
        it: raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator,
    ) -> *mut pair_const_State_ptr_i32 {
        it.unchecked_deref()
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn unchecked_deref(
        it: raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator,
    ) -> *mut pair_const_Regexp_ptr_i32 {
        it.unchecked_deref()
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn unchecked_deref(it: raw_hash_set_79d1_iterator) -> *mut pair_const_string_f1fd {
        it.unchecked_deref()
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn unchecked_deref(it: raw_hash_set_FlatHashMapPolicy_usize_i32_iterator) -> *mut pair_const_usize_i32 {
        it.unchecked_deref()
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn unchecked_deref(it: raw_hash_set_5a1e_iterator) -> *mut pair_7fba { it.unchecked_deref() }
}

impl raw_hash_set_2414 {
    // Prefetch the heap-allocated memory region to resolve potential TLB and
    // cache misses. This is intended to overlap with execution of calculating the
    // hash for a key.
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn prefetch_heap_block(this: *const Self) { Self::control(this) as *const rt::c_void; }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_FlatHashMapPolicy_string_string {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonFields { &raw mut (*this).common_ }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_FlatHashMapPolicy_string_string {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn common_const(this: *const Self) -> *const CommonFields { &raw const (*this).common_ }
}

impl raw_hash_set_2414 {
    // For use when the capacity is potentially invalid we return
    // HashtableCapacity directly.
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_026a {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_1128 {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn maybe_invalid_capacity(this: *const Self) -> HashtableCapacity {
        (*Self::common_const(this)).maybe_invalid_capacity()
    }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut ctrl_t {
        let ctrl: *mut ctrl_t = (*Self::common_const(this)).control();
        ctrl
    }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut map_slot_type_FastTypeIdType_fn {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut map_slot_type_FastTypeIdType_fn
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut map_slot_type_i32_i32 {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut map_slot_type_i32_i32
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut map_slot_type_i32_vector_ASTNode_ptr {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut map_slot_type_i32_vector_ASTNode_ptr
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut map_slot_type_State_ptr_i32 {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut map_slot_type_State_ptr_i32
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut map_slot_type_Regexp_ptr_i32 {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut map_slot_type_Regexp_ptr_i32
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut map_slot_type_string_pair_fn_fn {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut map_slot_type_string_pair_fn_fn
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut map_slot_type_string_string {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut map_slot_type_string_string
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut map_slot_type_string_unique_ptr_MoveOnlyAny {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut map_slot_type_string_unique_ptr_MoveOnlyAny
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut map_slot_type_usize_i32 {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut map_slot_type_usize_i32
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut map_slot_type_SnapshotScopeId_9cc0 {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut map_slot_type_SnapshotScopeId_9cc0
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut DictionaryEntry_string {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut DictionaryEntry_string
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut DictionaryEntry_vector_i32 {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut DictionaryEntry_vector_i32
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut DictionaryEntry_vector_u8 {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut DictionaryEntry_vector_u8
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut DictionaryEntry_vector_u16 {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut DictionaryEntry_vector_u16
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut *mut DFA_State {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut *mut DFA_State
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut *mut Prefilter {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut *mut Prefilter
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut string {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut string
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut u8 {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut u8
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut u32 {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut u32
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn slot_array(this: *const Self, capacity: usize) -> *mut u16 {
        // Note: we don't use common().slot_array(capacity) here because it misses
        // the separate storage assumption in raw_hash_set::control().
        let this_1 = Self::common_const(this);
        let a_2 = Self::control(this);
        (*this_1).slot_array_ctrl_t_ptr(a_2, capacity) as *mut u16
    }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut map_slot_type_FastTypeIdType_fn {
        CommonFields::soo_data(Self::common(this)) as *mut map_slot_type_FastTypeIdType_fn
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut map_slot_type_i32_i32 {
        CommonFields::soo_data(Self::common(this)) as *mut map_slot_type_i32_i32
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut map_slot_type_i32_vector_ASTNode_ptr {
        CommonFields::soo_data(Self::common(this)) as *mut map_slot_type_i32_vector_ASTNode_ptr
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut map_slot_type_State_ptr_i32 {
        CommonFields::soo_data(Self::common(this)) as *mut map_slot_type_State_ptr_i32
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut map_slot_type_Regexp_ptr_i32 {
        CommonFields::soo_data(Self::common(this)) as *mut map_slot_type_Regexp_ptr_i32
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut map_slot_type_string_pair_fn_fn {
        CommonFields::soo_data(Self::common(this)) as *mut map_slot_type_string_pair_fn_fn
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut map_slot_type_string_string {
        CommonFields::soo_data(Self::common(this)) as *mut map_slot_type_string_string
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut map_slot_type_string_unique_ptr_MoveOnlyAny {
        CommonFields::soo_data(Self::common(this)) as *mut map_slot_type_string_unique_ptr_MoveOnlyAny
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut map_slot_type_usize_i32 {
        CommonFields::soo_data(Self::common(this)) as *mut map_slot_type_usize_i32
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut map_slot_type_SnapshotScopeId_9cc0 {
        CommonFields::soo_data(Self::common(this)) as *mut map_slot_type_SnapshotScopeId_9cc0
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut DictionaryEntry_string {
        CommonFields::soo_data(Self::common(this)) as *mut DictionaryEntry_string
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut DictionaryEntry_vector_i32 {
        CommonFields::soo_data(Self::common(this)) as *mut DictionaryEntry_vector_i32
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut DictionaryEntry_vector_u8 {
        CommonFields::soo_data(Self::common(this)) as *mut DictionaryEntry_vector_u8
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut DictionaryEntry_vector_u16 {
        CommonFields::soo_data(Self::common(this)) as *mut DictionaryEntry_vector_u16
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut *mut DFA_State {
        CommonFields::soo_data(Self::common(this)) as *mut *mut DFA_State
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut *mut Prefilter {
        CommonFields::soo_data(Self::common(this)) as *mut *mut Prefilter
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut string { CommonFields::soo_data(Self::common(this)) as *mut string }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut u8 { CommonFields::soo_data(Self::common(this)) as *mut u8 }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut u32 { CommonFields::soo_data(Self::common(this)) as *mut u32 }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn soo_slot(this: *mut Self) -> *mut u16 { CommonFields::soo_data(Self::common(this)) as *mut u16 }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut map_slot_type_FastTypeIdType_fn {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut map_slot_type_i32_i32 {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut map_slot_type_i32_vector_ASTNode_ptr {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut map_slot_type_State_ptr_i32 {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut map_slot_type_Regexp_ptr_i32 {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut map_slot_type_string_pair_fn_fn {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut map_slot_type_string_string {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut map_slot_type_string_unique_ptr_MoveOnlyAny {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut map_slot_type_usize_i32 {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut map_slot_type_SnapshotScopeId_9cc0 {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut DictionaryEntry_string {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut DictionaryEntry_vector_i32 {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut DictionaryEntry_vector_u8 {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut DictionaryEntry_vector_u16 {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut *mut DFA_State {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut *mut Prefilter {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut string {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut u8 {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut u32 {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn single_slot(this: *mut Self) -> *mut u16 {
        // Note: we don't use common().single_non_soo_slot() here because it misses
        // the separate storage assumption in raw_hash_set::control().
        if Self::SooEnabled() { Self::soo_slot(this) } else { Self::to_slot(Self::control(this) as *mut rt::c_void) }
    }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_2414_iterator {
        raw_hash_set_2414_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_4579_iterator {
        raw_hash_set_4579_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator {
        raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator {
        raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_e872_iterator {
        raw_hash_set_e872_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_string_string {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_FlatHashMapPolicy_string_string_iterator {
        raw_hash_set_FlatHashMapPolicy_string_string_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_79d1_iterator {
        raw_hash_set_79d1_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_FlatHashMapPolicy_usize_i32_iterator {
        raw_hash_set_FlatHashMapPolicy_usize_i32_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_5a1e_iterator {
        raw_hash_set_5a1e_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_2a54_iterator {
        raw_hash_set_2a54_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_9456_iterator {
        raw_hash_set_9456_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_939e_iterator {
        raw_hash_set_939e_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_ea0c_iterator {
        raw_hash_set_ea0c_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_3b56_iterator {
        raw_hash_set_3b56_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_dc7d_iterator {
        raw_hash_set_dc7d_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_FlatHashSetPolicy_string_iterator {
        raw_hash_set_FlatHashSetPolicy_string_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_FlatHashSetPolicy_u8_iterator {
        raw_hash_set_FlatHashSetPolicy_u8_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_FlatHashSetPolicy_u32_iterator {
        raw_hash_set_FlatHashSetPolicy_u32_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn single_iterator(this: *mut Self) -> raw_hash_set_FlatHashSetPolicy_u16_iterator {
        raw_hash_set_FlatHashSetPolicy_u16_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::single_slot(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut Hash_FastTypeIdType { this as *mut Hash_FastTypeIdType }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut Hash_i32 { this as *mut Hash_i32 }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut Hash_i32 { this as *mut Hash_i32 }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut HashEq_State_ptr_Hash { this as *mut HashEq_State_ptr_Hash }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut HashEq_Regexp_ptr_Hash { this as *mut HashEq_Regexp_ptr_Hash }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut StringHash { this as *mut StringHash }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut StringHash { this as *mut StringHash }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut Hash_usize { this as *mut Hash_usize }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut Hash_SnapshotScopeId { this as *mut Hash_SnapshotScopeId }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut Hash_DictionaryEntry_string {
        this as *mut Hash_DictionaryEntry_string
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut Hash_DictionaryEntry_vector_i32 {
        this as *mut Hash_DictionaryEntry_vector_i32
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut Hash_DictionaryEntry_vector_u8 {
        this as *mut Hash_DictionaryEntry_vector_u8
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut Hash_DictionaryEntry_vector_u16 {
        this as *mut Hash_DictionaryEntry_vector_u16
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut DFA_StateHash { this as *mut DFA_StateHash }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut PrefilterTree_PrefilterHash {
        this as *mut PrefilterTree_PrefilterHash
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut StringHash { this as *mut StringHash }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut Hash_u8 { this as *mut Hash_u8 }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut Hash_u32 { this as *mut Hash_u32 }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn hash_ref(this: *mut Self) -> *mut Hash_u16 { this as *mut Hash_u16 }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const Hash_FastTypeIdType { this as *const Hash_FastTypeIdType }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const Hash_i32 { this as *const Hash_i32 }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const Hash_i32 { this as *const Hash_i32 }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const HashEq_State_ptr_Hash {
        this as *const HashEq_State_ptr_Hash
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const HashEq_Regexp_ptr_Hash {
        this as *const HashEq_Regexp_ptr_Hash
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const StringHash { this as *const StringHash }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const StringHash { this as *const StringHash }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const Hash_usize { this as *const Hash_usize }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const Hash_SnapshotScopeId {
        this as *const Hash_SnapshotScopeId
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const Hash_DictionaryEntry_string {
        this as *const Hash_DictionaryEntry_string
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const Hash_DictionaryEntry_vector_i32 {
        this as *const Hash_DictionaryEntry_vector_i32
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const Hash_DictionaryEntry_vector_u8 {
        this as *const Hash_DictionaryEntry_vector_u8
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const Hash_DictionaryEntry_vector_u16 {
        this as *const Hash_DictionaryEntry_vector_u16
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const DFA_StateHash { this as *const DFA_StateHash }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const PrefilterTree_PrefilterHash {
        this as *const PrefilterTree_PrefilterHash
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const StringHash { this as *const StringHash }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const Hash_u8 { this as *const Hash_u8 }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const Hash_u32 { this as *const Hash_u32 }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn hash_ref_const(this: *const Self) -> *const Hash_u16 { this as *const Hash_u16 }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn eq_ref(this: *mut Self) -> *mut equal_to_FastTypeIdType { this as *mut equal_to_FastTypeIdType }

    #[inline]
    pub unsafe fn eq_ref_const(this: *const Self) -> *const equal_to_FastTypeIdType {
        this as *const equal_to_FastTypeIdType
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const equal_to_i32 { this as *const equal_to_i32 }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const equal_to_i32 { this as *const equal_to_i32 }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const HashEq_State_ptr_Eq { this as *const HashEq_State_ptr_Eq }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const HashEq_Regexp_ptr_Eq { this as *const HashEq_Regexp_ptr_Eq }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const StringEq { this as *const StringEq }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const StringEq { this as *const StringEq }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const equal_to_usize { this as *const equal_to_usize }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const equal_to_SnapshotScopeId {
        this as *const equal_to_SnapshotScopeId
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const equal_to_DictionaryEntry_string {
        this as *const equal_to_DictionaryEntry_string
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const equal_to_DictionaryEntry_vector_i32 {
        this as *const equal_to_DictionaryEntry_vector_i32
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const equal_to_DictionaryEntry_vector_u8 {
        this as *const equal_to_DictionaryEntry_vector_u8
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const equal_to_DictionaryEntry_vector_u16 {
        this as *const equal_to_DictionaryEntry_vector_u16
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const DFA_StateEqual { this as *const DFA_StateEqual }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const PrefilterTree_PrefilterEqual {
        this as *const PrefilterTree_PrefilterEqual
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const StringEq { this as *const StringEq }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const equal_to_u8 { this as *const equal_to_u8 }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const equal_to_u32 { this as *const equal_to_u32 }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn eq_ref(this: *const Self) -> *const equal_to_u16 { this as *const equal_to_u16 }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn char_alloc_ref(this: *mut Self) -> *mut allocator_i8 { this as *mut allocator_i8 }
}

impl raw_hash_set_1128 {
    #[inline]
    pub unsafe fn char_alloc_ref_const(this: *const Self) -> *const ZoneAllocator_i8 { &raw const (*this).alloc_ }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot(src);
        let mut dst_slot = Self::to_slot(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer(h, dst_slot, src_slot);
            count = count.wrapping_sub(1);
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot(src);
        let mut dst_slot = Self::to_slot(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer(h, dst_slot, src_slot);
            count = count.wrapping_sub(1);
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot(src);
        let mut dst_slot = Self::to_slot(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer(h, dst_slot, src_slot);
            count = count.wrapping_sub(1);
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot(src);
        let mut dst_slot = Self::to_slot(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer(h, dst_slot, src_slot);
            count = count.wrapping_sub(1);
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot(src);
        let mut dst_slot = Self::to_slot(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer(h, dst_slot, src_slot);
            count = count.wrapping_sub(1);
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot(src);
        let mut dst_slot = Self::to_slot(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer(h, dst_slot, src_slot);
            count = count.wrapping_sub(1);
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot(src);
        let mut dst_slot = Self::to_slot(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer(h, dst_slot, src_slot);
            count = count.wrapping_sub(1);
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot(src);
        let mut dst_slot = Self::to_slot(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer(h, dst_slot, src_slot);
            count = count.wrapping_sub(1);
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }
}

impl raw_hash_set_1128 {
    #[inline]
    pub unsafe fn copy_slot_fn(set: *mut rt::c_void, dst: *mut rt::c_void, src: *const rt::c_void) {
        // TODO(b/413598253): type erase for trivially copyable types via
        // PolicyTraits.
        Self::construct_u32_ref(
            set as *mut Self,
            Self::to_slot(dst),
            *common_policy_traits_FlatHashSetPolicy_u32::element_FlatHashSetPolicy_u32(src as *mut u32),
        );
    }
}

impl raw_hash_set_026a {
    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy(h, Self::to_slot(slot));
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy(h, Self::to_slot(slot));
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy(h, Self::to_slot(slot));
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy(h, Self::to_slot(slot));
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy(h, Self::to_slot(slot));
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy(h, Self::to_slot(slot));
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy(h, Self::to_slot(slot));
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits_FlatHashMapPolicy_State_ptr_i32::destroy_is_trivial_d494() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl)
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits_FlatHashMapPolicy_usize_i32::destroy_is_trivial_allocator_pair_const_usize_i32() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl)
        }
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits_FlatHashSetPolicy_State_ptr::destroy_is_trivial_allocator_State_ptr() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl)
        }
    }
}

impl raw_hash_set_2414 {
    // TODO(b/382423690): Try to type erase entire function or at least type erase
    // by GetKey + Hash for memcpyable types.
    // TODO(b/382423690): Try to type erase for big slots: sizeof(slot_type) > 16.
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut map_slot_type_FastTypeIdType_fn = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut map_slot_type_FastTypeIdType_fn = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut map_slot_type_i32_i32 = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut map_slot_type_i32_i32 = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut map_slot_type_i32_vector_ASTNode_ptr = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut map_slot_type_i32_vector_ASTNode_ptr = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut map_slot_type_State_ptr_i32 = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut map_slot_type_State_ptr_i32 = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut map_slot_type_Regexp_ptr_i32 = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut map_slot_type_Regexp_ptr_i32 = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut map_slot_type_string_pair_fn_fn = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut map_slot_type_string_pair_fn_fn = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut map_slot_type_usize_i32 = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut map_slot_type_usize_i32 = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut map_slot_type_SnapshotScopeId_9cc0 = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut map_slot_type_SnapshotScopeId_9cc0 = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut DictionaryEntry_string = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut DictionaryEntry_string = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut DictionaryEntry_vector_i32 = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut DictionaryEntry_vector_i32 = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut DictionaryEntry_vector_u8 = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut DictionaryEntry_vector_u8 = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut DictionaryEntry_vector_u16 = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut DictionaryEntry_vector_u16 = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut *mut DFA_State = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut *mut DFA_State = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut *mut Prefilter = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut *mut Prefilter = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut string = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut string = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut u8 = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut u8 = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut u32 = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut u32 = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots = Self::slot_array(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            rt::memset_inline(
                new_ctrl.add(group_index) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            rt::memset_inline(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1: BitMask_u32_16 = old_g.MaskFull();
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.op_deref();
                    let old_index: usize = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot: *mut u16 = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot: *mut u16 = new_slots.add(new_index);
                    Self::transfer(set, new_slot, old_slot);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }
}

impl raw_hash_set_026a {
    #[inline]
    pub unsafe fn get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(DeallocateBackingArray_8_ZoneAllocator_i8)
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(DeallocateBackingArray_4_allocator_i8)
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(DeallocateBackingArray_1_allocator_i8)
    }
}

impl raw_hash_set_1128 {
    #[inline]
    pub unsafe fn get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(DeallocateBackingArray_4_ZoneAllocator_i8)
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(DeallocateBackingArray_4_allocator_i8)
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn get_dealloc_backing_array_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(DeallocateBackingArray_2_allocator_i8)
    }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetTrivialDestructRef_16_8() }
}

impl raw_hash_set_026a {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetRef_309b() }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetTrivialDestructRef_8_4() }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetRef_791a() }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetTrivialDestructRef_16_8() }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetRef_8e26() }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetTrivialDestructRef_16_8() }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetTrivialDestructRef_16_8() }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetRef_75e3() }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetRef_8e4c() }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetRef_4a99() }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetRef_6eb0() }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetTrivialDestructRef_8_8() }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetTrivialDestructRef_8_8() }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetRef_24d0() }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetTrivialDestructRef_1_1() }
}

impl raw_hash_set_1128 {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetRef_7b04() }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetTrivialDestructRef_4_4() }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn GetDtorPolicy() -> *const DtorPolicy { DtorPolicy::GetTrivialDestructRef_2_2() }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn GetAllocPolicy() -> *const AllocPolicy { AllocPolicy::GetNormalRef_16_8_8_16() }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn GetAllocPolicy() -> *const AllocPolicy { AllocPolicy::GetNormalRef_16_8_8_16() }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn GetAllocPolicy() -> *const AllocPolicy { AllocPolicy::GetNormalRef_8_8_8_8() }
}

impl raw_hash_set_2414 {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions { raw_hash_set_2414_GetPolicyFunctions_value.p() }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions {
        raw_hash_set_FlatHashMapPolicy_i32_i32_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions { raw_hash_set_4579_GetPolicyFunctions_value.p() }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions {
        raw_hash_set_FlatHashMapPolicy_State_ptr_i32_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions {
        raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_e872 {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions { raw_hash_set_e872_GetPolicyFunctions_value.p() }
}

impl raw_hash_set_79d1 {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions { raw_hash_set_79d1_GetPolicyFunctions_value.p() }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions {
        raw_hash_set_FlatHashMapPolicy_usize_i32_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_5a1e {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions { raw_hash_set_5a1e_GetPolicyFunctions_value.p() }
}

impl raw_hash_set_2a54 {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions { raw_hash_set_2a54_GetPolicyFunctions_value.p() }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions { raw_hash_set_9456_GetPolicyFunctions_value.p() }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions { raw_hash_set_939e_GetPolicyFunctions_value.p() }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions { raw_hash_set_ea0c_GetPolicyFunctions_value.p() }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions { raw_hash_set_3b56_GetPolicyFunctions_value.p() }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions { raw_hash_set_dc7d_GetPolicyFunctions_value.p() }
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions {
        raw_hash_set_FlatHashSetPolicy_string_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions {
        raw_hash_set_FlatHashSetPolicy_u8_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions {
        raw_hash_set_FlatHashSetPolicy_u32_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn GetPolicyFunctions() -> *const PolicyFunctions {
        raw_hash_set_FlatHashSetPolicy_u16_GetPolicyFunctions_value.p()
    }
}

pub static raw_hash_set_FlatHashMapPolicy_State_ptr_i32_GetPolicyFunctions_value: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type_State_ptr_i32>() as u32,
        hasher_offset: 0,
        hash_slot: Some(TypeErasedApplyToSlotFn_Hash_State_ptr_1_0),
        transfer_n: Some(TransferNRelocatable_16),
        alloc_policy: AllocPolicy_P_16_8_8_16_kP_.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set_FlatHashMapPolicy_State_ptr_i32::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static raw_hash_set_FlatHashMapPolicy_usize_i32_GetPolicyFunctions_value: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type_usize_i32>() as u32,
        hasher_offset: 0,
        hash_slot: Some(TypeErasedApplyToSlotFn_Hash_usize_usize_1_0),
        transfer_n: Some(TransferNRelocatable_16),
        alloc_policy: AllocPolicy_P_16_8_8_16_kP_.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set_FlatHashMapPolicy_usize_i32::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static raw_hash_set_FlatHashMapPolicy_i32_i32_GetPolicyFunctions_value: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type_i32_i32>() as u32,
        hasher_offset: 0,
        hash_slot: Some(TypeErasedApplyToSlotFn_Hash_i32_i32_1_0),
        transfer_n: Some(TransferNRelocatable_8),
        alloc_policy: AllocPolicy_S_4d14_kP.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set_FlatHashMapPolicy_i32_i32::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static raw_hash_set_939e_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<DictionaryEntry_vector_u8>() as u32,
    hasher_offset: 0,
    hash_slot: Some(TypeErasedApplyToSlotFn_bbe5),
    transfer_n: Some(raw_hash_set_939e::transfer_n_slots_fn),
    alloc_policy: AllocPolicy_P_40_8_40_40_kP_.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_939e::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static raw_hash_set_4579_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type_i32_vector_ASTNode_ptr>() as u32,
    hasher_offset: 0,
    hash_slot: Some(TypeErasedApplyToSlotFn_Hash_i32_i32_1_0),
    transfer_n: Some(raw_hash_set_4579::transfer_n_slots_fn),
    alloc_policy: AllocPolicy_P_32_8_4_32_kP_.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_4579::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_GetPolicyFunctions_value: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type_Regexp_ptr_i32>() as u32,
        hasher_offset: 0,
        hash_slot: Some(TypeErasedApplyToSlotFn_Hash_Regexp_ptr_1_0),
        transfer_n: Some(TransferNRelocatable_16),
        alloc_policy: AllocPolicy_P_16_8_8_16_kP_.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static raw_hash_set_9456_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<DictionaryEntry_vector_i32>() as u32,
    hasher_offset: 0,
    hash_slot: Some(TypeErasedApplyToSlotFn_16c0),
    transfer_n: Some(raw_hash_set_9456::transfer_n_slots_fn),
    alloc_policy: AllocPolicy_P_40_8_40_40_kP_.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_9456::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static raw_hash_set_FlatHashSetPolicy_string_GetPolicyFunctions_value: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<string>() as u32,
        hasher_offset: 0,
        hash_slot: Some(TypeErasedApplyToSlotFn_StringHash_string_1_0),
        transfer_n: Some(raw_hash_set_FlatHashSetPolicy_string::transfer_n_slots_fn),
        alloc_policy: AllocPolicy_P_24_8_24_24_kP_.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set_FlatHashSetPolicy_string::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static raw_hash_set_e872_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type_string_pair_fn_fn>() as u32,
    hasher_offset: 0,
    hash_slot: Some(TypeErasedApplyToSlotFn_StringHash_string_1_0),
    transfer_n: Some(raw_hash_set_e872::transfer_n_slots_fn),
    alloc_policy: AllocPolicy_P_40_8_24_40_kP_.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_e872::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static raw_hash_set_5a1e_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type_SnapshotScopeId_9cc0>() as u32,
    hasher_offset: 0,
    hash_slot: Some(TypeErasedApplyToSlotFn_1419),
    transfer_n: Some(TransferNRelocatable_16),
    alloc_policy: AllocPolicy_P_16_8_8_16_kP_.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_5a1e::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static raw_hash_set_ea0c_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<DictionaryEntry_vector_u16>() as u32,
    hasher_offset: 0,
    hash_slot: Some(TypeErasedApplyToSlotFn_2213),
    transfer_n: Some(raw_hash_set_ea0c::transfer_n_slots_fn),
    alloc_policy: AllocPolicy_P_40_8_40_40_kP_.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_ea0c::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static raw_hash_set_2a54_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<DictionaryEntry_string>() as u32,
    hasher_offset: 0,
    hash_slot: Some(TypeErasedApplyToSlotFn_f815),
    transfer_n: Some(raw_hash_set_2a54::transfer_n_slots_fn),
    alloc_policy: AllocPolicy_P_40_8_40_40_kP_.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_2a54::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static raw_hash_set_79d1_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type_string_unique_ptr_MoveOnlyAny>() as u32,
    hasher_offset: 0,
    hash_slot: Some(TypeErasedApplyToSlotFn_StringHash_string_1_0),
    transfer_n: Some(raw_hash_set_79d1::transfer_n_slots_fn),
    alloc_policy: AllocPolicy_P_32_8_24_32_kP_.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_79d1::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static raw_hash_set_2414_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type_FastTypeIdType_fn>() as u32,
    hasher_offset: 0,
    hash_slot: Some(TypeErasedApplyToSlotFn_a497),
    transfer_n: Some(TransferNRelocatable_16),
    alloc_policy: AllocPolicy_P_16_8_8_16_kP_.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_2414::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static raw_hash_set_dc7d_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<*mut Prefilter>() as u32,
    hasher_offset: 0,
    hash_slot: Some(TypeErasedApplyToSlotFn_PrefilterHash_Prefilter_ptr_0_8),
    transfer_n: Some(TransferNRelocatable_8),
    alloc_policy: AllocPolicy_P_8_8_8_8_kP_.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_dc7d::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static raw_hash_set_3b56_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<*mut DFA_State>() as u32,
    hasher_offset: 0,
    hash_slot: Some(TypeErasedApplyToSlotFn_StateHash_State_ptr_0_8),
    transfer_n: Some(TransferNRelocatable_8),
    alloc_policy: AllocPolicy_P_8_8_8_8_kP_.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_3b56::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static raw_hash_set_FlatHashSetPolicy_u16_GetPolicyFunctions_value: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<u16>() as u32,
        hasher_offset: 0,
        hash_slot: Some(TypeErasedApplyToSlotFn_Hash_u16_u16_1_0),
        transfer_n: Some(TransferNRelocatable_2),
        alloc_policy: AllocPolicy_S_5d2b_kP.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set_FlatHashSetPolicy_u16::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static raw_hash_set_FlatHashSetPolicy_u32_GetPolicyFunctions_value: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<u32>() as u32,
        hasher_offset: 0,
        hash_slot: Some(TypeErasedApplyToSlotFn_Hash_u32_u32_1_0),
        transfer_n: Some(TransferNRelocatable_4),
        alloc_policy: AllocPolicy_S_86ca_kP.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set_FlatHashSetPolicy_u32::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static raw_hash_set_FlatHashSetPolicy_u8_GetPolicyFunctions_value: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<u8>() as u32,
        hasher_offset: 0,
        hash_slot: Some(TypeErasedApplyToSlotFn_Hash_u8_u8_1_0),
        transfer_n: Some(TransferNRelocatable_1),
        alloc_policy: AllocPolicy_S_7f09_kP.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set_FlatHashSetPolicy_u8::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });
