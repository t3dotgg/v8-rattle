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
use crate::lib::functional::{EqualToString, equal_to};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{allocator, allocator_traits};
use crate::lib::string::basic_string;
use crate::lib::utility::{
    PairDFAState, PairFastTypeIdType, PairI32VectorDictionaryEntryPtrBool, PairRegexpPtrMapSlotTypePtr,
    PairSnapshotScopeId, PairStringBasicStringConstFn, PairStringBasicStringConstMoveOnlyAny,
    PairStringDictionaryEntryPtrBool, PairU16VectorDictionaryEntryPtrBool, PairU8VectorDictionaryEntryPtrBool, pair,
};
use crate::lib::vector::{VectorASTNodePtrAllocator, VectorI32Allocator, VectorU16Allocator, VectorWasmType};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    type_erased_apply_to_slot_fn_i32, type_erased_apply_to_slot_fn_string, type_erased_apply_to_slot_fn_u32,
    type_erased_apply_to_slot_fn_usize,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    P_16_8_STATIC, P_32_24_STATIC, P_8_STATIC, S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_2,
    S_P_FLAT_HASH_SET_POLICY_RAW_HASH_SET, transfer_n_relocatable_16, transfer_n_relocatable_4,
};
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    AlignedType2, allocate, deallocate, type_erased_apply_to_slot_fn_fast_type_id_type,
    type_erased_apply_to_slot_fn_hash_eq_hash_dfa_state, type_erased_apply_to_slot_fn_hash_eq_hash_regexp,
    type_erased_apply_to_slot_fn_prefilter_hash, type_erased_apply_to_slot_fn_snapshot_scope_id,
    type_erased_apply_to_slot_fn_state_hash, type_erased_apply_to_slot_fn_u16_hash,
    type_erased_apply_to_slot_fn_u16_vector_dictionary_entry_hash, type_erased_apply_to_slot_fn_u8_hash,
    type_erased_apply_to_slot_fn_u8_vector_dictionary_entry_hash,
};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicyBase, FlatHashMapPolicyFn, FlatHashMapPolicyFnPair, FlatHashMapPolicyMoveOnlyAny,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, FlatHashSetPolicyString};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    CommonPolicyTraitsI32DFAState, CommonPolicyTraitsI32Usize, CommonPolicyTraitsI8, CommonPolicyTraitsU8,
    common_policy_traits,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElementStringBasicString, EqualElementU8VectorDictionaryEntry, HashElementU16Hash, HashElementU32,
    HashElementU8Hash, HashElementU8VectorDictionaryEntryHash, HashKeyDFAStateHashEqHash, HashKeyDFAStateStateHash,
    HashKeyFastTypeIdType, HashKeyI32U32, HashKeyI32VectorDictionaryEntry, HashKeyI8, HashKeyPrefilter, HashKeyRegexp,
    HashKeySnapshotScopeId, HashKeyStringDictionaryEntry, HashKeyU16, HashKeyU16VectorDictionaryEntry, HashKeyU32,
    HashKeyU8, HashKeyU8VectorDictionaryEntry, HashtableTypeInfo, MapSlotTypeFn, MapSlotTypeFnPair,
    MapSlotTypeMoveOnlyAny, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::{
    HashPolicyTraitsI8, HashPolicyTraitsU8, hash_policy_traits,
};
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::{
    BitMask, GroupSse2Impl, ctrl_t, ctrl_t_, ne_u32,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    AllocPolicy, AllocPolicyP24_24, AllocPolicyP32_4, AllocPolicyP40_24, AllocPolicyP40_40, CommonFields,
    CustomAllocPolicy, DtorPolicy, PROBED_ELEMENT_INDEX_SENTINEL, PolicyFunctions, RawHashSetASTNode,
    RawHashSetConstIteratorPrefilter, RawHashSetDFAState, RawHashSetEmplaceDecomposableString, RawHashSetI32DFAState,
    RawHashSetI32I32, RawHashSetI32Regexp, RawHashSetI32Usize, RawHashSetI32Vector, RawHashSetI8,
    RawHashSetInstruction, RawHashSetIteratorPrefilter, RawHashSetIteratorStringFlatHashSetPolicy, RawHashSetPrefilter,
    RawHashSetSnapshotSourceScopeData, RawHashSetU16, RawHashSetU32ZoneAllocator, RawHashSetU8, copy, eq_3,
    grow_soo_table_to_next_capacity_and_prepare_insert, h2, next_capacity, prepare_insert_small_non_soo, raw_hash_set,
    transfer_n_relocatable, try_find_new_index_without_probing,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashString};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::re2::src::re2::dfa::DFAState;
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

impl AllocPolicyP24_24 {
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

pub static P_24_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP24_24::P);

impl AllocPolicyP32_4 {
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

pub static P_32_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP32_4::P);

impl AllocPolicyP40_24 {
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

pub static P_40_24_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP40_24::P);

