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

use crate::lib::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::functional::{EqualToI32, EqualToU16, EqualToU8, equal_to};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{AllocatorU8DictionaryEntry, allocator, allocator_traits};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{tuple_0, tuple_1_2};
use crate::lib::utility::{
    PairFastTypeIdType, PairI32ConstASTNode, PairI32VectorDictionaryEntryBool, PairRawHashSetIteratorBool_10,
    PairStringBasicStringMoveOnlyAny, PairU16DictionaryEntryBool, PairU8VectorDictionaryEntryBool, pair,
    piecewise_construct_t,
};
use crate::lib::vector::vector;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    type_erased_apply_to_slot_fn_i32, type_erased_apply_to_slot_fn_string, type_erased_apply_to_slot_fn_u32,
    type_erased_apply_to_slot_fn_usize,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    P_16_8_STATIC, P_32_24_STATIC, P_8_STATIC, S_P_FLAT_HASH_MAP_POLICY, S_P_FLAT_HASH_SET_POLICY,
    transfer_n_relocatable_16, transfer_n_relocatable_4,
};
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    AlignedType2, allocate, deallocate, type_erased_apply_to_slot_fn_fast_type_id_type,
    type_erased_apply_to_slot_fn_hash_eq_hash_dfa_state, type_erased_apply_to_slot_fn_hash_eq_hash_regexp,
    type_erased_apply_to_slot_fn_prefilter_hash, type_erased_apply_to_slot_fn_snapshot_scope_id,
    type_erased_apply_to_slot_fn_state_hash, type_erased_apply_to_slot_fn_u16_hash,
    type_erased_apply_to_slot_fn_u16_vector, type_erased_apply_to_slot_fn_u8_hash,
    type_erased_apply_to_slot_fn_u8_vector,
};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapPolicyASTNode, FlatHashMapPolicyBase, FlatHashMapPolicyMoveOnlyAny,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetPolicyI32, FlatHashSetPolicyU16, FlatHashSetPolicyU8,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    CommonPolicyTraitsFnPair, common_policy_traits,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement, EqualElementU8, HashElement, HashKey, HashKeyDFAState, HashKeyFastTypeIdType, HashKeyI32U32,
    HashKeyI32Vector, HashKeyI8, HashKeyRegexp, HashKeySnapshotScopeId, HashKeyStringDictionaryEntry, HashKeyU16,
    HashKeyU16Vector, HashKeyU32, HashKeyU8, HashKeyU8Vector, HashtableTypeInfo, MapSlotTypeASTNode,
    MapSlotTypeMoveOnlyAny, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash, StringEq};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::{
    HashPolicyTraitsFnPair, hash_policy_traits,
};
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    AllocPolicy, AllocPolicyP, CommonFields, CustomAllocPolicy, DtorPolicy, EmplaceDecomposable, PolicyFunctions,
    RawHashSetFastTypeIdType, RawHashSetI8, RawHashSetIteratorPrefilter, RawHashSetSourcePosition,
    RawHashSetU32U32FlatHashSetPolicy, copy, eq_4, grow_soo_table_to_next_capacity_and_prepare_insert,
    prepare_insert_small_non_soo, raw_hash_set_2, raw_hash_set_2_2, raw_hash_set_const_iterator,
    transfer_n_relocatable,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashI32, HashU16, HashU8};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::re2::src::re2::dfa::{DFAState, StateEqual, StateHash};
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prefilter_tree::{PrefilterEqual, PrefilterHash};
use crate::third_party::re2::src::re2::regexp::Regexp;

/// Allocates `n` bytes for a backing array.
pub unsafe fn allocate_backing_array_1(alloc_: *mut rt::c_void, n: usize) -> *mut rt::c_void {
    allocate(alloc_ as *mut allocator<i8>, n)
}

pub unsafe fn allocate_backing_array_2(alloc_: *mut rt::c_void, n: usize) -> *mut rt::c_void {
    container_memory::allocate::<allocator<i8>, allocator<AlignedType2>, i8, AlignedType2>(
        alloc_ as *mut allocator<i8>,
        n,
    )
}

pub unsafe fn deallocate_backing_array_1(alloc_: *mut rt::c_void, backing_array: *mut rt::c_void, n: usize) {
    deallocate(alloc_ as *mut allocator<i8>, backing_array, n);
}

pub unsafe fn deallocate_backing_array_2(alloc_: *mut rt::c_void, backing_array: *mut rt::c_void, n: usize) {
    container_memory::deallocate::<i8, AlignedType2>(alloc_ as *mut allocator<i8>, backing_array, n);
}

impl AllocPolicyP<24, 24, 24> {
    pub const P: AllocPolicy = AllocPolicy {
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

pub static P_24_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP::<24, 24, 24>::P);

impl AllocPolicyP<32, 4, 32> {
    pub const P: AllocPolicy = AllocPolicy {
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

pub static P_32_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP::<32, 4, 32>::P);

impl AllocPolicyP<40, 24, 40> {
    pub const P: AllocPolicy = AllocPolicy {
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

pub static P_40_24_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP::<40, 24, 40>::P);

impl AllocPolicyP<40, 40, 40> {
    pub const P: AllocPolicy = AllocPolicy {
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

pub static P_40_40_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP::<40, 40, 40>::P);

pub static S_P_U8: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_: Some(allocate_backing_array_1),
    dealloc: Some(deallocate_backing_array_1),
});

pub static S_P_U16: rt::Const<CustomAllocPolicy> = rt::Const::new(CustomAllocPolicy {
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
    alloc_: Some(allocate_backing_array_2),
    dealloc: Some(deallocate_backing_array_2),
});

impl DtorPolicy {
    /// Code below is aimed to optimize linker input size. Destructors are being
    /// instantiated way more often than other functions, so we make a small effort
    /// to minimize the name length of static variables.
    #[inline]
    pub unsafe fn r_1() -> *const Self { R_P_1.p() }

