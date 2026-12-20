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

use crate::lib::__functional::operations::{__Cr_equal_to_7c429, equal_to_pair_usize_Symbol_ptr};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__utility::pair::{pair, pair_61bd};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::third_party::abseil_cpp::absl::base::prefetch::PrefetchToLocalCache;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_280ac;
use crate::lib::tuple::{__Cr_tuple_ae173, tuple_pair_usize_Symbol_ptr_ref};
use crate::src::base::hashing::hash_pair_usize_Symbol_ptr;
use crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    TypeErasedDerefAndApplyToSlotFn_b879, TypeErasedDerefAndApplyToSlotFn_hash_Item_Item_0_8,
};
use crate::src::torque::earley_parser::{Item, Symbol};
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::common_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_9964, EqualElement_Item_equal_to_Item, HashElement_hash_Item_0_8,
    HashElement_hash_pair_usize_Symbol_ptr_0_8, HashKey_b7f8, HashKey_hash_Item_Item_0_8, HashtableTypeInfo,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::hash_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::{
    BitMask, GroupSse2Impl, NonIterableBitMask, ctrl_t, ctrl_t_, op_ne,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    AllocPolicy, AllocPolicy_P_8_8_16_40, AllocPolicy_P_8_8_48_48, CommonFields, CommonFieldsGenerationInfoDisabled,
    Destruct_1, DtorPolicy, GrowSooTableToNextCapacityAndPrepareInsert, H2, NextCapacity, PolicyFunctions,
    PrepareInsertLarge, PrepareInsertLargeGenerationsEnabled, ProbeCapacity, SooControl, SwisstableGenerationsEnabled,
    TransferNRelocatable_8, TryFindNewIndexWithoutProbing_void, container_internal_raw_hash_set_5da91,
    kProbedElementIndexSentinel, probe, probe_seq_16, raw_hash_set_NodeHashSetPolicy_Item_hash_Item,
    raw_hash_set_NodeHashSetPolicy_Item_hash_Item_EmplaceDecomposable,
    raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator, raw_hash_set_e039_iterator,
};
use crate::third_party::abseil_cpp::absl::container::node_hash_map::NodeHashMapPolicy_5927;
use crate::third_party::abseil_cpp::absl::container::node_hash_set::NodeHashSetPolicy_Item;

impl AllocPolicy_P_8_8_16_40 {
    pub const container_internal_kP_c24b8: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 8,
            slot_align_mask: 7,
            soo_enabled: true,
            bits: 0,
            key_size: 16,
            value_size: 40,
        },
    };
}

pub static AllocPolicy_P_8_8_16_40_kP_: rt::Const<AllocPolicy> =
    rt::Const::new(AllocPolicy_P_8_8_16_40::container_internal_kP_c24b8);

impl AllocPolicy_P_8_8_48_48 {
    pub const container_internal_kP_9a1eb: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 8,
            slot_align_mask: 7,
            soo_enabled: true,
            bits: 0,
            key_size: 48,
            value_size: 48,
        },
    };
}

pub static AllocPolicy_P_8_8_48_48_kP_: rt::Const<AllocPolicy> =
    rt::Const::new(AllocPolicy_P_8_8_48_48::container_internal_kP_9a1eb);

impl DtorPolicy {
    #[inline]
    pub unsafe fn GetRef_f3ac() -> *const Self { Self::R_64e1() }

    #[inline]
    pub unsafe fn GetRef_b63b() -> *const Self { Self::R_27e5() }

    #[inline]
    pub unsafe fn R_64e1() -> *const Self { DtorPolicy_R_64e1_p.p() }

    #[inline]
    pub unsafe fn R_27e5() -> *const Self { DtorPolicy_R_27e5_p.p() }
}

pub static DtorPolicy_R_64e1_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy { slot_size: size_of::<*mut pair_61bd>() as u32, slot_align_mask: (align_of::<*mut pair_61bd>() - 1) as u16, destroy_slot: Some(container_internal_raw_hash_set_5da91::<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr>::container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_13504) });