impl AllocPolicyP40_40 {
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

pub static P_40_40_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP40_40::P);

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
    slot_size: size_of::<DictionaryEntry<VectorWasmType>>() as u32,
    slot_align_mask: (align_of::<DictionaryEntry<VectorWasmType>>() - 1) as u16,
    destroy_slot: Some(RawHashSetU8::destroy_slot_fn_impl),
});

pub static R_P_I32_FLAT_HASH_MAP_POLICY_RAW_HASH_SET: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<i32, VectorASTNodePtrAllocator>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<i32, VectorASTNodePtrAllocator>>() - 1) as u16,
    destroy_slot: Some(RawHashSetASTNode::destroy_slot_fn_impl),
});

pub static R_P_INSTRUCTION: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*const Instruction, SourcePosition>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*const Instruction, SourcePosition>>() - 1) as u16,
    destroy_slot: Some(RawHashSetInstruction::destroy_slot_fn_impl),
});

pub static R_P_I32_VECTOR_DICTIONARY_ENTRY_FLAT_HASH_SET_POLICY_RAW_HASH_SET: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy {
        slot_size: size_of::<DictionaryEntry<VectorI32Allocator>>() as u32,
        slot_align_mask: (align_of::<DictionaryEntry<VectorI32Allocator>>() - 1) as u16,
        destroy_slot: Some(RawHashSetI32Vector::destroy_slot_fn_impl),
    });

pub static R_P_STRING_FLAT_HASH_SET_POLICY_RAW_HASH_SET: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<basic_string<i8>>() as u32,
    slot_align_mask: (align_of::<basic_string<i8>>() - 1) as u16,
    destroy_slot: Some(RawHashSetI8::destroy_slot_fn_impl),
});

pub static R_P_U16: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<DictionaryEntry<VectorU16Allocator>>() as u32,
    slot_align_mask: (align_of::<DictionaryEntry<VectorU16Allocator>>() - 1) as u16,
    destroy_slot: Some(RawHashSetU16::destroy_slot_fn_impl),
});

pub static R_P_STRING_DICTIONARY_ENTRY_FLAT_HASH_SET_POLICY_RAW_HASH_SET: rt::Const<DtorPolicy> =
    rt::Const::new(DtorPolicy {
        slot_size: size_of::<DictionaryEntry<basic_string<i8>>>() as u32,
        slot_align_mask: (align_of::<DictionaryEntry<basic_string<i8>>>() - 1) as u16,
        destroy_slot: Some(raw_hash_set::<FlatHashSetPolicyString>::destroy_slot_fn_impl),
    });

pub static R_P_STRING_FLAT_HASH_MAP_POLICY_RAW_HASH_SET: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<MapSlotTypeMoveOnlyAny>() as u32,
    slot_align_mask: (align_of::<MapSlotTypeMoveOnlyAny>() - 1) as u16,
    destroy_slot: Some(raw_hash_set::<FlatHashMapPolicyMoveOnlyAny>::destroy_slot_fn_impl),
});

pub static R_P_U32: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<u32>() as u32,
    slot_align_mask: (align_of::<u32>() - 1) as u16,
    destroy_slot: Some(RawHashSetU32ZoneAllocator::destroy_slot_fn_impl),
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

impl RawHashSetConstIteratorPrefilter {
    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const *mut Prefilter {
        RawHashSetIteratorPrefilter::deref(&raw const (*this).inner)
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        RawHashSetIteratorPrefilter::inc(&raw mut (*this).inner);
        this
    }
}

#[inline]
pub unsafe fn eq(a: *const RawHashSetConstIteratorPrefilter, b: *const RawHashSetConstIteratorPrefilter) -> bool {
    eq_3::<FlatHashSetPolicy<*mut Prefilter>, PrefilterHash, PrefilterEqual, *mut Prefilter>(
        &raw const (*a).inner,
        &raw const (*b).inner,
    )
}

#[inline]
pub unsafe fn ne(a: *const RawHashSetConstIteratorPrefilter, b: *const RawHashSetConstIteratorPrefilter) -> bool {
    !eq(a, b)
}

impl RawHashSetU32ZoneAllocator {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, that: *const Self) {
        Self::construct(
            this,
            that,
            allocator_traits::<ZoneAllocator<u32>>::select_on_container_copy_construction(
                ZoneAllocator::<u32>::from_other::<i8>(*Self::char_alloc_ref_const(that)),
            ),
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, that: *const Self, a: ZoneAllocator<u32>) {
        Self::construct_with_reservation_size::<true, u32>(
            this,
            0,
            *Self::hash_ref_const(that),
            *Self::eq_ref_const(that),
            a,
        );
        copy(Self::common(this), Self::get_policy_functions(), Self::common_const(that), Some(Self::copy_slot_fn));
    }