    #[inline]
    pub unsafe fn r_2() -> *const Self { R_P_2.p() }
}

pub static R_P_1: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy { slot_size: 1, slot_align_mask: 1 - 1, destroy_slot: None });

pub static R_P_2: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy { slot_size: 2, slot_align_mask: 2 - 1, destroy_slot: None });

pub static R_P_U8: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<DictionaryEntry<vector<u8, allocator<u8>>>>() as u32,
    slot_align_mask: (align_of::<DictionaryEntry<vector<u8, allocator<u8>>>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashSetPolicyU8>::destroy_slot_fn_impl),
});

pub static R_P_I32_FLAT_HASH_MAP_POLICY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeASTNode>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeASTNode>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashMapPolicyASTNode>::destroy_slot_fn_impl),
});

pub static R_P_INSTRUCTION: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*const Instruction, SourcePosition>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*const Instruction, SourcePosition>>() - 1) as u16,
    destroy_slot: Some(RawHashSetSourcePosition::destroy_slot_fn_impl),
});

pub static R_P_I32_VECTOR: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<DictionaryEntry<vector<i32, allocator<i32>>>>() as u32,
    slot_align_mask: (align_of::<DictionaryEntry<vector<i32, allocator<i32>>>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashSetPolicyI32>::destroy_slot_fn_impl),
});

pub static R_P_STRING_FLAT_HASH_SET_POLICY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<string>() as u32,
    slot_align_mask: (align_of::<string>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashSetPolicy<string>>::destroy_slot_fn_impl),
});

pub static R_P_U16: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<DictionaryEntry<vector<u16, allocator<u16>>>>() as u32,
    slot_align_mask: (align_of::<DictionaryEntry<vector<u16, allocator<u16>>>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashSetPolicyU16>::destroy_slot_fn_impl),
});

pub static R_P_STRING_DICTIONARY_ENTRY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<DictionaryEntry<string>>() as u32,
    slot_align_mask: (align_of::<DictionaryEntry<string>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashSetPolicy<DictionaryEntry<string>>>::destroy_slot_fn_impl),
});

pub static R_P_STRING_FLAT_HASH_MAP_POLICY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeMoveOnlyAny>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeMoveOnlyAny>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashMapPolicyMoveOnlyAny>::destroy_slot_fn_impl),
});

pub static R_P_U32: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<u32>() as u32,
    slot_align_mask: (align_of::<u32>() - 1) as u16,
    destroy_slot: Some(RawHashSetU32U32FlatHashSetPolicy::destroy_slot_fn_impl),
});

/// For trivially relocatable types we use memcpy directly. This allows us to
/// share the same function body for raw_hash_set instantiations that have the
/// same slot size as long as they are relocatable.
/// Separate function for relocating single slot cause significant binary bloat.
#[inline(never)]
pub unsafe fn transfer_n_relocatable_1(p1: *mut rt::c_void, dst: *mut rt::c_void, src: *mut rt::c_void, count: usize) {
    // TODO(b/382423690): Experiment with making specialization for power of 2 and
    // non power of 2. This would require passing the size of the slot.
    rt::memcpy(dst, src, 1 * count);
}

#[inline(never)]
pub unsafe fn transfer_n_relocatable_2(p1: *mut rt::c_void, dst: *mut rt::c_void, src: *mut rt::c_void, count: usize) {
    // TODO(b/382423690): Experiment with making specialization for power of 2 and
    // non power of 2. This would require passing the size of the slot.
    rt::memcpy(dst, src, 2usize.wrapping_mul(count));
}

#[inline]
pub unsafe fn eq(
    a: *const raw_hash_set_const_iterator<RawHashSetIteratorPrefilter>,
    b: *const raw_hash_set_const_iterator<RawHashSetIteratorPrefilter>,
) -> bool {
    eq_4::<FlatHashSetPolicy<*mut Prefilter>, PrefilterHash, PrefilterEqual, *mut Prefilter>(
        &raw const (*a).inner,
        &raw const (*b).inner,
    )
}

impl RawHashSetU32U32FlatHashSetPolicy {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, that: *const Self) {
        Self::construct(
            this,
            that,
            allocator_traits::<ZoneAllocator<u32>>::select_on_container_copy_construction(
                ZoneAllocator::<u32>::from_other::<i8>(*Self::char_alloc_ref(that)),
            ),
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, that: *const Self, a: ZoneAllocator<u32>) {
        Self::construct_with_reservation_size::<true, u32>(this, 0, *Self::hash_ref(that), *Self::eq_ref(that), a);
        copy(Self::common_mut(this), Self::get_policy_functions(), Self::common(that), Some(Self::copy_slot_fn));
    }