pub static DtorPolicy_R_27e5_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<*mut Item>() as u32,
    slot_align_mask: (align_of::<*mut Item>() - 1) as u16,
    destroy_slot: Some(
        raw_hash_set_NodeHashSetPolicy_Item_hash_Item::container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_5ddab,
    ),
});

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
impl rt::Destroy for container_internal_raw_hash_set_5da91<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut container_internal_raw_hash_set_5da91<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr>,
    ) {
        container_internal_raw_hash_set_5da91::<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr>::container_internal_dtor_bb5a1(this)
    }
}

impl rt::Destroy for raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline(always)]
    unsafe fn destroy(this: *mut raw_hash_set_NodeHashSetPolicy_Item_hash_Item) {
        raw_hash_set_NodeHashSetPolicy_Item_hash_Item::container_internal_dtor_962dc(this)
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator {
    /// PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn container_internal_op_deref_const_5a38d(this: *const Self) -> *const Item {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).container_internal_unchecked_deref_const_505c2()
    }

    /// PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn container_internal_op_arrow_const_52b6d(this: *const Self) -> *const Item {
        Self::assert_is_full(this, c"operator->".as_ptr());
        Self::container_internal_op_deref_const_5a38d(this)
    }

    /// Dereferences the iterator without ABSL Hardening iterator invalidation
    /// checks.
    #[inline]
    pub unsafe fn container_internal_unchecked_deref_const_505c2(self) -> *const Item {
        common_policy_traits::<NodeHashSetPolicy_Item>::container_internal_element_T_85_63bd5::<Item>(self.slot_)
    }
}

impl raw_hash_set_e039_iterator {
    #[inline]
    pub unsafe fn container_internal_unchecked_deref_const_d441a(self) -> *mut pair_61bd {
        common_policy_traits::<NodeHashMapPolicy_5927>::container_internal_element_T_85_63bd5::<pair_61bd>(self.slot_)
    }
}

impl container_internal_raw_hash_set_5da91<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr> {
    #[inline]
    pub unsafe fn container_internal_dtor_bb5a1(this: *mut Self) {
        Self::container_internal_destructor_impl_bfabd(this);
    }

    #[inline]
    pub unsafe fn construct_16b5(
        this: *mut Self,
        slot: *mut *mut pair_61bd,
        args: piecewise_construct_t,
        args_3: tuple_pair_usize_Symbol_ptr_ref,
        args_4: __Cr_tuple_ae173,
    ) {
        let mut alloc_: allocator<pair_61bd> = allocator::<pair_61bd>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<NodeHashMapPolicy_5927>::construct_436f(&raw mut alloc_, slot, args, args_3, args_4);
    }

    #[inline]
    pub unsafe fn destroy_pair_61bd_ptr_ptr(this: *mut Self, slot: *mut *mut pair_61bd) {
        let mut alloc_: allocator<pair_61bd> = allocator::<pair_61bd>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<NodeHashMapPolicy_5927>::destroy_46b2(&raw mut alloc_, slot);
    }

    #[inline]
    pub unsafe fn container_internal_destructor_impl_bfabd(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits::<NodeHashMapPolicy_5927>::destroy_is_trivial::<false>()
                || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1(Self::common(this), Self::container_internal_GetDtorPolicy_2a93d());
    }

