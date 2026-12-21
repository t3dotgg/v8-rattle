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
use crate::lib::memory::{allocator, allocator_traits};
use crate::lib::string::string;
use crate::lib::utility::{
    PairFastTypeIdType, PairI32ConstASTNode, PairI32VectorDictionaryEntryBool, PairStringBasicStringMoveOnlyAny,
    PairU16DictionaryEntryBool, PairU8VectorDictionaryEntryBool, pair,
};
use crate::lib::vector::vector;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    type_erased_apply_to_slot_fn_plain_i32, type_erased_apply_to_slot_fn_plain_string,
    type_erased_apply_to_slot_fn_plain_u32, type_erased_apply_to_slot_fn_plain_usize,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    P_16_8_STATIC, P_32_24_STATIC, P_8_STATIC, S_P_FLAT_HASH_MAP_POLICY, S_P_FLAT_HASH_SET_POLICY,
    transfer_n_relocatable_plain_16, transfer_n_relocatable_plain_4,
};
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    AlignedType2, allocate, deallocate, type_erased_apply_to_slot_fn_plain_fast_type_id_type,
    type_erased_apply_to_slot_fn_plain_hash_eq_hash_dfa_state, type_erased_apply_to_slot_fn_plain_hash_eq_hash_regexp,
    type_erased_apply_to_slot_fn_plain_prefilter_hash, type_erased_apply_to_slot_fn_plain_snapshot_scope_id,
    type_erased_apply_to_slot_fn_plain_state_hash, type_erased_apply_to_slot_fn_plain_u16_hash,
    type_erased_apply_to_slot_fn_plain_u16_vector, type_erased_apply_to_slot_fn_plain_u8_hash,
    type_erased_apply_to_slot_fn_plain_u8_vector,
};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapPolicyASTNode, FlatHashMapPolicyMoveOnlyAny,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetPolicyI32, FlatHashSetPolicyU16, FlatHashSetPolicyU8,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::common_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey, HashKeyDFAState, HashKeyFastTypeIdType, HashKeyI32U32, HashKeyI32Vector, HashKeyI8, HashKeyRegexp,
    HashKeySnapshotScopeId, HashKeyStringDictionaryEntry, HashKeyU16, HashKeyU16Vector, HashKeyU32, HashKeyU8,
    HashKeyU8Vector, HashtableTypeInfo, MapSlotTypeASTNode, MapSlotTypeMoveOnlyAny, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash, StringHash};
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    AllocPolicy, AllocPolicyP, CommonFields, CustomAllocPolicy, DtorPolicy, PolicyFunctions,
    RawHashSetConstIteratorPrefilter, RawHashSetFastTypeIdType, RawHashSetI8, RawHashSetSourcePosition,
    RawHashSetU32U32FlatHashSetPolicy, copy, eq_4, grow_soo_table_to_next_capacity_and_prepare_insert,
    prepare_insert_small_non_soo, raw_hash_set_2, raw_hash_set_2_2, transfer_n_relocatable,
    transfer_n_relocatable_plain,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashI32, HashU16, HashU8};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::re2::src::re2::dfa::{DFAState, StateEqual, StateHash};
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prefilter_tree::{PrefilterEqual, PrefilterHash};
use crate::third_party::re2::src::re2::regexp::Regexp;
use rt::{Place as _, Ptr, Text as _};

/// Allocates `n` bytes for a backing array.
pub unsafe fn allocate_backing_array(alloc_: Ptr<rt::c_void>, n: usize) -> Ptr<rt::c_void> {
    allocate(alloc_.cast(), n)
}

pub unsafe fn allocate_backing_array_plain_1(p0: *mut rt::c_void, p1: usize) -> *mut rt::c_void {
    allocate_backing_array(Ptr::new(p0), p1).raw()
}

pub unsafe fn allocate_backing_array_plain_2(p0: *mut rt::c_void, p1: usize) -> *mut rt::c_void {
    raw_hash_set::allocate_backing_array::<allocator<i8>, allocator<AlignedType2>, _>(Ptr::new(p0), p1).raw()
}

pub unsafe fn deallocate_backing_array(alloc_: Ptr<rt::c_void>, backing_array: Ptr<rt::c_void>, n: usize) {
    deallocate(alloc_.cast(), backing_array, n);
}