    #[inline]
    pub unsafe fn char_alloc_ref(this: *const Self) -> *const ZoneAllocator<i8> { &raw const (*this).alloc_ }

    #[inline]
    pub unsafe fn copy_slot_fn(set: *mut rt::c_void, dst: *mut rt::c_void, src: *const rt::c_void) {
        // TODO(b/413598253): type erase for trivially copyable types via
        // PolicyTraits.
        Self::construct_ptr::<*mut u32>(
            set as *mut Self,
            Self::to_slot(dst),
            *common_policy_traits::<FlatHashSetPolicy<u32>>::element::<u32, u32, FlatHashSetPolicy<u32>>(
                src as *mut u32,
            ),
        );
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<string>> {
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
    pub unsafe fn emplace_string(this: *mut Self, args: *mut string) -> PairRawHashSetIteratorBool_10 {
        hash_policy_traits::<FlatHashSetPolicy<string>>::apply_string(
            &mut EmplaceDecomposable::<raw_hash_set_2<FlatHashSetPolicy<string>>> { s: this },
            args,
        )
    }

    #[inline]
    pub unsafe fn construct_ptr_string(this: *mut Self, slot: *mut string, args: *mut string) {
        let mut alloc_ = allocator::<string>::new::<i8>(*Self::char_alloc_ref_mut(this));
        common_policy_traits::<FlatHashSetPolicy<string>>::construct_string(&raw mut alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn insert_range(this: *mut Self, mut first: __wrap_iter<*mut string>, last: __wrap_iter<*mut string>) {
        while !eq_wrap_iter::<string>(first, last) {
            Self::emplace_string(this, first.deref());
            __wrap_iter::<*mut string>::inc(&raw mut first);
        }
    }

    pub unsafe fn transfer_n_slots_fn_by_pointer(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        count: usize,
    ) {
        Self::transfer_n_slots_fn::<string>(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<string, string>(h, Self::to_slot::<string>(slot));
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<string>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicyMoveOnlyAny> {
    #[inline]
    pub unsafe fn construct_ptr_string_view(
        this: *mut Self,
        slot: *mut MapSlotTypeMoveOnlyAny,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1_2<*mut string_view>,
        args_3: *mut tuple_0,
    ) {
        let mut alloc_ = allocator::<PairStringBasicStringMoveOnlyAny>::new::<i8>(*Self::char_alloc_ref_mut(this));
        common_policy_traits::<FlatHashMapPolicyMoveOnlyAny>::construct_string_view(
            &raw mut alloc_,
            slot,
            args,
            args_2,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn destroy_with_slot_move_only_any(this: *mut Self, slot: *mut MapSlotTypeMoveOnlyAny) {
        let mut alloc_ = allocator::<PairStringBasicStringMoveOnlyAny>::new::<i8>(*Self::char_alloc_ref_mut(this));
        common_policy_traits::<FlatHashMapPolicyMoveOnlyAny>::destroy_string(&raw mut alloc_, slot);
    }

    #[inline]
    pub unsafe fn transfer_string_flat_hash_map_policy(
        this: *mut Self,
        to: *mut MapSlotTypeMoveOnlyAny,
        from: *mut MapSlotTypeMoveOnlyAny,
    ) {
        let mut alloc_ = allocator::<PairStringBasicStringMoveOnlyAny>::new::<i8>(*Self::char_alloc_ref_mut(this));
        common_policy_traits::<FlatHashMapPolicyMoveOnlyAny>::transfer_string_flat_hash_map_policy(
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
        Self::transfer_n_slots_fn::<MapSlotTypeMoveOnlyAny>(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot_move_only_any(h, Self::to_slot::<MapSlotTypeMoveOnlyAny>(slot));
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<MapSlotTypeMoveOnlyAny>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashSetPolicyU8> {
    #[inline]
    pub unsafe fn construct_ptr_u8_vector(
        this: *mut Self,
        slot: *mut DictionaryEntry<vector<u8, allocator<u8>>>,
        args: *const DictionaryEntry<vector<u8, allocator<u8>>>,
    ) {
        let mut alloc_ = AllocatorU8DictionaryEntry::new::<i8>(*Self::char_alloc_ref_mut(this));
        common_policy_traits::<FlatHashSetPolicyU8>::construct_u8_vector(&raw mut alloc_, slot, args);
    }

    #[inline(always)]
    pub unsafe fn equal_to_u8(
        this: *const Self,
        key: *const DictionaryEntry<vector<u8, allocator<u8>>>,
        slot: *mut DictionaryEntry<vector<u8, allocator<u8>>>,
    ) -> bool {
        hash_policy_traits::<FlatHashSetPolicyU8>::apply_u8_vector_equal_element(
            &mut {
                let mut v = rt::room!(EqualElementU8);
                v.rhs = key;
                _ = *Self::eq_ref::<EqualToU8>(this);
                v
            },
            common_policy_traits::<FlatHashSetPolicyU8>::element::<
                DictionaryEntry<vector<u8, allocator<u8>>>,
                DictionaryEntry<vector<u8, allocator<u8>>>,
                FlatHashSetPolicyU8,
            >(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr_u8_vector(
        this: *const Self,
        slot: *mut DictionaryEntry<vector<u8, allocator<u8>>>,
    ) -> usize {
        hash_policy_traits::<FlatHashSetPolicyU8>::apply_u8_vector_hash(
            &mut HashElement::<HashU8, true, 0>::new(
                *Self::hash_ref::<HashU8>(this),
                (*Self::common(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicyU8>::element::<
                DictionaryEntry<vector<u8, allocator<u8>>>,
                DictionaryEntry<vector<u8, allocator<u8>>>,
                FlatHashSetPolicyU8,
            >(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_u8(
        this: *mut Self,
        key: *const DictionaryEntry<vector<u8, allocator<u8>>>,
    ) -> PairU8VectorDictionaryEntryBool {
        if !Self::empty_when_small(this) {
            if Self::equal_to_u8(this, key, Self::single_slot::<DictionaryEntry<vector<u8, allocator<u8>>>>(this)) {
                return PairU8VectorDictionaryEntryBool::with_u1(
                    Self::single_slot::<DictionaryEntry<vector<u8, allocator<u8>>>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyU8Vector = {
            let mut v = rt::room!(HashKeyU8Vector);
            _ = *Self::hash_ref_mut::<HashU8>(this);
            v.key = key;
            v
        };
        PairU8VectorDictionaryEntryBool::with_u1(
            Self::to_slot::<DictionaryEntry<vector<u8, allocator<u8>>>>(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyU8Vector::get_hash),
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
        Self::transfer_n_slots_fn::<DictionaryEntry<vector<u8, allocator<u8>>>>(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<DictionaryEntry<vector<u8, allocator<u8>>>, DictionaryEntry<vector<u8, allocator<u8>>>>(
            h,
            Self::to_slot::<DictionaryEntry<vector<u8, allocator<u8>>>>(slot),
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
        Self::transfer_unprobed_elements_to_next_capacity_fn::<DictionaryEntry<vector<u8, allocator<u8>>>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<u8>> {
    #[inline]
    pub unsafe fn construct_ptr_u8_flat_hash_set_policy(this: *mut Self, slot: *mut u8, args: i8) {
        let mut alloc_ = allocator::<u8>::new::<i8>(*Self::char_alloc_ref_mut(this));
        common_policy_traits::<FlatHashSetPolicy<u8>>::construct_u8_flat_hash_set_policy(&raw mut alloc_, slot, args);
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr_u8_flat_hash_set_policy(this: *const Self, slot: *mut u8) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<u8>>::apply_u8_flat_hash_set_policy(
            &mut HashElement::<Hash<u8>, true, 0>::new(
                *Self::hash_ref::<Hash<u8>>(this),
                (*Self::common(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicy<u8>>::element::<u8, u8, FlatHashSetPolicy<u8>>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_i8(this: *mut Self, key: *const i8) -> pair<*mut u8, bool> {
        let mut slot = Self::single_slot::<u8>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to_2::<i8, u8, equal_to<u8>, u8, FlatHashSetPolicy<u8>>(this, *key, slot) {
            return pair::<*mut u8, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyI8 = {
            let mut v = rt::room!(HashKeyI8);
            _ = *Self::hash_ref_mut::<Hash<u8>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<u8>(grow_soo_table_to_next_capacity_and_prepare_insert::<1>(
            Self::common_mut(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyI8::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_u8(this: *mut Self, key: *const u8) -> pair<*mut u8, bool> {
        let mut slot = Self::single_slot::<u8>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<u8, u8, u8, equal_to<u8>, u8, FlatHashSetPolicy<u8>>(this, *key, slot) {
            return pair::<*mut u8, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyU8 = {
            let mut v = rt::room!(HashKeyU8);
            _ = *Self::hash_ref_mut::<Hash<u8>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<u8>(grow_soo_table_to_next_capacity_and_prepare_insert::<1>(
            Self::common_mut(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyU8::get_hash),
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
        Self::transfer_unprobed_elements_to_next_capacity_fn::<u8>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }

    #[inline]
    pub unsafe fn get_dealloc_backing_array_fn_u8() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(deallocate_backing_array_1)
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<u32>> {
    #[inline]
    pub unsafe fn construct_ptr_u32(this: *mut Self, slot: *mut u32, args: i32) {
        let mut alloc_ = allocator::<u32>::new::<i8>(*Self::char_alloc_ref_mut(this));
        common_policy_traits::<FlatHashSetPolicy<u32>>::construct_u32_flat_hash_set_policy(&raw mut alloc_, slot, args);
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr_u32(this: *const Self, slot: *mut u32) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<u32>>::apply_u32(
            &mut HashElement::<Hash<u32>, true, 0>::new(
                *Self::hash_ref::<Hash<u32>>(this),
                (*Self::common(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicy<u32>>::element::<u32, u32, FlatHashSetPolicy<u32>>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_i32(this: *mut Self, key: *const i32) -> pair<*mut u32, bool> {
        let mut slot = Self::single_slot::<u32>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to_2::<i32, u32, equal_to<u32>, u32, FlatHashSetPolicy<u32>>(this, *key, slot) {
            return pair::<*mut u32, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyI32U32 = {
            let mut v = rt::room!(HashKeyI32U32);
            _ = *Self::hash_ref_mut::<Hash<u32>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<u32>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyI32U32::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_u32(this: *mut Self, key: *const u32) -> pair<*mut u32, bool> {
        let mut slot = Self::single_slot::<u32>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<u32, u32, u32, equal_to<u32>, u32, FlatHashSetPolicy<u32>>(this, *key, slot) {
            return pair::<*mut u32, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyU32 = {
            let mut v = rt::room!(HashKeyU32);
            _ = *Self::hash_ref_mut::<Hash<u32>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<u32>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyU32::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_u32_flat_hash_set_policy(
        this: *mut Self,
        key: *const i32,
    ) -> pair<*mut u32, bool> {
        Self::find_or_prepare_insert_soo_i32(this, key)
    }

    /// Attempts to find `key` in the table; if it isn't found, returns an iterator
    /// where the value can be inserted into, with the control byte already set to
    /// `key`'s H2. Returns a bool indicating whether an insertion can take place.
    #[inline]
    pub unsafe fn find_or_prepare_insert_u32_flat_hash_set_policy(
        this: *mut Self,
        key: *const i32,
    ) -> pair<*mut u32, bool> {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_u32_flat_hash_set_policy(this, key)
        } else {
            Self::find_or_prepare_insert_large::<i32, u32, Hash<u32>, i32, (), ()>(this, *key)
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
        Self::transfer_unprobed_elements_to_next_capacity_fn::<u32>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetI8 {
    #[inline(always)]
    pub unsafe fn equal_to_string(
        this: *const Self,
        key: *const string,
        slot: *mut map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>,
    ) -> bool {
        HashPolicyTraitsFnPair::apply_flat_hash_map_policy::<
            EqualElement<string, StringEq, *const string>,
            bool,
            *const string,
            *mut pair<Option<unsafe fn()>, Option<unsafe fn()>>,
        >(
            &mut {
                let mut v = rt::room!(EqualElement<string, StringEq, *const string>);
                v.rhs = key;
                _ = *Self::eq_ref::<StringEq>(this);
                v
            },
            CommonPolicyTraitsFnPair::element::<
                map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>,
                pair<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>,
                FlatHashMapPolicy<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>,
            >(slot),
        )
    }

    pub unsafe fn transfer_n_slots_fn_by_pointer(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        count: usize,
    ) {
        Self::transfer_n_slots_fn::<map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>>(
            set, dst, src, count,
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
            map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<u16>> {
    #[inline(always)]
    pub unsafe fn hash_of_ptr_u16(this: *const Self, slot: *mut u16) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<u16>>::apply_u16(
            &mut HashElement::<Hash<u16>, true, 0>::new(
                *Self::hash_ref::<Hash<u16>>(this),
                (*Self::common(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicy<u16>>::element::<u16, u16, FlatHashSetPolicy<u16>>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_u16(this: *mut Self, key: *const u16) -> pair<*mut u16, bool> {
        let mut slot = Self::single_slot::<u16>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<u16, u16, u16, equal_to<u16>, u16, FlatHashSetPolicy<u16>>(this, *key, slot) {
            return pair::<*mut u16, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyU16 = {
            let mut v = rt::room!(HashKeyU16);
            _ = *Self::hash_ref_mut::<Hash<u16>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<u16>(grow_soo_table_to_next_capacity_and_prepare_insert::<4>(
            Self::common_mut(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyU16::get_hash),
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
        Self::transfer_unprobed_elements_to_next_capacity_fn::<u16>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }

    #[inline]
    pub unsafe fn get_dealloc_backing_array_fn_u16() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(deallocate_backing_array_2)
    }
}

impl raw_hash_set_2_2<FlatHashSetPolicy<*mut DFAState>, StateHash, StateEqual> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_dfa_state(
        this: *mut Self,
        key: *const *mut DFAState,
    ) -> pair<*mut *mut DFAState, bool> {
        let mut slot = Self::single_slot::<*mut DFAState>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<*mut DFAState, *mut DFAState, *mut DFAState, FlatHashSetPolicy<*mut DFAState>>(
            this, *key, slot,
        ) {
            return pair::<*mut *mut DFAState, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKey<StateHash, *mut DFAState, false, 8> = {
            let mut v = rt::room!(HashKey<StateHash, *mut DFAState, false, 8>);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*mut DFAState>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(<HashKey<StateHash, *mut DFAState, false, 8>>::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashSetPolicy<*mut DFAState>>::destroy_is_trivial_allocator() {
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
        Self::transfer_unprobed_elements_to_next_capacity_fn::<*mut DFAState, (), ()>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2_2<FlatHashSetPolicy<*mut Prefilter>, PrefilterHash, PrefilterEqual> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_prefilter(
        this: *mut Self,
        key: *const *mut Prefilter,
    ) -> pair<*mut *mut Prefilter, bool> {
        let mut slot = Self::single_slot::<*mut Prefilter>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<*mut Prefilter, *mut Prefilter, *mut Prefilter, FlatHashSetPolicy<*mut Prefilter>>(
            this, *key, slot,
        ) {
            return pair::<*mut *mut Prefilter, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKey<PrefilterHash, *mut Prefilter, false, 8> = {
            let mut v = rt::room!(HashKey<PrefilterHash, *mut Prefilter, false, 8>);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*mut Prefilter>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(<HashKey<PrefilterHash, *mut Prefilter, false, 8>>::get_hash),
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
        Self::transfer_unprobed_elements_to_next_capacity_fn::<*mut Prefilter, (), ()>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetFastTypeIdType {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_fast_type_id_type(
        this: *mut Self,
        key: *const FastTypeIdType,
    ) -> PairFastTypeIdType {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<
                map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
            >(this);
            if Self::equal_to::<
                FastTypeIdType,
                map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
                FastTypeIdType,
                equal_to<FastTypeIdType>,
                pair<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
                FlatHashMapPolicyBase,
            >(this, *key, a)
            {
                return PairFastTypeIdType::with_u1(
                    Self::single_slot::<
                        map_slot_type<
                            FastTypeIdType,
                            Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
                        >,
                    >(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyFastTypeIdType = {
            let mut v = rt::room!(HashKeyFastTypeIdType);
            _ = *Self::hash_ref_mut::<Hash<FastTypeIdType>>(this);
            v.key = *key;
            v
        };
        PairFastTypeIdType::with_u1(
            Self::to_slot::<
                map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
            >(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyFastTypeIdType::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_fast_type_id_type(
        this: *mut Self,
        key: *const FastTypeIdType,
    ) -> PairFastTypeIdType {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_fast_type_id_type(this, key)
        } else {
            Self::find_or_prepare_insert_large::<
                FastTypeIdType,
                map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
                Hash<FastTypeIdType>,
                FastTypeIdType,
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
            map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<*mut DFAState, i32>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_dfa_state(
        this: *mut Self,
        key: *const *mut DFAState,
    ) -> pair<*mut map_slot_type<*mut DFAState, i32>, bool> {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<map_slot_type<*mut DFAState, i32>>(this);
            if Self::equal_to::<
                *mut DFAState,
                map_slot_type<*mut DFAState, i32>,
                *mut DFAState,
                HashEqEq<*mut DFAState>,
                pair<*mut DFAState, i32>,
                FlatHashMapPolicyBase,
            >(this, *key, a)
            {
                return pair::with_u1(Self::single_slot::<map_slot_type<*mut DFAState, i32>>(this), false);
            }
        }
        let mut hash_key: HashKeyDFAState = {
            let mut v = rt::room!(HashKeyDFAState);
            _ = *Self::hash_ref_mut::<HashEqHash<*mut DFAState>>(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<*mut DFAState, i32>>(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyDFAState::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_dfa_state(
        this: *mut Self,
        key: *const *mut DFAState,
    ) -> pair<*mut map_slot_type<*mut DFAState, i32>, bool> {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_dfa_state(this, key)
        } else {
            Self::find_or_prepare_insert_large::<
                *mut DFAState,
                map_slot_type<*mut DFAState, i32>,
                HashEqHash<*mut DFAState>,
                *mut DFAState,
                (),
                (),
            >(this, *key)
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashMapPolicy<*mut DFAState, i32>>::destroy_is_trivial_allocator() {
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
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<*mut DFAState, i32>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<*mut Regexp, i32>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_regexp(
        this: *mut Self,
        key: *const *mut Regexp,
    ) -> pair<*mut map_slot_type<*mut Regexp, i32>, bool> {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<map_slot_type<*mut Regexp, i32>>(this);
            if Self::equal_to::<
                *mut Regexp,
                map_slot_type<*mut Regexp, i32>,
                *mut Regexp,
                HashEqEq<*mut Regexp>,
                pair<*mut Regexp, i32>,
                FlatHashMapPolicyBase,
            >(this, *key, a)
            {
                return pair::with_u1(Self::single_slot::<map_slot_type<*mut Regexp, i32>>(this), false);
            }
        }
        let mut hash_key: HashKeyRegexp = {
            let mut v = rt::room!(HashKeyRegexp);
            _ = *Self::hash_ref_mut::<HashEqHash<*mut Regexp>>(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<*mut Regexp, i32>>(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyRegexp::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_regexp(
        this: *mut Self,
        key: *const *mut Regexp,
    ) -> pair<*mut map_slot_type<*mut Regexp, i32>, bool> {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_regexp(this, key)
        } else {
            Self::find_or_prepare_insert_large::<
                *mut Regexp,
                map_slot_type<*mut Regexp, i32>,
                HashEqHash<*mut Regexp>,
                *mut Regexp,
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
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<*mut Regexp, i32>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<SnapshotScopeId, *mut SnapshotSourceScopeData>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_snapshot_scope_id(
        this: *mut Self,
        key: *const SnapshotScopeId,
    ) -> pair<*mut map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>, bool> {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(this);
            if Self::equal_to::<
                SnapshotScopeId,
                map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>,
                SnapshotScopeId,
                equal_to<SnapshotScopeId>,
                pair<SnapshotScopeId, *mut SnapshotSourceScopeData>,
                FlatHashMapPolicyBase,
            >(this, *key, a)
            {
                return pair::with_u1(
                    Self::single_slot::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeySnapshotScopeId = {
            let mut v = rt::room!(HashKeySnapshotScopeId);
            _ = *Self::hash_ref_mut::<Hash<SnapshotScopeId>>(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(
                prepare_insert_small_non_soo(
                    Self::common_mut(this),
                    Self::get_policy_functions(),
                    &raw mut hash_key as *mut rt::c_void,
                    Some(HashKeySnapshotScopeId::get_hash),
                ),
            ),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_snapshot_scope_id(
        this: *mut Self,
        key: *const SnapshotScopeId,
    ) -> pair<*mut map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>, bool> {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_snapshot_scope_id(this, key)
        } else {
            Self::find_or_prepare_insert_large::<
                SnapshotScopeId,
                map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>,
                Hash<SnapshotScopeId>,
                SnapshotScopeId,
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
            map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>,
        >(common, old_ctrl, probed_storage, old_slots, old_capacity, encode_probed_element)
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<string>>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_dictionary_entry(
        this: *mut Self,
        key: *const DictionaryEntry<string>,
    ) -> pair<*mut DictionaryEntry<string>, bool> {
        if !Self::empty_when_small(this) {
            if Self::equal_to_3::<equal_to<DictionaryEntry<string>>>(
                this,
                key,
                Self::single_slot::<DictionaryEntry<string>>(this),
            ) {
                return pair::with_u1(Self::single_slot::<DictionaryEntry<string>>(this), false);
            }
        }
        let mut hash_key: HashKeyStringDictionaryEntry = {
            let mut v = rt::room!(HashKeyStringDictionaryEntry);
            _ = *Self::hash_ref_mut::<Hash<DictionaryEntry<string>>>(this);
            v.key = key;
            v
        };
        pair::with_u1(
            Self::to_slot::<DictionaryEntry<string>>(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStringDictionaryEntry::get_hash),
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
        Self::transfer_n_slots_fn::<DictionaryEntry<string>>(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<DictionaryEntry<string>, DictionaryEntry<string>>(
            h,
            Self::to_slot::<DictionaryEntry<string>>(slot),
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
        Self::transfer_unprobed_elements_to_next_capacity_fn::<DictionaryEntry<string>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashSetPolicyI32> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_i32_vector(
        this: *mut Self,
        key: *const DictionaryEntry<vector<i32, allocator<i32>>>,
    ) -> PairI32VectorDictionaryEntryBool {
        if !Self::empty_when_small(this) {
            if Self::equal_to_3::<EqualToI32>(
                this,
                key,
                Self::single_slot::<DictionaryEntry<vector<i32, allocator<i32>>>>(this),
            ) {
                return PairI32VectorDictionaryEntryBool::with_u1(
                    Self::single_slot::<DictionaryEntry<vector<i32, allocator<i32>>>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyI32Vector = {
            let mut v = rt::room!(HashKeyI32Vector);
            _ = *Self::hash_ref_mut::<HashI32>(this);
            v.key = key;
            v
        };
        PairI32VectorDictionaryEntryBool::with_u1(
            Self::to_slot::<DictionaryEntry<vector<i32, allocator<i32>>>>(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyI32Vector::get_hash),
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
        Self::transfer_n_slots_fn::<DictionaryEntry<vector<i32, allocator<i32>>>>(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<
            DictionaryEntry<vector<i32, allocator<i32>>>,
            DictionaryEntry<vector<i32, allocator<i32>>>,
        >(h, Self::to_slot::<DictionaryEntry<vector<i32, allocator<i32>>>>(slot));
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<DictionaryEntry<vector<i32, allocator<i32>>>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashSetPolicyU16> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_u16(
        this: *mut Self,
        key: *const DictionaryEntry<vector<u16, allocator<u16>>>,
    ) -> PairU16DictionaryEntryBool {
        if !Self::empty_when_small(this) {
            if Self::equal_to_3::<EqualToU16>(
                this,
                key,
                Self::single_slot::<DictionaryEntry<vector<u16, allocator<u16>>>>(this),
            ) {
                return PairU16DictionaryEntryBool::with_u1(
                    Self::single_slot::<DictionaryEntry<vector<u16, allocator<u16>>>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyU16Vector = {
            let mut v = rt::room!(HashKeyU16Vector);
            _ = *Self::hash_ref_mut::<HashU16>(this);
            v.key = key;
            v
        };
        PairU16DictionaryEntryBool::with_u1(
            Self::to_slot::<DictionaryEntry<vector<u16, allocator<u16>>>>(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyU16Vector::get_hash),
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
        Self::transfer_n_slots_fn::<DictionaryEntry<vector<u16, allocator<u16>>>>(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<
            DictionaryEntry<vector<u16, allocator<u16>>>,
            DictionaryEntry<vector<u16, allocator<u16>>>,
        >(h, Self::to_slot::<DictionaryEntry<vector<u16, allocator<u16>>>>(slot));
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<DictionaryEntry<vector<u16, allocator<u16>>>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicyASTNode> {
    pub unsafe fn transfer_n_slots_fn_by_pointer(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        count: usize,
    ) {
        Self::transfer_n_slots_fn::<MapSlotTypeASTNode>(set, dst, src, count)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<MapSlotTypeASTNode, PairI32ConstASTNode>(
            h,
            Self::to_slot::<MapSlotTypeASTNode>(slot),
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
        Self::transfer_unprobed_elements_to_next_capacity_fn::<MapSlotTypeASTNode>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl RawHashSetSourcePosition {
    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}
}

impl raw_hash_set_2<FlatHashMapPolicy<usize, i32>> {
    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashMapPolicy<usize, i32>>::destroy_is_trivial_allocator() {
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
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<usize, i32>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<i32, i32>> {
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_by_pointer(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<i32, i32>>(
            common,
            old_ctrl,
            probed_storage,
            old_slots,
            old_capacity,
            encode_probed_element,
        )
    }
}

pub static GET_POLICY_FUNCTIONS_VALUE_DFA_STATE_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<*mut DFAState, i32>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_hash_eq_hash_dfa_state), transfer_n: Some(transfer_n_relocatable_16), alloc_policy: P_16_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<*mut DFAState, i32>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_USIZE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<usize, i32>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_usize),
    transfer_n: Some(transfer_n_relocatable_16),
    alloc_policy: P_16_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_2::<FlatHashMapPolicy<usize, i32>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<i32, i32>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_i32),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set_2::<FlatHashMapPolicy<i32, i32>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_U8_VECTOR: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<DictionaryEntry<vector<u8, allocator<u8>>>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_u8_vector),
    transfer_n: Some(raw_hash_set_2::<FlatHashSetPolicyU8>::transfer_n_slots_fn_by_pointer),
    alloc_policy: P_40_40_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_2::<FlatHashSetPolicyU8>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypeASTNode>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_i32),
        transfer_n: Some(raw_hash_set_2::<FlatHashMapPolicyASTNode>::transfer_n_slots_fn_by_pointer),
        alloc_policy: P_32_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set_2::<FlatHashMapPolicyASTNode>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_REGEXP: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<*mut Regexp, i32>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_hash_eq_hash_regexp), transfer_n: Some(transfer_n_relocatable_16), alloc_policy: P_16_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<*mut Regexp, i32>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_I32_VECTOR: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<DictionaryEntry<vector<i32, allocator<i32>>>>() as u32, hasher_offset: 0, hash_slot: Some(crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::type_erased_apply_to_slot_fn_i32), transfer_n: Some(raw_hash_set_2::<FlatHashSetPolicyI32>::transfer_n_slots_fn_by_pointer), alloc_policy: P_40_40_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicyI32>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<string>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_string),
        transfer_n: Some(raw_hash_set_2::<FlatHashSetPolicy<string>>::transfer_n_slots_fn_by_pointer),
        alloc_policy: P_24_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set_2::<FlatHashSetPolicy<string>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_string),
        transfer_n: Some(RawHashSetI8::transfer_n_slots_fn_by_pointer),
        alloc_policy: P_40_24_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetI8::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_SNAPSHOT_SCOPE_ID: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_snapshot_scope_id), transfer_n: Some(transfer_n_relocatable_16), alloc_policy: P_16_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<SnapshotScopeId, *mut SnapshotSourceScopeData>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_U16_VECTOR: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<DictionaryEntry<vector<u16, allocator<u16>>>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_u16_vector),
    transfer_n: Some(raw_hash_set_2::<FlatHashSetPolicyU16>::transfer_n_slots_fn_by_pointer),
    alloc_policy: P_40_40_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_2::<FlatHashSetPolicyU16>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_DICTIONARY_ENTRY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<DictionaryEntry<string>>() as u32, hasher_offset: 0, hash_slot: Some(crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::type_erased_apply_to_slot_fn_string), transfer_n: Some(raw_hash_set_2::<FlatHashSetPolicy<DictionaryEntry<string>>>::transfer_n_slots_fn_by_pointer), alloc_policy: P_40_40_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<DictionaryEntry<string>>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypeMoveOnlyAny>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_string),
        transfer_n: Some(raw_hash_set_2::<FlatHashMapPolicyMoveOnlyAny>::transfer_n_slots_fn_by_pointer),
        alloc_policy: P_32_24_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set_2::<FlatHashMapPolicyMoveOnlyAny>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_FAST_TYPE_ID_TYPE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<
        map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
    >() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_fast_type_id_type),
    transfer_n: Some(transfer_n_relocatable_16),
    alloc_policy: P_16_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetFastTypeIdType::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_PREFILTER: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<*mut Prefilter>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_prefilter_hash), transfer_n: Some(transfer_n_relocatable), alloc_policy: P_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2_2::<FlatHashSetPolicy<*mut Prefilter>, PrefilterHash, PrefilterEqual>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_DFA_STATE_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<*mut DFAState>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_state_hash), transfer_n: Some(transfer_n_relocatable), alloc_policy: P_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2_2::<FlatHashSetPolicy<*mut DFAState>, StateHash, StateEqual>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer) });

pub static GET_POLICY_FUNCTIONS_VALUE_U16_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<u16>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_u16_hash),
        transfer_n: Some(transfer_n_relocatable_2),
        alloc_policy: S_P_U16.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set_2::<FlatHashSetPolicy<u16>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_U32: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<u32>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_u32),
    transfer_n: Some(transfer_n_relocatable_4),
    alloc_policy: S_P_FLAT_HASH_SET_POLICY.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_2::<FlatHashSetPolicy<u32>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_U8_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<u8>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_u8_hash),
        transfer_n: Some(transfer_n_relocatable_1),
        alloc_policy: S_P_U8.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set_2::<FlatHashSetPolicy<u8>>::transfer_unprobed_elements_to_next_capacity_fn_by_pointer,
        ),
    });