    #[inline(always)]
    pub unsafe fn equal_to_pair_usize_Symbol_ptr(
        this: *const Self,
        key: pair<usize, *mut Symbol>,
        slot: *mut *mut pair_61bd,
    ) -> bool {
        hash_policy_traits::<NodeHashMapPolicy_5927>::apply_e642(
            &mut {
                let mut v_1 = rt::room!(EqualElement_9964);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<equal_to_pair_usize_Symbol_ptr>(this);
                v_1
            },
            common_policy_traits::<NodeHashMapPolicy_5927>::container_internal_element_T_85_63bd5::<pair_61bd>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_pair_usize_Symbol_ptr(this: *const Self, key: *const pair<usize, *mut Symbol>) -> usize {
        HashElement_hash_pair_usize_Symbol_ptr_0_8::call_pair_usize_Symbol_ptr(
            &HashElement_hash_pair_usize_Symbol_ptr_0_8::container_internal_new_T_usize_42673(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_pair_61bd_ptr_ptr(this: *const Self, slot: *mut *mut pair_61bd) -> usize {
        hash_policy_traits::<NodeHashMapPolicy_5927>::apply_6b06(
            &mut HashElement_hash_pair_usize_Symbol_ptr_0_8::container_internal_new_T_usize_42673(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<NodeHashMapPolicy_5927>::container_internal_element_T_85_63bd5::<pair_61bd>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_pair_usize_Symbol_ptr(
        this: *mut Self,
        key: *const pair<usize, *mut Symbol>,
    ) -> pair<*mut *mut pair_61bd, bool> {
        let mut slot: *mut *mut pair_61bd = Self::container_internal_single_slot_33dcb::<pair_61bd>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::<*mut *mut pair_61bd, bool>::__Cr_new_T_T_155_a811d(slot, true);
            }
            true
        } else if Self::equal_to_pair_usize_Symbol_ptr(this, *key, slot) {
            return pair::<*mut *mut pair_61bd, bool>::__Cr_new_T_T_155_a811d(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKey_b7f8 = {
            let mut v_1 = rt::room!(HashKey_b7f8);
            _ = *Self::hash_ref(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot::<*mut pair_61bd>(GrowSooTableToNextCapacityAndPrepareInsert::<8>(
            Self::common(this),
            Self::container_internal_GetPolicyFunctions_3086c(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_b7f8::container_internal_GetHash_void_ptr_usize_33106),
            force_sampling,
        ));
        pair::<*mut *mut pair_61bd, bool>::__Cr_new_T_T_155_a811d(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_pair_usize_Symbol_ptr(
        this: *mut Self,
        key: *const pair<usize, *mut Symbol>,
    ) -> pair<*mut *mut pair_61bd, bool> {
        Self::find_or_prepare_insert_soo_pair_usize_Symbol_ptr(this, key)
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_pair_usize_Symbol_ptr(
        this: *mut Self,
        key: pair<usize, *mut Symbol>,
    ) -> pair<*mut *mut pair_61bd, bool> {
        Self::container_internal_prefetch_heap_block_const_66b13(this);
        let hash: usize = Self::hash_of_pair_usize_Symbol_ptr(this, &raw const key);
        let cap: usize = Self::container_internal_capacity_const_aa49f(this);
        let mut seq: probe_seq_16 = probe(ProbeCapacity { capacity: cap }, hash);
        let h2: u8 = H2(hash);
        let ctrl = Self::container_internal_control_const_7c38f(this) as *const ctrl_t;
        let slot_array: *mut *mut pair_61bd =
            Self::container_internal_slot_array_usize_const_060f1::<pair_61bd>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g: GroupSse2Impl = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask<u32, 16> = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::equal_to_pair_usize_Symbol_ptr(this, key, slot) {
                        return pair::<*mut *mut pair_61bd, bool>::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask<u32, 16> = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset: usize = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_3086c(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_b848(&mut {
                            let mut v_1 = rt::room!(HashKey_b7f8);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_3086c(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::<*mut *mut pair_61bd, bool>::__Cr_new_T_T_155_a811d(
                    Self::to_slot::<*mut pair_61bd>(slot),
                    true,
                );
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    /// Attempts to find `key` in the table; if it isn't found, returns an iterator
    /// where the value can be inserted into, with the control byte already set to
    /// `key`'s H2. Returns a bool indicating whether an insertion can take place.
    #[inline]
    pub unsafe fn find_or_prepare_insert_pair_usize_Symbol_ptr(
        this: *mut Self,
        key: *const pair<usize, *mut Symbol>,
    ) -> pair<*mut *mut pair_61bd, bool> {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_pair_usize_Symbol_ptr(this, key)
        } else {
            Self::find_or_prepare_insert_large_pair_usize_Symbol_ptr(this, *key)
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
    pub unsafe fn emplace_at_a228(
        this: *mut Self,
        slot: *mut *mut pair_61bd,
        args: piecewise_construct_t,
        args_3: tuple_pair_usize_Symbol_ptr_ref,
        args_4: __Cr_tuple_ae173,
    ) {
        Self::construct_16b5(this, slot, args, args_3, args_4);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    /// For use in raw_hash_map and friend functions.
    #[inline]
    pub unsafe fn unchecked_deref(it: raw_hash_set_e039_iterator) -> *mut pair_61bd {
        it.container_internal_unchecked_deref_const_d441a()
    }

    #[inline]
    pub unsafe fn container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_13504(
        set: *mut rt::c_void,
        slot: *mut rt::c_void,
    ) {
        let h = set as *mut Self;
        Self::destroy_pair_61bd_ptr_ptr(h, Self::to_slot::<*mut pair_61bd>(slot));
    }

    /// TODO(b/382423690): Try to type erase entire function or at least type erase
    /// by GetKey + Hash for memcpyable types.
    /// TODO(b/382423690): Try to type erase for big slots: sizeof(slot_type) > 16.
    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_735d4(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity: usize = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr: *mut *mut pair_61bd = Self::to_slot::<*mut pair_61bd>(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots: *mut *mut pair_61bd =
            Self::container_internal_slot_array_usize_const_060f1::<pair_61bd>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g: GroupSse2Impl = GroupSse2Impl::new(old_ctrl.add(group_index));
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
            let range_1: BitMask<u32, 16> = old_g.MaskFull();
            let mut begin_1: BitMask<u32, 16> = range_1.begin();
            let end_1: BitMask<u32, 16> = range_1.container_internal_end_const_ddf3a();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash: usize = Self::hash_of_pair_61bd_ptr_ptr(set, old_slot);
                    let new_index: usize =
                        TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer::<pair_61bd>(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetDtorPolicy_2a93d() -> *const DtorPolicy { DtorPolicy::GetRef_f3ac() }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_3086c() -> *const PolicyFunctions {
        raw_hash_set_e039_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item {
    #[inline]
    pub unsafe fn container_internal_dtor_962dc(this: *mut Self) {
        Self::container_internal_destructor_impl_abb2d(this);
    }

    /// This overload kicks in when the argument is an rvalue of init_type. Its
    /// purpose is to handle brace-init-list arguments.
    ///
    ///   flat_hash_map<std::string, int> s;
    ///   s.insert({"abc", 42});
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        value: *const Item,
    ) -> pair<raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator, bool> {
        Self::emplace_const_Item_0(this, value)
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
    pub unsafe fn emplace_const_Item_0(
        this: *mut Self,
        args: *const Item,
    ) -> pair<raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator, bool> {
        hash_policy_traits::<NodeHashSetPolicy_Item>::apply_7f2d(
            &mut raw_hash_set_NodeHashSetPolicy_Item_hash_Item_EmplaceDecomposable {
                s: this,
                _of: std::marker::PhantomData,
            },
            args,
        )
    }

    /// The API of find() has one extension: the type of the key argument doesn't
    /// have to be key_type. This is so called heterogeneous key support.
    #[inline]
    pub unsafe fn find_Item(
        this: *mut Self,
        key: *const Item,
    ) -> raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator {
        if Self::is_small(this) {
            return Self::find_small_Item(this, key);
        }
        Self::find_large_Item_ref(this, key)
    }

    #[inline]
    pub unsafe fn construct_const_Item(this: *mut Self, slot: *mut *mut Item, args: *const Item) {
        let mut alloc_: allocator<Item> = allocator::<Item>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<NodeHashSetPolicy_Item>::construct_allocator_Item_const_Item(
            &raw mut alloc_,
            slot,
            args,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self, slot: *mut *mut Item) {
        let mut alloc_: allocator<Item> = allocator::<Item>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<NodeHashSetPolicy_Item>::destroy_allocator_Item(&raw mut alloc_, slot);
    }

    /// TODO(b/289225379): consider having a helper class that has the impls for
    /// SOO functionality.
    #[inline(always)]
    pub unsafe fn find_small_Item(
        this: *mut Self,
        key: *const Item,
    ) -> raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator {
        if Self::empty_when_small(this)
            || !Self::equal_to_Item(this, key, Self::container_internal_single_slot_33dcb::<Item>(this))
        {
            Self::end::<*mut Item>(this)
        } else {
            Self::container_internal_single_iterator_cbe0f(this)
        }
    }

    #[inline]
    pub unsafe fn find_large_Item_ref(
        this: *mut Self,
        key: *const Item,
    ) -> raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator {
        Self::container_internal_prefetch_heap_block_const_66b13(this);
        let hash: usize = Self::hash_of_Item(this, key);
        let cap: usize = (*Self::common(this)).capacity();
        let mut seq: probe_seq_16 = probe(ProbeCapacity { capacity: cap }, hash);
        let h2: u8 = H2(hash);
        let ctrl: *mut ctrl_t = Self::container_internal_control_const_7c38f(this);
        let slot_array: *mut *mut Item = Self::container_internal_slot_array_usize_const_060f1::<Item>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g: GroupSse2Impl = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_: BitMask<u32, 16> = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let offset: usize = probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    );
                    if Self::equal_to_Item(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<*mut Item>(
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
                return Self::end::<*mut Item>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn container_internal_destructor_impl_abb2d(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::is_small(this)
            && (common_policy_traits::<NodeHashSetPolicy_Item>::destroy_is_trivial::<false>()
                || Self::empty_when_small(this))
        {
            return;
        }
        Destruct_1(Self::common(this), Self::container_internal_GetDtorPolicy_d0061());
    }

    #[inline(always)]
    pub unsafe fn equal_to_Item(this: *const Self, key: *const Item, slot: *mut *mut Item) -> bool {
        hash_policy_traits::<NodeHashSetPolicy_Item>::apply_c46a(
            &mut {
                let mut v_1 = rt::room!(EqualElement_Item_equal_to_Item);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<__Cr_equal_to_7c429<Item>>(this);
                v_1
            },
            common_policy_traits::<NodeHashSetPolicy_Item>::container_internal_element_T_85_63bd5::<Item>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_Item(this: *const Self, key: *const Item) -> usize {
        HashElement_hash_Item_0_8::call_Item(
            &HashElement_hash_Item_0_8::container_internal_new_T_usize_42673(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            key,
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of(this: *const Self, slot: *mut *mut Item) -> usize {
        hash_policy_traits::<NodeHashSetPolicy_Item>::apply_fda0(
            &mut HashElement_hash_Item_0_8::container_internal_new_T_usize_42673(
                *Self::hash_ref_const(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<NodeHashSetPolicy_Item>::container_internal_element_T_85_63bd5::<Item>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_Item(this: *mut Self, key: *const Item) -> pair<*mut *mut Item, bool> {
        let mut slot: *mut *mut Item = Self::container_internal_single_slot_33dcb::<Item>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::<*mut *mut Item, bool>::__Cr_new_T_T_155_a811d(slot, true);
            }
            true
        } else if Self::equal_to_Item(this, key, slot) {
            return pair::<*mut *mut Item, bool>::__Cr_new_T_T_155_a811d(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKey_hash_Item_Item_0_8 = {
            let mut v_1 = rt::room!(HashKey_hash_Item_Item_0_8);
            _ = *Self::hash_ref(this);
            v_1.key = key;
            v_1
        };
        slot = Self::to_slot::<*mut Item>(GrowSooTableToNextCapacityAndPrepareInsert::<8>(
            Self::common(this),
            Self::container_internal_GetPolicyFunctions_81873(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_hash_Item_Item_0_8::container_internal_GetHash_void_ptr_usize_fbf33),
            force_sampling,
        ));
        pair::<*mut *mut Item, bool>::__Cr_new_T_T_155_a811d(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_Item(this: *mut Self, key: *const Item) -> pair<*mut *mut Item, bool> {
        Self::find_or_prepare_insert_soo_Item(this, key)
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_Item_ref(
        this: *mut Self,
        key: *const Item,
    ) -> pair<*mut *mut Item, bool> {
        Self::container_internal_prefetch_heap_block_const_66b13(this);
        let hash: usize = Self::hash_of_Item(this, key);
        let cap: usize = Self::container_internal_capacity_const_aa49f(this);
        let mut seq: probe_seq_16 = probe(ProbeCapacity { capacity: cap }, hash);
        let h2: u8 = H2(hash);
        let ctrl = Self::container_internal_control_const_7c38f(this) as *const ctrl_t;
        let slot_array: *mut *mut Item = Self::container_internal_slot_array_usize_const_060f1::<Item>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g: GroupSse2Impl = GroupSse2Impl::new(ctrl.add(probe_seq_16::offset(&raw const seq)));
            PrefetchToLocalCache(slot_array.add(probe_seq_16::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask<u32, 16> = g.Match(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq_16::offset_usize(
                        &raw const seq,
                        match_.container_internal_op_deref_const_a6164() as usize,
                    ));
                    if Self::equal_to_Item(this, key, slot) {
                        return pair::<*mut *mut Item, bool>::__Cr_new_T_T_155_a811d(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask<u32, 16> = g.MaskEmpty();
            if mask_empty.to_bool() {
                let target_group_offset: usize = probe_seq_16::offset(&raw const seq);
                let slot: *mut rt::c_void = if SwisstableGenerationsEnabled() {
                    PrepareInsertLargeGenerationsEnabled(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_81873(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_hash_Item_Item_0_8_void(&mut {
                            let mut v_1 = rt::room!(HashKey_hash_Item_Item_0_8);
                            _ = *Self::hash_ref(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_81873(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::<*mut *mut Item, bool>::__Cr_new_T_T_155_a811d(Self::to_slot::<*mut Item>(slot), true);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_Item(this: *mut Self, key: *const Item) -> pair<*mut *mut Item, bool> {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_Item(this, key)
        } else {
            Self::find_or_prepare_insert_large_Item_ref(this, key)
        }
    }

    #[inline]
    pub unsafe fn emplace_at_const_Item(this: *mut Self, slot: *mut *mut Item, args: *const Item) {
        Self::construct_const_Item(this, slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn container_internal_single_iterator_cbe0f(
        this: *mut Self,
    ) -> raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator {
        raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator::new_ctrl_t_ptr(
            SooControl(),
            Self::container_internal_single_slot_33dcb::<Item>(this),
            (*(Self::common(this) as *const CommonFieldsGenerationInfoDisabled)).generation_ptr(),
        )
    }

    #[inline]
    pub unsafe fn container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_5ddab(
        set: *mut rt::c_void,
        slot: *mut rt::c_void,
    ) {
        let h = set as *mut Self;
        Self::destroy(h, Self::to_slot::<*mut Item>(slot));
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_48deb(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity: usize = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr: *mut *mut Item = Self::to_slot::<*mut Item>(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots: *mut *mut Item =
            Self::container_internal_slot_array_usize_const_060f1::<Item>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g: GroupSse2Impl = GroupSse2Impl::new(old_ctrl.add(group_index));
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
            let range_1: BitMask<u32, 16> = old_g.MaskFull();
            let mut begin_1: BitMask<u32, 16> = range_1.begin();
            let end_1: BitMask<u32, 16> = range_1.container_internal_end_const_ddf3a();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index: u32 = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash: usize = Self::hash_of(set, old_slot);
                    let new_index: usize =
                        TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer::<Item>(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetDtorPolicy_d0061() -> *const DtorPolicy { DtorPolicy::GetRef_b63b() }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_81873() -> *const PolicyFunctions {
        raw_hash_set_NodeHashSetPolicy_Item_hash_Item_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_NodeHashSetPolicy_Item_hash_Item_EmplaceDecomposable {
    #[inline]
    pub unsafe fn call_Item_const_Item(
        this: *const Self,
        key: *const Item,
        args: *const Item,
    ) -> pair<raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator, bool> {
        let res: pair<*mut *mut Item, bool> =
            raw_hash_set_NodeHashSetPolicy_Item_hash_Item::find_or_prepare_insert_Item((*this).s, key);
        if res.second {
            raw_hash_set_NodeHashSetPolicy_Item_hash_Item::emplace_at_const_Item((*this).s, res.first, args);
        }
        pair::<raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_NodeHashSetPolicy_Item_hash_Item::non_iterable_iterator_at_slot::<*mut Item>(
                (*this).s,
                res.first,
            ),
            res.second,
        )
    }
}

pub static raw_hash_set_e039_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<*mut pair_61bd>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedDerefAndApplyToSlotFn_b879), transfer_n: Some(TransferNRelocatable_8), alloc_policy: AllocPolicy_P_8_8_16_40_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(container_internal_raw_hash_set_5da91::<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr>::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_735d4) });

pub static raw_hash_set_NodeHashSetPolicy_Item_hash_Item_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<*mut Item>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedDerefAndApplyToSlotFn_hash_Item_Item_0_8), transfer_n: Some(TransferNRelocatable_8), alloc_policy: AllocPolicy_P_8_8_48_48_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_NodeHashSetPolicy_Item_hash_Item::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_48deb) });