pub unsafe fn deallocate_backing_array_plain_1(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: usize) {
    deallocate_backing_array(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn deallocate_backing_array_plain_2(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: usize) {
    raw_hash_set::deallocate_backing_array::<AlignedType2>(Ptr::new(p0), Ptr::new(p1), p2)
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
    alloc_: Some(allocate_backing_array_plain_1),
    dealloc: Some(deallocate_backing_array_plain_1),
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
    alloc_: Some(allocate_backing_array_plain_2),
    dealloc: Some(deallocate_backing_array_plain_2),
});

impl DtorPolicy {
    /// Code below is aimed to optimize linker input size. Destructors are being
    /// instantiated way more often than other functions, so we make a small effort
    /// to minimize the name length of static variables.
    #[inline]
    pub unsafe fn r_1() -> Ptr<Self> { R_P_1.p() }

    #[inline]
    pub unsafe fn r_2() -> Ptr<Self> { R_P_2.p() }
}

pub static R_P_1: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy { slot_size: 1, slot_align_mask: 1 - 1, destroy_slot: None });

pub static R_P_2: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy { slot_size: 2, slot_align_mask: 2 - 1, destroy_slot: None });

pub static R_P_U8: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<DictionaryEntry<vector<u8, allocator<u8>>>>() as u32,
    slot_align_mask: (align_of::<DictionaryEntry<vector<u8, allocator<u8>>>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashSetPolicyU8>::destroy_slot_fn_impl_plain),
});

pub static R_P_I32_FLAT_HASH_MAP_POLICY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeASTNode>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeASTNode>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashMapPolicyASTNode>::destroy_slot_fn_impl_plain),
});

pub static R_P_INSTRUCTION: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<Ptr<Instruction>, SourcePosition>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<Ptr<Instruction>, SourcePosition>>() - 1) as u16,
    destroy_slot: Some(RawHashSetSourcePosition::destroy_slot_fn_impl_plain_source_position),
});

pub static R_P_I32_VECTOR: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<DictionaryEntry<vector<i32, allocator<i32>>>>() as u32,
    slot_align_mask: (align_of::<DictionaryEntry<vector<i32, allocator<i32>>>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashSetPolicyI32>::destroy_slot_fn_impl_plain),
});

pub static R_P_STRING_FLAT_HASH_SET_POLICY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<string>() as u32,
    slot_align_mask: (align_of::<string>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashSetPolicy<string>>::destroy_slot_fn_impl_plain),
});

pub static R_P_U16: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<DictionaryEntry<vector<u16, allocator<u16>>>>() as u32,
    slot_align_mask: (align_of::<DictionaryEntry<vector<u16, allocator<u16>>>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashSetPolicyU16>::destroy_slot_fn_impl_plain),
});

pub static R_P_STRING_DICTIONARY_ENTRY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<DictionaryEntry<string>>() as u32,
    slot_align_mask: (align_of::<DictionaryEntry<string>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashSetPolicy<DictionaryEntry<string>>>::destroy_slot_fn_impl_plain),
});

pub static R_P_STRING_FLAT_HASH_MAP_POLICY: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeMoveOnlyAny>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeMoveOnlyAny>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_2::<FlatHashMapPolicyMoveOnlyAny>::destroy_slot_fn_impl_plain),
});

pub static R_P_U32: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<u32>() as u32,
    slot_align_mask: (align_of::<u32>() - 1) as u16,
    destroy_slot: Some(RawHashSetU32U32FlatHashSetPolicy::destroy_slot_fn_impl_plain_u32),
});

pub unsafe fn transfer_n_relocatable_plain_1(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
    transfer_n_relocatable::<1>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
}

pub unsafe fn transfer_n_relocatable_plain_2(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
    transfer_n_relocatable::<2>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
}

impl RawHashSetConstIteratorPrefilter {
    #[inline]
    pub unsafe fn deref(&self) -> Ptr<Ptr<Prefilter>> { self.inner.deref::<Ptr<Prefilter>>() }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.inner.inc();
        self.p()
    }
}

#[inline]
pub unsafe fn eq(a: Ptr<RawHashSetConstIteratorPrefilter>, b: Ptr<RawHashSetConstIteratorPrefilter>) -> bool {
    eq_4(a.inner.p(), b.inner.p())
}

#[inline]
pub unsafe fn ne(a: Ptr<RawHashSetConstIteratorPrefilter>, b: Ptr<RawHashSetConstIteratorPrefilter>) -> bool {
    !eq(a, b)
}

impl RawHashSetU32U32FlatHashSetPolicy {
    #[inline]
    pub unsafe fn construct_copy(&self, that: Ptr<Self>) {
        self.construct(
            that,
            allocator_traits::select_on_container_copy_construction(ZoneAllocator::<u32>::from_other(
                *that.char_alloc_ref(),
            )),
        );
    }

    #[inline]
    pub unsafe fn construct(&self, that: Ptr<Self>, a: ZoneAllocator<u32>) {
        self.construct_with_reservation_size::<true, u32>(0, *that.hash_ref(), *that.eq_ref(), a);
        copy(self.common_mut(), Self::get_policy_functions(), that.common(), Some(Self::copy_slot_fn_plain));
    }

    #[inline]
    pub unsafe fn char_alloc_ref(&self) -> Ptr<ZoneAllocator<i8>> { self.alloc_.p() }

    #[inline]
    pub unsafe fn copy_slot_fn(set: Ptr<rt::c_void>, dst: Ptr<rt::c_void>, src: Ptr<rt::c_void>) {
        // TODO(b/413598253): type erase for trivially copyable types via
        // PolicyTraits.
        set.cast::<Self>().construct_ptr::<Ptr<u32>, _>(
            Self::to_slot(dst),
            *common_policy_traits::<FlatHashSetPolicy<u32>>::element::<u32, u32, FlatHashSetPolicy<u32>>(src.cast()),
        );
    }

    pub unsafe fn copy_slot_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *const rt::c_void) {
        Self::copy_slot_fn(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }
}