    #[inline]
    pub unsafe fn char_alloc_ref_const(this: *const Self) -> *const ZoneAllocator<i8> { &raw const (*this).alloc_ }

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

impl RawHashSetI8 {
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
    pub unsafe fn emplace_string(
        this: *mut Self,
        args: *mut basic_string<i8>,
    ) -> pair<RawHashSetIteratorStringFlatHashSetPolicy, bool> {
        HashPolicyTraitsI8::apply_string(
            &mut RawHashSetEmplaceDecomposableString { s: this, _of: std::marker::PhantomData },
            args,
        )
    }

    #[inline]
    pub unsafe fn construct_ptr_string(this: *mut Self, slot: *mut basic_string<i8>, args: *mut basic_string<i8>) {
        let mut alloc_ = allocator::<basic_string<i8>>::new::<i8>(*Self::char_alloc_ref(this));
        CommonPolicyTraitsI8::construct_string_string_ref(&raw mut alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn insert_range_string(
        this: *mut Self,
        mut first: __wrap_iter<*mut basic_string<i8>>,
        last: __wrap_iter<*mut basic_string<i8>>,
    ) {
        while !eq_wrap_iter::<basic_string<i8>>(first, last) {
            Self::emplace_string(this, first.deref());
            __wrap_iter::<*mut basic_string<i8>>::inc_2(&raw mut first);
        }
    }

    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<basic_string<i8>>(src);
        let mut dst_slot = Self::to_slot::<basic_string<i8>>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_ptr(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<basic_string<i8>, basic_string<i8>>(h, Self::to_slot::<basic_string<i8>>(slot));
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
        let old_slots_ptr = Self::to_slot::<basic_string<i8>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<basic_string<i8>>(set, new_capacity);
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
                    let hash = Self::hash_of_ptr_ptr::<StringHash>(set, old_slot);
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

impl raw_hash_set<FlatHashSetPolicy<u8>> {
    #[inline]
    pub unsafe fn construct_ptr_i8(this: *mut Self, slot: *mut u8, args: i8) {
        let mut alloc_ = allocator::<u8>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<u8>>::construct_u8(&raw mut alloc_, slot, args);
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr_u8_flat_hash_set_policy(this: *const Self, slot: *mut u8) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<u8>>::apply_u8_flat_hash_set_policy(
            &mut HashElementU8Hash::new(
                *Self::hash_ref_const::<Hash<u8>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicy<u8>>::element::<u8, u8, FlatHashSetPolicy<u8>>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_i8(this: *mut Self, key: *const i8) -> pair<*mut u8, bool> {
        let mut slot = Self::single_slot::<u8>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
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
            _ = *Self::hash_ref::<Hash<u8>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<u8>(grow_soo_table_to_next_capacity_and_prepare_insert::<1>(
            Self::common(this),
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
                CommonFields::set_full_soo(Self::common(this));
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
            _ = *Self::hash_ref::<Hash<u8>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<u8>(grow_soo_table_to_next_capacity_and_prepare_insert::<1>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyU8::get_hash),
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
        let old_slots_ptr = Self::to_slot::<u8>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<u8>(set, new_capacity);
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
                    let hash = Self::hash_of_ptr_u8_flat_hash_set_policy(set, old_slot);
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

    #[inline]
    pub unsafe fn get_dealloc_backing_array_fn_u8() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(deallocate_backing_array_1)
    }
}

impl raw_hash_set<FlatHashSetPolicy<u32>> {
    #[inline]
    pub unsafe fn construct_ptr_i32(this: *mut Self, slot: *mut u32, args: i32) {
        let mut alloc_ = allocator::<u32>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy<u32>>::construct_u32_allocator(&raw mut alloc_, slot, args);
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr_u32(this: *const Self, slot: *mut u32) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<u32>>::apply_u32(
            &mut HashElementU32::new(
                *Self::hash_ref_const::<Hash<u32>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicy<u32>>::element::<u32, u32, FlatHashSetPolicy<u32>>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_i32(this: *mut Self, key: *const i32) -> pair<*mut u32, bool> {
        let mut slot = Self::single_slot::<u32>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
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
            _ = *Self::hash_ref::<Hash<u32>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<u32>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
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
                CommonFields::set_full_soo(Self::common(this));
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
            _ = *Self::hash_ref::<Hash<u32>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<u32>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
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
        let old_slots_ptr = Self::to_slot::<u32>(old_slots);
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
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl raw_hash_set<FlatHashMapPolicyMoveOnlyAny> {
    #[inline]
    pub unsafe fn destroy_with_slot_move_only_any(this: *mut Self, slot: *mut MapSlotTypeMoveOnlyAny) {
        let mut alloc_ = allocator::<PairStringBasicStringConstMoveOnlyAny>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicyMoveOnlyAny>::destroy_string(&raw mut alloc_, slot);
    }

    #[inline]
    pub unsafe fn transfer_string_flat_hash_map_policy(
        this: *mut Self,
        to: *mut MapSlotTypeMoveOnlyAny,
        from: *mut MapSlotTypeMoveOnlyAny,
    ) {
        let mut alloc_ = allocator::<PairStringBasicStringConstMoveOnlyAny>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicyMoveOnlyAny>::transfer_string_flat_hash_map_policy(
            &raw mut alloc_,
            to,
            from,
        );
    }

    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<MapSlotTypeMoveOnlyAny>(src);
        let mut dst_slot = Self::to_slot::<MapSlotTypeMoveOnlyAny>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_string_flat_hash_map_policy(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot_move_only_any(h, Self::to_slot::<MapSlotTypeMoveOnlyAny>(slot));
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
        let old_slots_ptr = Self::to_slot::<MapSlotTypeMoveOnlyAny>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeMoveOnlyAny>(set, new_capacity);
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
                    Self::transfer_string_flat_hash_map_policy(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl raw_hash_set<FlatHashMapPolicyFnPair> {
    #[inline(always)]
    pub unsafe fn equal_to_string(
        this: *const Self,
        key: *const basic_string<i8>,
        slot: *mut MapSlotTypeFnPair,
    ) -> bool {
        hash_policy_traits::<FlatHashMapPolicyFnPair>::apply_flat_hash_map_policy::<
            EqualElementStringBasicString,
            bool,
            *const basic_string<i8>,
            *mut pair<Option<unsafe fn()>, Option<unsafe fn()>>,
        >(
            &mut {
                let mut v = rt::room!(EqualElementStringBasicString);
                v.rhs = key;
                _ = *Self::eq_ref_const::<StringEq>(this);
                v
            },
            common_policy_traits::<FlatHashMapPolicyFnPair>::element::<
                MapSlotTypeFnPair,
                PairStringBasicStringConstFn,
                FlatHashMapPolicyFnPair,
            >(slot),
        )
    }

    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<MapSlotTypeFnPair>(src);
        let mut dst_slot = Self::to_slot::<MapSlotTypeFnPair>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_string_map_slot_type_ptr(h, dst_slot, src_slot);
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
        let old_slots_ptr = Self::to_slot::<MapSlotTypeFnPair>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeFnPair>(set, new_capacity);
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

impl RawHashSetU8 {
    #[inline(always)]
    pub unsafe fn equal_to_u8(
        this: *const Self,
        key: *const DictionaryEntry<VectorWasmType>,
        slot: *mut DictionaryEntry<VectorWasmType>,
    ) -> bool {
        HashPolicyTraitsU8::apply_u8_vector_dictionary_entry_flat_hash_set_policy_u8_vector_dictionary_entry_equal_element(&mut {
            let mut v = rt::room!(EqualElementU8VectorDictionaryEntry);
            v.rhs = key;
            _ = *Self::eq_ref_const::<equal_to<DictionaryEntry<VectorWasmType>>>(this);
            v
        }, CommonPolicyTraitsU8::element::<DictionaryEntry<VectorWasmType>, DictionaryEntry<VectorWasmType>, FlatHashSetPolicy<DictionaryEntry<VectorWasmType>>>(slot))
    }

    #[inline(always)]
    pub unsafe fn hash_of_ptr_u8_vector_dictionary_entry_flat_hash_set_policy(
        this: *const Self,
        slot: *mut DictionaryEntry<VectorWasmType>,
    ) -> usize {
        HashPolicyTraitsU8::apply_u8_vector_dictionary_entry_flat_hash_set_policy_u8_vector_dictionary_entry_hash_hash_element(&mut HashElementU8VectorDictionaryEntryHash::new(*Self::hash_ref_const::<Hash<DictionaryEntry<VectorWasmType>>>(this), (*Self::common_const(this)).seed().seed()), CommonPolicyTraitsU8::element::<DictionaryEntry<VectorWasmType>, DictionaryEntry<VectorWasmType>, FlatHashSetPolicy<DictionaryEntry<VectorWasmType>>>(slot))
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_u8(
        this: *mut Self,
        key: *const DictionaryEntry<VectorWasmType>,
    ) -> PairU8VectorDictionaryEntryPtrBool {
        if !Self::empty_when_small(this) {
            if Self::equal_to_u8(this, key, Self::single_slot::<DictionaryEntry<VectorWasmType>>(this)) {
                return PairU8VectorDictionaryEntryPtrBool::with_u1(
                    Self::single_slot::<DictionaryEntry<VectorWasmType>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyU8VectorDictionaryEntry = {
            let mut v = rt::room!(HashKeyU8VectorDictionaryEntry);
            _ = *Self::hash_ref::<Hash<DictionaryEntry<VectorWasmType>>>(this);
            v.key = key;
            v
        };
        PairU8VectorDictionaryEntryPtrBool::with_u1(
            Self::to_slot::<DictionaryEntry<VectorWasmType>>(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyU8VectorDictionaryEntry::get_hash),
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
        let mut src_slot = Self::to_slot::<DictionaryEntry<VectorWasmType>>(src);
        let mut dst_slot = Self::to_slot::<DictionaryEntry<VectorWasmType>>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_ptr(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<DictionaryEntry<VectorWasmType>, DictionaryEntry<VectorWasmType>>(
            h,
            Self::to_slot::<DictionaryEntry<VectorWasmType>>(slot),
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
        let old_slots_ptr = Self::to_slot::<DictionaryEntry<VectorWasmType>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<DictionaryEntry<VectorWasmType>>(set, new_capacity);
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
                    let hash = Self::hash_of_ptr_u8_vector_dictionary_entry_flat_hash_set_policy(set, old_slot);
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

impl raw_hash_set<FlatHashSetPolicy<u16>> {
    #[inline(always)]
    pub unsafe fn hash_of_ptr_u16(this: *const Self, slot: *mut u16) -> usize {
        hash_policy_traits::<FlatHashSetPolicy<u16>>::apply_u16(
            &mut HashElementU16Hash::new(
                *Self::hash_ref_const::<Hash<u16>>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicy<u16>>::element::<u16, u16, FlatHashSetPolicy<u16>>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_u16(this: *mut Self, key: *const u16) -> pair<*mut u16, bool> {
        let mut slot = Self::single_slot::<u16>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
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
            _ = *Self::hash_ref::<Hash<u16>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<u16>(grow_soo_table_to_next_capacity_and_prepare_insert::<4>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyU16::get_hash),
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
        let old_slots_ptr = Self::to_slot::<u16>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<u16>(set, new_capacity);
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
                    let hash = Self::hash_of_ptr_u16(set, old_slot);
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

    #[inline]
    pub unsafe fn get_dealloc_backing_array_fn_u16() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, usize)> {
        Some(deallocate_backing_array_2)
    }
}

impl RawHashSetDFAState {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_dfa_state(
        this: *mut Self,
        key: *const *mut DFAState,
    ) -> pair<*mut *mut DFAState, bool> {
        let mut slot = Self::single_slot::<*mut DFAState>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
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
        let mut hash_key: HashKeyDFAStateStateHash = {
            let mut v = rt::room!(HashKeyDFAStateStateHash);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*mut DFAState>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyDFAStateStateHash::get_hash),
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
        let old_slots_ptr = Self::to_slot::<*mut DFAState>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*mut DFAState>(set, new_capacity);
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
                    let hash = Self::hash_of_ptr_ptr_ptr(set, old_slot);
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

impl RawHashSetPrefilter {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_prefilter(
        this: *mut Self,
        key: *const *mut Prefilter,
    ) -> pair<*mut *mut Prefilter, bool> {
        let mut slot = Self::single_slot::<*mut Prefilter>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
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
        let mut hash_key: HashKeyPrefilter = {
            let mut v = rt::room!(HashKeyPrefilter);
            _ = *Self::hash_ref(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*mut Prefilter>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyPrefilter::get_hash),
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
        let old_slots_ptr = Self::to_slot::<*mut Prefilter>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*mut Prefilter>(set, new_capacity);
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
                    let hash = Self::hash_of_ptr_ptr_ptr(set, old_slot);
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

impl raw_hash_set<FlatHashMapPolicyFn> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_fast_type_id_type(
        this: *mut Self,
        key: *const FastTypeIdType,
    ) -> pair<*mut MapSlotTypeFn, bool> {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<MapSlotTypeFn>(this);
            if Self::equal_to::<
                FastTypeIdType,
                MapSlotTypeFn,
                FastTypeIdType,
                equal_to<FastTypeIdType>,
                PairFastTypeIdType,
                FlatHashMapPolicyBase,
            >(this, *key, a)
            {
                return pair::with_u1(Self::single_slot::<MapSlotTypeFn>(this), false);
            }
        }
        let mut hash_key: HashKeyFastTypeIdType = {
            let mut v = rt::room!(HashKeyFastTypeIdType);
            _ = *Self::hash_ref::<Hash<FastTypeIdType>>(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<MapSlotTypeFn>(prepare_insert_small_non_soo(
                Self::common(this),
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
    ) -> pair<*mut MapSlotTypeFn, bool> {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_fast_type_id_type(this, key)
        } else {
            Self::find_or_prepare_insert_large::<
                FastTypeIdType,
                MapSlotTypeFn,
                Hash<FastTypeIdType>,
                FastTypeIdType,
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
        let old_slots_ptr = Self::to_slot::<MapSlotTypeFn>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeFn>(set, new_capacity);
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
                        MapSlotTypeFn,
                        Hash<FastTypeIdType>,
                        PairFastTypeIdType,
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

impl RawHashSetI32DFAState {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_dfa_state(this: *mut Self, key: *const *mut DFAState) -> PairDFAState {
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
                return PairDFAState::with_u1(Self::single_slot::<map_slot_type<*mut DFAState, i32>>(this), false);
            }
        }
        let mut hash_key: HashKeyDFAStateHashEqHash = {
            let mut v = rt::room!(HashKeyDFAStateHashEqHash);
            _ = *Self::hash_ref::<HashEqHash<*mut DFAState>>(this);
            v.key = *key;
            v
        };
        PairDFAState::with_u1(
            Self::to_slot::<map_slot_type<*mut DFAState, i32>>(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyDFAStateHashEqHash::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_dfa_state(this: *mut Self, key: *const *mut DFAState) -> PairDFAState {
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
        if CommonPolicyTraitsI32DFAState::destroy_is_trivial_allocator() {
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
        let old_slots_ptr = Self::to_slot::<map_slot_type<*mut DFAState, i32>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*mut DFAState, i32>>(set, new_capacity);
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
                        map_slot_type<*mut DFAState, i32>,
                        HashEqHash<*mut DFAState>,
                        pair<*mut DFAState, i32>,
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

impl RawHashSetI32Regexp {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_regexp(
        this: *mut Self,
        key: *const *mut Regexp,
    ) -> PairRegexpPtrMapSlotTypePtr {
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
                return PairRegexpPtrMapSlotTypePtr::with_u1(
                    Self::single_slot::<map_slot_type<*mut Regexp, i32>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyRegexp = {
            let mut v = rt::room!(HashKeyRegexp);
            _ = *Self::hash_ref::<HashEqHash<*mut Regexp>>(this);
            v.key = *key;
            v
        };
        PairRegexpPtrMapSlotTypePtr::with_u1(
            Self::to_slot::<map_slot_type<*mut Regexp, i32>>(prepare_insert_small_non_soo(
                Self::common(this),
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
    ) -> PairRegexpPtrMapSlotTypePtr {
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
        let old_slots_ptr = Self::to_slot::<map_slot_type<*mut Regexp, i32>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*mut Regexp, i32>>(set, new_capacity);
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
                        map_slot_type<*mut Regexp, i32>,
                        HashEqHash<*mut Regexp>,
                        pair<*mut Regexp, i32>,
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

impl RawHashSetSnapshotSourceScopeData {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_snapshot_scope_id(
        this: *mut Self,
        key: *const SnapshotScopeId,
    ) -> PairSnapshotScopeId {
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
                return PairSnapshotScopeId::with_u1(
                    Self::single_slot::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeySnapshotScopeId = {
            let mut v = rt::room!(HashKeySnapshotScopeId);
            _ = *Self::hash_ref::<Hash<SnapshotScopeId>>(this);
            v.key = *key;
            v
        };
        PairSnapshotScopeId::with_u1(
            Self::to_slot::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(
                prepare_insert_small_non_soo(
                    Self::common(this),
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
    ) -> PairSnapshotScopeId {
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
        let old_slots_ptr = Self::to_slot::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots =
            Self::slot_array::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(set, new_capacity);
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
                        map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>,
                        Hash<SnapshotScopeId>,
                        pair<SnapshotScopeId, *mut SnapshotSourceScopeData>,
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

impl raw_hash_set<FlatHashSetPolicyString> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_dictionary_entry_flat_hash_set_policy(
        this: *mut Self,
        key: *const DictionaryEntry<basic_string<i8>>,
    ) -> PairStringDictionaryEntryPtrBool {
        if !Self::empty_when_small(this) {
            if Self::equal_to_3::<EqualToString>(
                this,
                key,
                Self::single_slot::<DictionaryEntry<basic_string<i8>>>(this),
            ) {
                return PairStringDictionaryEntryPtrBool::with_u1(
                    Self::single_slot::<DictionaryEntry<basic_string<i8>>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyStringDictionaryEntry = {
            let mut v = rt::room!(HashKeyStringDictionaryEntry);
            _ = *Self::hash_ref::<HashString>(this);
            v.key = key;
            v
        };
        PairStringDictionaryEntryPtrBool::with_u1(
            Self::to_slot::<DictionaryEntry<basic_string<i8>>>(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyStringDictionaryEntry::get_hash),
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
        let mut src_slot = Self::to_slot::<DictionaryEntry<basic_string<i8>>>(src);
        let mut dst_slot = Self::to_slot::<DictionaryEntry<basic_string<i8>>>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_ptr(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<DictionaryEntry<basic_string<i8>>, DictionaryEntry<basic_string<i8>>>(
            h,
            Self::to_slot::<DictionaryEntry<basic_string<i8>>>(slot),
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
        let old_slots_ptr = Self::to_slot::<DictionaryEntry<basic_string<i8>>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<DictionaryEntry<basic_string<i8>>>(set, new_capacity);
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
                    let hash = Self::hash_of_ptr_ptr::<HashString>(set, old_slot);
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

impl RawHashSetI32Vector {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_i32_vector_dictionary_entry_flat_hash_set_policy(
        this: *mut Self,
        key: *const DictionaryEntry<VectorI32Allocator>,
    ) -> PairI32VectorDictionaryEntryPtrBool {
        if !Self::empty_when_small(this) {
            if Self::equal_to_3::<equal_to<DictionaryEntry<VectorI32Allocator>>>(
                this,
                key,
                Self::single_slot::<DictionaryEntry<VectorI32Allocator>>(this),
            ) {
                return PairI32VectorDictionaryEntryPtrBool::with_u1(
                    Self::single_slot::<DictionaryEntry<VectorI32Allocator>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyI32VectorDictionaryEntry = {
            let mut v = rt::room!(HashKeyI32VectorDictionaryEntry);
            _ = *Self::hash_ref::<Hash<DictionaryEntry<VectorI32Allocator>>>(this);
            v.key = key;
            v
        };
        PairI32VectorDictionaryEntryPtrBool::with_u1(
            Self::to_slot::<DictionaryEntry<VectorI32Allocator>>(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyI32VectorDictionaryEntry::get_hash),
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
        let mut src_slot = Self::to_slot::<DictionaryEntry<VectorI32Allocator>>(src);
        let mut dst_slot = Self::to_slot::<DictionaryEntry<VectorI32Allocator>>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_ptr(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<DictionaryEntry<VectorI32Allocator>, DictionaryEntry<VectorI32Allocator>>(
            h,
            Self::to_slot::<DictionaryEntry<VectorI32Allocator>>(slot),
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
        let old_slots_ptr = Self::to_slot::<DictionaryEntry<VectorI32Allocator>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<DictionaryEntry<VectorI32Allocator>>(set, new_capacity);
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
                    let hash = Self::hash_of_ptr_ptr::<Hash<DictionaryEntry<VectorI32Allocator>>>(set, old_slot);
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

impl RawHashSetU16 {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_u16(
        this: *mut Self,
        key: *const DictionaryEntry<VectorU16Allocator>,
    ) -> PairU16VectorDictionaryEntryPtrBool {
        if !Self::empty_when_small(this) {
            if Self::equal_to_3::<equal_to<DictionaryEntry<VectorU16Allocator>>>(
                this,
                key,
                Self::single_slot::<DictionaryEntry<VectorU16Allocator>>(this),
            ) {
                return PairU16VectorDictionaryEntryPtrBool::with_u1(
                    Self::single_slot::<DictionaryEntry<VectorU16Allocator>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyU16VectorDictionaryEntry = {
            let mut v = rt::room!(HashKeyU16VectorDictionaryEntry);
            _ = *Self::hash_ref::<Hash<DictionaryEntry<VectorU16Allocator>>>(this);
            v.key = key;
            v
        };
        PairU16VectorDictionaryEntryPtrBool::with_u1(
            Self::to_slot::<DictionaryEntry<VectorU16Allocator>>(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyU16VectorDictionaryEntry::get_hash),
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
        let mut src_slot = Self::to_slot::<DictionaryEntry<VectorU16Allocator>>(src);
        let mut dst_slot = Self::to_slot::<DictionaryEntry<VectorU16Allocator>>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_ptr(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<DictionaryEntry<VectorU16Allocator>, DictionaryEntry<VectorU16Allocator>>(
            h,
            Self::to_slot::<DictionaryEntry<VectorU16Allocator>>(slot),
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
        let old_slots_ptr = Self::to_slot::<DictionaryEntry<VectorU16Allocator>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<DictionaryEntry<VectorU16Allocator>>(set, new_capacity);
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
                    let hash = Self::hash_of_ptr_ptr::<Hash<DictionaryEntry<VectorU16Allocator>>>(set, old_slot);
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

impl RawHashSetASTNode {
    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<map_slot_type<i32, VectorASTNodePtrAllocator>>(src);
        let mut dst_slot = Self::to_slot::<map_slot_type<i32, VectorASTNodePtrAllocator>>(dst);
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
        Self::destroy_with_slot::<map_slot_type<i32, VectorASTNodePtrAllocator>, pair<i32, VectorASTNodePtrAllocator>>(
            h,
            Self::to_slot::<map_slot_type<i32, VectorASTNodePtrAllocator>>(slot),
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
        let old_slots_ptr = Self::to_slot::<map_slot_type<i32, VectorASTNodePtrAllocator>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<i32, VectorASTNodePtrAllocator>>(set, new_capacity);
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
                        map_slot_type<i32, VectorASTNodePtrAllocator>,
                        Hash<i32>,
                        pair<i32, VectorASTNodePtrAllocator>,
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

impl RawHashSetInstruction {
    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}
}

impl RawHashSetI32Usize {
    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn get_destroy_slot_fn() -> Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
        if CommonPolicyTraitsI32Usize::destroy_is_trivial_allocator() { None } else { Some(Self::destroy_slot_fn_impl) }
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
        let old_slots_ptr = Self::to_slot::<map_slot_type<usize, i32>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<usize, i32>>(set, new_capacity);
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
                        map_slot_type<usize, i32>,
                        Hash<usize>,
                        pair<usize, i32>,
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

impl RawHashSetI32I32 {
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
        let old_slots_ptr = Self::to_slot::<map_slot_type<i32, i32>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<i32, i32>>(set, new_capacity);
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
                        Self::hash_of_ptr::<map_slot_type<i32, i32>, Hash<i32>, pair<i32, i32>, FlatHashMapPolicyBase>(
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
                    Self::transfer_map_slot_type_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

pub static GET_POLICY_FUNCTIONS_VALUE_DFA_STATE_PTR_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*mut DFAState, i32>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_hash_eq_hash_dfa_state),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: P_16_8_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetI32DFAState::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_USIZE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<usize, i32>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_usize),
    transfer_n: Some(transfer_n_relocatable_16),
    alloc_policy: P_16_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetI32Usize::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<i32, i32>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_i32),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: S_P_FLAT_HASH_MAP_POLICY_RAW_HASH_SET_2.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetI32I32::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_U8_VECTOR_DICTIONARY_ENTRY_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<DictionaryEntry<VectorWasmType>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_u8_vector_dictionary_entry_hash),
        transfer_n: Some(RawHashSetU8::transfer_n_slots_fn),
        alloc_policy: P_40_40_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(RawHashSetU8::transfer_unprobed_elements_to_next_capacity_fn),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_I32_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<i32, VectorASTNodePtrAllocator>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_i32),
        transfer_n: Some(RawHashSetASTNode::transfer_n_slots_fn),
        alloc_policy: P_32_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetASTNode::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_REGEXP: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<*mut Regexp, i32>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_hash_eq_hash_regexp),
    transfer_n: Some(transfer_n_relocatable_16),
    alloc_policy: P_16_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetI32Regexp::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_I32_VECTOR_DICTIONARY_ENTRY_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<DictionaryEntry<VectorI32Allocator>>() as u32, hasher_offset: 0, hash_slot: Some(crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::type_erased_apply_to_slot_fn_i32), transfer_n: Some(RawHashSetI32Vector::transfer_n_slots_fn), alloc_policy: P_40_40_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(RawHashSetI32Vector::transfer_unprobed_elements_to_next_capacity_fn) });

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<basic_string<i8>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_string),
        transfer_n: Some(RawHashSetI8::transfer_n_slots_fn),
        alloc_policy: P_24_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(RawHashSetI8::transfer_unprobed_elements_to_next_capacity_fn),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypeFnPair>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_string),
        transfer_n: Some(raw_hash_set::<FlatHashMapPolicyFnPair>::transfer_n_slots_fn),
        alloc_policy: P_40_24_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set::<FlatHashMapPolicyFnPair>::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_SNAPSHOT_SCOPE_ID: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_snapshot_scope_id),
    transfer_n: Some(transfer_n_relocatable_16),
    alloc_policy: P_16_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetSnapshotSourceScopeData::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_U16_VECTOR_DICTIONARY_ENTRY_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<DictionaryEntry<VectorU16Allocator>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_u16_vector_dictionary_entry_hash),
        transfer_n: Some(RawHashSetU16::transfer_n_slots_fn),
        alloc_policy: P_40_40_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetU16::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_DICTIONARY_ENTRY_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<DictionaryEntry<basic_string<i8>>>() as u32, hasher_offset: 0, hash_slot: Some(crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::type_erased_apply_to_slot_fn_string), transfer_n: Some(raw_hash_set::<FlatHashSetPolicyString>::transfer_n_slots_fn), alloc_policy: P_40_40_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set::<FlatHashSetPolicyString>::transfer_unprobed_elements_to_next_capacity_fn) });

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_FLAT_HASH_MAP_POLICY_2: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypeMoveOnlyAny>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_string),
        transfer_n: Some(raw_hash_set::<FlatHashMapPolicyMoveOnlyAny>::transfer_n_slots_fn),
        alloc_policy: P_32_24_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set::<FlatHashMapPolicyMoveOnlyAny>::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_FAST_TYPE_ID_TYPE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<MapSlotTypeFn>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_fast_type_id_type),
    transfer_n: Some(transfer_n_relocatable_16),
    alloc_policy: P_16_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set::<FlatHashMapPolicyFn>::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_PREFILTER: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<*mut Prefilter>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_prefilter_hash),
    transfer_n: Some(transfer_n_relocatable),
    alloc_policy: P_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetPrefilter::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_DFA_STATE_PTR_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<*mut DFAState>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_state_hash),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: P_8_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetDFAState::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_U16_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<u16>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_u16_hash),
        transfer_n: Some(transfer_n_relocatable_2),
        alloc_policy: S_P_U16.p() as *const AllocPolicy,
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set::<FlatHashSetPolicy<u16>>::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_U32: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<u32>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_u32),
    transfer_n: Some(transfer_n_relocatable_4),
    alloc_policy: S_P_FLAT_HASH_SET_POLICY_RAW_HASH_SET.p() as *const AllocPolicy,
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set::<FlatHashSetPolicy<u32>>::transfer_unprobed_elements_to_next_capacity_fn,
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
            raw_hash_set::<FlatHashSetPolicy<u8>>::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });
