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

use crate::lib::__functional::operations::{__Cr_equal_to_7c429, equal_to_DictionaryEntry_string};
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_d2a2d;
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter, __wrap_iter_const_DictionaryEntry_string_ptr,
};
use crate::lib::__memory::allocator::{allocator, allocator_84fc, allocator_DictionaryEntry_string};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::{
    pair, pair_1434, pair_1e18, pair_1fdf, pair_601e, pair_DictionaryEntry_string_ptr_bool, pair_const_string_f1fd,
    pair_const_string_pair_fn_fn, pair_f535, pair_f942, pair_fec9, pair_map_slot_type_i32_i32_ptr_bool,
    pair_map_slot_type_usize_i32_ptr_bool, pair_string_ptr_bool,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{vector_ASTNode_ptr, vector_JsType, vector_i32, vector_u16};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::third_party::abseil_cpp::absl::base::prefetch::PrefetchToLocalCache;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_280ac;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173, __Cr_tuple_string_view_ref_c4d50, tuple_fn_ref_fn_ref};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    TypeErasedApplyToSlotFn_Hash_i32_i32_1_0, TypeErasedApplyToSlotFn_Hash_u32_u32_1_0,
    TypeErasedApplyToSlotFn_Hash_usize_usize_1_0, TypeErasedApplyToSlotFn_StringHash_string_1_0,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    AllocPolicy_P_16_8_8_16_kP_, AllocPolicy_P_32_8_24_32_kP_, AllocPolicy_P_8_8_8_8_kP_, TransferNRelocatable_16,
    TransferNRelocatable_4, container_internal_AllocPolicy_S_kP_11ceb, container_internal_AllocPolicy_S_kP_48bb6,
};
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    AlignedType_2, Allocate_1_allocator_i8, Deallocate_1_allocator_i8, TypeErasedApplyToSlotFn_1419,
    TypeErasedApplyToSlotFn_16c0, TypeErasedApplyToSlotFn_2213, TypeErasedApplyToSlotFn_Hash_Regexp_ptr_1_0,
    TypeErasedApplyToSlotFn_Hash_State_ptr_1_0, TypeErasedApplyToSlotFn_Hash_u16_u16_1_0,
    TypeErasedApplyToSlotFn_Hash_u8_u8_1_0, TypeErasedApplyToSlotFn_PrefilterHash_Prefilter_ptr_0_8,
    TypeErasedApplyToSlotFn_StateHash_State_ptr_0_8, TypeErasedApplyToSlotFn_a497, TypeErasedApplyToSlotFn_bbe5,
    TypeErasedApplyToSlotFn_f815,
};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy_FastTypeIdType_fn, FlatHashMapPolicy_string_pair_fn_fn,
    FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetPolicy_DictionaryEntry_string,
};
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    common_policy_traits, common_policy_traits_2cc3, common_policy_traits_602a, common_policy_traits_9307,
    common_policy_traits_FlatHashMapPolicy_State_ptr_i32, common_policy_traits_FlatHashMapPolicy_usize_i32,
    common_policy_traits_FlatHashSetPolicy_string,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    Allocate, Deallocate, EqualElement, EqualElement_0d02, EqualElement_5e64, EqualElement_FastTypeIdType_9acc,
    EqualElement_SnapshotScopeId_b327, EqualElement_i32_equal_to_u32, EqualElement_i8_equal_to_u8,
    EqualElement_string_StringEq, EqualElement_string_view_StringEq, EqualElement_u16_equal_to_u16,
    EqualElement_u32_equal_to_u32, EqualElement_u8_equal_to_u8, HashElement_583b,
    HashElement_Hash_DictionaryEntry_string_1_0, HashElement_Hash_FastTypeIdType_1_0,
    HashElement_Hash_SnapshotScopeId_1_0, HashElement_Hash_u16_1_0, HashElement_Hash_u32_1_0, HashElement_Hash_u8_1_0,
    HashElement_PrefilterHash_0_8, HashElement_StateHash_0_8, HashElement_StringHash_1_0, HashKey_20ff, HashKey_7208,
    HashKey_864a, HashKey_Hash_Regexp_ptr_1_0, HashKey_Hash_State_ptr_1_0, HashKey_Hash_i32_i32_1_0,
    HashKey_Hash_u16_u16_1_0, HashKey_Hash_u32_i32_1_0, HashKey_Hash_u32_u32_1_0, HashKey_Hash_u8_i8_1_0,
    HashKey_Hash_u8_u8_1_0, HashKey_Hash_usize_usize_1_0, HashKey_PrefilterHash_Prefilter_ptr_0_8,
    HashKey_StateHash_State_ptr_0_8, HashKey_StringHash_string_1_0, HashKey_StringHash_string_view_1_0, HashKey_d8e6,
    HashKey_e643, HashKey_ef0b, HashtableTypeInfo, map_slot_type, map_slot_type_FastTypeIdType_fn,
    map_slot_type_string_pair_fn_fn, map_slot_type_string_unique_ptr_MoveOnlyAny,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEq_Hash, StringEq, StringHash};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::{
    hash_policy_traits, hash_policy_traits_0297, hash_policy_traits_0bb6, hash_policy_traits_357f,
    hash_policy_traits_9e87, hash_policy_traits_FlatHashMapPolicy_State_ptr_i32,
    hash_policy_traits_FlatHashSetPolicy_string,
};
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::{
    BitMask, GroupSse2Impl, ctrl_t, ctrl_t_,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    AllocPolicy, AllocPolicy_P_24_8_24_24, AllocPolicy_P_32_8_4_32, AllocPolicy_P_40_8_24_40, AllocPolicy_P_40_8_40_40,
    Clear_0, Clear_1, CommonFields, Copy_, CustomAllocPolicy, Destruct_0,
    Destruct_0_CommonFields_ref_DtorPolicy_ref_fn_void_ptr_101, Destruct_1_CommonFields_ref_DtorPolicy_ref_fn_1022,
    Destruct_1_CommonFields_ref_DtorPolicy_ref_fn_void_ptr_101, DtorPolicy, GrowSooTableToNextCapacityAndPrepareInsert,
    H2, NextCapacity, PolicyFunctions, PrepareInsertLarge, PrepareInsertLargeGenerationsEnabled,
    PrepareInsertSmallNonSoo, ProbeCapacity, ReserveTableToFitNewSize, SwisstableGenerationsEnabled,
    TransferNRelocatable_8, TryFindNewIndexWithoutProbing_void,
    container_internal_op_eq_iterator_ref_iterator_ref_f7ae9, container_internal_raw_hash_set_60269,
    container_internal_raw_hash_set_EmplaceDecomposable_fa565, container_internal_raw_hash_set_const_iterator_3b3d9,
    container_internal_raw_hash_set_iterator_4711d, kProbedElementIndexSentinel, probe, probe_seq_16,
    raw_hash_set_026a, raw_hash_set_1128, raw_hash_set_2a54_iterator, raw_hash_set_3b56,
    raw_hash_set_3b56_EmplaceDecomposable, raw_hash_set_3b56_iterator, raw_hash_set_4579, raw_hash_set_5a1e,
    raw_hash_set_5a1e_iterator, raw_hash_set_939e, raw_hash_set_939e_EmplaceDecomposable, raw_hash_set_939e_iterator,
    raw_hash_set_9456, raw_hash_set_9456_EmplaceDecomposable, raw_hash_set_9456_iterator,
    raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32, raw_hash_set_FlatHashMapPolicy_State_ptr_i32,
    raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable,
    raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator, raw_hash_set_FlatHashMapPolicy_i32_i32,
    raw_hash_set_FlatHashMapPolicy_usize_i32, raw_hash_set_FlatHashSetPolicy_string,
    raw_hash_set_FlatHashSetPolicy_string_EmplaceDecomposable, raw_hash_set_FlatHashSetPolicy_string_const_iterator,
    raw_hash_set_FlatHashSetPolicy_string_iterator, raw_hash_set_FlatHashSetPolicy_u16_iterator,
    raw_hash_set_FlatHashSetPolicy_u32_iterator, raw_hash_set_FlatHashSetPolicy_u8_iterator, raw_hash_set_dc7d,
    raw_hash_set_dc7d_EmplaceDecomposable, raw_hash_set_dc7d_const_iterator, raw_hash_set_dc7d_iterator,
    raw_hash_set_ea0c, raw_hash_set_ea0c_EmplaceDecomposable, raw_hash_set_ea0c_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, Hash_DictionaryEntry_string};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::re2::src::re2::dfa::{DFA_State, DFA_StateEqual};
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prefilter_tree::{PrefilterTree_PrefilterEqual, PrefilterTree_PrefilterHash};
use crate::third_party::re2::src::re2::regexp::Regexp;

pub unsafe fn SelectReservationSizeForIterRange___wrap_iter_string_ptr(
    first: __wrap_iter<*mut basic_string<i8>>,
    last: __wrap_iter<*mut basic_string<i8>>,
    reservation_size: usize,
) -> usize {
    if reservation_size != 0 {
        return reservation_size;
    }
    if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
        return __Cr_distance_T_T_73_d2a2d::<basic_string<i8>>(first, last) as usize;
    }
    0
}

/// Allocates `n` bytes for a backing array.
pub unsafe fn AllocateBackingArray_1_allocator_i8(alloc_: *mut rt::c_void, n: usize) -> *mut rt::c_void {
    Allocate_1_allocator_i8(alloc_ as *mut allocator<i8>, n)
}

pub unsafe fn AllocateBackingArray_2_allocator_i8(alloc_: *mut rt::c_void, n: usize) -> *mut rt::c_void {
    Allocate::<i8, AlignedType_2>(alloc_ as *mut allocator<i8>, n)
}

pub unsafe fn DeallocateBackingArray_1_allocator_i8(alloc_: *mut rt::c_void, backing_array: *mut rt::c_void, n: usize) {
    Deallocate_1_allocator_i8(alloc_ as *mut allocator<i8>, backing_array, n);
}

pub unsafe fn DeallocateBackingArray_2_allocator_i8(alloc_: *mut rt::c_void, backing_array: *mut rt::c_void, n: usize) {
    Deallocate::<i8, AlignedType_2>(alloc_ as *mut allocator<i8>, backing_array, n);
}

impl AllocPolicy_P_24_8_24_24 {
    pub const container_internal_kP_9f094: AllocPolicy = AllocPolicy {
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

pub static AllocPolicy_P_24_8_24_24_kP_: rt::Const<AllocPolicy> =
    rt::Const::new(AllocPolicy_P_24_8_24_24::container_internal_kP_9f094);

impl AllocPolicy_P_32_8_4_32 {
    pub const container_internal_kP_b6ea3: AllocPolicy = AllocPolicy {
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

pub static AllocPolicy_P_32_8_4_32_kP_: rt::Const<AllocPolicy> =
    rt::Const::new(AllocPolicy_P_32_8_4_32::container_internal_kP_b6ea3);

impl AllocPolicy_P_40_8_24_40 {
    pub const container_internal_kP_5d6de: AllocPolicy = AllocPolicy {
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

pub static AllocPolicy_P_40_8_24_40_kP_: rt::Const<AllocPolicy> =
    rt::Const::new(AllocPolicy_P_40_8_24_40::container_internal_kP_5d6de);

impl AllocPolicy_P_40_8_40_40 {
    pub const container_internal_kP_956d5: AllocPolicy = AllocPolicy {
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

pub static AllocPolicy_P_40_8_40_40_kP_: rt::Const<AllocPolicy> =
    rt::Const::new(AllocPolicy_P_40_8_40_40::container_internal_kP_956d5);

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

    /// Code below is aimed to optimize linker input size. Destructors are being
    /// instantiated way more often than other functions, so we make a small effort
    /// to minimize the name length of static variables.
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
    slot_size: size_of::<DictionaryEntry<vector_JsType>>() as u32,
    slot_align_mask: (align_of::<DictionaryEntry<vector_JsType>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_939e::container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_169cb),
});

pub static DtorPolicy_R_438c_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<i32, vector_ASTNode_ptr>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<i32, vector_ASTNode_ptr>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_4579::container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_39909),
});

pub static DtorPolicy_R_f663_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*const Instruction, SourcePosition>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*const Instruction, SourcePosition>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_026a::container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_5325f),
});

pub static DtorPolicy_R_0304_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<DictionaryEntry<vector_i32>>() as u32,
    slot_align_mask: (align_of::<DictionaryEntry<vector_i32>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_9456::container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_9d2be),
});

pub static DtorPolicy_R_169d_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<basic_string<i8>>() as u32,
    slot_align_mask: (align_of::<basic_string<i8>>() - 1) as u16,
    destroy_slot: Some(
        raw_hash_set_FlatHashSetPolicy_string::container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_e2410,
    ),
});

pub static DtorPolicy_R_1146_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<DictionaryEntry<vector_u16>>() as u32,
    slot_align_mask: (align_of::<DictionaryEntry<vector_u16>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_ea0c::container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_8635e),
});

pub static DtorPolicy_R_9835_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy { slot_size: size_of::<DictionaryEntry<basic_string<i8>>>() as u32, slot_align_mask: (align_of::<DictionaryEntry<basic_string<i8>>>() - 1) as u16, destroy_slot: Some(container_internal_raw_hash_set_60269::<FlatHashSetPolicy_DictionaryEntry_string>::container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_21498) });

pub static DtorPolicy_R_ab29_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy { slot_size: size_of::<map_slot_type_string_unique_ptr_MoveOnlyAny>() as u32, slot_align_mask: (align_of::<map_slot_type_string_unique_ptr_MoveOnlyAny>() - 1) as u16, destroy_slot: Some(container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny>::container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_e03aa) });

pub static DtorPolicy_R_a5a2_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<u32>() as u32,
    slot_align_mask: (align_of::<u32>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_1128::container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_86853),
});

/// For trivially relocatable types we use memcpy directly. This allows us to
/// share the same function body for raw_hash_set instantiations that have the
/// same slot size as long as they are relocatable.
/// Separate function for relocating single slot cause significant binary bloat.
#[inline(never)]
pub unsafe fn TransferNRelocatable_1(p1: *mut rt::c_void, dst: *mut rt::c_void, src: *mut rt::c_void, count: usize) {
    // TODO(b/382423690): Experiment with making specialization for power of 2 and
    // non power of 2. This would require passing the size of the slot.
    rt::memcpy(dst, src, 1 * count);
}

#[inline(never)]
pub unsafe fn TransferNRelocatable_2(p1: *mut rt::c_void, dst: *mut rt::c_void, src: *mut rt::c_void, count: usize) {
    // TODO(b/382423690): Experiment with making specialization for power of 2 and
    // non power of 2. This would require passing the size of the slot.
    rt::memcpy(dst, src, 2usize.wrapping_mul(count));
}

impl raw_hash_set_dc7d_const_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const *mut Prefilter {
        raw_hash_set_dc7d_iterator::container_internal_op_deref_const_bc31f(&raw const (*this).inner_)
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        raw_hash_set_dc7d_iterator::op_inc(&raw mut (*this).inner_);
        this
    }
}

#[inline]
pub unsafe fn op_eq(a: *const raw_hash_set_dc7d_const_iterator, b: *const raw_hash_set_dc7d_const_iterator) -> bool {
    container_internal_op_eq_iterator_ref_iterator_ref_f7ae9::<
        FlatHashSetPolicy<*mut Prefilter>,
        PrefilterTree_PrefilterHash,
        PrefilterTree_PrefilterEqual,
        *mut Prefilter,
    >(&raw const (*a).inner_, &raw const (*b).inner_)
}

#[inline]
pub unsafe fn op_ne(a: *const raw_hash_set_dc7d_const_iterator, b: *const raw_hash_set_dc7d_const_iterator) -> bool {
    !op_eq(a, b)
}