impl raw_hash_set_2_2<FlatHashSetPolicy<Ptr<DFAState>>, StateHash, StateEqual> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_dfa_state(
        &self,
        key: Ptr<Ptr<DFAState>>,
    ) -> pair<Ptr<Ptr<DFAState>>, bool> {
        let mut slot = self.single_slot::<Ptr<DFAState>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<_, _, Ptr<DFAState>>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKey<StateHash, Ptr<DFAState>, false, 8> = {
            let mut v = rt::room!(HashKey<StateHash, Ptr<DFAState>, false, 8>);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<Ptr<DFAState>>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(<HashKey<StateHash, Ptr<DFAState>, false, 8>>::get_hash_plain_dfa_state),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: Ptr<rt::c_void>, slot: Ptr<rt::c_void>) {}

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashSetPolicy<Ptr<DFAState>>>::destroy_is_trivial_allocator() {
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
        Self::transfer_unprobed_elements_to_next_capacity_fn::<Ptr<DFAState>, (), (), Ptr<DFAState>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl raw_hash_set_2_2<FlatHashSetPolicy<Ptr<Prefilter>>, PrefilterHash, PrefilterEqual> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_prefilter(
        &self,
        key: Ptr<Ptr<Prefilter>>,
    ) -> pair<Ptr<Ptr<Prefilter>>, bool> {
        let mut slot = self.single_slot::<Ptr<Prefilter>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<_, _, Ptr<Prefilter>>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKey<PrefilterHash, Ptr<Prefilter>, false, 8> = {
            let mut v = rt::room!(HashKey<PrefilterHash, Ptr<Prefilter>, false, 8>);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<Ptr<Prefilter>>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(<HashKey<PrefilterHash, Ptr<Prefilter>, false, 8>>::get_hash_plain_prefilter),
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
        Self::transfer_unprobed_elements_to_next_capacity_fn::<Ptr<Prefilter>, (), (), Ptr<Prefilter>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<u8>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_i8(&self, key: Ptr<i8>) -> pair<Ptr<u8>, bool> {
        let mut slot = self.single_slot::<u8>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to_2::<_, _, equal_to<u8>, u8>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyI8 = {
            let mut v = rt::room!(HashKeyI8);
            _ = *self.hash_ref_mut::<Hash<u8>>();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<u8>(grow_soo_table_to_next_capacity_and_prepare_insert::<1>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyI8::get_hash_plain_i8),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_u8(&self, key: Ptr<u8>) -> pair<Ptr<u8>, bool> {
        let mut slot = self.single_slot::<u8>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<u8, _, _, equal_to<u8>, u8, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyU8 = {
            let mut v = rt::room!(HashKeyU8);
            _ = *self.hash_ref_mut::<Hash<u8>>();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<u8>(grow_soo_table_to_next_capacity_and_prepare_insert::<1>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyU8::get_hash_plain_u8),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_u8_flat_hash_set_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<u8, Hash<u8>, u8, ()>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }

    #[inline]
    pub unsafe fn get_dealloc_backing_array_fn_u8() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(deallocate_backing_array_plain_1)
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<u32>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_i32(&self, key: Ptr<i32>) -> pair<Ptr<u32>, bool> {
        let mut slot = self.single_slot::<u32>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to_2::<_, _, equal_to<u32>, u32>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyI32U32 = {
            let mut v = rt::room!(HashKeyI32U32);
            _ = *self.hash_ref_mut::<Hash<u32>>();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<u32>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyI32U32::get_hash_plain_i32),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_u32(&self, key: Ptr<u32>) -> pair<Ptr<u32>, bool> {
        let mut slot = self.single_slot::<u32>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<u32, _, _, equal_to<u32>, u32, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyU32 = {
            let mut v = rt::room!(HashKeyU32);
            _ = *self.hash_ref_mut::<Hash<u32>>();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<u32>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyU32::get_hash_plain_u32),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_u32_flat_hash_set_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<u32, Hash<u32>, u32, ()>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<u16>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_u16(&self, key: Ptr<u16>) -> pair<Ptr<u16>, bool> {
        let mut slot = self.single_slot::<u16>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<u16, _, _, equal_to<u16>, u16, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyU16 = {
            let mut v = rt::room!(HashKeyU16);
            _ = *self.hash_ref_mut::<Hash<u16>>();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<u16>(grow_soo_table_to_next_capacity_and_prepare_insert::<4>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyU16::get_hash_plain_u16),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_u16_flat_hash_set_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<u16, Hash<u16>, u16, ()>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }

    #[inline]
    pub unsafe fn get_dealloc_backing_array_fn_u16() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(deallocate_backing_array_plain_2)
    }
}

impl RawHashSetFastTypeIdType {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_fast_type_id_type(
        &self,
        key: Ptr<FastTypeIdType>,
    ) -> PairFastTypeIdType {
        if !self.empty_when_small() {
            let a =
                self.single_slot::<map_slot_type<
                    FastTypeIdType,
                    Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
                >>();
            if self.equal_to::<FastTypeIdType, _, _, equal_to<FastTypeIdType>, pair<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>, ()>(*key, a) {
                return PairFastTypeIdType::with_u1(self.single_slot::<map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>>(), false);
            }
        }
        let mut hash_key: HashKeyFastTypeIdType = {
            let mut v = rt::room!(HashKeyFastTypeIdType);
            _ = *self.hash_ref_mut::<Hash<FastTypeIdType>>();
            v.key = *key;
            v
        };
        PairFastTypeIdType::with_u1(
            Self::to_slot::<
                map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
            >(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyFastTypeIdType::get_hash_plain_fast_type_id_type),
            )),
            true,
        )
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_fast_type_id_type(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
            Hash<FastTypeIdType>,
            pair<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<Ptr<DFAState>, i32>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_dfa_state(
        &self,
        key: Ptr<Ptr<DFAState>>,
    ) -> pair<Ptr<map_slot_type<Ptr<DFAState>, i32>>, bool> {
        if !self.empty_when_small() {
            let a = self.single_slot::<map_slot_type<Ptr<DFAState>, i32>>();
            if self.equal_to::<Ptr<DFAState>, _, _, HashEqEq<Ptr<DFAState>>, pair<Ptr<DFAState>, i32>, ()>(*key, a) {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<DFAState>, i32>>(), false);
            }
        }
        let mut hash_key: HashKeyDFAState = {
            let mut v = rt::room!(HashKeyDFAState);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<DFAState>>>();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<Ptr<DFAState>, i32>>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyDFAState::get_hash_plain_dfa_state),
            )),
            true,
        )
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl_2(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashMapPolicy<Ptr<DFAState>, i32>>::destroy_is_trivial_allocator() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl_plain)
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_dfa_state(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<Ptr<DFAState>, i32>,
            HashEqHash<Ptr<DFAState>>,
            pair<Ptr<DFAState>, i32>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<Ptr<Regexp>, i32>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_regexp(
        &self,
        key: Ptr<Ptr<Regexp>>,
    ) -> pair<Ptr<map_slot_type<Ptr<Regexp>, i32>>, bool> {
        if !self.empty_when_small() {
            let a = self.single_slot::<map_slot_type<Ptr<Regexp>, i32>>();
            if self.equal_to::<Ptr<Regexp>, _, _, HashEqEq<Ptr<Regexp>>, pair<Ptr<Regexp>, i32>, ()>(*key, a) {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<Regexp>, i32>>(), false);
            }
        }
        let mut hash_key: HashKeyRegexp = {
            let mut v = rt::room!(HashKeyRegexp);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<Regexp>>>();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<Ptr<Regexp>, i32>>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyRegexp::get_hash_plain_regexp),
            )),
            true,
        )
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_regexp(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<Ptr<Regexp>, i32>,
            HashEqHash<Ptr<Regexp>>,
            pair<Ptr<Regexp>, i32>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_snapshot_scope_id(
        &self,
        key: Ptr<SnapshotScopeId>,
    ) -> pair<Ptr<map_slot_type<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>, bool> {
        if !self.empty_when_small() {
            let a = self.single_slot::<map_slot_type<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>();
            if self.equal_to::<SnapshotScopeId, _, _, equal_to<SnapshotScopeId>, pair<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>, ()>(*key, a) {
                return pair::with_u1(self.single_slot::<map_slot_type<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>(), false);
            }
        }
        let mut hash_key: HashKeySnapshotScopeId = {
            let mut v = rt::room!(HashKeySnapshotScopeId);
            _ = *self.hash_ref_mut::<Hash<SnapshotScopeId>>();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>(
                prepare_insert_small_non_soo(
                    self.common_mut(),
                    Self::get_policy_functions(),
                    hash_key.p().cast(),
                    Some(HashKeySnapshotScopeId::get_hash_plain_snapshot_scope_id),
                ),
            ),
            true,
        )
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_snapshot_scope_id(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>,
            Hash<SnapshotScopeId>,
            pair<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<string>>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_dictionary_entry(
        &self,
        key: Ptr<DictionaryEntry<string>>,
    ) -> pair<Ptr<DictionaryEntry<string>>, bool> {
        if !self.empty_when_small() {
            if self.equal_to::<DictionaryEntry<string>, _, _, equal_to<DictionaryEntry<string>>, DictionaryEntry<string>, ()>(key, self.single_slot::<DictionaryEntry<string>>()) {
                return pair::with_u1(self.single_slot::<DictionaryEntry<string>>(), false);
            }
        }
        let mut hash_key: HashKeyStringDictionaryEntry = {
            let mut v = rt::room!(HashKeyStringDictionaryEntry);
            _ = *self.hash_ref_mut::<Hash<DictionaryEntry<string>>>();
            v.key = key;
            v
        };
        pair::with_u1(
            Self::to_slot::<DictionaryEntry<string>>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyStringDictionaryEntry::get_hash_plain_string_dictionary_entry),
            )),
            true,
        )
    }

    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn::<DictionaryEntry<string>, DictionaryEntry<string>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            p3,
        )
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl::<DictionaryEntry<string>, DictionaryEntry<string>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_string_dictionary_entry(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            DictionaryEntry<string>,
            Hash<DictionaryEntry<string>>,
            DictionaryEntry<string>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashSetPolicyI32> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_i32_vector(
        &self,
        key: Ptr<DictionaryEntry<vector<i32, allocator<i32>>>>,
    ) -> PairI32VectorDictionaryEntryBool {
        if !self.empty_when_small() {
            if self.equal_to::<DictionaryEntry<vector<i32, allocator<i32>>>, _, _, EqualToI32, DictionaryEntry<vector<i32, allocator<i32>>>, ()>(key, self.single_slot::<DictionaryEntry<vector<i32, allocator<i32>>>>()) {
                return PairI32VectorDictionaryEntryBool::with_u1(self.single_slot::<DictionaryEntry<vector<i32, allocator<i32>>>>(), false);
            }
        }
        let mut hash_key: HashKeyI32Vector = {
            let mut v = rt::room!(HashKeyI32Vector);
            _ = *self.hash_ref_mut::<HashI32>();
            v.key = key;
            v
        };
        PairI32VectorDictionaryEntryBool::with_u1(
            Self::to_slot::<DictionaryEntry<vector<i32, allocator<i32>>>>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyI32Vector::get_hash_plain_i32_vector),
            )),
            true,
        )
    }

    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn::<
            DictionaryEntry<vector<i32, allocator<i32>>>,
            DictionaryEntry<vector<i32, allocator<i32>>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl::<
            DictionaryEntry<vector<i32, allocator<i32>>>,
            DictionaryEntry<vector<i32, allocator<i32>>>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_i32_vector(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            DictionaryEntry<vector<i32, allocator<i32>>>,
            HashI32,
            DictionaryEntry<vector<i32, allocator<i32>>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashSetPolicyU8> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_u8(
        &self,
        key: Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>,
    ) -> PairU8VectorDictionaryEntryBool {
        if !self.empty_when_small() {
            if self.equal_to::<DictionaryEntry<vector<u8, allocator<u8>>>, _, _, EqualToU8, DictionaryEntry<vector<u8, allocator<u8>>>, ()>(key, self.single_slot::<DictionaryEntry<vector<u8, allocator<u8>>>>()) {
                return PairU8VectorDictionaryEntryBool::with_u1(self.single_slot::<DictionaryEntry<vector<u8, allocator<u8>>>>(), false);
            }
        }
        let mut hash_key: HashKeyU8Vector = {
            let mut v = rt::room!(HashKeyU8Vector);
            _ = *self.hash_ref_mut::<HashU8>();
            v.key = key;
            v
        };
        PairU8VectorDictionaryEntryBool::with_u1(
            Self::to_slot::<DictionaryEntry<vector<u8, allocator<u8>>>>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyU8Vector::get_hash_plain_u8_vector),
            )),
            true,
        )
    }

    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn::<
            DictionaryEntry<vector<u8, allocator<u8>>>,
            DictionaryEntry<vector<u8, allocator<u8>>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl::<
            DictionaryEntry<vector<u8, allocator<u8>>>,
            DictionaryEntry<vector<u8, allocator<u8>>>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_u8_vector(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            DictionaryEntry<vector<u8, allocator<u8>>>,
            HashU8,
            DictionaryEntry<vector<u8, allocator<u8>>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashSetPolicyU16> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_u16(
        &self,
        key: Ptr<DictionaryEntry<vector<u16, allocator<u16>>>>,
    ) -> PairU16DictionaryEntryBool {
        if !self.empty_when_small() {
            if self.equal_to::<DictionaryEntry<vector<u16, allocator<u16>>>, _, _, EqualToU16, DictionaryEntry<vector<u16, allocator<u16>>>, ()>(key, self.single_slot::<DictionaryEntry<vector<u16, allocator<u16>>>>()) {
                return PairU16DictionaryEntryBool::with_u1(self.single_slot::<DictionaryEntry<vector<u16, allocator<u16>>>>(), false);
            }
        }
        let mut hash_key: HashKeyU16Vector = {
            let mut v = rt::room!(HashKeyU16Vector);
            _ = *self.hash_ref_mut::<HashU16>();
            v.key = key;
            v
        };
        PairU16DictionaryEntryBool::with_u1(
            Self::to_slot::<DictionaryEntry<vector<u16, allocator<u16>>>>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyU16Vector::get_hash_plain_u16_vector),
            )),
            true,
        )
    }

    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn::<
            DictionaryEntry<vector<u16, allocator<u16>>>,
            DictionaryEntry<vector<u16, allocator<u16>>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl::<
            DictionaryEntry<vector<u16, allocator<u16>>>,
            DictionaryEntry<vector<u16, allocator<u16>>>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_u16_vector(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            DictionaryEntry<vector<u16, allocator<u16>>>,
            HashU16,
            DictionaryEntry<vector<u16, allocator<u16>>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashMapPolicyASTNode> {
    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn::<MapSlotTypeASTNode, PairI32ConstASTNode>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            p3,
        )
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl::<MapSlotTypeASTNode, PairI32ConstASTNode>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_i32_flat_hash_map_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<MapSlotTypeASTNode, Hash<i32>, PairI32ConstASTNode, ()>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetI8 {
    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn::<
            map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>,
            pair<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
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
            map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>,
            StringHash,
            pair<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashMapPolicyMoveOnlyAny> {
    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn::<MapSlotTypeMoveOnlyAny, PairStringBasicStringMoveOnlyAny>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            p3,
        )
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl::<MapSlotTypeMoveOnlyAny, PairStringBasicStringMoveOnlyAny>(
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
            MapSlotTypeMoveOnlyAny,
            StringHash,
            PairStringBasicStringMoveOnlyAny,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<string>> {
    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn::<string, string>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl::<string, string>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_string_flat_hash_set_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<string, StringHash, string, ()>(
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
    pub unsafe fn destroy_slot_fn_impl_plain_source_position(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl(Ptr::new(p0), Ptr::new(p1))
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<usize, i32>> {
    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl_2(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if common_policy_traits::<FlatHashMapPolicy<usize, i32>>::destroy_is_trivial_allocator() {
            None
        } else {
            Some(Self::destroy_slot_fn_impl_plain)
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_usize(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<
            map_slot_type<usize, i32>,
            Hash<usize>,
            pair<usize, i32>,
            (),
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<i32, i32>> {
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_i32_flat_hash_map_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<map_slot_type<i32, i32>, Hash<i32>, pair<i32, i32>, ()>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

pub static GET_POLICY_FUNCTIONS_VALUE_DFA_STATE_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<Ptr<DFAState>, i32>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_hash_eq_hash_dfa_state), transfer_n: Some(transfer_n_relocatable_plain_16), alloc_policy: P_16_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<Ptr<DFAState>, i32>>::transfer_unprobed_elements_to_next_capacity_fn_plain_dfa_state) });

pub static GET_POLICY_FUNCTIONS_VALUE_USIZE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<usize, i32>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_usize),
    transfer_n: Some(transfer_n_relocatable_plain_16),
    alloc_policy: P_16_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_2::<FlatHashMapPolicy<usize, i32>>::transfer_unprobed_elements_to_next_capacity_fn_plain_usize,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<i32, i32>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_i32), transfer_n: Some(transfer_n_relocatable_plain), alloc_policy: S_P_FLAT_HASH_MAP_POLICY.p().cast(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<i32, i32>>::transfer_unprobed_elements_to_next_capacity_fn_plain_i32_flat_hash_map_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_U8_VECTOR: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<DictionaryEntry<vector<u8, allocator<u8>>>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_u8_vector),
    transfer_n: Some(raw_hash_set_2::<FlatHashSetPolicyU8>::transfer_n_slots_fn_plain),
    alloc_policy: P_40_40_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_2::<FlatHashSetPolicyU8>::transfer_unprobed_elements_to_next_capacity_fn_plain_u8_vector,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<MapSlotTypeASTNode>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_i32), transfer_n: Some(raw_hash_set_2::<FlatHashMapPolicyASTNode>::transfer_n_slots_fn_plain), alloc_policy: P_32_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicyASTNode>::transfer_unprobed_elements_to_next_capacity_fn_plain_i32_flat_hash_map_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_REGEXP: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<Ptr<Regexp>, i32>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_hash_eq_hash_regexp), transfer_n: Some(transfer_n_relocatable_plain_16), alloc_policy: P_16_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<Ptr<Regexp>, i32>>::transfer_unprobed_elements_to_next_capacity_fn_plain_regexp) });