impl raw_hash_set_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn container_internal_ctor_usize_StringHash_ref_StringEq_ref_allocator_str_1c0a9(
        this: *mut Self,
        reservation_size: usize,
        hash: StringHash,
        eq: StringEq,
        alloc_: allocator<basic_string<i8>>,
    ) {
        (*this).common_ = CommonFields::CreateDefault_0();
        _ = allocator::<i8>::new::<basic_string<i8>>(alloc_);
        if reservation_size > Self::DefaultCapacity::<basic_string<i8>>() {
            ReserveTableToFitNewSize(
                Self::common(this),
                Self::container_internal_GetPolicyFunctions_1f66e(),
                reservation_size,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor___wrap_iter_string_ptr(
        this: *mut Self,
        first: __wrap_iter<*mut basic_string<i8>>,
        last: __wrap_iter<*mut basic_string<i8>>,
        reservation_size: usize,
        hash: StringHash,
        eq: StringEq,
        alloc_: allocator<basic_string<i8>>,
    ) {
        Self::container_internal_ctor_usize_StringHash_ref_StringEq_ref_allocator_str_1c0a9(
            this,
            SelectReservationSizeForIterRange___wrap_iter_string_ptr(first, last, reservation_size),
            hash,
            eq,
            alloc_,
        );
        Self::insert___wrap_iter_string_ptr(this, first, last);
    }

    #[inline]
    pub unsafe fn container_internal_dtor_dc8b3(this: *mut Self) {
        Self::container_internal_destructor_impl_b40af(this);
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_string_ptr(
        this: *mut Self,
        first: __wrap_iter<*mut basic_string<i8>>,
        last: __wrap_iter<*mut basic_string<i8>>,
    ) {
        Self::insert_range___wrap_iter_string_ptr(this, first, last);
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
    pub unsafe fn emplace_string_ref_0(
        this: *mut Self,
        args: *mut basic_string<i8>,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_string_iterator, bool> {
        hash_policy_traits_FlatHashSetPolicy_string::apply_f361(
            &mut raw_hash_set_FlatHashSetPolicy_string_EmplaceDecomposable { s: this, _of: std::marker::PhantomData },
            args,
        )
    }

    /// The API of find() has one extension: the type of the key argument doesn't
    /// have to be key_type. This is so called heterogeneous key support.
    #[inline]
    pub unsafe fn container_internal_find_string_string_ref_3509_76a0f(
        this: *mut Self,
        key: *const basic_string<i8>,
    ) -> raw_hash_set_FlatHashSetPolicy_string_iterator {
        if Self::is_small(this) {
            return Self::container_internal_find_small_string_string_ref_3669_69c02(this, key);
        }
        Self::container_internal_find_large_string_view_string_view_3676_4d234(
            this,
            <basic_string<i8>>::to_string_view(key),
        )
    }

    #[inline]
    pub unsafe fn container_internal_find_string_string_ref_const_3522_6049d(
        this: *const Self,
        key: *const basic_string<i8>,
    ) -> raw_hash_set_FlatHashSetPolicy_string_const_iterator {
        raw_hash_set_FlatHashSetPolicy_string_const_iterator::new(
            Self::container_internal_find_string_string_ref_3509_76a0f(this as *mut Self, key),
        )
    }

    #[inline]
    pub unsafe fn container_internal_contains_string_string_ref_const_3528_b987e(
        this: *const Self,
        key: *const basic_string<i8>,
    ) -> bool {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::container_internal_find_string_string_ref_const_3522_6049d(this, key)
            .unchecked_equals(Self::end_const::<basic_string<i8>>(this))
    }

    #[inline]
    pub unsafe fn construct_string_ref(this: *mut Self, slot: *mut basic_string<i8>, args: *mut basic_string<i8>) {
        let mut alloc_ = allocator::<basic_string<i8>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_string::construct_allocator_string_string_ref(
            &raw mut alloc_,
            slot,
            args,
        );
    }

    #[inline]
    pub unsafe fn destroy_string_ptr(this: *mut Self, slot: *mut basic_string<i8>) {
        let mut alloc_ = allocator::<basic_string<i8>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_string::destroy_allocator_string(&raw mut alloc_, slot);
    }

    #[inline]
    pub unsafe fn transfer_string_ptr(this: *mut Self, to: *mut basic_string<i8>, from: *mut basic_string<i8>) {
        let mut alloc_ = allocator::<basic_string<i8>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits_FlatHashSetPolicy_string::transfer_allocator_string(&raw mut alloc_, to, from);
    }

    /// TODO(b/289225379): consider having a helper class that has the impls for
    /// SOO functionality.
    #[inline(always)]
    pub unsafe fn container_internal_find_small_string_string_ref_3669_69c02(
        this: *mut Self,
        key: *const basic_string<i8>,
    ) -> raw_hash_set_FlatHashSetPolicy_string_iterator {
        if Self::empty_when_small(this)
            || !Self::equal_to_string(this, key, Self::single_slot::<basic_string<i8>>(this))
        {
            Self::end::<basic_string<i8>>(this)
        } else {
            Self::single_iterator::<basic_string<i8>>(this)
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_large_string_view_string_view_3676_4d234(
        this: *mut Self,
        key: basic_string_view<i8, char_traits_i8>,
    ) -> raw_hash_set_FlatHashSetPolicy_string_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_string_view_ref(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<basic_string<i8>>(this, cap);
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
                    if Self::equal_to_string_view(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<basic_string<i8>>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end::<basic_string<i8>>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn container_internal_destructor_impl_b40af(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::container_internal_GetDtorPolicy_abe67());
    }

    #[inline(always)]
    pub unsafe fn equal_to_string(
        this: *const Self,
        key: *const basic_string<i8>,
        slot: *mut basic_string<i8>,
    ) -> bool {
        hash_policy_traits_FlatHashSetPolicy_string::apply_bbaf(
            &mut {
                let mut v_1 = rt::room!(EqualElement_string_StringEq);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<StringEq>(this);
                v_1
            },
            common_policy_traits_FlatHashSetPolicy_string::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn equal_to_string_view(
        this: *const Self,
        key: basic_string_view<i8, char_traits_i8>,
        slot: *mut basic_string<i8>,
    ) -> bool {
        hash_policy_traits_FlatHashSetPolicy_string::apply_f64c(
            {
                let mut v_1 = rt::room!(EqualElement_string_view_StringEq);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<StringEq>(this);
                v_1
            },
            common_policy_traits_FlatHashSetPolicy_string::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_string_ptr(this: *const Self, slot: *mut basic_string<i8>) -> usize {
        hash_policy_traits_FlatHashSetPolicy_string::apply_bcd7(
            &mut HashElement_StringHash_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<StringHash>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_FlatHashSetPolicy_string::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_or_prepare_insert_small_string_string_ref_3943_7b7cb(
        this: *mut Self,
        key: *const basic_string<i8>,
    ) -> pair_string_ptr_bool {
        if !Self::empty_when_small(this) {
            if Self::equal_to_string(this, key, Self::single_slot::<basic_string<i8>>(this)) {
                return pair_string_ptr_bool::__Cr_new_T_T_155_a811d(
                    Self::single_slot::<basic_string<i8>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKey_StringHash_string_1_0 = {
            let mut v_1 = rt::room!(HashKey_StringHash_string_1_0);
            _ = *Self::hash_ref::<StringHash>(this);
            v_1.key = key;
            v_1
        };
        pair_string_ptr_bool::__Cr_new_T_T_155_a811d(
            Self::to_slot::<basic_string<i8>>(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::container_internal_GetPolicyFunctions_1f66e(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_StringHash_string_1_0::container_internal_GetHash_void_ptr_usize_9a8a7),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_large_string_view_string_view_3960_e9d25(
        this: *mut Self,
        key: basic_string_view<i8, char_traits_i8>,
    ) -> pair_string_ptr_bool {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_string_view_ref(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<basic_string<i8>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::equal_to_string_view(this, key, slot) {
                        return pair_string_ptr_bool::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_1f66e(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_434d(&mut {
                            let mut v_1 = rt::room!(HashKey_StringHash_string_view_1_0);
                            _ = *Self::hash_ref::<StringHash>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_1f66e(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_string_ptr_bool::__Cr_new_T_T_155_a811d(Self::to_slot::<basic_string<i8>>(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn insert_range___wrap_iter_string_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*mut basic_string<i8>>,
        last: __wrap_iter<*mut basic_string<i8>>,
    ) {
        while !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(first, last) {
            Self::emplace_string_ref_0(this, first.op_deref());
            __wrap_iter::<*mut basic_string<i8>>::__Cr_op_inc_0be8d(&raw mut first);
        }
    }

    /// Attempts to find `key` in the table; if it isn't found, returns an iterator
    /// where the value can be inserted into, with the control byte already set to
    /// `key`'s H2. Returns a bool indicating whether an insertion can take place.
    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_string_string_ref_4048_b4d64(
        this: *mut Self,
        key: *const basic_string<i8>,
    ) -> pair_string_ptr_bool {
        if Self::is_small(this) {
            Self::container_internal_find_or_prepare_insert_small_string_string_ref_3943_7b7cb(this, key)
        } else {
            Self::container_internal_find_or_prepare_insert_large_string_view_string_view_3960_e9d25(
                this,
                <basic_string<i8>>::to_string_view(key),
            )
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
    pub unsafe fn emplace_at_string_ref(this: *mut Self, slot: *mut basic_string<i8>, args: *mut basic_string<i8>) {
        Self::construct_string_ref(this, slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn container_internal_transfer_n_slots_fn_void_ptr_void_ptr_void_ptr_usize_58db7(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<basic_string<i8>>(src);
        let mut dst_slot = Self::to_slot::<basic_string<i8>>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_string_ptr(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_e2410(
        set: *mut rt::c_void,
        slot: *mut rt::c_void,
    ) {
        let h = set as *mut Self;
        Self::destroy_string_ptr(h, Self::to_slot::<basic_string<i8>>(slot));
    }

    /// TODO(b/382423690): Try to type erase entire function or at least type erase
    /// by GetKey + Hash for memcpyable types.
    /// TODO(b/382423690): Try to type erase for big slots: sizeof(slot_type) > 16.
    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_52fd4(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<basic_string<i8>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<basic_string<i8>>(set, new_capacity);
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
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_string_ptr(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_string_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetDtorPolicy_abe67() -> *const DtorPolicy { DtorPolicy::GetRef_24d0() }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_1f66e() -> *const PolicyFunctions {
        raw_hash_set_FlatHashSetPolicy_string_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_1128 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, that: *const Self) {
        Self::ctor_ZoneAllocator_u32_ref(
            this,
            that,
            allocator_traits::<ZoneAllocator<u32>>::select_on_container_copy_construction(
                ZoneAllocator::<u32>::new_T::<i8>(*Self::char_alloc_ref_const(that)),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor_ZoneAllocator_u32_ref(this: *mut Self, that: *const Self, a: ZoneAllocator<u32>) {
        Self::container_internal_ctor_usize_Hash_u32_ref_equal_to_u32_ref_ZoneAllocat_249b8(
            this,
            0,
            *Self::hash_ref_const(that),
            *Self::eq_ref_const(that),
            a,
        );
        Copy_(
            Self::common(this),
            Self::container_internal_GetPolicyFunctions_04ac2(),
            Self::common_const(that),
            Some(Self::copy_slot_fn),
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_e78a0(this: *mut Self) {
        Self::container_internal_destructor_impl_6d522(this);
    }

    #[inline]
    pub unsafe fn container_internal_destructor_impl_6d522(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits::<FlatHashSetPolicy<u32>>::destroy_is_trivial::<false>()
                || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1_CommonFields_ref_DtorPolicy_ref_fn_void_ptr_101(
            Self::common(this),
            Self::container_internal_GetDtorPolicy_20720(),
            Self::container_internal_get_dealloc_backing_array_fn_0f265(),
            Self::char_alloc_ref(this) as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn char_alloc_ref_const(this: *const Self) -> *const ZoneAllocator<i8> { &raw const (*this).alloc_ }

    #[inline]
    pub unsafe fn copy_slot_fn(set: *mut rt::c_void, dst: *mut rt::c_void, src: *const rt::c_void) {
        // TODO(b/413598253): type erase for trivially copyable types via
        // PolicyTraits.
        Self::construct(
            set as *mut Self,
            Self::to_slot::<u32>(dst),
            *common_policy_traits::<FlatHashSetPolicy<u32>>::container_internal_element_T_85_c9d7d(src as *mut u32),
        );
    }

    #[inline]
    pub unsafe fn container_internal_GetDtorPolicy_20720() -> *const DtorPolicy { DtorPolicy::GetRef_7b04() }
}

impl raw_hash_set_026a {
    #[inline]
    pub unsafe fn container_internal_dtor_f1348(this: *mut Self) {
        Self::container_internal_destructor_impl_65e90(this);
    }

    #[inline]
    pub unsafe fn container_internal_destructor_impl_65e90(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0_CommonFields_ref_DtorPolicy_ref_fn_void_ptr_101(
            Self::common(this),
            Self::container_internal_GetDtorPolicy_b5626(),
            Self::container_internal_get_dealloc_backing_array_fn_042c3(),
            Self::char_alloc_ref(this) as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_5325f(
        set: *mut rt::c_void,
        slot: *mut rt::c_void,
    ) {
    }

    #[inline]
    pub unsafe fn container_internal_GetDtorPolicy_b5626() -> *const DtorPolicy { DtorPolicy::GetRef_309b() }
}

impl raw_hash_set_4579 {
    #[inline]
    pub unsafe fn container_internal_dtor_17daa(this: *mut Self) {
        Self::container_internal_destructor_impl_bb627(this);
    }

    #[inline]
    pub unsafe fn destroy_map_slot_type_i32_vector_ASTNode_ptr_ptr(
        this: *mut Self,
        slot: *mut map_slot_type<i32, vector_ASTNode_ptr>,
    ) {
        let mut alloc_ = allocator_84fc::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits_602a::destroy_2aac(&raw mut alloc_, slot);
    }

    #[inline]
    pub unsafe fn transfer_map_slot_type_i32_vector_ASTNode_ptr_ptr(
        this: *mut Self,
        to: *mut map_slot_type<i32, vector_ASTNode_ptr>,
        from: *mut map_slot_type<i32, vector_ASTNode_ptr>,
    ) {
        let mut alloc_ = allocator_84fc::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits_602a::transfer_730b(&raw mut alloc_, to, from);
    }

    #[inline]
    pub unsafe fn container_internal_destructor_impl_bb627(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::container_internal_GetDtorPolicy_d679f());
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_or_prepare_insert_small_i32_i32_ref_3943_8ea1a(
        this: *mut Self,
        key: *const i32,
    ) -> pair_fec9 {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot::<map_slot_type<i32, vector_ASTNode_ptr>>(this);
            if Self::equal_to_i32_ref(this, *key, a_2) {
                return pair_fec9::__Cr_new_T_T_155_a811d(
                    Self::single_slot::<map_slot_type<i32, vector_ASTNode_ptr>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKey_Hash_i32_i32_1_0 = {
            let mut v_3 = rt::room!(HashKey_Hash_i32_i32_1_0);
            _ = *Self::hash_ref::<Hash<i32>>(this);
            v_3.key = *key;
            v_3
        };
        pair_fec9::__Cr_new_T_T_155_a811d(
            Self::to_slot::<map_slot_type<i32, vector_ASTNode_ptr>>(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::container_internal_GetPolicyFunctions_33412(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_Hash_i32_i32_1_0::container_internal_GetHash_void_ptr_usize_41080),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_large_i32_i32_3960_c97df(
        this: *mut Self,
        key: i32,
    ) -> pair_fec9 {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_i32_ref(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<map_slot_type<i32, vector_ASTNode_ptr>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::equal_to_i32_ref(this, key, slot) {
                        return pair_fec9::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_33412(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_i32_i32_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_i32_i32_1_0);
                            _ = *Self::hash_ref::<Hash<i32>>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_33412(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_fec9::__Cr_new_T_T_155_a811d(
                    Self::to_slot::<map_slot_type<i32, vector_ASTNode_ptr>>(slot),
                    true,
                );
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_i32_i32_ref_4048_32350(
        this: *mut Self,
        key: *const i32,
    ) -> pair_fec9 {
        if Self::is_small(this) {
            Self::container_internal_find_or_prepare_insert_small_i32_i32_ref_3943_8ea1a(this, key)
        } else {
            Self::container_internal_find_or_prepare_insert_large_i32_i32_3960_c97df(this, *key)
        }
    }

    #[inline]
    pub unsafe fn container_internal_transfer_n_slots_fn_void_ptr_void_ptr_void_ptr_usize_59f28(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<map_slot_type<i32, vector_ASTNode_ptr>>(src);
        let mut dst_slot = Self::to_slot::<map_slot_type<i32, vector_ASTNode_ptr>>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_map_slot_type_i32_vector_ASTNode_ptr_ptr(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_39909(
        set: *mut rt::c_void,
        slot: *mut rt::c_void,
    ) {
        let h = set as *mut Self;
        Self::destroy_map_slot_type_i32_vector_ASTNode_ptr_ptr(
            h,
            Self::to_slot::<map_slot_type<i32, vector_ASTNode_ptr>>(slot),
        );
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_abc5a(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<i32, vector_ASTNode_ptr>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<i32, vector_ASTNode_ptr>>(set, new_capacity);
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
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::container_internal_hash_of_T_const_a7a13(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_i32_vector_ASTNode_ptr_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetDtorPolicy_d679f() -> *const DtorPolicy { DtorPolicy::GetRef_791a() }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_33412() -> *const PolicyFunctions {
        raw_hash_set_4579_GetPolicyFunctions_value.p()
    }
}

impl container_internal_raw_hash_set_60269<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny> {
    #[inline]
    pub unsafe fn container_internal_dtor_62138(this: *mut Self) {
        Self::container_internal_destructor_impl_0a8ed(this);
    }

    #[inline]
    pub unsafe fn construct_84f5(
        this: *mut Self,
        slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_string_view_ref_c4d50,
        args_4: *mut __Cr_tuple_ae173,
    ) {
        let mut alloc_ = allocator::<pair_const_string_f1fd>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny>::construct_6a0a(
            &raw mut alloc_,
            slot,
            args,
            args_3,
            args_4,
        );
    }

    #[inline]
    pub unsafe fn destroy_map_slot_type_string_unique_ptr_MoveOnlyAny_ptr(
        this: *mut Self,
        slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
    ) {
        let mut alloc_ = allocator::<pair_const_string_f1fd>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny>::destroy_c579(&raw mut alloc_, slot);
    }

    #[inline]
    pub unsafe fn transfer_map_slot_type_string_unique_ptr_MoveOnlyAny_ptr(
        this: *mut Self,
        to: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        from: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
    ) {
        let mut alloc_ = allocator::<pair_const_string_f1fd>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny>::transfer_ba49(
            &raw mut alloc_,
            to,
            from,
        );
    }

    #[inline]
    pub unsafe fn container_internal_destructor_impl_0a8ed(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::container_internal_GetDtorPolicy_41caa());
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_or_prepare_insert_small_string_view_string_view_ref_3943_2fe48(
        this: *mut Self,
        key: *const basic_string_view<i8, char_traits_i8>,
    ) -> pair<*mut map_slot_type_string_unique_ptr_MoveOnlyAny, bool> {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot::<map_slot_type_string_unique_ptr_MoveOnlyAny>(this);
            if Self::equal_to_string_view_ref(this, *key, a_2) {
                return pair::<*mut map_slot_type_string_unique_ptr_MoveOnlyAny, bool>::__Cr_new_T_T_155_a811d(
                    Self::single_slot::<map_slot_type_string_unique_ptr_MoveOnlyAny>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKey_StringHash_string_view_1_0 = {
            let mut v_3 = rt::room!(HashKey_StringHash_string_view_1_0);
            _ = *Self::hash_ref::<StringHash>(this);
            v_3.key = *key;
            v_3
        };
        pair::<*mut map_slot_type_string_unique_ptr_MoveOnlyAny, bool>::__Cr_new_T_T_155_a811d(
            Self::to_slot::<map_slot_type_string_unique_ptr_MoveOnlyAny>(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::container_internal_GetPolicyFunctions_82cad(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_StringHash_string_view_1_0::container_internal_GetHash_void_ptr_usize_ee89d),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_large_string_view_string_view_3960_fe8b2(
        this: *mut Self,
        key: basic_string_view<i8, char_traits_i8>,
    ) -> pair<*mut map_slot_type_string_unique_ptr_MoveOnlyAny, bool> {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_string_view_ref(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<map_slot_type_string_unique_ptr_MoveOnlyAny>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::equal_to_string_view_ref(this, key, slot) {
                        return pair::<*mut map_slot_type_string_unique_ptr_MoveOnlyAny, bool>::__Cr_new_T_T_155_a811d(
                            slot, false,
                        );
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_82cad(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_434d(&mut {
                            let mut v_1 = rt::room!(HashKey_StringHash_string_view_1_0);
                            _ = *Self::hash_ref::<StringHash>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_82cad(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::<*mut map_slot_type_string_unique_ptr_MoveOnlyAny, bool>::__Cr_new_T_T_155_a811d(
                    Self::to_slot::<map_slot_type_string_unique_ptr_MoveOnlyAny>(slot),
                    true,
                );
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_string_view_string_view_ref_4048_f85bd(
        this: *mut Self,
        key: *const basic_string_view<i8, char_traits_i8>,
    ) -> pair<*mut map_slot_type_string_unique_ptr_MoveOnlyAny, bool> {
        if Self::is_small(this) {
            Self::container_internal_find_or_prepare_insert_small_string_view_string_view_ref_3943_2fe48(this, key)
        } else {
            Self::container_internal_find_or_prepare_insert_large_string_view_string_view_3960_fe8b2(this, *key)
        }
    }

    #[inline]
    pub unsafe fn emplace_at_2132(
        this: *mut Self,
        slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_string_view_ref_c4d50,
        args_4: *mut __Cr_tuple_ae173,
    ) {
        Self::construct_84f5(this, slot, args, args_3, args_4);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn container_internal_transfer_n_slots_fn_void_ptr_void_ptr_void_ptr_usize_b7bc8(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<map_slot_type_string_unique_ptr_MoveOnlyAny>(src);
        let mut dst_slot = Self::to_slot::<map_slot_type_string_unique_ptr_MoveOnlyAny>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_map_slot_type_string_unique_ptr_MoveOnlyAny_ptr(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_e03aa(
        set: *mut rt::c_void,
        slot: *mut rt::c_void,
    ) {
        let h = set as *mut Self;
        Self::destroy_map_slot_type_string_unique_ptr_MoveOnlyAny_ptr(
            h,
            Self::to_slot::<map_slot_type_string_unique_ptr_MoveOnlyAny>(slot),
        );
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_29105(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type_string_unique_ptr_MoveOnlyAny>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type_string_unique_ptr_MoveOnlyAny>(set, new_capacity);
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
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::container_internal_hash_of_T_const_894cd(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_string_unique_ptr_MoveOnlyAny_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetDtorPolicy_41caa() -> *const DtorPolicy { DtorPolicy::GetRef_8e26() }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_82cad() -> *const PolicyFunctions {
        raw_hash_set_79d1_GetPolicyFunctions_value.p()
    }
}

impl container_internal_raw_hash_set_60269<FlatHashSetPolicy_DictionaryEntry_string> {
    #[inline]
    pub unsafe fn container_internal_dtor_a40c3(this: *mut Self) {
        Self::container_internal_destructor_impl_3d6f5(this);
    }

    #[inline]
    pub unsafe fn insert_3749(
        this: *mut Self,
        first: __wrap_iter_const_DictionaryEntry_string_ptr,
        last: __wrap_iter_const_DictionaryEntry_string_ptr,
    ) {
        Self::insert_range_2618(this, first, last);
    }

    #[inline]
    pub unsafe fn emplace_DictionaryEntry_string_ref_0(
        this: *mut Self,
        args: *const DictionaryEntry<basic_string<i8>>,
    ) -> pair<raw_hash_set_2a54_iterator, bool> {
        hash_policy_traits::<FlatHashSetPolicy_DictionaryEntry_string>::apply_a19b(
            &mut container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy_DictionaryEntry_string> {
                s: this,
                _of: std::marker::PhantomData,
            },
            args,
        )
    }

    #[inline]
    pub unsafe fn construct_DictionaryEntry_string_ref(
        this: *mut Self,
        slot: *mut DictionaryEntry<basic_string<i8>>,
        args: *const DictionaryEntry<basic_string<i8>>,
    ) {
        let mut alloc_ = allocator_DictionaryEntry_string::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy_DictionaryEntry_string>::construct_9018(&raw mut alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn destroy_DictionaryEntry_string_ptr(this: *mut Self, slot: *mut DictionaryEntry<basic_string<i8>>) {
        let mut alloc_ = allocator_DictionaryEntry_string::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy_DictionaryEntry_string>::destroy_allocator_DictionaryEntry_string(
            &raw mut alloc_,
            slot,
        );
    }

    #[inline]
    pub unsafe fn transfer_DictionaryEntry_string_ptr(
        this: *mut Self,
        to: *mut DictionaryEntry<basic_string<i8>>,
        from: *mut DictionaryEntry<basic_string<i8>>,
    ) {
        let mut alloc_ = allocator_DictionaryEntry_string::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy_DictionaryEntry_string>::transfer_allocator_DictionaryEntry_string(
            &raw mut alloc_,
            to,
            from,
        );
    }

    #[inline]
    pub unsafe fn container_internal_destructor_impl_3d6f5(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::container_internal_GetDtorPolicy_8d15f());
    }

    #[inline(always)]
    pub unsafe fn equal_to_DictionaryEntry_string(
        this: *const Self,
        key: *const DictionaryEntry<basic_string<i8>>,
        slot: *mut DictionaryEntry<basic_string<i8>>,
    ) -> bool {
        hash_policy_traits::<FlatHashSetPolicy_DictionaryEntry_string>::apply_aa01(
            &mut {
                let mut v_1 = rt::room!(EqualElement_5e64);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<equal_to_DictionaryEntry_string>(this);
                v_1
            },
            common_policy_traits::<FlatHashSetPolicy_DictionaryEntry_string>::container_internal_element_T_85_c9d7d(
                slot,
            ),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_DictionaryEntry_string(
        this: *const Self,
        key: *const DictionaryEntry<basic_string<i8>>,
    ) -> usize {
        HashElement_Hash_DictionaryEntry_string_1_0::call_DictionaryEntry_string(
            &HashElement_Hash_DictionaryEntry_string_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash_DictionaryEntry_string>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_DictionaryEntry_string_ptr(
        this: *const Self,
        slot: *mut DictionaryEntry<basic_string<i8>>,
    ) -> usize {
        hash_policy_traits::<FlatHashSetPolicy_DictionaryEntry_string>::apply_979e(
            &mut HashElement_Hash_DictionaryEntry_string_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash_DictionaryEntry_string>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicy_DictionaryEntry_string>::container_internal_element_T_85_c9d7d(
                slot,
            ),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_DictionaryEntry_string(
        this: *mut Self,
        key: *const DictionaryEntry<basic_string<i8>>,
    ) -> pair_DictionaryEntry_string_ptr_bool {
        if !Self::empty_when_small(this) {
            if Self::equal_to_DictionaryEntry_string(
                this,
                key,
                Self::single_slot::<DictionaryEntry<basic_string<i8>>>(this),
            ) {
                return pair_DictionaryEntry_string_ptr_bool::__Cr_new_T_T_155_a811d(
                    Self::single_slot::<DictionaryEntry<basic_string<i8>>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKey_864a = {
            let mut v_1 = rt::room!(HashKey_864a);
            _ = *Self::hash_ref::<Hash_DictionaryEntry_string>(this);
            v_1.key = key;
            v_1
        };
        pair_DictionaryEntry_string_ptr_bool::__Cr_new_T_T_155_a811d(
            Self::to_slot::<DictionaryEntry<basic_string<i8>>>(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::container_internal_GetPolicyFunctions_66f9c(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_864a::container_internal_GetHash_void_ptr_usize_16c3d),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_DictionaryEntry_string_ref(
        this: *mut Self,
        key: *const DictionaryEntry<basic_string<i8>>,
    ) -> pair_DictionaryEntry_string_ptr_bool {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_DictionaryEntry_string(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<DictionaryEntry<basic_string<i8>>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::equal_to_DictionaryEntry_string(this, key, slot) {
                        return pair_DictionaryEntry_string_ptr_bool::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_66f9c(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_dd69(&mut {
                            let mut v_1 = rt::room!(HashKey_864a);
                            _ = *Self::hash_ref::<Hash_DictionaryEntry_string>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_66f9c(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_DictionaryEntry_string_ptr_bool::__Cr_new_T_T_155_a811d(
                    Self::to_slot::<DictionaryEntry<basic_string<i8>>>(slot),
                    true,
                );
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn insert_range_2618(
        this: *mut Self,
        mut first: __wrap_iter_const_DictionaryEntry_string_ptr,
        last: __wrap_iter_const_DictionaryEntry_string_ptr,
    ) {
        while !__Cr_op_eq_T_T_1f82b::<DictionaryEntry<basic_string<i8>>>(first, last) {
            Self::emplace_DictionaryEntry_string_ref_0(this, first.op_deref());
            __wrap_iter_const_DictionaryEntry_string_ptr::__Cr_op_inc_9f5ff(&raw mut first);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_DictionaryEntry_string(
        this: *mut Self,
        key: *const DictionaryEntry<basic_string<i8>>,
    ) -> pair_DictionaryEntry_string_ptr_bool {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_DictionaryEntry_string(this, key)
        } else {
            Self::find_or_prepare_insert_large_DictionaryEntry_string_ref(this, key)
        }
    }

    #[inline]
    pub unsafe fn emplace_at_DictionaryEntry_string_ref(
        this: *mut Self,
        slot: *mut DictionaryEntry<basic_string<i8>>,
        args: *const DictionaryEntry<basic_string<i8>>,
    ) {
        Self::construct_DictionaryEntry_string_ref(this, slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn container_internal_transfer_n_slots_fn_void_ptr_void_ptr_void_ptr_usize_9d156(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<DictionaryEntry<basic_string<i8>>>(src);
        let mut dst_slot = Self::to_slot::<DictionaryEntry<basic_string<i8>>>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_DictionaryEntry_string_ptr(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_21498(
        set: *mut rt::c_void,
        slot: *mut rt::c_void,
    ) {
        let h = set as *mut Self;
        Self::destroy_DictionaryEntry_string_ptr(h, Self::to_slot::<DictionaryEntry<basic_string<i8>>>(slot));
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_3e733(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<DictionaryEntry<basic_string<i8>>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<DictionaryEntry<basic_string<i8>>>(set, new_capacity);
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
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_DictionaryEntry_string_ptr(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_DictionaryEntry_string_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetDtorPolicy_8d15f() -> *const DtorPolicy { DtorPolicy::GetRef_75e3() }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_66f9c() -> *const PolicyFunctions {
        raw_hash_set_2a54_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_9456 {
    #[inline]
    pub unsafe fn container_internal_dtor_c7ee2(this: *mut Self) {
        Self::container_internal_destructor_impl_a4d97(this);
    }

    #[inline]
    pub unsafe fn insert_5997(
        this: *mut Self,
        first: __wrap_iter<*const DictionaryEntry<vector_i32>>,
        last: __wrap_iter<*const DictionaryEntry<vector_i32>>,
    ) {
        Self::insert_range_a43b(this, first, last);
    }

    #[inline]
    pub unsafe fn emplace_DictionaryEntry_vector_i32_ref_0(
        this: *mut Self,
        args: *const DictionaryEntry<vector_i32>,
    ) -> pair<raw_hash_set_9456_iterator, bool> {
        hash_policy_traits_0297::apply_67d6(
            &mut raw_hash_set_9456_EmplaceDecomposable { s: this, _of: std::marker::PhantomData },
            args,
        )
    }

    #[inline]
    pub unsafe fn container_internal_destructor_impl_a4d97(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::container_internal_GetDtorPolicy_e5d41());
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_DictionaryEntry_vector_i32(
        this: *mut Self,
        key: *const DictionaryEntry<vector_i32>,
    ) -> pair_1e18 {
        if !Self::empty_when_small(this) {
            if Self::container_internal_equal_to_T_T_const_3790_7bca9(
                this,
                key,
                Self::single_slot::<DictionaryEntry<vector_i32>>(this),
            ) {
                return pair_1e18::__Cr_new_T_T_155_a811d(
                    Self::single_slot::<DictionaryEntry<vector_i32>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKey_20ff = {
            let mut v_1 = rt::room!(HashKey_20ff);
            _ = *Self::hash_ref::<Hash<DictionaryEntry<vector_i32>>>(this);
            v_1.key = key;
            v_1
        };
        pair_1e18::__Cr_new_T_T_155_a811d(
            Self::to_slot::<DictionaryEntry<vector_i32>>(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::container_internal_GetPolicyFunctions_966fd(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_20ff::container_internal_GetHash_void_ptr_usize_5aa25),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_DictionaryEntry_vector_i32_ref(
        this: *mut Self,
        key: *const DictionaryEntry<vector_i32>,
    ) -> pair_1e18 {
        Self::prefetch_heap_block(this);
        let hash = Self::container_internal_hash_of_T_const_3796_f860f(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<DictionaryEntry<vector_i32>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::container_internal_equal_to_T_T_const_3790_7bca9(this, key, slot) {
                        return pair_1e18::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_966fd(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_c985(&mut {
                            let mut v_1 = rt::room!(HashKey_20ff);
                            _ = *Self::hash_ref::<Hash<DictionaryEntry<vector_i32>>>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_966fd(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_1e18::__Cr_new_T_T_155_a811d(Self::to_slot::<DictionaryEntry<vector_i32>>(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn insert_range_a43b(
        this: *mut Self,
        mut first: __wrap_iter<*const DictionaryEntry<vector_i32>>,
        last: __wrap_iter<*const DictionaryEntry<vector_i32>>,
    ) {
        while !__Cr_op_eq_T_T_1f82b::<DictionaryEntry<vector_i32>>(first, last) {
            Self::emplace_DictionaryEntry_vector_i32_ref_0(this, first.op_deref());
            __wrap_iter::<*const DictionaryEntry<vector_i32>>::__Cr_op_inc_9f5ff(&raw mut first);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_DictionaryEntry_vector_i32(
        this: *mut Self,
        key: *const DictionaryEntry<vector_i32>,
    ) -> pair_1e18 {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_DictionaryEntry_vector_i32(this, key)
        } else {
            Self::find_or_prepare_insert_large_DictionaryEntry_vector_i32_ref(this, key)
        }
    }

    #[inline]
    pub unsafe fn container_internal_transfer_n_slots_fn_void_ptr_void_ptr_void_ptr_usize_444bc(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<DictionaryEntry<vector_i32>>(src);
        let mut dst_slot = Self::to_slot::<DictionaryEntry<vector_i32>>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::container_internal_transfer_T_T_2667b(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_9d2be(
        set: *mut rt::c_void,
        slot: *mut rt::c_void,
    ) {
        let h = set as *mut Self;
        Self::destroy(h, Self::to_slot::<DictionaryEntry<vector_i32>>(slot));
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_c27ab(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<DictionaryEntry<vector_i32>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<DictionaryEntry<vector_i32>>(set, new_capacity);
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
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::container_internal_hash_of_T_const_4b563(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::container_internal_transfer_T_T_2667b(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetDtorPolicy_e5d41() -> *const DtorPolicy { DtorPolicy::GetRef_8e4c() }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_966fd() -> *const PolicyFunctions {
        raw_hash_set_9456_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_939e {
    #[inline]
    pub unsafe fn container_internal_dtor_de52a(this: *mut Self) {
        Self::container_internal_destructor_impl_7eace(this);
    }

    #[inline]
    pub unsafe fn insert_0ab4(
        this: *mut Self,
        first: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
        last: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
    ) {
        Self::insert_range_dc0e(this, first, last);
    }

    #[inline]
    pub unsafe fn emplace_DictionaryEntry_vector_u8_ref_0(
        this: *mut Self,
        args: *const DictionaryEntry<vector_JsType>,
    ) -> pair<raw_hash_set_939e_iterator, bool> {
        hash_policy_traits_9e87::apply_705f(
            &mut raw_hash_set_939e_EmplaceDecomposable { s: this, _of: std::marker::PhantomData },
            args,
        )
    }

    #[inline]
    pub unsafe fn construct_DictionaryEntry_vector_u8_ref(
        this: *mut Self,
        slot: *mut DictionaryEntry<vector_JsType>,
        args: *const DictionaryEntry<vector_JsType>,
    ) {
        let mut alloc_ = allocator::<DictionaryEntry<vector_JsType>>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits_9307::construct_2720(&raw mut alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn container_internal_destructor_impl_7eace(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::container_internal_GetDtorPolicy_4b8f9());
    }

    #[inline(always)]
    pub unsafe fn equal_to_DictionaryEntry_vector_u8(
        this: *const Self,
        key: *const DictionaryEntry<vector_JsType>,
        slot: *mut DictionaryEntry<vector_JsType>,
    ) -> bool {
        hash_policy_traits_9e87::apply_d9f4(
            &mut {
                let mut v_1 = rt::room!(EqualElement_0d02);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<__Cr_equal_to_7c429<DictionaryEntry<vector_JsType>>>(this);
                v_1
            },
            common_policy_traits_9307::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_DictionaryEntry_vector_u8(
        this: *const Self,
        key: *const DictionaryEntry<vector_JsType>,
    ) -> usize {
        HashElement_583b::call_DictionaryEntry_vector_u8(
            &HashElement_583b::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash<DictionaryEntry<vector_JsType>>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_DictionaryEntry_vector_u8_ptr(
        this: *const Self,
        slot: *mut DictionaryEntry<vector_JsType>,
    ) -> usize {
        hash_policy_traits_9e87::apply_4c89(
            &mut HashElement_583b::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash<DictionaryEntry<vector_JsType>>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_9307::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_DictionaryEntry_vector_u8(
        this: *mut Self,
        key: *const DictionaryEntry<vector_JsType>,
    ) -> pair_1fdf {
        if !Self::empty_when_small(this) {
            if Self::equal_to_DictionaryEntry_vector_u8(
                this,
                key,
                Self::single_slot::<DictionaryEntry<vector_JsType>>(this),
            ) {
                return pair_1fdf::__Cr_new_T_T_155_a811d(
                    Self::single_slot::<DictionaryEntry<vector_JsType>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKey_d8e6 = {
            let mut v_1 = rt::room!(HashKey_d8e6);
            _ = *Self::hash_ref::<Hash<DictionaryEntry<vector_JsType>>>(this);
            v_1.key = key;
            v_1
        };
        pair_1fdf::__Cr_new_T_T_155_a811d(
            Self::to_slot::<DictionaryEntry<vector_JsType>>(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::container_internal_GetPolicyFunctions_3c0dd(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_d8e6::container_internal_GetHash_void_ptr_usize_901fb),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_DictionaryEntry_vector_u8_ref(
        this: *mut Self,
        key: *const DictionaryEntry<vector_JsType>,
    ) -> pair_1fdf {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_DictionaryEntry_vector_u8(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<DictionaryEntry<vector_JsType>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::equal_to_DictionaryEntry_vector_u8(this, key, slot) {
                        return pair_1fdf::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_3c0dd(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_e0ae(&mut {
                            let mut v_1 = rt::room!(HashKey_d8e6);
                            _ = *Self::hash_ref::<Hash<DictionaryEntry<vector_JsType>>>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_3c0dd(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_1fdf::__Cr_new_T_T_155_a811d(Self::to_slot::<DictionaryEntry<vector_JsType>>(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn insert_range_dc0e(
        this: *mut Self,
        mut first: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
        last: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
    ) {
        while !__Cr_op_eq_T_T_1f82b::<DictionaryEntry<vector_JsType>>(first, last) {
            Self::emplace_DictionaryEntry_vector_u8_ref_0(this, first.op_deref());
            __wrap_iter::<*const DictionaryEntry<vector_JsType>>::__Cr_op_inc_9f5ff(&raw mut first);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_DictionaryEntry_vector_u8(
        this: *mut Self,
        key: *const DictionaryEntry<vector_JsType>,
    ) -> pair_1fdf {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_DictionaryEntry_vector_u8(this, key)
        } else {
            Self::find_or_prepare_insert_large_DictionaryEntry_vector_u8_ref(this, key)
        }
    }

    #[inline]
    pub unsafe fn emplace_at_DictionaryEntry_vector_u8_ref(
        this: *mut Self,
        slot: *mut DictionaryEntry<vector_JsType>,
        args: *const DictionaryEntry<vector_JsType>,
    ) {
        Self::construct_DictionaryEntry_vector_u8_ref(this, slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn container_internal_transfer_n_slots_fn_void_ptr_void_ptr_void_ptr_usize_f339e(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<DictionaryEntry<vector_JsType>>(src);
        let mut dst_slot = Self::to_slot::<DictionaryEntry<vector_JsType>>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::container_internal_transfer_T_T_2667b(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_169cb(
        set: *mut rt::c_void,
        slot: *mut rt::c_void,
    ) {
        let h = set as *mut Self;
        Self::destroy(h, Self::to_slot::<DictionaryEntry<vector_JsType>>(slot));
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_261a9(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<DictionaryEntry<vector_JsType>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<DictionaryEntry<vector_JsType>>(set, new_capacity);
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
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_DictionaryEntry_vector_u8_ptr(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::container_internal_transfer_T_T_2667b(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetDtorPolicy_4b8f9() -> *const DtorPolicy { DtorPolicy::GetRef_4a99() }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_3c0dd() -> *const PolicyFunctions {
        raw_hash_set_939e_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_ea0c {
    #[inline]
    pub unsafe fn container_internal_dtor_8cec4(this: *mut Self) {
        Self::container_internal_destructor_impl_01023(this);
    }

    #[inline]
    pub unsafe fn insert_8917(
        this: *mut Self,
        first: __wrap_iter<*const DictionaryEntry<vector_u16>>,
        last: __wrap_iter<*const DictionaryEntry<vector_u16>>,
    ) {
        Self::insert_range_c54e(this, first, last);
    }

    #[inline]
    pub unsafe fn emplace_DictionaryEntry_vector_u16_ref_0(
        this: *mut Self,
        args: *const DictionaryEntry<vector_u16>,
    ) -> pair<raw_hash_set_ea0c_iterator, bool> {
        hash_policy_traits_0bb6::apply_b635(
            &mut raw_hash_set_ea0c_EmplaceDecomposable { s: this, _of: std::marker::PhantomData },
            args,
        )
    }

    #[inline]
    pub unsafe fn container_internal_destructor_impl_01023(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::container_internal_GetDtorPolicy_77d97());
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_DictionaryEntry_vector_u16(
        this: *mut Self,
        key: *const DictionaryEntry<vector_u16>,
    ) -> pair_601e {
        if !Self::empty_when_small(this) {
            if Self::container_internal_equal_to_T_T_const_3790_7bca9(
                this,
                key,
                Self::single_slot::<DictionaryEntry<vector_u16>>(this),
            ) {
                return pair_601e::__Cr_new_T_T_155_a811d(
                    Self::single_slot::<DictionaryEntry<vector_u16>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKey_7208 = {
            let mut v_1 = rt::room!(HashKey_7208);
            _ = *Self::hash_ref::<Hash<DictionaryEntry<vector_u16>>>(this);
            v_1.key = key;
            v_1
        };
        pair_601e::__Cr_new_T_T_155_a811d(
            Self::to_slot::<DictionaryEntry<vector_u16>>(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::container_internal_GetPolicyFunctions_1c28d(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_7208::container_internal_GetHash_void_ptr_usize_94c4a),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_DictionaryEntry_vector_u16_ref(
        this: *mut Self,
        key: *const DictionaryEntry<vector_u16>,
    ) -> pair_601e {
        Self::prefetch_heap_block(this);
        let hash = Self::container_internal_hash_of_T_const_3796_f860f(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<DictionaryEntry<vector_u16>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::container_internal_equal_to_T_T_const_3790_7bca9(this, key, slot) {
                        return pair_601e::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_1c28d(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_9679(&mut {
                            let mut v_1 = rt::room!(HashKey_7208);
                            _ = *Self::hash_ref::<Hash<DictionaryEntry<vector_u16>>>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_1c28d(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_601e::__Cr_new_T_T_155_a811d(Self::to_slot::<DictionaryEntry<vector_u16>>(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn insert_range_c54e(
        this: *mut Self,
        mut first: __wrap_iter<*const DictionaryEntry<vector_u16>>,
        last: __wrap_iter<*const DictionaryEntry<vector_u16>>,
    ) {
        while !__Cr_op_eq_T_T_1f82b::<DictionaryEntry<vector_u16>>(first, last) {
            Self::emplace_DictionaryEntry_vector_u16_ref_0(this, first.op_deref());
            __wrap_iter::<*const DictionaryEntry<vector_u16>>::__Cr_op_inc_9f5ff(&raw mut first);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_DictionaryEntry_vector_u16(
        this: *mut Self,
        key: *const DictionaryEntry<vector_u16>,
    ) -> pair_601e {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_DictionaryEntry_vector_u16(this, key)
        } else {
            Self::find_or_prepare_insert_large_DictionaryEntry_vector_u16_ref(this, key)
        }
    }

    #[inline]
    pub unsafe fn container_internal_transfer_n_slots_fn_void_ptr_void_ptr_void_ptr_usize_f3f9b(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<DictionaryEntry<vector_u16>>(src);
        let mut dst_slot = Self::to_slot::<DictionaryEntry<vector_u16>>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::container_internal_transfer_T_T_2667b(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_8635e(
        set: *mut rt::c_void,
        slot: *mut rt::c_void,
    ) {
        let h = set as *mut Self;
        Self::destroy(h, Self::to_slot::<DictionaryEntry<vector_u16>>(slot));
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_e128f(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<DictionaryEntry<vector_u16>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<DictionaryEntry<vector_u16>>(set, new_capacity);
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
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::container_internal_hash_of_T_const_4b563(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::container_internal_transfer_T_T_2667b(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetDtorPolicy_77d97() -> *const DtorPolicy { DtorPolicy::GetRef_6eb0() }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_1c28d() -> *const PolicyFunctions {
        raw_hash_set_ea0c_GetPolicyFunctions_value.p()
    }
}

impl container_internal_raw_hash_set_60269<FlatHashSetPolicy<u8>> {
    #[inline]
    pub unsafe fn container_internal_dtor_b8e9a(this: *mut Self) {
        Self::container_internal_destructor_impl_474f3(this);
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
    ///
    #[inline]
    pub unsafe fn insert_i8_0(
        this: *mut Self,
        value: *const i8,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u8_iterator, bool> {
        Self::emplace_i8_ref_0(this, value)
    }

    /// This overload kicks in when the argument is an rvalue of init_type. Its
    /// purpose is to handle brace-init-list arguments.
    ///
    ///   flat_hash_map<std::string, int> s;
    ///   s.insert({"abc", 42});
    #[inline]
    pub unsafe fn insert(this: *mut Self, mut value: u8) -> pair<raw_hash_set_FlatHashSetPolicy_u8_iterator, bool> {
        Self::emplace_u8_0(this, &raw mut value)
    }

    #[inline]
    pub unsafe fn emplace_i8_ref_0(
        this: *mut Self,
        args: *const i8,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u8_iterator, bool> {
        hash_policy_traits::<FlatHashSetPolicy<u8>>::apply_7214(
            &mut container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy<u8>> {
                s: this,
                _of: std::marker::PhantomData,
            },
            args,
        )
    }

    #[inline]
    pub unsafe fn emplace_u8_0(
        this: *mut Self,
        args: *mut u8,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u8_iterator, bool> {
        hash_policy_traits::<FlatHashSetPolicy<u8>>::apply_ba1a(
            &mut container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy<u8>> {
                s: this,
                _of: std::marker::PhantomData,
            },
            args,
        )
    }

    #[inline]
    pub unsafe fn construct_i8_ref(this: *mut Self, slot: *mut u8, args: i8) {
        let mut alloc_ = allocator::<u8>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<u8>>::construct_allocator_u8_i8_ref(&raw mut alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn container_internal_destructor_impl_474f3(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits::<FlatHashSetPolicy<u8>>::destroy_is_trivial::<true>()
                || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1_CommonFields_ref_DtorPolicy_ref_fn_1022(
            Self::common(this),
            Self::container_internal_GetDtorPolicy_b6c3d(),
            Self::container_internal_get_dealloc_backing_array_fn_13c0f(),
        );
    }

    #[inline(always)]
    pub unsafe fn equal_to_i8(this: *const Self, key: i8, slot: *mut u8) -> bool {
        hash_policy_traits::<FlatHashSetPolicy<u8>>::apply_008f(
            {
                let mut v_1 = rt::room!(EqualElement_i8_equal_to_u8);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<__Cr_equal_to_7c429<u8>>(this);
                v_1
            },
            common_policy_traits::<FlatHashSetPolicy<u8>>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn equal_to_u8(this: *const Self, key: u8, slot: *mut u8) -> bool {
        hash_policy_traits::<FlatHashSetPolicy<u8>>::apply_753d(
            &mut {
                let mut v_1 = rt::room!(EqualElement_u8_equal_to_u8);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<__Cr_equal_to_7c429<u8>>(this);
                v_1
            },
            common_policy_traits::<FlatHashSetPolicy<u8>>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_i8(this: *const Self, key: i8) -> usize {
        HashElement_Hash_u8_1_0::call_i8(
            &HashElement_Hash_u8_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash<u8>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_u8(this: *const Self, key: u8) -> usize {
        HashElement_Hash_u8_1_0::call_u8(
            &HashElement_Hash_u8_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash<u8>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_u8_ptr(this: *const Self, slot: *mut u8) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<u8>>::apply_2885(
            &mut HashElement_Hash_u8_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash<u8>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicy<u8>>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_i8(this: *mut Self, key: *const i8) -> pair<*mut u8, bool> {
        let mut slot = Self::single_slot::<u8>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::<*mut u8, bool>::__Cr_new_T_T_155_a811d(slot, true);
            }
            true
        } else if Self::equal_to_i8(this, *key, slot) {
            return pair::<*mut u8, bool>::__Cr_new_T_T_155_a811d(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKey_Hash_u8_i8_1_0 = {
            let mut v_1 = rt::room!(HashKey_Hash_u8_i8_1_0);
            _ = *Self::hash_ref::<Hash<u8>>(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot::<u8>(GrowSooTableToNextCapacityAndPrepareInsert::<1>(
            Self::common(this),
            Self::container_internal_GetPolicyFunctions_fe075(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_Hash_u8_i8_1_0::container_internal_GetHash_void_ptr_usize_978ff),
            force_sampling,
        ));
        pair::<*mut u8, bool>::__Cr_new_T_T_155_a811d(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_u8(this: *mut Self, key: *const u8) -> pair<*mut u8, bool> {
        let mut slot = Self::single_slot::<u8>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::<*mut u8, bool>::__Cr_new_T_T_155_a811d(slot, true);
            }
            true
        } else if Self::equal_to_u8(this, *key, slot) {
            return pair::<*mut u8, bool>::__Cr_new_T_T_155_a811d(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKey_Hash_u8_u8_1_0 = {
            let mut v_1 = rt::room!(HashKey_Hash_u8_u8_1_0);
            _ = *Self::hash_ref::<Hash<u8>>(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot::<u8>(GrowSooTableToNextCapacityAndPrepareInsert::<1>(
            Self::common(this),
            Self::container_internal_GetPolicyFunctions_fe075(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_Hash_u8_u8_1_0::container_internal_GetHash_void_ptr_usize_b260d),
            force_sampling,
        ));
        pair::<*mut u8, bool>::__Cr_new_T_T_155_a811d(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_i8(this: *mut Self, key: *const i8) -> pair<*mut u8, bool> {
        Self::find_or_prepare_insert_soo_i8(this, key)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_u8(this: *mut Self, key: *const u8) -> pair<*mut u8, bool> {
        Self::find_or_prepare_insert_soo_u8(this, key)
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_i8(this: *mut Self, key: i8) -> pair<*mut u8, bool> {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_i8(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<u8>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::equal_to_i8(this, key, slot) {
                        return pair::<*mut u8, bool>::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_fe075(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_u8_i8_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_u8_i8_1_0);
                            _ = *Self::hash_ref::<Hash<u8>>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_fe075(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::<*mut u8, bool>::__Cr_new_T_T_155_a811d(Self::to_slot::<u8>(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_u8(this: *mut Self, key: u8) -> pair<*mut u8, bool> {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_u8(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<u8>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::equal_to_u8(this, key, slot) {
                        return pair::<*mut u8, bool>::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_fe075(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_u8_u8_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_u8_u8_1_0);
                            _ = *Self::hash_ref::<Hash<u8>>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_fe075(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::<*mut u8, bool>::__Cr_new_T_T_155_a811d(Self::to_slot::<u8>(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_i8(this: *mut Self, key: *const i8) -> pair<*mut u8, bool> {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_i8(this, key)
        } else {
            Self::find_or_prepare_insert_large_i8(this, *key)
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_u8(this: *mut Self, key: *const u8) -> pair<*mut u8, bool> {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_u8(this, key)
        } else {
            Self::find_or_prepare_insert_large_u8(this, *key)
        }
    }

    #[inline]
    pub unsafe fn emplace_at_i8_ref(this: *mut Self, slot: *mut u8, args: i8) {
        Self::construct_i8_ref(this, slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_704d5(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<u8>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<u8>(set, new_capacity);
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
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_u8_ptr(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::container_internal_transfer_T_T_5d301(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_get_dealloc_backing_array_fn_13c0f()
    -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(DeallocateBackingArray_1_allocator_i8)
    }

    #[inline]
    pub unsafe fn container_internal_GetDtorPolicy_b6c3d() -> *const DtorPolicy {
        DtorPolicy::GetTrivialDestructRef_1_1()
    }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_fe075() -> *const PolicyFunctions {
        raw_hash_set_FlatHashSetPolicy_u8_GetPolicyFunctions_value.p()
    }
}

impl container_internal_raw_hash_set_60269<FlatHashSetPolicy<u16>> {
    #[inline]
    pub unsafe fn container_internal_dtor_ac89c(this: *mut Self) {
        Self::container_internal_destructor_impl_af818(this);
    }

    #[inline]
    pub unsafe fn insert_u16(
        this: *mut Self,
        mut value: u16,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u16_iterator, bool> {
        Self::emplace_u16_0(this, &raw mut value)
    }

    #[inline]
    pub unsafe fn emplace_u16_0(
        this: *mut Self,
        args: *mut u16,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u16_iterator, bool> {
        hash_policy_traits::<FlatHashSetPolicy<u16>>::apply_99a1(
            &mut container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy<u16>> {
                s: this,
                _of: std::marker::PhantomData,
            },
            args,
        )
    }

    #[inline]
    pub unsafe fn container_internal_destructor_impl_af818(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits::<FlatHashSetPolicy<u16>>::destroy_is_trivial::<true>()
                || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1_CommonFields_ref_DtorPolicy_ref_fn_1022(
            Self::common(this),
            Self::container_internal_GetDtorPolicy_1f968(),
            Self::container_internal_get_dealloc_backing_array_fn_2fe94(),
        );
    }

    #[inline(always)]
    pub unsafe fn equal_to_u16(this: *const Self, key: u16, slot: *mut u16) -> bool {
        hash_policy_traits::<FlatHashSetPolicy<u16>>::apply_657f(
            &mut {
                let mut v_1 = rt::room!(EqualElement_u16_equal_to_u16);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<__Cr_equal_to_7c429<u16>>(this);
                v_1
            },
            common_policy_traits::<FlatHashSetPolicy<u16>>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_u16(this: *const Self, key: u16) -> usize {
        HashElement_Hash_u16_1_0::call_u16(
            &HashElement_Hash_u16_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash<u16>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_u16_ptr(this: *const Self, slot: *mut u16) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<u16>>::apply_d74f(
            &mut HashElement_Hash_u16_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash<u16>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicy<u16>>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_u16(this: *mut Self, key: *const u16) -> pair<*mut u16, bool> {
        let mut slot = Self::single_slot::<u16>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::<*mut u16, bool>::__Cr_new_T_T_155_a811d(slot, true);
            }
            true
        } else if Self::equal_to_u16(this, *key, slot) {
            return pair::<*mut u16, bool>::__Cr_new_T_T_155_a811d(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKey_Hash_u16_u16_1_0 = {
            let mut v_1 = rt::room!(HashKey_Hash_u16_u16_1_0);
            _ = *Self::hash_ref::<Hash<u16>>(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot::<u16>(GrowSooTableToNextCapacityAndPrepareInsert::<4>(
            Self::common(this),
            Self::container_internal_GetPolicyFunctions_bb120(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_Hash_u16_u16_1_0::container_internal_GetHash_void_ptr_usize_9a69f),
            force_sampling,
        ));
        pair::<*mut u16, bool>::__Cr_new_T_T_155_a811d(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_u16(this: *mut Self, key: *const u16) -> pair<*mut u16, bool> {
        Self::find_or_prepare_insert_soo_u16(this, key)
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_u16(this: *mut Self, key: u16) -> pair<*mut u16, bool> {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_u16(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<u16>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::equal_to_u16(this, key, slot) {
                        return pair::<*mut u16, bool>::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_bb120(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_u16_u16_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_u16_u16_1_0);
                            _ = *Self::hash_ref::<Hash<u16>>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_bb120(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::<*mut u16, bool>::__Cr_new_T_T_155_a811d(Self::to_slot::<u16>(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_u16(this: *mut Self, key: *const u16) -> pair<*mut u16, bool> {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_u16(this, key)
        } else {
            Self::find_or_prepare_insert_large_u16(this, *key)
        }
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_e1839(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<u16>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<u16>(set, new_capacity);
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
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_u16_ptr(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::container_internal_transfer_T_T_5d301(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_get_dealloc_backing_array_fn_2fe94()
    -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(DeallocateBackingArray_2_allocator_i8)
    }

    #[inline]
    pub unsafe fn container_internal_GetDtorPolicy_1f968() -> *const DtorPolicy {
        DtorPolicy::GetTrivialDestructRef_2_2()
    }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_bb120() -> *const PolicyFunctions {
        raw_hash_set_FlatHashSetPolicy_u16_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn container_internal_clear_21112(this: *mut Self) {
        Clear_0(
            Self::common(this),
            Self::container_internal_GetAllocPolicy_66427(),
            Self::container_internal_get_destroy_slot_fn_edd01(),
        );
    }

    #[inline]
    pub unsafe fn emplace_State_ptr_ref_i32_0(
        this: *mut Self,
        args: *mut *mut DFA_State,
        args_2: *mut i32,
    ) -> pair<raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator, bool> {
        hash_policy_traits_FlatHashMapPolicy_State_ptr_i32::apply_b0b9(
            &mut raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable {
                s: this,
                _of: std::marker::PhantomData,
            },
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_State_ptr(this: *mut Self, key: *const *mut DFA_State) -> pair_1434 {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot::<map_slot_type<*mut DFA_State, i32>>(this);
            if Self::container_internal_equal_to_T_T_const_3790_5bf5b(this, *key, a_2) {
                return pair_1434::__Cr_new_T_T_155_a811d(
                    Self::single_slot::<map_slot_type<*mut DFA_State, i32>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKey_Hash_State_ptr_1_0 = {
            let mut v_3 = rt::room!(HashKey_Hash_State_ptr_1_0);
            _ = *Self::hash_ref::<HashEq_Hash<*mut DFA_State>>(this);
            v_3.key = *key;
            v_3
        };
        pair_1434::__Cr_new_T_T_155_a811d(
            Self::to_slot::<map_slot_type<*mut DFA_State, i32>>(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::container_internal_GetPolicyFunctions_f31a5(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_Hash_State_ptr_1_0::container_internal_GetHash_void_ptr_usize_ca2b6),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_State_ptr(this: *mut Self, key: *mut DFA_State) -> pair_1434 {
        Self::prefetch_heap_block(this);
        let hash = Self::container_internal_hash_of_T_const_3796_c4c1b::<DFA_State, *mut DFA_State>(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<map_slot_type<*mut DFA_State, i32>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::container_internal_equal_to_T_T_const_3790_5bf5b(this, key, slot) {
                        return pair_1434::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_f31a5(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_State_ptr_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_State_ptr_1_0);
                            _ = *Self::hash_ref::<HashEq_Hash<*mut DFA_State>>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_f31a5(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_1434::__Cr_new_T_T_155_a811d(
                    Self::to_slot::<map_slot_type<*mut DFA_State, i32>>(slot),
                    true,
                );
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_State_ptr(this: *mut Self, key: *const *mut DFA_State) -> pair_1434 {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_State_ptr(this, key)
        } else {
            Self::find_or_prepare_insert_large_State_ptr(this, *key)
        }
    }

    #[inline]
    pub unsafe fn container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_18762(
        set: *mut rt::c_void,
        slot: *mut rt::c_void,
    ) {
    }

    #[inline]
    pub unsafe fn container_internal_get_destroy_slot_fn_edd01() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)>
    {
        if common_policy_traits_FlatHashMapPolicy_State_ptr_i32::destroy_is_trivial::<true>() {
            None
        } else {
            Some(Self::container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_18762)
        }
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_0a106(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<*mut DFA_State, i32>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*mut DFA_State, i32>>(set, new_capacity);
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
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::container_internal_hash_of_T_const_3fc6f(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::container_internal_transfer_T_T_8fc0f(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_f31a5() -> *const PolicyFunctions {
        raw_hash_set_FlatHashMapPolicy_State_ptr_i32_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn container_internal_clear_b8cdc(this: *mut Self) {
        Clear_0(
            Self::common(this),
            Self::container_internal_GetAllocPolicy_66427(),
            Self::container_internal_get_destroy_slot_fn_bfdd2(),
        );
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_or_prepare_insert_small_usize_usize_ref_3943_aa341(
        this: *mut Self,
        key: *const usize,
    ) -> pair_map_slot_type_usize_i32_ptr_bool {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot::<map_slot_type<usize, i32>>(this);
            if Self::equal_to_usize_ref(this, *key, a_2) {
                return pair_map_slot_type_usize_i32_ptr_bool::__Cr_new_T_T_155_a811d(
                    Self::single_slot::<map_slot_type<usize, i32>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKey_Hash_usize_usize_1_0 = {
            let mut v_3 = rt::room!(HashKey_Hash_usize_usize_1_0);
            _ = *Self::hash_ref::<Hash<usize>>(this);
            v_3.key = *key;
            v_3
        };
        pair_map_slot_type_usize_i32_ptr_bool::__Cr_new_T_T_155_a811d(
            Self::to_slot::<map_slot_type<usize, i32>>(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::container_internal_GetPolicyFunctions_c8e2a(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_Hash_usize_usize_1_0::container_internal_GetHash_void_ptr_usize_b275e),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_large_usize_usize_3960_dc7f2(
        this: *mut Self,
        key: usize,
    ) -> pair_map_slot_type_usize_i32_ptr_bool {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_usize_ref(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<map_slot_type<usize, i32>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::equal_to_usize_ref(this, key, slot) {
                        return pair_map_slot_type_usize_i32_ptr_bool::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_c8e2a(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_5c92(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_usize_usize_1_0);
                            _ = *Self::hash_ref::<Hash<usize>>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_c8e2a(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_map_slot_type_usize_i32_ptr_bool::__Cr_new_T_T_155_a811d(
                    Self::to_slot::<map_slot_type<usize, i32>>(slot),
                    true,
                );
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_usize_usize_ref_4048_32f95(
        this: *mut Self,
        key: *const usize,
    ) -> pair_map_slot_type_usize_i32_ptr_bool {
        if Self::is_small(this) {
            Self::container_internal_find_or_prepare_insert_small_usize_usize_ref_3943_aa341(this, key)
        } else {
            Self::container_internal_find_or_prepare_insert_large_usize_usize_3960_dc7f2(this, *key)
        }
    }

    #[inline]
    pub unsafe fn container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_a626f(
        set: *mut rt::c_void,
        slot: *mut rt::c_void,
    ) {
    }

    #[inline]
    pub unsafe fn container_internal_get_destroy_slot_fn_bfdd2() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)>
    {
        if common_policy_traits_FlatHashMapPolicy_usize_i32::destroy_is_trivial::<true>() {
            None
        } else {
            Some(Self::container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_a626f)
        }
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_5c613(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<usize, i32>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<usize, i32>>(set, new_capacity);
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
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::container_internal_hash_of_T_const_7e8ed(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::container_internal_transfer_T_T_8fc0f(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_c8e2a() -> *const PolicyFunctions {
        raw_hash_set_FlatHashMapPolicy_usize_i32_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_3b56 {
    #[inline]
    pub unsafe fn container_internal_clear_32d85(this: *mut Self) {
        Clear_1(
            Self::common(this),
            Self::container_internal_GetAllocPolicy_887ba(),
            Self::container_internal_get_destroy_slot_fn_ef0e4(),
        );
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, mut value: *mut DFA_State) -> pair<raw_hash_set_3b56_iterator, bool> {
        Self::emplace_State_ptr_0(this, &raw mut value)
    }

    #[inline]
    pub unsafe fn emplace_State_ptr_0(
        this: *mut Self,
        args: *mut *mut DFA_State,
    ) -> pair<raw_hash_set_3b56_iterator, bool> {
        hash_policy_traits::<FlatHashSetPolicy<*mut DFA_State>>::apply_9c8b(
            &mut raw_hash_set_3b56_EmplaceDecomposable { s: this, _of: std::marker::PhantomData },
            args,
        )
    }

    #[inline]
    pub unsafe fn find_State_ptr(this: *mut Self, key: *const *mut DFA_State) -> raw_hash_set_3b56_iterator {
        if Self::is_small(this) {
            return Self::find_small_State_ptr(this, key);
        }
        Self::find_large_State_ptr(this, *key)
    }

    #[inline(always)]
    pub unsafe fn find_small_State_ptr(this: *mut Self, key: *const *mut DFA_State) -> raw_hash_set_3b56_iterator {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot::<*mut DFA_State>(this);
                Self::equal_to_State_ptr(this, *key, a_2)
            }
        {
            Self::end::<*mut DFA_State>(this)
        } else {
            Self::single_iterator::<*mut DFA_State>(this)
        }
    }

    #[inline]
    pub unsafe fn find_large_State_ptr(this: *mut Self, key: *mut DFA_State) -> raw_hash_set_3b56_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_State_ptr(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<*mut DFA_State>(this, cap);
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
                    if Self::equal_to_State_ptr(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<*mut DFA_State>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end::<*mut DFA_State>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn equal_to_State_ptr(this: *const Self, key: *mut DFA_State, slot: *mut *mut DFA_State) -> bool {
        hash_policy_traits::<FlatHashSetPolicy<*mut DFA_State>>::apply_251c(
            {
                let mut v_1 = rt::room!(EqualElement<*mut DFA_State, DFA_StateEqual>);
                v_1.rhs = key;
                _ = *Self::eq_ref_const(this);
                v_1
            },
            common_policy_traits::<FlatHashSetPolicy<*mut DFA_State>>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_State_ptr(this: *const Self, key: *mut DFA_State) -> usize {
        HashElement_StateHash_0_8::call_State_ptr(
            &HashElement_StateHash_0_8::container_internal_new_T_usize_42673(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut *mut DFA_State) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<*mut DFA_State>>::apply_36f7(
            &mut HashElement_StateHash_0_8::container_internal_new_T_usize_42673(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicy<*mut DFA_State>>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_State_ptr(
        this: *mut Self,
        key: *const *mut DFA_State,
    ) -> pair<*mut *mut DFA_State, bool> {
        let mut slot = Self::single_slot::<*mut DFA_State>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::<*mut *mut DFA_State, bool>::__Cr_new_T_T_155_a811d(slot, true);
            }
            true
        } else if Self::equal_to_State_ptr(this, *key, slot) {
            return pair::<*mut *mut DFA_State, bool>::__Cr_new_T_T_155_a811d(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKey_StateHash_State_ptr_0_8 = {
            let mut v_1 = rt::room!(HashKey_StateHash_State_ptr_0_8);
            _ = *Self::hash_ref(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot::<*mut DFA_State>(GrowSooTableToNextCapacityAndPrepareInsert::<8>(
            Self::common(this),
            Self::container_internal_GetPolicyFunctions_d96fe(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_StateHash_State_ptr_0_8::container_internal_GetHash_void_ptr_usize_73547),
            force_sampling,
        ));
        pair::<*mut *mut DFA_State, bool>::__Cr_new_T_T_155_a811d(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_State_ptr(
        this: *mut Self,
        key: *const *mut DFA_State,
    ) -> pair<*mut *mut DFA_State, bool> {
        Self::find_or_prepare_insert_soo_State_ptr(this, key)
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_State_ptr(
        this: *mut Self,
        key: *mut DFA_State,
    ) -> pair<*mut *mut DFA_State, bool> {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_State_ptr(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<*mut DFA_State>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::equal_to_State_ptr(this, key, slot) {
                        return pair::<*mut *mut DFA_State, bool>::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_d96fe(),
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
                        Self::container_internal_GetPolicyFunctions_d96fe(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::<*mut *mut DFA_State, bool>::__Cr_new_T_T_155_a811d(
                    Self::to_slot::<*mut DFA_State>(slot),
                    true,
                );
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_State_ptr(
        this: *mut Self,
        key: *const *mut DFA_State,
    ) -> pair<*mut *mut DFA_State, bool> {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_State_ptr(this, key)
        } else {
            Self::find_or_prepare_insert_large_State_ptr(this, *key)
        }
    }

    #[inline]
    pub unsafe fn container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_27380(
        set: *mut rt::c_void,
        slot: *mut rt::c_void,
    ) {
    }

    #[inline]
    pub unsafe fn container_internal_get_destroy_slot_fn_ef0e4() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)>
    {
        if common_policy_traits::<FlatHashSetPolicy<*mut DFA_State>>::destroy_is_trivial::<true>() {
            None
        } else {
            Some(Self::container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_27380)
        }
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_68635(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<*mut DFA_State>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*mut DFA_State>(set, new_capacity);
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
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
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
                    let new_slot = new_slots.add(new_index);
                    Self::container_internal_transfer_T_T_f3779(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetAllocPolicy_887ba() -> *const AllocPolicy {
        AllocPolicy::GetNormalRef_8_8_8_8()
    }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_d96fe() -> *const PolicyFunctions {
        raw_hash_set_3b56_GetPolicyFunctions_value.p()
    }
}

impl container_internal_raw_hash_set_60269<FlatHashSetPolicy<u32>> {
    #[inline]
    pub unsafe fn insert_i32_0(
        this: *mut Self,
        value: *const i32,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u32_iterator, bool> {
        Self::emplace_i32_ref_0(this, value)
    }

    #[inline]
    pub unsafe fn insert_u32(
        this: *mut Self,
        mut value: u32,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u32_iterator, bool> {
        Self::emplace_u32_0(this, &raw mut value)
    }

    #[inline]
    pub unsafe fn emplace_i32_ref_0(
        this: *mut Self,
        args: *const i32,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u32_iterator, bool> {
        hash_policy_traits::<FlatHashSetPolicy<u32>>::apply_5f1b(
            &mut container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy<u32>> {
                s: this,
                _of: std::marker::PhantomData,
            },
            args,
        )
    }

    #[inline]
    pub unsafe fn emplace_u32_0(
        this: *mut Self,
        args: *mut u32,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u32_iterator, bool> {
        hash_policy_traits::<FlatHashSetPolicy<u32>>::apply_fa0f(
            &mut container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy<u32>> {
                s: this,
                _of: std::marker::PhantomData,
            },
            args,
        )
    }

    #[inline]
    pub unsafe fn construct_i32_ref(this: *mut Self, slot: *mut u32, args: i32) {
        let mut alloc_ = allocator::<u32>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<u32>>::construct_allocator_u32_i32_ref(&raw mut alloc_, slot, args);
    }

    #[inline(always)]
    pub unsafe fn equal_to_i32_u32_ptr(this: *const Self, key: i32, slot: *mut u32) -> bool {
        hash_policy_traits::<FlatHashSetPolicy<u32>>::apply_ef6a(
            {
                let mut v_1 = rt::room!(EqualElement_i32_equal_to_u32);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<__Cr_equal_to_7c429<u32>>(this);
                v_1
            },
            common_policy_traits::<FlatHashSetPolicy<u32>>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn equal_to_u32(this: *const Self, key: u32, slot: *mut u32) -> bool {
        hash_policy_traits::<FlatHashSetPolicy<u32>>::apply_d260(
            &mut {
                let mut v_1 = rt::room!(EqualElement_u32_equal_to_u32);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<__Cr_equal_to_7c429<u32>>(this);
                v_1
            },
            common_policy_traits::<FlatHashSetPolicy<u32>>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_i32(this: *const Self, key: i32) -> usize {
        HashElement_Hash_u32_1_0::container_internal_call_i32_i32_ref_const_580_e4da8(
            &HashElement_Hash_u32_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash<u32>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_u32_ptr(this: *const Self, slot: *mut u32) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<u32>>::apply_f9d3(
            &mut HashElement_Hash_u32_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash<u32>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicy<u32>>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_or_prepare_insert_soo_i32_i32_ref_3914_9e8d2(
        this: *mut Self,
        key: *const i32,
    ) -> pair<*mut u32, bool> {
        let mut slot = Self::single_slot::<u32>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::<*mut u32, bool>::__Cr_new_T_T_155_a811d(slot, true);
            }
            true
        } else if Self::equal_to_i32_u32_ptr(this, *key, slot) {
            return pair::<*mut u32, bool>::__Cr_new_T_T_155_a811d(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKey_Hash_u32_i32_1_0 = {
            let mut v_1 = rt::room!(HashKey_Hash_u32_i32_1_0);
            _ = *Self::hash_ref::<Hash<u32>>(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot::<u32>(GrowSooTableToNextCapacityAndPrepareInsert::<8>(
            Self::common(this),
            Self::container_internal_GetPolicyFunctions_b4640(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_Hash_u32_i32_1_0::container_internal_GetHash_void_ptr_usize_a7f72),
            force_sampling,
        ));
        pair::<*mut u32, bool>::__Cr_new_T_T_155_a811d(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_u32(this: *mut Self, key: *const u32) -> pair<*mut u32, bool> {
        let mut slot = Self::single_slot::<u32>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::<*mut u32, bool>::__Cr_new_T_T_155_a811d(slot, true);
            }
            true
        } else if Self::equal_to_u32(this, *key, slot) {
            return pair::<*mut u32, bool>::__Cr_new_T_T_155_a811d(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKey_Hash_u32_u32_1_0 = {
            let mut v_1 = rt::room!(HashKey_Hash_u32_u32_1_0);
            _ = *Self::hash_ref::<Hash<u32>>(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot::<u32>(GrowSooTableToNextCapacityAndPrepareInsert::<8>(
            Self::common(this),
            Self::container_internal_GetPolicyFunctions_b4640(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_Hash_u32_u32_1_0::container_internal_GetHash_void_ptr_usize_7e9c8),
            force_sampling,
        ));
        pair::<*mut u32, bool>::__Cr_new_T_T_155_a811d(slot, true)
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_or_prepare_insert_small_i32_i32_ref_3943_5256c(
        this: *mut Self,
        key: *const i32,
    ) -> pair<*mut u32, bool> {
        Self::container_internal_find_or_prepare_insert_soo_i32_i32_ref_3914_9e8d2(this, key)
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_or_prepare_insert_small_u32_u32_ref_3943_e953e(
        this: *mut Self,
        key: *const u32,
    ) -> pair<*mut u32, bool> {
        Self::find_or_prepare_insert_soo_u32(this, key)
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_large_i32_i32_3960_fe7bf(
        this: *mut Self,
        key: i32,
    ) -> pair<*mut u32, bool> {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_i32(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<u32>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::equal_to_i32_u32_ptr(this, key, slot) {
                        return pair::<*mut u32, bool>::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_b4640(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_u32_i32_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_u32_i32_1_0);
                            _ = *Self::hash_ref::<Hash<u32>>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_b4640(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::<*mut u32, bool>::__Cr_new_T_T_155_a811d(Self::to_slot::<u32>(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_large_u32_u32_3960_e1c0d(
        this: *mut Self,
        key: u32,
    ) -> pair<*mut u32, bool> {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_u32_ref(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<u32>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::equal_to_u32(this, key, slot) {
                        return pair::<*mut u32, bool>::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_b4640(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_u32_u32_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_u32_u32_1_0);
                            _ = *Self::hash_ref::<Hash<u32>>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_b4640(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::<*mut u32, bool>::__Cr_new_T_T_155_a811d(Self::to_slot::<u32>(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_i32_i32_ref_4048_462a4(
        this: *mut Self,
        key: *const i32,
    ) -> pair<*mut u32, bool> {
        if Self::is_small(this) {
            Self::container_internal_find_or_prepare_insert_small_i32_i32_ref_3943_5256c(this, key)
        } else {
            Self::container_internal_find_or_prepare_insert_large_i32_i32_3960_fe7bf(this, *key)
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_u32_u32_ref_4048_99106(
        this: *mut Self,
        key: *const u32,
    ) -> pair<*mut u32, bool> {
        if Self::is_small(this) {
            Self::container_internal_find_or_prepare_insert_small_u32_u32_ref_3943_e953e(this, key)
        } else {
            Self::container_internal_find_or_prepare_insert_large_u32_u32_3960_e1c0d(this, *key)
        }
    }

    #[inline]
    pub unsafe fn emplace_at_i32_ref(this: *mut Self, slot: *mut u32, args: i32) {
        Self::construct_i32_ref(this, slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_26873(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<u32>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<u32>(set, new_capacity);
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
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_u32_ptr(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::container_internal_transfer_T_T_5d301(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_b4640() -> *const PolicyFunctions {
        raw_hash_set_FlatHashSetPolicy_u32_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_dc7d {
    #[inline]
    pub unsafe fn emplace_Prefilter_ptr_ref_0(
        this: *mut Self,
        args: *mut *mut Prefilter,
    ) -> pair<raw_hash_set_dc7d_iterator, bool> {
        hash_policy_traits::<FlatHashSetPolicy<*mut Prefilter>>::apply_d284(
            &mut raw_hash_set_dc7d_EmplaceDecomposable { s: this, _of: std::marker::PhantomData },
            args,
        )
    }

    #[inline]
    pub unsafe fn find_Prefilter_ptr(this: *mut Self, key: *const *mut Prefilter) -> raw_hash_set_dc7d_iterator {
        if Self::is_small(this) {
            return Self::find_small_Prefilter_ptr(this, key);
        }
        Self::find_large_Prefilter_ptr(this, *key)
    }

    #[inline(always)]
    pub unsafe fn find_small_Prefilter_ptr(this: *mut Self, key: *const *mut Prefilter) -> raw_hash_set_dc7d_iterator {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot::<*mut Prefilter>(this);
                Self::equal_to_Prefilter_ptr(this, *key, a_2)
            }
        {
            Self::end::<*mut Prefilter>(this)
        } else {
            Self::single_iterator::<*mut Prefilter>(this)
        }
    }

    #[inline]
    pub unsafe fn find_large_Prefilter_ptr(this: *mut Self, key: *mut Prefilter) -> raw_hash_set_dc7d_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_Prefilter_ptr(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<*mut Prefilter>(this, cap);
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
                    if Self::equal_to_Prefilter_ptr(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<*mut Prefilter>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end::<*mut Prefilter>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn equal_to_Prefilter_ptr(this: *const Self, key: *mut Prefilter, slot: *mut *mut Prefilter) -> bool {
        hash_policy_traits::<FlatHashSetPolicy<*mut Prefilter>>::apply_e9f2(
            {
                let mut v_1 = rt::room!(EqualElement<*mut Prefilter, PrefilterTree_PrefilterEqual>);
                v_1.rhs = key;
                _ = *Self::eq_ref_const(this);
                v_1
            },
            common_policy_traits::<FlatHashSetPolicy<*mut Prefilter>>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_Prefilter_ptr(this: *const Self, key: *mut Prefilter) -> usize {
        HashElement_PrefilterHash_0_8::call_Prefilter_ptr(
            &HashElement_PrefilterHash_0_8::container_internal_new_T_usize_42673(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_Prefilter_ptr_ptr(this: *const Self, slot: *mut *mut Prefilter) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<*mut Prefilter>>::apply_422c(
            &mut HashElement_PrefilterHash_0_8::container_internal_new_T_usize_42673(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicy<*mut Prefilter>>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_Prefilter_ptr(
        this: *mut Self,
        key: *const *mut Prefilter,
    ) -> pair<*mut *mut Prefilter, bool> {
        let mut slot = Self::single_slot::<*mut Prefilter>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::<*mut *mut Prefilter, bool>::__Cr_new_T_T_155_a811d(slot, true);
            }
            true
        } else if Self::equal_to_Prefilter_ptr(this, *key, slot) {
            return pair::<*mut *mut Prefilter, bool>::__Cr_new_T_T_155_a811d(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKey_PrefilterHash_Prefilter_ptr_0_8 = {
            let mut v_1 = rt::room!(HashKey_PrefilterHash_Prefilter_ptr_0_8);
            _ = *Self::hash_ref(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot::<*mut Prefilter>(GrowSooTableToNextCapacityAndPrepareInsert::<8>(
            Self::common(this),
            Self::container_internal_GetPolicyFunctions_a6024(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_PrefilterHash_Prefilter_ptr_0_8::container_internal_GetHash_void_ptr_usize_5106b),
            force_sampling,
        ));
        pair::<*mut *mut Prefilter, bool>::__Cr_new_T_T_155_a811d(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_Prefilter_ptr(
        this: *mut Self,
        key: *const *mut Prefilter,
    ) -> pair<*mut *mut Prefilter, bool> {
        Self::find_or_prepare_insert_soo_Prefilter_ptr(this, key)
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_Prefilter_ptr(
        this: *mut Self,
        key: *mut Prefilter,
    ) -> pair<*mut *mut Prefilter, bool> {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_Prefilter_ptr(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<*mut Prefilter>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::equal_to_Prefilter_ptr(this, key, slot) {
                        return pair::<*mut *mut Prefilter, bool>::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_a6024(),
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
                        Self::container_internal_GetPolicyFunctions_a6024(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::<*mut *mut Prefilter, bool>::__Cr_new_T_T_155_a811d(
                    Self::to_slot::<*mut Prefilter>(slot),
                    true,
                );
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_Prefilter_ptr(
        this: *mut Self,
        key: *const *mut Prefilter,
    ) -> pair<*mut *mut Prefilter, bool> {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_Prefilter_ptr(this, key)
        } else {
            Self::find_or_prepare_insert_large_Prefilter_ptr(this, *key)
        }
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_e24ac(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<*mut Prefilter>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*mut Prefilter>(set, new_capacity);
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
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_Prefilter_ptr_ptr(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::container_internal_transfer_T_T_f3779(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_a6024() -> *const PolicyFunctions {
        raw_hash_set_dc7d_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32 {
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
    pub unsafe fn erase_Regexp_ptr(this: *mut Self, key: *const *mut Regexp) -> usize {
        let it = Self::container_internal_find_T_3509_5921d(this, key);
        if it.unchecked_equals(Self::end::<map_slot_type<*mut Regexp, i32>>(this)) {
            return 0;
        }
        Self::container_internal_erase_iterator_9df0f::<map_slot_type<*mut Regexp, i32>>(this, it);
        1
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_Regexp_ptr(this: *mut Self, key: *const *mut Regexp) -> pair_f535 {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot::<map_slot_type<*mut Regexp, i32>>(this);
            if Self::container_internal_equal_to_T_T_const_3790_5bf5b(this, *key, a_2) {
                return pair_f535::__Cr_new_T_T_155_a811d(
                    Self::single_slot::<map_slot_type<*mut Regexp, i32>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKey_Hash_Regexp_ptr_1_0 = {
            let mut v_3 = rt::room!(HashKey_Hash_Regexp_ptr_1_0);
            _ = *Self::hash_ref::<HashEq_Hash<*mut Regexp>>(this);
            v_3.key = *key;
            v_3
        };
        pair_f535::__Cr_new_T_T_155_a811d(
            Self::to_slot::<map_slot_type<*mut Regexp, i32>>(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::container_internal_GetPolicyFunctions_30155(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_Hash_Regexp_ptr_1_0::container_internal_GetHash_void_ptr_usize_6092a),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_Regexp_ptr(this: *mut Self, key: *mut Regexp) -> pair_f535 {
        Self::prefetch_heap_block(this);
        let hash = Self::container_internal_hash_of_T_const_3796_c4c1b::<Regexp, *mut Regexp>(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<map_slot_type<*mut Regexp, i32>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::container_internal_equal_to_T_T_const_3790_5bf5b(this, key, slot) {
                        return pair_f535::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_30155(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_Regexp_ptr_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_Regexp_ptr_1_0);
                            _ = *Self::hash_ref::<HashEq_Hash<*mut Regexp>>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_30155(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_f535::__Cr_new_T_T_155_a811d(Self::to_slot::<map_slot_type<*mut Regexp, i32>>(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_Regexp_ptr(this: *mut Self, key: *const *mut Regexp) -> pair_f535 {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_Regexp_ptr(this, key)
        } else {
            Self::find_or_prepare_insert_large_Regexp_ptr(this, *key)
        }
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_543aa(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<*mut Regexp, i32>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*mut Regexp, i32>>(set, new_capacity);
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
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::container_internal_hash_of_T_const_3fc6f(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::container_internal_transfer_T_T_8fc0f(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_30155() -> *const PolicyFunctions {
        raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_GetPolicyFunctions_value.p()
    }
}

impl container_internal_raw_hash_set_60269<FlatHashMapPolicy_FastTypeIdType_fn> {
    #[inline]
    pub unsafe fn find_FastTypeIdType(
        this: *mut Self,
        key: *const FastTypeIdType,
    ) -> container_internal_raw_hash_set_iterator_4711d<
        FlatHashMapPolicy_FastTypeIdType_fn,
        map_slot_type_FastTypeIdType_fn,
    > {
        if Self::is_small(this) {
            return Self::find_small_FastTypeIdType(this, key);
        }
        Self::find_large_FastTypeIdType(this, *key)
    }

    #[inline]
    pub unsafe fn find_FastTypeIdType_const(
        this: *const Self,
        key: *const FastTypeIdType,
    ) -> container_internal_raw_hash_set_const_iterator_3b3d9<
        FlatHashMapPolicy_FastTypeIdType_fn,
        map_slot_type_FastTypeIdType_fn,
    > {
        container_internal_raw_hash_set_const_iterator_3b3d9::<
            FlatHashMapPolicy_FastTypeIdType_fn,
            map_slot_type_FastTypeIdType_fn,
        >::new(Self::find_FastTypeIdType(this as *mut Self, key))
    }

    #[inline(always)]
    pub unsafe fn find_small_FastTypeIdType(
        this: *mut Self,
        key: *const FastTypeIdType,
    ) -> container_internal_raw_hash_set_iterator_4711d<
        FlatHashMapPolicy_FastTypeIdType_fn,
        map_slot_type_FastTypeIdType_fn,
    > {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot::<map_slot_type_FastTypeIdType_fn>(this);
                Self::equal_to_FastTypeIdType(this, *key, a_2)
            }
        {
            Self::end::<map_slot_type_FastTypeIdType_fn>(this)
        } else {
            Self::single_iterator::<map_slot_type_FastTypeIdType_fn>(this)
        }
    }

    #[inline]
    pub unsafe fn find_large_FastTypeIdType(
        this: *mut Self,
        key: FastTypeIdType,
    ) -> container_internal_raw_hash_set_iterator_4711d<
        FlatHashMapPolicy_FastTypeIdType_fn,
        map_slot_type_FastTypeIdType_fn,
    > {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_FastTypeIdType(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<map_slot_type_FastTypeIdType_fn>(this, cap);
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
                    if Self::equal_to_FastTypeIdType(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<map_slot_type_FastTypeIdType_fn>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end::<map_slot_type_FastTypeIdType_fn>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn equal_to_FastTypeIdType(
        this: *const Self,
        key: FastTypeIdType,
        slot: *mut map_slot_type_FastTypeIdType_fn,
    ) -> bool {
        hash_policy_traits::<FlatHashMapPolicy_FastTypeIdType_fn>::apply_0510(
            &mut {
                let mut v_1 = rt::room!(EqualElement_FastTypeIdType_9acc);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<__Cr_equal_to_7c429<FastTypeIdType>>(this);
                v_1
            },
            common_policy_traits::<FlatHashMapPolicy_FastTypeIdType_fn>::container_internal_element_T_85_aed8b(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_FastTypeIdType(this: *const Self, key: FastTypeIdType) -> usize {
        HashElement_Hash_FastTypeIdType_1_0::call_FastTypeIdType(
            &HashElement_Hash_FastTypeIdType_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash<FastTypeIdType>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_map_slot_type_FastTypeIdType_fn_ptr(
        this: *const Self,
        slot: *mut map_slot_type_FastTypeIdType_fn,
    ) -> usize {
        hash_policy_traits::<FlatHashMapPolicy_FastTypeIdType_fn>::apply_73de(
            &mut HashElement_Hash_FastTypeIdType_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash<FastTypeIdType>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashMapPolicy_FastTypeIdType_fn>::container_internal_element_T_85_aed8b(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_FastTypeIdType(
        this: *mut Self,
        key: *const FastTypeIdType,
    ) -> pair<*mut map_slot_type_FastTypeIdType_fn, bool> {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot::<map_slot_type_FastTypeIdType_fn>(this);
            if Self::equal_to_FastTypeIdType(this, *key, a_2) {
                return pair::<*mut map_slot_type_FastTypeIdType_fn, bool>::__Cr_new_T_T_155_a811d(
                    Self::single_slot::<map_slot_type_FastTypeIdType_fn>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKey_e643 = {
            let mut v_3 = rt::room!(HashKey_e643);
            _ = *Self::hash_ref::<Hash<FastTypeIdType>>(this);
            v_3.key = *key;
            v_3
        };
        pair::<*mut map_slot_type_FastTypeIdType_fn, bool>::__Cr_new_T_T_155_a811d(
            Self::to_slot::<map_slot_type_FastTypeIdType_fn>(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::container_internal_GetPolicyFunctions_d06a3(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_e643::container_internal_GetHash_void_ptr_usize_23919),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_FastTypeIdType(
        this: *mut Self,
        key: FastTypeIdType,
    ) -> pair<*mut map_slot_type_FastTypeIdType_fn, bool> {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_FastTypeIdType(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<map_slot_type_FastTypeIdType_fn>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::equal_to_FastTypeIdType(this, key, slot) {
                        return pair::<*mut map_slot_type_FastTypeIdType_fn, bool>::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_d06a3(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_f771(&mut {
                            let mut v_1 = rt::room!(HashKey_e643);
                            _ = *Self::hash_ref::<Hash<FastTypeIdType>>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_d06a3(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::<*mut map_slot_type_FastTypeIdType_fn, bool>::__Cr_new_T_T_155_a811d(
                    Self::to_slot::<map_slot_type_FastTypeIdType_fn>(slot),
                    true,
                );
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_FastTypeIdType(
        this: *mut Self,
        key: *const FastTypeIdType,
    ) -> pair<*mut map_slot_type_FastTypeIdType_fn, bool> {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_FastTypeIdType(this, key)
        } else {
            Self::find_or_prepare_insert_large_FastTypeIdType(this, *key)
        }
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_1f08b(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type_FastTypeIdType_fn>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type_FastTypeIdType_fn>(set, new_capacity);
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
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_map_slot_type_FastTypeIdType_fn_ptr(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::container_internal_transfer_T_T_8fc0f(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_d06a3() -> *const PolicyFunctions {
        raw_hash_set_2414_GetPolicyFunctions_value.p()
    }
}

impl container_internal_raw_hash_set_60269<FlatHashMapPolicy_string_pair_fn_fn> {
    #[inline]
    pub unsafe fn container_internal_find_string_string_ref_3509_4db2b(
        this: *mut Self,
        key: *const basic_string<i8>,
    ) -> container_internal_raw_hash_set_iterator_4711d<
        FlatHashMapPolicy_string_pair_fn_fn,
        map_slot_type_string_pair_fn_fn,
    > {
        if Self::is_small(this) {
            return Self::container_internal_find_small_string_string_ref_3669_7fa68(this, key);
        }
        Self::container_internal_find_large_string_view_string_view_3676_5c0a7(
            this,
            <basic_string<i8>>::to_string_view(key),
        )
    }

    #[inline]
    pub unsafe fn construct_91e6(
        this: *mut Self,
        slot: *mut map_slot_type_string_pair_fn_fn,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        args_4: *mut tuple_fn_ref_fn_ref,
    ) {
        let mut alloc_ = allocator::<pair_const_string_pair_fn_fn>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy_string_pair_fn_fn>::construct_5272(
            &raw mut alloc_,
            slot,
            args,
            args_3,
            args_4,
        );
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_small_string_string_ref_3669_7fa68(
        this: *mut Self,
        key: *const basic_string<i8>,
    ) -> container_internal_raw_hash_set_iterator_4711d<
        FlatHashMapPolicy_string_pair_fn_fn,
        map_slot_type_string_pair_fn_fn,
    > {
        if Self::empty_when_small(this)
            || !Self::equal_to_string_map_slot_type_string_pair_fn_fn_ptr(
                this,
                key,
                Self::single_slot::<map_slot_type_string_pair_fn_fn>(this),
            )
        {
            Self::end::<map_slot_type_string_pair_fn_fn>(this)
        } else {
            Self::single_iterator::<map_slot_type_string_pair_fn_fn>(this)
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_large_string_view_string_view_3676_5c0a7(
        this: *mut Self,
        key: basic_string_view<i8, char_traits_i8>,
    ) -> container_internal_raw_hash_set_iterator_4711d<
        FlatHashMapPolicy_string_pair_fn_fn,
        map_slot_type_string_pair_fn_fn,
    > {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_string_view_ref(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<map_slot_type_string_pair_fn_fn>(this, cap);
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
                    if Self::equal_to_string_view_ref(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<map_slot_type_string_pair_fn_fn>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end::<map_slot_type_string_pair_fn_fn>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn equal_to_string_map_slot_type_string_pair_fn_fn_ptr(
        this: *const Self,
        key: *const basic_string<i8>,
        slot: *mut map_slot_type_string_pair_fn_fn,
    ) -> bool {
        hash_policy_traits::<FlatHashMapPolicy_string_pair_fn_fn>::apply_abb3(
            &mut {
                let mut v_1 = rt::room!(EqualElement_string_StringEq);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<StringEq>(this);
                v_1
            },
            common_policy_traits::<FlatHashMapPolicy_string_pair_fn_fn>::container_internal_element_T_85_aed8b(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_or_prepare_insert_small_string_string_ref_3943_fa8ef(
        this: *mut Self,
        key: *const basic_string<i8>,
    ) -> pair<*mut map_slot_type_string_pair_fn_fn, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to_string_map_slot_type_string_pair_fn_fn_ptr(
                this,
                key,
                Self::single_slot::<map_slot_type_string_pair_fn_fn>(this),
            ) {
                return pair::<*mut map_slot_type_string_pair_fn_fn, bool>::__Cr_new_T_T_155_a811d(
                    Self::single_slot::<map_slot_type_string_pair_fn_fn>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKey_StringHash_string_1_0 = {
            let mut v_1 = rt::room!(HashKey_StringHash_string_1_0);
            _ = *Self::hash_ref::<StringHash>(this);
            v_1.key = key;
            v_1
        };
        pair::<*mut map_slot_type_string_pair_fn_fn, bool>::__Cr_new_T_T_155_a811d(
            Self::to_slot::<map_slot_type_string_pair_fn_fn>(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::container_internal_GetPolicyFunctions_2b80e(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_StringHash_string_1_0::container_internal_GetHash_void_ptr_usize_9a8a7),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_large_string_view_string_view_3960_03328(
        this: *mut Self,
        key: basic_string_view<i8, char_traits_i8>,
    ) -> pair<*mut map_slot_type_string_pair_fn_fn, bool> {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_string_view_ref(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<map_slot_type_string_pair_fn_fn>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::equal_to_string_view_ref(this, key, slot) {
                        return pair::<*mut map_slot_type_string_pair_fn_fn, bool>::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_2b80e(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_434d(&mut {
                            let mut v_1 = rt::room!(HashKey_StringHash_string_view_1_0);
                            _ = *Self::hash_ref::<StringHash>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_2b80e(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::<*mut map_slot_type_string_pair_fn_fn, bool>::__Cr_new_T_T_155_a811d(
                    Self::to_slot::<map_slot_type_string_pair_fn_fn>(slot),
                    true,
                );
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_string_string_ref_4048_053ba(
        this: *mut Self,
        key: *const basic_string<i8>,
    ) -> pair<*mut map_slot_type_string_pair_fn_fn, bool> {
        if Self::is_small(this) {
            Self::container_internal_find_or_prepare_insert_small_string_string_ref_3943_fa8ef(this, key)
        } else {
            Self::container_internal_find_or_prepare_insert_large_string_view_string_view_3960_03328(
                this,
                <basic_string<i8>>::to_string_view(key),
            )
        }
    }

    #[inline]
    pub unsafe fn emplace_at_5045(
        this: *mut Self,
        slot: *mut map_slot_type_string_pair_fn_fn,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        args_4: *mut tuple_fn_ref_fn_ref,
    ) {
        Self::construct_91e6(this, slot, args, args_3, args_4);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn container_internal_transfer_n_slots_fn_void_ptr_void_ptr_void_ptr_usize_284ff(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<map_slot_type_string_pair_fn_fn>(src);
        let mut dst_slot = Self::to_slot::<map_slot_type_string_pair_fn_fn>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::container_internal_transfer_T_T_318a5(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_0e563(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type_string_pair_fn_fn>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type_string_pair_fn_fn>(set, new_capacity);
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
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::container_internal_hash_of_T_const_894cd(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::container_internal_transfer_T_T_318a5(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_2b80e() -> *const PolicyFunctions {
        raw_hash_set_e872_GetPolicyFunctions_value.p()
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

    #[inline(always)]
    pub unsafe fn find_small_SnapshotScopeId(
        this: *mut Self,
        key: *const SnapshotScopeId,
    ) -> raw_hash_set_5a1e_iterator {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(this);
                Self::equal_to_SnapshotScopeId(this, *key, a_2)
            }
        {
            Self::end::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(this)
        } else {
            Self::single_iterator::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(this)
        }
    }

    #[inline]
    pub unsafe fn find_large_SnapshotScopeId(this: *mut Self, key: SnapshotScopeId) -> raw_hash_set_5a1e_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_SnapshotScopeId(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(this, cap);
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
                    if Self::equal_to_SnapshotScopeId(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.MaskEmpty().to_bool() {
                return Self::end::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn equal_to_SnapshotScopeId(
        this: *const Self,
        key: SnapshotScopeId,
        slot: *mut map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>,
    ) -> bool {
        hash_policy_traits_357f::apply_bdd3(
            &mut {
                let mut v_1 = rt::room!(EqualElement_SnapshotScopeId_b327);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<__Cr_equal_to_7c429<SnapshotScopeId>>(this);
                v_1
            },
            common_policy_traits_2cc3::container_internal_element_T_85_aed8b(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_SnapshotScopeId(this: *const Self, key: SnapshotScopeId) -> usize {
        HashElement_Hash_SnapshotScopeId_1_0::call_SnapshotScopeId(
            &HashElement_Hash_SnapshotScopeId_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash<SnapshotScopeId>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_map_slot_type_SnapshotScopeId_9cc0_ptr(
        this: *const Self,
        slot: *mut map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>,
    ) -> usize {
        hash_policy_traits_357f::apply_2f2a(
            &mut HashElement_Hash_SnapshotScopeId_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<Hash<SnapshotScopeId>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits_2cc3::container_internal_element_T_85_aed8b(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_SnapshotScopeId(
        this: *mut Self,
        key: *const SnapshotScopeId,
    ) -> pair_f942 {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(this);
            if Self::equal_to_SnapshotScopeId(this, *key, a_2) {
                return pair_f942::__Cr_new_T_T_155_a811d(
                    Self::single_slot::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKey_ef0b = {
            let mut v_3 = rt::room!(HashKey_ef0b);
            _ = *Self::hash_ref::<Hash<SnapshotScopeId>>(this);
            v_3.key = *key;
            v_3
        };
        pair_f942::__Cr_new_T_T_155_a811d(
            Self::to_slot::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::container_internal_GetPolicyFunctions_3ce8d(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_ef0b::container_internal_GetHash_void_ptr_usize_5f8db),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_SnapshotScopeId(this: *mut Self, key: SnapshotScopeId) -> pair_f942 {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_SnapshotScopeId(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::equal_to_SnapshotScopeId(this, key, slot) {
                        return pair_f942::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_3ce8d(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_f616(&mut {
                            let mut v_1 = rt::room!(HashKey_ef0b);
                            _ = *Self::hash_ref::<Hash<SnapshotScopeId>>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_3ce8d(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_f942::__Cr_new_T_T_155_a811d(
                    Self::to_slot::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(slot),
                    true,
                );
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_SnapshotScopeId(this: *mut Self, key: *const SnapshotScopeId) -> pair_f942 {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_SnapshotScopeId(this, key)
        } else {
            Self::find_or_prepare_insert_large_SnapshotScopeId(this, *key)
        }
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_f6dad(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots =
            Self::slot_array::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(set, new_capacity);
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
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_map_slot_type_SnapshotScopeId_9cc0_ptr(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::container_internal_transfer_T_T_8fc0f(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_3ce8d() -> *const PolicyFunctions {
        raw_hash_set_5a1e_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_State_ptr_State_ptr_ref_i32(
        this: *const Self,
        key: *const *mut DFA_State,
        args: *mut *mut DFA_State,
        args_3: *mut i32,
    ) -> pair<raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator, bool> {
        let res = raw_hash_set_FlatHashMapPolicy_State_ptr_i32::find_or_prepare_insert_State_ptr((*this).s, key);
        if res.second {
            raw_hash_set_FlatHashMapPolicy_State_ptr_i32::container_internal_emplace_at_T_T_T_4063_5a73b(
                (*this).s,
                res.first,
                args,
                args_3,
            );
        }
        pair::<raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_FlatHashMapPolicy_State_ptr_i32::non_iterable_iterator_at_slot::<
                map_slot_type<*mut DFA_State, i32>,
            >((*this).s, res.first),
            res.second,
        )
    }
}

impl container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy_DictionaryEntry_string> {
    #[inline]
    pub unsafe fn call_8eac(
        this: *const Self,
        key: *const DictionaryEntry<basic_string<i8>>,
        args: *const DictionaryEntry<basic_string<i8>>,
    ) -> pair<raw_hash_set_2a54_iterator, bool> {
        let res = container_internal_raw_hash_set_60269::<FlatHashSetPolicy_DictionaryEntry_string>::find_or_prepare_insert_DictionaryEntry_string((*this).s, key);
        if res.second {
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy_DictionaryEntry_string>::emplace_at_DictionaryEntry_string_ref((*this).s, res.first, args);
        }
        pair::<raw_hash_set_2a54_iterator, bool>::__Cr_new_T_T_155_a811d(container_internal_raw_hash_set_60269::<FlatHashSetPolicy_DictionaryEntry_string>::non_iterable_iterator_at_slot::<DictionaryEntry<basic_string<i8>>>((*this).s, res.first), res.second)
    }
}

impl raw_hash_set_9456_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_d2a3(
        this: *const Self,
        key: *const DictionaryEntry<vector_i32>,
        args: *const DictionaryEntry<vector_i32>,
    ) -> pair<raw_hash_set_9456_iterator, bool> {
        let res = raw_hash_set_9456::find_or_prepare_insert_DictionaryEntry_vector_i32((*this).s, key);
        if res.second {
            raw_hash_set_9456::container_internal_emplace_at_T_T_4063_4a321((*this).s, res.first, args);
        }
        pair::<raw_hash_set_9456_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_9456::non_iterable_iterator_at_slot::<DictionaryEntry<vector_i32>>((*this).s, res.first),
            res.second,
        )
    }
}

impl raw_hash_set_939e_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_442d(
        this: *const Self,
        key: *const DictionaryEntry<vector_JsType>,
        args: *const DictionaryEntry<vector_JsType>,
    ) -> pair<raw_hash_set_939e_iterator, bool> {
        let res = raw_hash_set_939e::find_or_prepare_insert_DictionaryEntry_vector_u8((*this).s, key);
        if res.second {
            raw_hash_set_939e::emplace_at_DictionaryEntry_vector_u8_ref((*this).s, res.first, args);
        }
        pair::<raw_hash_set_939e_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_939e::non_iterable_iterator_at_slot::<DictionaryEntry<vector_JsType>>((*this).s, res.first),
            res.second,
        )
    }
}

impl raw_hash_set_ea0c_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_e3df(
        this: *const Self,
        key: *const DictionaryEntry<vector_u16>,
        args: *const DictionaryEntry<vector_u16>,
    ) -> pair<raw_hash_set_ea0c_iterator, bool> {
        let res = raw_hash_set_ea0c::find_or_prepare_insert_DictionaryEntry_vector_u16((*this).s, key);
        if res.second {
            raw_hash_set_ea0c::container_internal_emplace_at_T_T_4063_4a321((*this).s, res.first, args);
        }
        pair::<raw_hash_set_ea0c_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_ea0c::non_iterable_iterator_at_slot::<DictionaryEntry<vector_u16>>((*this).s, res.first),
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
    ) -> pair<raw_hash_set_3b56_iterator, bool> {
        let res = raw_hash_set_3b56::find_or_prepare_insert_State_ptr((*this).s, key);
        if res.second {
            raw_hash_set_3b56::emplace_at((*this).s, res.first, *args);
        }
        pair::<raw_hash_set_3b56_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_3b56::non_iterable_iterator_at_slot::<*mut DFA_State>((*this).s, res.first),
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
    ) -> pair<raw_hash_set_dc7d_iterator, bool> {
        let res = raw_hash_set_dc7d::find_or_prepare_insert_Prefilter_ptr((*this).s, key);
        if res.second {
            raw_hash_set_dc7d::emplace_at((*this).s, res.first, *args);
        }
        pair::<raw_hash_set_dc7d_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_dc7d::non_iterable_iterator_at_slot::<*mut Prefilter>((*this).s, res.first),
            res.second,
        )
    }
}

impl raw_hash_set_FlatHashSetPolicy_string_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_string_string_ref(
        this: *const Self,
        key: *const basic_string<i8>,
        args: *mut basic_string<i8>,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_string_iterator, bool> {
        let res = raw_hash_set_FlatHashSetPolicy_string::container_internal_find_or_prepare_insert_string_string_ref_4048_b4d64((*this).s, key);
        if res.second {
            raw_hash_set_FlatHashSetPolicy_string::emplace_at_string_ref((*this).s, res.first, args);
        }
        pair::<raw_hash_set_FlatHashSetPolicy_string_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_FlatHashSetPolicy_string::non_iterable_iterator_at_slot::<basic_string<i8>>(
                (*this).s,
                res.first,
            ),
            res.second,
        )
    }
}

impl container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<u8>> {
    #[inline]
    pub unsafe fn call_i8_i8_ref(
        this: *const Self,
        key: *const i8,
        args: *const i8,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u8_iterator, bool> {
        let res =
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u8>>::find_or_prepare_insert_i8((*this).s, key);
        if res.second {
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u8>>::emplace_at_i8_ref(
                (*this).s,
                res.first,
                *args,
            );
        }
        pair::<raw_hash_set_FlatHashSetPolicy_u8_iterator, bool>::__Cr_new_T_T_155_a811d(
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u8>>::non_iterable_iterator_at_slot::<u8>(
                (*this).s,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn call_u8_u8(
        this: *const Self,
        key: *const u8,
        args: *mut u8,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u8_iterator, bool> {
        let res =
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u8>>::find_or_prepare_insert_u8((*this).s, key);
        if res.second {
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u8>>::container_internal_emplace_at_T_T_4063_d08eb((*this).s, res.first, *args);
        }
        pair::<raw_hash_set_FlatHashSetPolicy_u8_iterator, bool>::__Cr_new_T_T_155_a811d(
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u8>>::non_iterable_iterator_at_slot::<u8>(
                (*this).s,
                res.first,
            ),
            res.second,
        )
    }
}

impl container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<u32>> {
    #[inline]
    pub unsafe fn call_i32_i32_ref(
        this: *const Self,
        key: *const i32,
        args: *const i32,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u32_iterator, bool> {
        let res = container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u32>>::container_internal_find_or_prepare_insert_i32_i32_ref_4048_462a4((*this).s, key);
        if res.second {
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u32>>::emplace_at_i32_ref(
                (*this).s,
                res.first,
                *args,
            );
        }
        pair::<raw_hash_set_FlatHashSetPolicy_u32_iterator, bool>::__Cr_new_T_T_155_a811d(
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u32>>::non_iterable_iterator_at_slot::<u32>(
                (*this).s,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn call_u32_u32(
        this: *const Self,
        key: *const u32,
        args: *mut u32,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u32_iterator, bool> {
        let res = container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u32>>::container_internal_find_or_prepare_insert_u32_u32_ref_4048_99106((*this).s, key);
        if res.second {
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u32>>::container_internal_emplace_at_T_T_4063_d08eb((*this).s, res.first, *args);
        }
        pair::<raw_hash_set_FlatHashSetPolicy_u32_iterator, bool>::__Cr_new_T_T_155_a811d(
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u32>>::non_iterable_iterator_at_slot::<u32>(
                (*this).s,
                res.first,
            ),
            res.second,
        )
    }
}

impl container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<u16>> {
    #[inline]
    pub unsafe fn call_u16_u16(
        this: *const Self,
        key: *const u16,
        args: *mut u16,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u16_iterator, bool> {
        let res =
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u16>>::find_or_prepare_insert_u16((*this).s, key);
        if res.second {
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u16>>::container_internal_emplace_at_T_T_4063_d08eb((*this).s, res.first, *args);
        }
        pair::<raw_hash_set_FlatHashSetPolicy_u16_iterator, bool>::__Cr_new_T_T_155_a811d(
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u16>>::non_iterable_iterator_at_slot::<u16>(
                (*this).s,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_set_FlatHashMapPolicy_i32_i32 {
    #[inline(always)]
    pub unsafe fn container_internal_find_or_prepare_insert_soo_i32_i32_ref_3914_b9181(
        this: *mut Self,
        key: *const i32,
    ) -> pair_map_slot_type_i32_i32_ptr_bool {
        let mut slot = Self::single_slot::<map_slot_type<i32, i32>>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair_map_slot_type_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(slot, true);
            }
            true
        } else if Self::equal_to_i32_ref(this, *key, slot) {
            return pair_map_slot_type_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKey_Hash_i32_i32_1_0 = {
            let mut v_1 = rt::room!(HashKey_Hash_i32_i32_1_0);
            _ = *Self::hash_ref::<Hash<i32>>(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot::<map_slot_type<i32, i32>>(GrowSooTableToNextCapacityAndPrepareInsert::<8>(
            Self::common(this),
            Self::container_internal_GetPolicyFunctions_1b7a1(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_Hash_i32_i32_1_0::container_internal_GetHash_void_ptr_usize_41080),
            force_sampling,
        ));
        pair_map_slot_type_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(slot, true)
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_or_prepare_insert_small_i32_i32_ref_3943_9fc22(
        this: *mut Self,
        key: *const i32,
    ) -> pair_map_slot_type_i32_i32_ptr_bool {
        Self::container_internal_find_or_prepare_insert_soo_i32_i32_ref_3914_b9181(this, key)
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_large_i32_i32_3960_66c28(
        this: *mut Self,
        key: i32,
    ) -> pair_map_slot_type_i32_i32_ptr_bool {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_i32_ref(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<map_slot_type<i32, i32>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::equal_to_i32_ref(this, key, slot) {
                        return pair_map_slot_type_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_1b7a1(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_i32_i32_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_i32_i32_1_0);
                            _ = *Self::hash_ref::<Hash<i32>>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_1b7a1(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_map_slot_type_i32_i32_ptr_bool::__Cr_new_T_T_155_a811d(
                    Self::to_slot::<map_slot_type<i32, i32>>(slot),
                    true,
                );
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_i32_i32_ref_4048_e78a3(
        this: *mut Self,
        key: *const i32,
    ) -> pair_map_slot_type_i32_i32_ptr_bool {
        if Self::is_small(this) {
            Self::container_internal_find_or_prepare_insert_small_i32_i32_ref_3943_9fc22(this, key)
        } else {
            Self::container_internal_find_or_prepare_insert_large_i32_i32_3960_66c28(this, *key)
        }
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_78588(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<i32, i32>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<i32, i32>>(set, new_capacity);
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
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::op_ne(
                begin_1, end_1,
            ) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::container_internal_hash_of_T_const_a7a13(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::container_internal_transfer_T_T_8fc0f(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_1b7a1() -> *const PolicyFunctions {
        raw_hash_set_FlatHashMapPolicy_i32_i32_GetPolicyFunctions_value.p()
    }
}

pub static raw_hash_set_FlatHashMapPolicy_State_ptr_i32_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<*mut DFA_State, i32>>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_Hash_State_ptr_1_0), transfer_n: Some(TransferNRelocatable_16), alloc_policy: AllocPolicy_P_16_8_8_16_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_FlatHashMapPolicy_State_ptr_i32::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_0a106) });

pub static raw_hash_set_FlatHashMapPolicy_usize_i32_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<usize, i32>>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_Hash_usize_usize_1_0), transfer_n: Some(TransferNRelocatable_16), alloc_policy: AllocPolicy_P_16_8_8_16_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_FlatHashMapPolicy_usize_i32::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_5c613) });

pub static raw_hash_set_FlatHashMapPolicy_i32_i32_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<i32, i32>>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_Hash_i32_i32_1_0), transfer_n: Some(TransferNRelocatable_8), alloc_policy: container_internal_AllocPolicy_S_kP_11ceb.p() as *const AllocPolicy, transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_FlatHashMapPolicy_i32_i32::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_78588) });

pub static raw_hash_set_939e_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<DictionaryEntry<vector_JsType>>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_bbe5), transfer_n: Some(raw_hash_set_939e::container_internal_transfer_n_slots_fn_void_ptr_void_ptr_void_ptr_usize_f339e), alloc_policy: AllocPolicy_P_40_8_40_40_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_939e::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_261a9) });

pub static raw_hash_set_4579_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<i32, vector_ASTNode_ptr>>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_Hash_i32_i32_1_0), transfer_n: Some(raw_hash_set_4579::container_internal_transfer_n_slots_fn_void_ptr_void_ptr_void_ptr_usize_59f28), alloc_policy: AllocPolicy_P_32_8_4_32_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_4579::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_abc5a) });

pub static raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<*mut Regexp, i32>>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_Hash_Regexp_ptr_1_0), transfer_n: Some(TransferNRelocatable_16), alloc_policy: AllocPolicy_P_16_8_8_16_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_543aa) });

pub static raw_hash_set_9456_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<DictionaryEntry<vector_i32>>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_16c0), transfer_n: Some(raw_hash_set_9456::container_internal_transfer_n_slots_fn_void_ptr_void_ptr_void_ptr_usize_444bc), alloc_policy: AllocPolicy_P_40_8_40_40_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_9456::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_c27ab) });

pub static raw_hash_set_FlatHashSetPolicy_string_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<basic_string<i8>>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_StringHash_string_1_0), transfer_n: Some(raw_hash_set_FlatHashSetPolicy_string::container_internal_transfer_n_slots_fn_void_ptr_void_ptr_void_ptr_usize_58db7), alloc_policy: AllocPolicy_P_24_8_24_24_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_FlatHashSetPolicy_string::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_52fd4) });

pub static raw_hash_set_e872_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type_string_pair_fn_fn>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_StringHash_string_1_0), transfer_n: Some(container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_pair_fn_fn>::container_internal_transfer_n_slots_fn_void_ptr_void_ptr_void_ptr_usize_284ff), alloc_policy: AllocPolicy_P_40_8_24_40_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_pair_fn_fn>::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_0e563) });

pub static raw_hash_set_5a1e_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_1419), transfer_n: Some(TransferNRelocatable_16), alloc_policy: AllocPolicy_P_16_8_8_16_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_5a1e::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_f6dad) });

pub static raw_hash_set_ea0c_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<DictionaryEntry<vector_u16>>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_2213), transfer_n: Some(raw_hash_set_ea0c::container_internal_transfer_n_slots_fn_void_ptr_void_ptr_void_ptr_usize_f3f9b), alloc_policy: AllocPolicy_P_40_8_40_40_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_ea0c::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_e128f) });

pub static raw_hash_set_2a54_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<DictionaryEntry<basic_string<i8>>>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_f815), transfer_n: Some(container_internal_raw_hash_set_60269::<FlatHashSetPolicy_DictionaryEntry_string>::container_internal_transfer_n_slots_fn_void_ptr_void_ptr_void_ptr_usize_9d156), alloc_policy: AllocPolicy_P_40_8_40_40_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(container_internal_raw_hash_set_60269::<FlatHashSetPolicy_DictionaryEntry_string>::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_3e733) });

pub static raw_hash_set_79d1_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type_string_unique_ptr_MoveOnlyAny>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_StringHash_string_1_0), transfer_n: Some(container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny>::container_internal_transfer_n_slots_fn_void_ptr_void_ptr_void_ptr_usize_b7bc8), alloc_policy: AllocPolicy_P_32_8_24_32_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny>::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_29105) });

pub static raw_hash_set_2414_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type_FastTypeIdType_fn>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_a497), transfer_n: Some(TransferNRelocatable_16), alloc_policy: AllocPolicy_P_16_8_8_16_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(container_internal_raw_hash_set_60269::<FlatHashMapPolicy_FastTypeIdType_fn>::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_1f08b) });

pub static raw_hash_set_dc7d_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<*mut Prefilter>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_PrefilterHash_Prefilter_ptr_0_8), transfer_n: Some(TransferNRelocatable_8), alloc_policy: AllocPolicy_P_8_8_8_8_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_dc7d::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_e24ac) });

pub static raw_hash_set_3b56_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<*mut DFA_State>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_StateHash_State_ptr_0_8), transfer_n: Some(TransferNRelocatable_8), alloc_policy: AllocPolicy_P_8_8_8_8_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_3b56::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_68635) });

pub static raw_hash_set_FlatHashSetPolicy_u16_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<u16>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_Hash_u16_u16_1_0), transfer_n: Some(TransferNRelocatable_2), alloc_policy: AllocPolicy_S_5d2b_kP.p() as *const AllocPolicy, transfer_unprobed_elements_to_next_capacity: Some(container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u16>>::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_e1839) });

pub static raw_hash_set_FlatHashSetPolicy_u32_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<u32>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_Hash_u32_u32_1_0), transfer_n: Some(TransferNRelocatable_4), alloc_policy: container_internal_AllocPolicy_S_kP_48bb6.p() as *const AllocPolicy, transfer_unprobed_elements_to_next_capacity: Some(container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u32>>::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_26873) });

pub static raw_hash_set_FlatHashSetPolicy_u8_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<u8>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_Hash_u8_u8_1_0), transfer_n: Some(TransferNRelocatable_1), alloc_policy: AllocPolicy_S_7f09_kP.p() as *const AllocPolicy, transfer_unprobed_elements_to_next_capacity: Some(container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u8>>::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_704d5) });