pub static GET_POLICY_FUNCTIONS_VALUE_I32_VECTOR: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<DictionaryEntry<vector<i32, allocator<i32>>>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(container_memory::type_erased_apply_to_slot_fn_plain_i32),
    transfer_n: Some(raw_hash_set_2::<FlatHashSetPolicyI32>::transfer_n_slots_fn_plain),
    alloc_policy: P_40_40_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_2::<FlatHashSetPolicyI32>::transfer_unprobed_elements_to_next_capacity_fn_plain_i32_vector,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<string>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_string), transfer_n: Some(raw_hash_set_2::<FlatHashSetPolicy<string>>::transfer_n_slots_fn_plain), alloc_policy: P_24_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<string>>::transfer_unprobed_elements_to_next_capacity_fn_plain_string_flat_hash_set_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_plain_string),
        transfer_n: Some(RawHashSetI8::transfer_n_slots_fn_plain),
        alloc_policy: P_40_24_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetI8::transfer_unprobed_elements_to_next_capacity_fn_plain_string_flat_hash_map_policy,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_SNAPSHOT_SCOPE_ID: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_snapshot_scope_id), transfer_n: Some(transfer_n_relocatable_plain_16), alloc_policy: P_16_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_snapshot_scope_id) });

pub static GET_POLICY_FUNCTIONS_VALUE_U16_VECTOR: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<DictionaryEntry<vector<u16, allocator<u16>>>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_u16_vector),
    transfer_n: Some(raw_hash_set_2::<FlatHashSetPolicyU16>::transfer_n_slots_fn_plain),
    alloc_policy: P_40_40_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_2::<FlatHashSetPolicyU16>::transfer_unprobed_elements_to_next_capacity_fn_plain_u16_vector,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_DICTIONARY_ENTRY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<DictionaryEntry<string>>() as u32, hasher_offset: 0, hash_slot: Some(container_memory::type_erased_apply_to_slot_fn_plain_string), transfer_n: Some(raw_hash_set_2::<FlatHashSetPolicy<DictionaryEntry<string>>>::transfer_n_slots_fn_plain), alloc_policy: P_40_40_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<DictionaryEntry<string>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_string_dictionary_entry) });

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<MapSlotTypeMoveOnlyAny>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_string), transfer_n: Some(raw_hash_set_2::<FlatHashMapPolicyMoveOnlyAny>::transfer_n_slots_fn_plain), alloc_policy: P_32_24_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicyMoveOnlyAny>::transfer_unprobed_elements_to_next_capacity_fn_plain_string_flat_hash_map_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_FAST_TYPE_ID_TYPE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<
        map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
    >() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_fast_type_id_type),
    transfer_n: Some(transfer_n_relocatable_plain_16),
    alloc_policy: P_16_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetFastTypeIdType::transfer_unprobed_elements_to_next_capacity_fn_plain_fast_type_id_type,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_PREFILTER: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<Ptr<Prefilter>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_prefilter_hash), transfer_n: Some(transfer_n_relocatable_plain), alloc_policy: P_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2_2::<FlatHashSetPolicy<Ptr<Prefilter>>, PrefilterHash, PrefilterEqual>::transfer_unprobed_elements_to_next_capacity_fn_plain) });

pub static GET_POLICY_FUNCTIONS_VALUE_DFA_STATE_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<Ptr<DFAState>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_state_hash), transfer_n: Some(transfer_n_relocatable_plain), alloc_policy: P_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2_2::<FlatHashSetPolicy<Ptr<DFAState>>, StateHash, StateEqual>::transfer_unprobed_elements_to_next_capacity_fn_plain) });

pub static GET_POLICY_FUNCTIONS_VALUE_U16_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<u16>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_u16_hash), transfer_n: Some(transfer_n_relocatable_plain_2), alloc_policy: S_P_U16.p().cast(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<u16>>::transfer_unprobed_elements_to_next_capacity_fn_plain_u16_flat_hash_set_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_U32: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<u32>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_u32), transfer_n: Some(transfer_n_relocatable_plain_4), alloc_policy: S_P_FLAT_HASH_SET_POLICY.p().cast(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<u32>>::transfer_unprobed_elements_to_next_capacity_fn_plain_u32_flat_hash_set_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_U8_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<u8>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_u8_hash), transfer_n: Some(transfer_n_relocatable_plain_1), alloc_policy: S_P_U8.p().cast(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<u8>>::transfer_unprobed_elements_to_next_capacity_fn_plain_u8_flat_hash_set_policy) });
