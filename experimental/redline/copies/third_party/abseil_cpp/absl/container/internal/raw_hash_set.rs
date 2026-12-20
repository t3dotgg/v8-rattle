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

use crate::experimental::redline::copies::lib::__iterator::distance::distance_const_iterator;
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    TypeErasedApplyToSlotFn_Hash_Binding_ptr_1_0, TypeErasedApplyToSlotFn_Hash_Scope_ptr_1_0,
    TypeErasedApplyToSlotFn_Hash_const_Binding_ptr_1_0, TypeErasedApplyToSlotFn_Hash_const_Node_ptr_1_0,
    TypeErasedApplyToSlotFn_StringHash_string_view_1_0,
};
use crate::experimental::redline::fast::ast::{Identifier, Node};
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_c1179;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::allocator::{
    allocator, allocator_8b30, allocator_pair_const_Node_ptr_Node_ptr, allocator_string_view,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::{
    pair, pair_9287, pair_const_string_view_Binding_ptr, pair_ebbf, pair_string_view_ptr_bool,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::prefetch::PrefetchToLocalCache;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_280ac;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::lib::x86_64_linux_gnu::bits::string_fortified::memset;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    AllocPolicy_P_16_8_8_16_kP_, AllocPolicy_P_24_8_8_24_kP_, AllocPolicy_P_8_8_8_8_kP_, TransferNRelocatable_16,
    TransferNRelocatable_24,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy_string_view_Binding_ptr;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetPolicy_string_view, flat_hash_set_string_view_8258,
};
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    common_policy_traits, common_policy_traits_517e, common_policy_traits_53d9,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_Identifier_ptr_Eq, EqualElement_string_StringEq, EqualElement_string_view_StringEq,
    HashElement_StringHash_1_0, HashKey_Hash_Node_ptr_1_0, HashKey_Hash_Scope_ptr_1_0,
    HashKey_StringHash_string_view_1_0, HashtableTypeInfo, container_internal_HashKey_Hash_Binding_ptr_1_0_28521,
    container_internal_HashKey_Hash_Binding_ptr_1_0_6cfcb, map_slot_type, map_slot_type_string_view_Binding_ptr,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEq_Eq, HashEq_Hash, StringEq, StringHash,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::{
    hash_policy_traits, hash_policy_traits_6670,
};
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::{
    BitMask, GroupSse2Impl, ctrl_t, ctrl_t_, op_ne,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    AllocPolicy, AllocPolicy_P_16_8_16_16, AllocPolicy_P_24_8_16_24, CommonFields, Destruct_0, DtorPolicy,
    GrowSooTableToNextCapacityAndPrepareInsert, H2, NextCapacity, PolicyFunctions, PrepareInsertLarge,
    PrepareInsertLargeGenerationsEnabled, PrepareInsertSmallNonSoo, ProbeCapacity, ReserveTableToFitNewSize,
    SwisstableGenerationsEnabled, TransferNRelocatable_8, TryFindNewIndexWithoutProbing_void,
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_2711f, container_internal_raw_hash_set_60269,
    container_internal_raw_hash_set_EmplaceDecomposable_fa565, container_internal_raw_hash_set_const_iterator_3b3d9,
    container_internal_raw_hash_set_iterator_4711d, kProbedElementIndexSentinel, probe, probe_seq_16,
    raw_hash_set_3ce2, raw_hash_set_3ce2_iterator, raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator,
    raw_hash_set_FlatHashSetPolicy_const_Node_ptr_const_iterator,
    raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator, raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
    raw_hash_set_FlatHashSetPolicy_string_view_iterator, raw_hash_set_ae75, raw_hash_set_f1e5_const_iterator,
    raw_hash_set_f1e5_iterator,
};

pub unsafe fn SelectReservationSizeForIterRange_const_iterator(
    first: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
    last: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
    reservation_size: usize,
) -> usize {
    if reservation_size != 0 {
        return reservation_size;
    }
    if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
        return distance_const_iterator(first, last) as usize;
    }
    0
}

pub unsafe fn SelectReservationSizeForIterRange_59a0(
    first: __wrap_iter<*const *mut Binding>,
    last: __wrap_iter<*const *mut Binding>,
    reservation_size: usize,
) -> usize {
    if reservation_size != 0 {
        return reservation_size;
    }
    if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
        return __Cr_distance_T_T_73_c1179::<*mut Binding>(first, last) as usize;
    }
    0
}

impl AllocPolicy_P_16_8_16_16 {
    pub const container_internal_kP_a92cb: AllocPolicy = AllocPolicy {
        base: HashtableTypeInfo {
            slot_size: 16,
            slot_align_mask: 7,
            soo_enabled: false,
            bits: 0,
            key_size: 16,
            value_size: 16,
        },
    };
}

pub static AllocPolicy_P_16_8_16_16_kP_: rt::Const<AllocPolicy> =
    rt::Const::new(AllocPolicy_P_16_8_16_16::container_internal_kP_a92cb);

impl AllocPolicy_P_24_8_16_24 {
    pub const container_internal_kP_83f51: AllocPolicy = AllocPolicy {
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

pub static AllocPolicy_P_24_8_16_24_kP_: rt::Const<AllocPolicy> =
    rt::Const::new(AllocPolicy_P_24_8_16_24::container_internal_kP_83f51);

impl DtorPolicy {
    #[inline]
    pub unsafe fn GetRef_23d8() -> *const Self { Self::R_2fbe() }

    #[inline]
    pub unsafe fn R_2fbe() -> *const Self { DtorPolicy_R_2fbe_p.p() }
}

pub static DtorPolicy_R_2fbe_p: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut Scope, flat_hash_set_string_view_8258>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut Scope, flat_hash_set_string_view_8258>>() - 1) as u16,
    destroy_slot: Some(raw_hash_set_ae75::container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_b70b4),
});

impl raw_hash_set_FlatHashSetPolicy_string_view_const_iterator {
    #[inline]
    pub unsafe fn container_internal_op_deref_const_28f20(
        this: *const Self,
    ) -> *const basic_string_view<i8, char_traits_i8> {
        raw_hash_set_FlatHashSetPolicy_string_view_iterator::container_internal_op_deref_const_e3293(
            &raw const (*this).inner_,
        )
    }
}

impl container_internal_raw_hash_set_60269<FlatHashSetPolicy<*const Binding>> {
    #[inline]
    pub unsafe fn ctor_usize_Hash_ref_Eq_ref_allocator_const_Binding_p(
        this: *mut Self,
        reservation_size: usize,
        hash: HashEq_Hash<*const Binding>,
        eq: HashEq_Eq<*const Binding>,
        alloc_: allocator<*const Binding>,
    ) {
        (*this).common_ = CommonFields::CreateDefault_1();
        _ = allocator::<i8>::new::<*const Binding>(alloc_);
        if reservation_size > Self::DefaultCapacity::<*const Binding>() {
            ReserveTableToFitNewSize(
                Self::common(this),
                Self::container_internal_GetPolicyFunctions_f367d(),
                reservation_size,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor_f317(
        this: *mut Self,
        first: __wrap_iter<*const *mut Binding>,
        last: __wrap_iter<*const *mut Binding>,
        reservation_size: usize,
        hash: HashEq_Hash<*const Binding>,
        eq: HashEq_Eq<*const Binding>,
        alloc_: allocator<*const Binding>,
    ) {
        Self::ctor_usize_Hash_ref_Eq_ref_allocator_const_Binding_p(
            this,
            SelectReservationSizeForIterRange_59a0(first, last, reservation_size),
            hash,
            eq,
            alloc_,
        );
        Self::insert_f1f1(this, first, last);
    }

    #[inline]
    pub unsafe fn insert_f1f1(
        this: *mut Self,
        first: __wrap_iter<*const *mut Binding>,
        last: __wrap_iter<*const *mut Binding>,
    ) {
        Self::insert_range_7a5a(this, first, last);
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
    pub unsafe fn emplace_Binding_ptr_ref_0(
        this: *mut Self,
        args: *const *mut Binding,
    ) -> pair<raw_hash_set_f1e5_iterator, bool> {
        hash_policy_traits::<FlatHashSetPolicy<*const Binding>>::apply_95b7(
            &mut container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy<*const Binding>> {
                s: this,
                _of: std::marker::PhantomData,
            },
            args,
        )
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
    pub unsafe fn container_internal_count_Binding_ptr_Binding_ptr_ref_const_3478_1dc74(
        this: *const Self,
        key: *const *mut Binding,
    ) -> usize {
        (if Self::contains_Binding_ptr(this, key) { 1i32 } else { 0i32 }) as usize
    }

    #[inline]
    pub unsafe fn find_Binding_ptr(this: *const Self, key: *const *mut Binding) -> raw_hash_set_f1e5_const_iterator {
        raw_hash_set_f1e5_const_iterator::new(Self::container_internal_find_T_3509_8d6e1(this as *mut Self, key))
    }

    #[inline]
    pub unsafe fn contains_Binding_ptr(this: *const Self, key: *const *mut Binding) -> bool {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::find_Binding_ptr(this, key).unchecked_equals(Self::end_const::<*const Binding>(this))
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_or_prepare_insert_soo_Binding_ptr_Binding_ptr_ref_3914_0f491(
        this: *mut Self,
        key: *const *mut Binding,
    ) -> pair<*mut *const Binding, bool> {
        let mut slot = Self::single_slot::<*const Binding>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::<*mut *const Binding, bool>::__Cr_new_T_T_155_a811d(slot, true);
            }
            true
        } else if Self::container_internal_equal_to_T_T_const_3790_cf8cd(this, *key, slot) {
            return pair::<*mut *const Binding, bool>::__Cr_new_T_T_155_a811d(slot, false);
        } else {
            false
        };
        let mut hash_key: container_internal_HashKey_Hash_Binding_ptr_1_0_28521 = {
            let mut v_1 = rt::room!(container_internal_HashKey_Hash_Binding_ptr_1_0_28521);
            _ = *Self::hash_ref::<HashEq_Hash<*const Binding>>(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot::<*const Binding>(GrowSooTableToNextCapacityAndPrepareInsert::<8>(
            Self::common(this),
            Self::container_internal_GetPolicyFunctions_f367d(),
            &raw mut hash_key as *mut rt::c_void,
            Some(
                container_internal_HashKey_Hash_Binding_ptr_1_0_28521::container_internal_GetHash_void_ptr_usize_03636,
            ),
            force_sampling,
        ));
        pair::<*mut *const Binding, bool>::__Cr_new_T_T_155_a811d(slot, true)
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_or_prepare_insert_small_Binding_ptr_Binding_ptr_ref_3943_2e9b5(
        this: *mut Self,
        key: *const *mut Binding,
    ) -> pair<*mut *const Binding, bool> {
        Self::container_internal_find_or_prepare_insert_soo_Binding_ptr_Binding_ptr_ref_3914_0f491(this, key)
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_large_Binding_ptr_Binding_ptr_3960_3ce56(
        this: *mut Self,
        key: *mut Binding,
    ) -> pair<*mut *const Binding, bool> {
        Self::prefetch_heap_block(this);
        let hash = Self::container_internal_hash_of_T_const_3796_c4c1b::<Binding, *const Binding>(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<*const Binding>(this, cap);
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
                    if Self::container_internal_equal_to_T_T_const_3790_cf8cd(this, key, slot) {
                        return pair::<*mut *const Binding, bool>::__Cr_new_T_T_155_a811d(slot, false);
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
                        Self::container_internal_GetPolicyFunctions_f367d(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_dc6d(&mut {
                            let mut v_1 = rt::room!(container_internal_HashKey_Hash_Binding_ptr_1_0_28521);
                            _ = *Self::hash_ref::<HashEq_Hash<*const Binding>>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_f367d(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::<*mut *const Binding, bool>::__Cr_new_T_T_155_a811d(
                    Self::to_slot::<*const Binding>(slot),
                    true,
                );
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn insert_range_7a5a(
        this: *mut Self,
        mut first: __wrap_iter<*const *mut Binding>,
        last: __wrap_iter<*const *mut Binding>,
    ) {
        while !__Cr_op_eq_T_T_1f82b::<*mut Binding>(first, last) {
            Self::emplace_Binding_ptr_ref_0(this, first.op_deref());
            __wrap_iter::<*const *mut Binding>::__Cr_op_inc_9f5ff(&raw mut first);
        }
    }

    /// Attempts to find `key` in the table; if it isn't found, returns an iterator
    /// where the value can be inserted into, with the control byte already set to
    /// `key`'s H2. Returns a bool indicating whether an insertion can take place.
    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_Binding_ptr_Binding_ptr_ref_4048_9444f(
        this: *mut Self,
        key: *const *mut Binding,
    ) -> pair<*mut *const Binding, bool> {
        if Self::is_small(this) {
            Self::container_internal_find_or_prepare_insert_small_Binding_ptr_Binding_ptr_ref_3943_2e9b5(this, key)
        } else {
            Self::container_internal_find_or_prepare_insert_large_Binding_ptr_Binding_ptr_3960_3ce56(this, *key)
        }
    }

    /// TODO(b/382423690): Try to type erase entire function or at least type erase
    /// by GetKey + Hash for memcpyable types.
    /// TODO(b/382423690): Try to type erase for big slots: sizeof(slot_type) > 16.
    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_a40eb(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<*const Binding>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*const Binding>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            memset(new_ctrl.add(group_index) as *mut rt::c_void, ctrl_t_::kEmpty as i32, GroupSse2Impl::kWidth);
            memset(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::container_internal_hash_of_T_const_5054d(set, old_slot);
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
    pub unsafe fn container_internal_GetPolicyFunctions_f367d() -> *const PolicyFunctions {
        raw_hash_set_f1e5_GetPolicyFunctions_value.p()
    }
}

impl container_internal_raw_hash_set_60269<FlatHashSetPolicy_string_view> {
    #[inline]
    pub unsafe fn container_internal_ctor_usize_StringHash_ref_StringEq_ref_allocator_str_2740a(
        this: *mut Self,
        reservation_size: usize,
        hash: StringHash,
        eq: StringEq,
        alloc_: allocator_string_view,
    ) {
        (*this).common_ = CommonFields::CreateDefault_0();
        _ = allocator::<i8>::new::<basic_string_view<i8, char_traits_i8>>(alloc_);
        if reservation_size > Self::DefaultCapacity::<basic_string_view<i8, char_traits_i8>>() {
            ReserveTableToFitNewSize(
                Self::common(this),
                Self::container_internal_GetPolicyFunctions_f57be(),
                reservation_size,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor_const_iterator(
        this: *mut Self,
        first: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
        last: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
        reservation_size: usize,
        hash: *const StringHash,
        eq: *const StringEq,
        alloc_: *const allocator_string_view,
    ) {
        Self::container_internal_ctor_usize_StringHash_ref_StringEq_ref_allocator_str_2740a(
            this,
            SelectReservationSizeForIterRange_const_iterator(first, last, reservation_size),
            *hash,
            *eq,
            *alloc_,
        );
        Self::insert_const_iterator(this, first, last);
    }

    /// This overload kicks in when the argument is an rvalue of init_type. Its
    /// purpose is to handle brace-init-list arguments.
    ///
    ///   flat_hash_map<std::string, int> s;
    ///   s.insert({"abc", 42});
    #[inline]
    pub unsafe fn insert_string_view(
        this: *mut Self,
        mut value: basic_string_view<i8, char_traits_i8>,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_string_view_iterator, bool> {
        Self::emplace_string_view_0(this, &raw mut value)
    }

    #[inline]
    pub unsafe fn insert_const_iterator(
        this: *mut Self,
        first: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
        last: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
    ) {
        Self::insert_range_const_iterator(this, first, last);
    }

    #[inline]
    pub unsafe fn emplace_string_view_ref_0(
        this: *mut Self,
        args: *const basic_string_view<i8, char_traits_i8>,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_string_view_iterator, bool> {
        hash_policy_traits::<FlatHashSetPolicy_string_view>::apply_b657(
            &mut container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy_string_view> {
                s: this,
                _of: std::marker::PhantomData,
            },
            args,
        )
    }

    #[inline]
    pub unsafe fn emplace_string_view_0(
        this: *mut Self,
        args: *mut basic_string_view<i8, char_traits_i8>,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_string_view_iterator, bool> {
        hash_policy_traits::<FlatHashSetPolicy_string_view>::apply_733c(
            &mut container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy_string_view> {
                s: this,
                _of: std::marker::PhantomData,
            },
            args,
        )
    }

    #[inline]
    pub unsafe fn count_string(this: *const Self, key: *const basic_string<i8>) -> usize {
        (if Self::container_internal_contains_string_string_ref_const_3528_a6182(this, key) { 1i32 } else { 0i32 })
            as usize
    }

    #[inline]
    pub unsafe fn count_string_view(this: *const Self, key: *const basic_string_view<i8, char_traits_i8>) -> usize {
        (if Self::container_internal_contains_string_view_string_view_ref_const_3528_5570a(this, key) {
            1i32
        } else {
            0i32
        }) as usize
    }

    /// The API of find() has one extension: the type of the key argument doesn't
    /// have to be key_type. This is so called heterogeneous key support.
    #[inline]
    pub unsafe fn container_internal_find_string_string_ref_3509_f11bb(
        this: *mut Self,
        key: *const basic_string<i8>,
    ) -> raw_hash_set_FlatHashSetPolicy_string_view_iterator {
        if Self::is_small(this) {
            return Self::container_internal_find_small_string_string_ref_3669_b0b54(this, key);
        }
        Self::container_internal_find_large_string_view_string_view_3676_24db3(
            this,
            <basic_string<i8>>::to_string_view(key),
        )
    }

    #[inline]
    pub unsafe fn container_internal_find_string_view_string_view_ref_3509_f1753(
        this: *mut Self,
        key: *const basic_string_view<i8, char_traits_i8>,
    ) -> raw_hash_set_FlatHashSetPolicy_string_view_iterator {
        if Self::is_small(this) {
            return Self::container_internal_find_small_string_view_string_view_ref_3669_a0b93(this, key);
        }
        Self::container_internal_find_large_string_view_string_view_3676_24db3(this, *key)
    }

    #[inline]
    pub unsafe fn container_internal_find_string_string_ref_const_3522_523dc(
        this: *const Self,
        key: *const basic_string<i8>,
    ) -> raw_hash_set_FlatHashSetPolicy_string_view_const_iterator {
        raw_hash_set_FlatHashSetPolicy_string_view_const_iterator::new(
            Self::container_internal_find_string_string_ref_3509_f11bb(this as *mut Self, key),
        )
    }

    #[inline]
    pub unsafe fn container_internal_find_string_view_string_view_ref_const_3522_53c7a(
        this: *const Self,
        key: *const basic_string_view<i8, char_traits_i8>,
    ) -> raw_hash_set_FlatHashSetPolicy_string_view_const_iterator {
        raw_hash_set_FlatHashSetPolicy_string_view_const_iterator::new(
            Self::container_internal_find_string_view_string_view_ref_3509_f1753(this as *mut Self, key),
        )
    }

    #[inline]
    pub unsafe fn container_internal_contains_string_string_ref_const_3528_a6182(
        this: *const Self,
        key: *const basic_string<i8>,
    ) -> bool {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::container_internal_find_string_string_ref_const_3522_523dc(this, key)
            .unchecked_equals(Self::end_const::<basic_string_view<i8, char_traits_i8>>(this))
    }

    #[inline]
    pub unsafe fn container_internal_contains_string_view_string_view_ref_const_3528_5570a(
        this: *const Self,
        key: *const basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::container_internal_find_string_view_string_view_ref_const_3522_53c7a(this, key)
            .unchecked_equals(Self::end_const::<basic_string_view<i8, char_traits_i8>>(this))
    }

    #[inline]
    pub unsafe fn transfer_string_view_ptr(
        this: *mut Self,
        to: *mut basic_string_view<i8, char_traits_i8>,
        from: *mut basic_string_view<i8, char_traits_i8>,
    ) {
        let mut alloc_ = allocator_string_view::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicy_string_view>::container_internal_transfer_T_T_T_76_2a9c9::<
            allocator_string_view,
        >(&raw mut alloc_, to, from);
    }

    /// TODO(b/289225379): consider having a helper class that has the impls for
    /// SOO functionality.
    #[inline(always)]
    pub unsafe fn container_internal_find_small_string_string_ref_3669_b0b54(
        this: *mut Self,
        key: *const basic_string<i8>,
    ) -> raw_hash_set_FlatHashSetPolicy_string_view_iterator {
        if Self::empty_when_small(this)
            || !Self::equal_to_string_string_view_ptr(
                this,
                key,
                Self::single_slot::<basic_string_view<i8, char_traits_i8>>(this),
            )
        {
            Self::end::<basic_string_view<i8, char_traits_i8>>(this)
        } else {
            Self::single_iterator::<basic_string_view<i8, char_traits_i8>>(this)
        }
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_small_string_view_string_view_ref_3669_a0b93(
        this: *mut Self,
        key: *const basic_string_view<i8, char_traits_i8>,
    ) -> raw_hash_set_FlatHashSetPolicy_string_view_iterator {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot::<basic_string_view<i8, char_traits_i8>>(this);
                Self::equal_to_string_view_string_view_ptr(this, *key, a_2)
            }
        {
            Self::end::<basic_string_view<i8, char_traits_i8>>(this)
        } else {
            Self::single_iterator::<basic_string_view<i8, char_traits_i8>>(this)
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_large_string_view_string_view_3676_24db3(
        this: *mut Self,
        key: basic_string_view<i8, char_traits_i8>,
    ) -> raw_hash_set_FlatHashSetPolicy_string_view_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_string_view_ref(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<basic_string_view<i8, char_traits_i8>>(this, cap);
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
                    if Self::equal_to_string_view_string_view_ptr(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<basic_string_view<i8, char_traits_i8>>(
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
                return Self::end::<basic_string_view<i8, char_traits_i8>>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn equal_to_string_string_view_ptr(
        this: *const Self,
        key: *const basic_string<i8>,
        slot: *mut basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        hash_policy_traits::<FlatHashSetPolicy_string_view>::apply_f9b2(
            &mut {
                let mut v_1 = rt::room!(EqualElement_string_StringEq);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<StringEq>(this);
                v_1
            },
            common_policy_traits::<FlatHashSetPolicy_string_view>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn equal_to_string_view_string_view_ptr(
        this: *const Self,
        key: basic_string_view<i8, char_traits_i8>,
        slot: *mut basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        hash_policy_traits::<FlatHashSetPolicy_string_view>::apply_42c7(
            {
                let mut v_1 = rt::room!(EqualElement_string_view_StringEq);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<StringEq>(this);
                v_1
            },
            common_policy_traits::<FlatHashSetPolicy_string_view>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_string_view_ptr(
        this: *const Self,
        slot: *mut basic_string_view<i8, char_traits_i8>,
    ) -> usize {
        hash_policy_traits::<FlatHashSetPolicy_string_view>::apply_eeb6(
            &mut HashElement_StringHash_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<StringHash>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashSetPolicy_string_view>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_or_prepare_insert_small_string_view_string_view_ref_3943_a6c2c(
        this: *mut Self,
        key: *const basic_string_view<i8, char_traits_i8>,
    ) -> pair_string_view_ptr_bool {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot::<basic_string_view<i8, char_traits_i8>>(this);
            if Self::equal_to_string_view_string_view_ptr(this, *key, a_2) {
                return pair_string_view_ptr_bool::__Cr_new_T_T_155_a811d(
                    Self::single_slot::<basic_string_view<i8, char_traits_i8>>(this),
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
        pair_string_view_ptr_bool::__Cr_new_T_T_155_a811d(
            Self::to_slot::<basic_string_view<i8, char_traits_i8>>(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::container_internal_GetPolicyFunctions_f57be(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_StringHash_string_view_1_0::container_internal_GetHash_void_ptr_usize_ee89d),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_large_string_view_string_view_3960_efa61(
        this: *mut Self,
        key: basic_string_view<i8, char_traits_i8>,
    ) -> pair_string_view_ptr_bool {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_string_view_ref(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<basic_string_view<i8, char_traits_i8>>(this, cap);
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
                    if Self::equal_to_string_view_string_view_ptr(this, key, slot) {
                        return pair_string_view_ptr_bool::__Cr_new_T_T_155_a811d(slot, false);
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
                        Self::container_internal_GetPolicyFunctions_f57be(),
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
                        Self::container_internal_GetPolicyFunctions_f57be(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_string_view_ptr_bool::__Cr_new_T_T_155_a811d(
                    Self::to_slot::<basic_string_view<i8, char_traits_i8>>(slot),
                    true,
                );
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn insert_range_const_iterator(
        this: *mut Self,
        mut first: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
        last: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
    ) {
        while container_internal_op_ne_const_iterator_ref_const_iterator_ref_2711f::<
            FlatHashSetPolicy_string_view,
            basic_string_view<i8, char_traits_i8>,
        >(&raw const first, &raw const last)
        {
            Self::emplace_string_view_ref_0(
                this,
                raw_hash_set_FlatHashSetPolicy_string_view_const_iterator::container_internal_op_deref_const_28f20(
                    &raw const first,
                ),
            );
            raw_hash_set_FlatHashSetPolicy_string_view_const_iterator::op_inc(&raw mut first);
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_string_view_string_view_ref_4048_ad547(
        this: *mut Self,
        key: *const basic_string_view<i8, char_traits_i8>,
    ) -> pair_string_view_ptr_bool {
        if Self::is_small(this) {
            Self::container_internal_find_or_prepare_insert_small_string_view_string_view_ref_3943_a6c2c(this, key)
        } else {
            Self::container_internal_find_or_prepare_insert_large_string_view_string_view_3960_efa61(this, *key)
        }
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_cf189(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<basic_string_view<i8, char_traits_i8>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<basic_string_view<i8, char_traits_i8>>(set, new_capacity);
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
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_string_view_ptr(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_string_view_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_f57be() -> *const PolicyFunctions {
        raw_hash_set_FlatHashSetPolicy_string_view_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_ae75 {
    #[inline]
    pub unsafe fn container_internal_dtor_20251(this: *mut Self) {
        Self::container_internal_destructor_impl_5cbb6(this);
    }

    #[inline]
    pub unsafe fn construct_3195(
        this: *mut Self,
        slot: *mut map_slot_type<*mut Scope, flat_hash_set_string_view_8258>,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_39ed7<*const *mut Scope>,
        args_4: *mut __Cr_tuple_ae173,
    ) {
        let mut alloc_ = allocator_8b30::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits_53d9::construct_c963(&raw mut alloc_, slot, args, args_3, args_4);
    }

    #[inline]
    pub unsafe fn destroy_map_slot_type_Scope_ptr_c694_ptr(
        this: *mut Self,
        slot: *mut map_slot_type<*mut Scope, flat_hash_set_string_view_8258>,
    ) {
        let mut alloc_ = allocator_8b30::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits_53d9::destroy_3cd0(&raw mut alloc_, slot);
    }

    #[inline]
    pub unsafe fn transfer_map_slot_type_Scope_ptr_c694_ptr(
        this: *mut Self,
        to: *mut map_slot_type<*mut Scope, flat_hash_set_string_view_8258>,
        from: *mut map_slot_type<*mut Scope, flat_hash_set_string_view_8258>,
    ) {
        let mut alloc_ = allocator_8b30::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits_53d9::transfer_960b(&raw mut alloc_, to, from);
    }

    #[inline]
    pub unsafe fn container_internal_destructor_impl_5cbb6(this: *mut Self) {
        if SwisstableGenerationsEnabled() && Self::maybe_invalid_capacity(this).IsMovedFrom() {
            return;
        }
        if Self::capacity(this) == 0 {
            return;
        }
        Destruct_0(Self::common(this), Self::container_internal_GetDtorPolicy_02ab9());
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_Scope_ptr(this: *mut Self, key: *const *mut Scope) -> pair_ebbf {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot::<map_slot_type<*mut Scope, flat_hash_set_string_view_8258>>(this);
            if Self::container_internal_equal_to_T_T_const_3790_5bf5b(this, *key, a_2) {
                return pair_ebbf::__Cr_new_T_T_155_a811d(
                    Self::single_slot::<map_slot_type<*mut Scope, flat_hash_set_string_view_8258>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKey_Hash_Scope_ptr_1_0 = {
            let mut v_3 = rt::room!(HashKey_Hash_Scope_ptr_1_0);
            _ = *Self::hash_ref::<HashEq_Hash<*mut Scope>>(this);
            v_3.key = *key;
            v_3
        };
        pair_ebbf::__Cr_new_T_T_155_a811d(
            Self::to_slot::<map_slot_type<*mut Scope, flat_hash_set_string_view_8258>>(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::container_internal_GetPolicyFunctions_30468(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_Hash_Scope_ptr_1_0::container_internal_GetHash_void_ptr_usize_80d09),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_Scope_ptr(this: *mut Self, key: *mut Scope) -> pair_ebbf {
        Self::prefetch_heap_block(this);
        let hash = Self::container_internal_hash_of_T_const_3796_c4c1b::<Scope, *mut Scope>(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<map_slot_type<*mut Scope, flat_hash_set_string_view_8258>>(this, cap);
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
                        return pair_ebbf::__Cr_new_T_T_155_a811d(slot, false);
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
                        Self::container_internal_GetPolicyFunctions_30468(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_Scope_ptr_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_Scope_ptr_1_0);
                            _ = *Self::hash_ref::<HashEq_Hash<*mut Scope>>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_30468(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_ebbf::__Cr_new_T_T_155_a811d(
                    Self::to_slot::<map_slot_type<*mut Scope, flat_hash_set_string_view_8258>>(slot),
                    true,
                );
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_Scope_ptr(this: *mut Self, key: *const *mut Scope) -> pair_ebbf {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_Scope_ptr(this, key)
        } else {
            Self::find_or_prepare_insert_large_Scope_ptr(this, *key)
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
    pub unsafe fn emplace_at_0368(
        this: *mut Self,
        slot: *mut map_slot_type<*mut Scope, flat_hash_set_string_view_8258>,
        args: *const piecewise_construct_t,
        args_3: *mut __Cr_tuple_39ed7<*const *mut Scope>,
        args_4: *mut __Cr_tuple_ae173,
    ) {
        Self::construct_3195(this, slot, args, args_3, args_4);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn container_internal_transfer_n_slots_fn_void_ptr_void_ptr_void_ptr_usize_4dbb2(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<map_slot_type<*mut Scope, flat_hash_set_string_view_8258>>(src);
        let mut dst_slot = Self::to_slot::<map_slot_type<*mut Scope, flat_hash_set_string_view_8258>>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_map_slot_type_Scope_ptr_c694_ptr(h, dst_slot, src_slot);
            count = count.wrapping_sub(1);
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn container_internal_destroy_slot_fn_impl_void_ptr_void_ptr_b70b4(
        set: *mut rt::c_void,
        slot: *mut rt::c_void,
    ) {
        let h = set as *mut Self;
        Self::destroy_map_slot_type_Scope_ptr_c694_ptr(
            h,
            Self::to_slot::<map_slot_type<*mut Scope, flat_hash_set_string_view_8258>>(slot),
        );
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_aab99(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<*mut Scope, flat_hash_set_string_view_8258>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots =
            Self::slot_array::<map_slot_type<*mut Scope, flat_hash_set_string_view_8258>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            memset(new_ctrl.add(group_index) as *mut rt::c_void, ctrl_t_::kEmpty as i32, GroupSse2Impl::kWidth);
            memset(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while op_ne(begin_1, end_1) {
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
                    Self::transfer_map_slot_type_Scope_ptr_c694_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetDtorPolicy_02ab9() -> *const DtorPolicy { DtorPolicy::GetRef_23d8() }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_30468() -> *const PolicyFunctions {
        raw_hash_set_ae75_GetPolicyFunctions_value.p()
    }
}

impl container_internal_raw_hash_set_60269<FlatHashSetPolicy<*const Node>> {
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
    pub unsafe fn insert_Node_ptr_0(
        this: *mut Self,
        value: *const *mut Node,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator, bool> {
        Self::emplace_Node_ptr_ref_0(this, value)
    }

    #[inline]
    pub unsafe fn emplace_Node_ptr_ref_0(
        this: *mut Self,
        args: *const *mut Node,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator, bool> {
        hash_policy_traits::<FlatHashSetPolicy<*const Node>>::apply_2b9e(
            &mut container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy<*const Node>> {
                s: this,
                _of: std::marker::PhantomData,
            },
            args,
        )
    }

    #[inline]
    pub unsafe fn count_Identifier_ptr(this: *const Self, key: *const *mut Identifier) -> usize {
        (if Self::contains_Identifier_ptr(this, key) { 1i32 } else { 0i32 }) as usize
    }

    #[inline]
    pub unsafe fn container_internal_find_Identifier_ptr_Identifier_ptr_ref_3509_2bd59(
        this: *mut Self,
        key: *const *mut Identifier,
    ) -> raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator {
        if Self::is_small(this) {
            return Self::container_internal_find_small_Identifier_ptr_Identifier_ptr_ref_3669_2c727(this, key);
        }
        Self::container_internal_find_large_Identifier_ptr_Identifier_ptr_3676_4b617(this, *key)
    }

    #[inline]
    pub unsafe fn find_Identifier_ptr_const(
        this: *const Self,
        key: *const *mut Identifier,
    ) -> raw_hash_set_FlatHashSetPolicy_const_Node_ptr_const_iterator {
        raw_hash_set_FlatHashSetPolicy_const_Node_ptr_const_iterator::new(
            Self::container_internal_find_Identifier_ptr_Identifier_ptr_ref_3509_2bd59(this as *mut Self, key),
        )
    }

    #[inline]
    pub unsafe fn contains_Identifier_ptr(this: *const Self, key: *const *mut Identifier) -> bool {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::find_Identifier_ptr_const(this, key).unchecked_equals(Self::end_const::<*const Node>(this))
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_small_Identifier_ptr_Identifier_ptr_ref_3669_2c727(
        this: *mut Self,
        key: *const *mut Identifier,
    ) -> raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot::<*const Node>(this);
                Self::equal_to_Identifier_ptr(this, *key, a_2)
            }
        {
            Self::end::<*const Node>(this)
        } else {
            Self::single_iterator::<*const Node>(this)
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_large_Identifier_ptr_Identifier_ptr_3676_4b617(
        this: *mut Self,
        key: *mut Identifier,
    ) -> raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_Identifier_ptr_ref(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<*const Node>(this, cap);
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
                    if Self::equal_to_Identifier_ptr(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<*const Node>(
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
                return Self::end::<*const Node>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn equal_to_Identifier_ptr(this: *const Self, key: *mut Identifier, slot: *mut *const Node) -> bool {
        hash_policy_traits::<FlatHashSetPolicy<*const Node>>::apply_98d8(
            &mut {
                let mut v_1 = rt::room!(EqualElement_Identifier_ptr_Eq);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<HashEq_Eq<*const Node>>(this);
                v_1
            },
            common_policy_traits::<FlatHashSetPolicy<*const Node>>::container_internal_element_T_85_c9d7d(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_Node_ptr(
        this: *mut Self,
        key: *const *mut Node,
    ) -> pair<*mut *const Node, bool> {
        let mut slot = Self::single_slot::<*const Node>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::<*mut *const Node, bool>::__Cr_new_T_T_155_a811d(slot, true);
            }
            true
        } else if Self::container_internal_equal_to_T_T_const_3790_cf8cd(this, *key, slot) {
            return pair::<*mut *const Node, bool>::__Cr_new_T_T_155_a811d(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKey_Hash_Node_ptr_1_0 = {
            let mut v_1 = rt::room!(HashKey_Hash_Node_ptr_1_0);
            _ = *Self::hash_ref::<HashEq_Hash<*const Node>>(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot::<*const Node>(GrowSooTableToNextCapacityAndPrepareInsert::<8>(
            Self::common(this),
            Self::container_internal_GetPolicyFunctions_8268e(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKey_Hash_Node_ptr_1_0::container_internal_GetHash_void_ptr_usize_eecc2),
            force_sampling,
        ));
        pair::<*mut *const Node, bool>::__Cr_new_T_T_155_a811d(slot, true)
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_or_prepare_insert_small_Node_ptr_Node_ptr_ref_3943_15064(
        this: *mut Self,
        key: *const *mut Node,
    ) -> pair<*mut *const Node, bool> {
        Self::find_or_prepare_insert_soo_Node_ptr(this, key)
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_large_Node_ptr_Node_ptr_3960_e1dc0(
        this: *mut Self,
        key: *mut Node,
    ) -> pair<*mut *const Node, bool> {
        Self::prefetch_heap_block(this);
        let hash = Self::container_internal_hash_of_T_const_3796_c4c1b::<Node, *const Node>(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<*const Node>(this, cap);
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
                    if Self::container_internal_equal_to_T_T_const_3790_cf8cd(this, key, slot) {
                        return pair::<*mut *const Node, bool>::__Cr_new_T_T_155_a811d(slot, false);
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
                        Self::container_internal_GetPolicyFunctions_8268e(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_Node_ptr_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_Node_ptr_1_0);
                            _ = *Self::hash_ref::<HashEq_Hash<*const Node>>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_8268e(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::<*mut *const Node, bool>::__Cr_new_T_T_155_a811d(
                    Self::to_slot::<*const Node>(slot),
                    true,
                );
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_Node_ptr_Node_ptr_ref_4048_204bd(
        this: *mut Self,
        key: *const *mut Node,
    ) -> pair<*mut *const Node, bool> {
        if Self::is_small(this) {
            Self::container_internal_find_or_prepare_insert_small_Node_ptr_Node_ptr_ref_3943_15064(this, key)
        } else {
            Self::container_internal_find_or_prepare_insert_large_Node_ptr_Node_ptr_3960_e1dc0(this, *key)
        }
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_15e60(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<*const Node>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*const Node>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            memset(new_ctrl.add(group_index) as *mut rt::c_void, ctrl_t_::kEmpty as i32, GroupSse2Impl::kWidth);
            memset(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::container_internal_hash_of_T_const_5054d(set, old_slot);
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
    pub unsafe fn container_internal_GetPolicyFunctions_8268e() -> *const PolicyFunctions {
        raw_hash_set_FlatHashSetPolicy_const_Node_ptr_GetPolicyFunctions_value.p()
    }
}

impl container_internal_raw_hash_set_60269<FlatHashSetPolicy<*mut Binding>> {
    #[inline]
    pub unsafe fn insert_Binding_ptr(
        this: *mut Self,
        mut value: *mut Binding,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator, bool> {
        Self::emplace_Binding_ptr_0(this, &raw mut value)
    }

    #[inline]
    pub unsafe fn emplace_Binding_ptr_0(
        this: *mut Self,
        args: *mut *mut Binding,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator, bool> {
        hash_policy_traits::<FlatHashSetPolicy<*mut Binding>>::apply_b959(
            &mut container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy<*mut Binding>> {
                s: this,
                _of: std::marker::PhantomData,
            },
            args,
        )
    }

    #[inline]
    pub unsafe fn container_internal_count_Binding_ptr_Binding_ptr_ref_const_3478_c621b(
        this: *const Self,
        key: *const *mut Binding,
    ) -> usize {
        (if Self::contains(this, key) { 1i32 } else { 0i32 }) as usize
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_or_prepare_insert_soo_Binding_ptr_Binding_ptr_ref_3914_0d779(
        this: *mut Self,
        key: *const *mut Binding,
    ) -> pair<*mut *mut Binding, bool> {
        let mut slot = Self::single_slot::<*mut Binding>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::<*mut *mut Binding, bool>::__Cr_new_T_T_155_a811d(slot, true);
            }
            true
        } else if Self::container_internal_equal_to_T_T_const_3790_a89af(this, *key, slot) {
            return pair::<*mut *mut Binding, bool>::__Cr_new_T_T_155_a811d(slot, false);
        } else {
            false
        };
        let mut hash_key: container_internal_HashKey_Hash_Binding_ptr_1_0_6cfcb = {
            let mut v_1 = rt::room!(container_internal_HashKey_Hash_Binding_ptr_1_0_6cfcb);
            _ = *Self::hash_ref::<HashEq_Hash<*mut Binding>>(this);
            v_1.key = *key;
            v_1
        };
        slot = Self::to_slot::<*mut Binding>(GrowSooTableToNextCapacityAndPrepareInsert::<8>(
            Self::common(this),
            Self::container_internal_GetPolicyFunctions_6e02a(),
            &raw mut hash_key as *mut rt::c_void,
            Some(
                container_internal_HashKey_Hash_Binding_ptr_1_0_6cfcb::container_internal_GetHash_void_ptr_usize_eac3d,
            ),
            force_sampling,
        ));
        pair::<*mut *mut Binding, bool>::__Cr_new_T_T_155_a811d(slot, true)
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_or_prepare_insert_small_Binding_ptr_Binding_ptr_ref_3943_60124(
        this: *mut Self,
        key: *const *mut Binding,
    ) -> pair<*mut *mut Binding, bool> {
        Self::container_internal_find_or_prepare_insert_soo_Binding_ptr_Binding_ptr_ref_3914_0d779(this, key)
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_large_Binding_ptr_Binding_ptr_3960_d19a2(
        this: *mut Self,
        key: *mut Binding,
    ) -> pair<*mut *mut Binding, bool> {
        Self::prefetch_heap_block(this);
        let hash = Self::container_internal_hash_of_T_const_3796_c4c1b::<Binding, *mut Binding>(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<*mut Binding>(this, cap);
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
                    if Self::container_internal_equal_to_T_T_const_3790_a89af(this, key, slot) {
                        return pair::<*mut *mut Binding, bool>::__Cr_new_T_T_155_a811d(slot, false);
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
                        Self::container_internal_GetPolicyFunctions_6e02a(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_50b9(&mut {
                            let mut v_1 = rt::room!(container_internal_HashKey_Hash_Binding_ptr_1_0_6cfcb);
                            _ = *Self::hash_ref::<HashEq_Hash<*mut Binding>>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_6e02a(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::<*mut *mut Binding, bool>::__Cr_new_T_T_155_a811d(
                    Self::to_slot::<*mut Binding>(slot),
                    true,
                );
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_Binding_ptr_Binding_ptr_ref_4048_afcc6(
        this: *mut Self,
        key: *const *mut Binding,
    ) -> pair<*mut *mut Binding, bool> {
        if Self::is_small(this) {
            Self::container_internal_find_or_prepare_insert_small_Binding_ptr_Binding_ptr_ref_3943_60124(this, key)
        } else {
            Self::container_internal_find_or_prepare_insert_large_Binding_ptr_Binding_ptr_3960_d19a2(this, *key)
        }
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_9fbe7(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<*mut Binding>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*mut Binding>(set, new_capacity);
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
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::container_internal_hash_of_T_const_a3657(set, old_slot);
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
    pub unsafe fn container_internal_GetPolicyFunctions_6e02a() -> *const PolicyFunctions {
        raw_hash_set_FlatHashSetPolicy_Binding_ptr_GetPolicyFunctions_value.p()
    }
}

impl container_internal_raw_hash_set_60269<FlatHashMapPolicy_string_view_Binding_ptr> {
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
    pub unsafe fn erase_string_view(this: *mut Self, key: *const basic_string_view<i8, char_traits_i8>) -> usize {
        let it = Self::container_internal_find_string_view_string_view_ref_3509_0f7bc(this, key);
        if it.unchecked_equals(Self::end::<map_slot_type_string_view_Binding_ptr>(this)) {
            return 0;
        }
        Self::container_internal_erase_iterator_9df0f::<map_slot_type_string_view_Binding_ptr>(this, it);
        1
    }

    #[inline]
    pub unsafe fn container_internal_find_string_view_string_view_ref_3509_0f7bc(
        this: *mut Self,
        key: *const basic_string_view<i8, char_traits_i8>,
    ) -> container_internal_raw_hash_set_iterator_4711d<
        FlatHashMapPolicy_string_view_Binding_ptr,
        map_slot_type_string_view_Binding_ptr,
    > {
        if Self::is_small(this) {
            return Self::container_internal_find_small_string_view_string_view_ref_3669_9643a(this, key);
        }
        Self::container_internal_find_large_string_view_string_view_3676_908ed(this, *key)
    }

    #[inline]
    pub unsafe fn container_internal_find_string_view_string_view_ref_const_3522_bc6dc(
        this: *const Self,
        key: *const basic_string_view<i8, char_traits_i8>,
    ) -> container_internal_raw_hash_set_const_iterator_3b3d9<
        FlatHashMapPolicy_string_view_Binding_ptr,
        map_slot_type_string_view_Binding_ptr,
    > {
        container_internal_raw_hash_set_const_iterator_3b3d9::<
            FlatHashMapPolicy_string_view_Binding_ptr,
            map_slot_type_string_view_Binding_ptr,
        >::new(Self::container_internal_find_string_view_string_view_ref_3509_0f7bc(this as *mut Self, key))
    }

    #[inline]
    pub unsafe fn container_internal_contains_string_view_string_view_ref_const_3528_9b0cd(
        this: *const Self,
        key: *const basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::container_internal_find_string_view_string_view_ref_const_3522_bc6dc(this, key)
            .unchecked_equals(Self::end_const::<map_slot_type_string_view_Binding_ptr>(this))
    }

    #[inline]
    pub unsafe fn transfer_map_slot_type_string_view_Binding_ptr_ptr(
        this: *mut Self,
        to: *mut map_slot_type_string_view_Binding_ptr,
        from: *mut map_slot_type_string_view_Binding_ptr,
    ) {
        let mut alloc_ = allocator::<pair_const_string_view_Binding_ptr>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicy_string_view_Binding_ptr>::transfer_6e6a(&raw mut alloc_, to, from);
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_small_string_view_string_view_ref_3669_9643a(
        this: *mut Self,
        key: *const basic_string_view<i8, char_traits_i8>,
    ) -> container_internal_raw_hash_set_iterator_4711d<
        FlatHashMapPolicy_string_view_Binding_ptr,
        map_slot_type_string_view_Binding_ptr,
    > {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot::<map_slot_type_string_view_Binding_ptr>(this);
                Self::equal_to_string_view_map_slot_type_string_view_Binding_ptr_ptr(this, *key, a_2)
            }
        {
            Self::end::<map_slot_type_string_view_Binding_ptr>(this)
        } else {
            Self::single_iterator::<map_slot_type_string_view_Binding_ptr>(this)
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_large_string_view_string_view_3676_908ed(
        this: *mut Self,
        key: basic_string_view<i8, char_traits_i8>,
    ) -> container_internal_raw_hash_set_iterator_4711d<
        FlatHashMapPolicy_string_view_Binding_ptr,
        map_slot_type_string_view_Binding_ptr,
    > {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_string_view_ref(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<map_slot_type_string_view_Binding_ptr>(this, cap);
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
                    if Self::equal_to_string_view_map_slot_type_string_view_Binding_ptr_ptr(
                        this,
                        key,
                        slot_array.add(offset),
                    ) {
                        return Self::iterator_at_ptr::<map_slot_type_string_view_Binding_ptr>(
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
                return Self::end::<map_slot_type_string_view_Binding_ptr>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn equal_to_string_view_map_slot_type_string_view_Binding_ptr_ptr(
        this: *const Self,
        key: basic_string_view<i8, char_traits_i8>,
        slot: *mut map_slot_type_string_view_Binding_ptr,
    ) -> bool {
        hash_policy_traits::<FlatHashMapPolicy_string_view_Binding_ptr>::apply_f772(
            {
                let mut v_1 = rt::room!(EqualElement_string_view_StringEq);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<StringEq>(this);
                v_1
            },
            common_policy_traits::<FlatHashMapPolicy_string_view_Binding_ptr>::container_internal_element_T_85_aed8b(
                slot,
            ),
        )
    }

    #[inline(always)]
    pub unsafe fn hash_of_map_slot_type_string_view_Binding_ptr_ptr(
        this: *const Self,
        slot: *mut map_slot_type_string_view_Binding_ptr,
    ) -> usize {
        hash_policy_traits::<FlatHashMapPolicy_string_view_Binding_ptr>::apply_06ae(
            &mut HashElement_StringHash_1_0::container_internal_new_T_usize_0268f(
                *Self::hash_ref_const::<StringHash>(this),
                (*Self::common_const(this)).seed().seed(),
            ),
            common_policy_traits::<FlatHashMapPolicy_string_view_Binding_ptr>::container_internal_element_T_85_aed8b(
                slot,
            ),
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_or_prepare_insert_small_string_view_string_view_ref_3943_0afe7(
        this: *mut Self,
        key: *const basic_string_view<i8, char_traits_i8>,
    ) -> pair<*mut map_slot_type_string_view_Binding_ptr, bool> {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot::<map_slot_type_string_view_Binding_ptr>(this);
            if Self::equal_to_string_view_map_slot_type_string_view_Binding_ptr_ptr(this, *key, a_2) {
                return pair::<*mut map_slot_type_string_view_Binding_ptr, bool>::__Cr_new_T_T_155_a811d(
                    Self::single_slot::<map_slot_type_string_view_Binding_ptr>(this),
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
        pair::<*mut map_slot_type_string_view_Binding_ptr, bool>::__Cr_new_T_T_155_a811d(
            Self::to_slot::<map_slot_type_string_view_Binding_ptr>(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::container_internal_GetPolicyFunctions_f5c81(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_StringHash_string_view_1_0::container_internal_GetHash_void_ptr_usize_ee89d),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_large_string_view_string_view_3960_a8bc9(
        this: *mut Self,
        key: basic_string_view<i8, char_traits_i8>,
    ) -> pair<*mut map_slot_type_string_view_Binding_ptr, bool> {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_string_view_ref(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<map_slot_type_string_view_Binding_ptr>(this, cap);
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
                    if Self::equal_to_string_view_map_slot_type_string_view_Binding_ptr_ptr(this, key, slot) {
                        return pair::<*mut map_slot_type_string_view_Binding_ptr, bool>::__Cr_new_T_T_155_a811d(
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
                        Self::container_internal_GetPolicyFunctions_f5c81(),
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
                        Self::container_internal_GetPolicyFunctions_f5c81(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::<*mut map_slot_type_string_view_Binding_ptr, bool>::__Cr_new_T_T_155_a811d(
                    Self::to_slot::<map_slot_type_string_view_Binding_ptr>(slot),
                    true,
                );
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_string_view_string_view_ref_4048_7d0fb(
        this: *mut Self,
        key: *const basic_string_view<i8, char_traits_i8>,
    ) -> pair<*mut map_slot_type_string_view_Binding_ptr, bool> {
        if Self::is_small(this) {
            Self::container_internal_find_or_prepare_insert_small_string_view_string_view_ref_3943_0afe7(this, key)
        } else {
            Self::container_internal_find_or_prepare_insert_large_string_view_string_view_3960_a8bc9(this, *key)
        }
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_0b372(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type_string_view_Binding_ptr>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type_string_view_Binding_ptr>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            memset(new_ctrl.add(group_index) as *mut rt::c_void, ctrl_t_::kEmpty as i32, GroupSse2Impl::kWidth);
            memset(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::hash_of_map_slot_type_string_view_Binding_ptr_ptr(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_string_view_Binding_ptr_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_f5c81() -> *const PolicyFunctions {
        raw_hash_set_5e23_GetPolicyFunctions_value.p()
    }
}

impl raw_hash_set_3ce2 {
    #[inline]
    pub unsafe fn container_internal_find_Identifier_ptr_Identifier_ptr_ref_3509_2a729(
        this: *mut Self,
        key: *const *mut Identifier,
    ) -> raw_hash_set_3ce2_iterator {
        if Self::is_small(this) {
            return Self::container_internal_find_small_Identifier_ptr_Identifier_ptr_ref_3669_47ee2(this, key);
        }
        Self::container_internal_find_large_Identifier_ptr_Identifier_ptr_3676_15e57(this, *key)
    }

    #[inline]
    pub unsafe fn construct_Node_ptr_ref_Node_ptr(
        this: *mut Self,
        slot: *mut map_slot_type<*const Node, *mut Node>,
        args: *const *mut Node,
        args_3: *mut *mut Node,
    ) {
        let mut alloc_ = allocator_pair_const_Node_ptr_Node_ptr::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits_517e::construct_57df(&raw mut alloc_, slot, args, args_3);
    }

    #[inline]
    pub unsafe fn transfer_map_slot_type_const_Node_ptr_Node_ptr_ptr(
        this: *mut Self,
        to: *mut map_slot_type<*const Node, *mut Node>,
        from: *mut map_slot_type<*const Node, *mut Node>,
    ) {
        let mut alloc_ = allocator_pair_const_Node_ptr_Node_ptr::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits_517e::transfer_216d(&raw mut alloc_, to, from);
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_small_Identifier_ptr_Identifier_ptr_ref_3669_47ee2(
        this: *mut Self,
        key: *const *mut Identifier,
    ) -> raw_hash_set_3ce2_iterator {
        if Self::empty_when_small(this)
            || !{
                let a_2 = Self::single_slot::<map_slot_type<*const Node, *mut Node>>(this);
                Self::equal_to_Identifier_ptr_map_slot_type_const_Node_ptr_Node_ptr_ptr(this, *key, a_2)
            }
        {
            Self::end::<map_slot_type<*const Node, *mut Node>>(this)
        } else {
            Self::single_iterator::<map_slot_type<*const Node, *mut Node>>(this)
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_large_Identifier_ptr_Identifier_ptr_3676_15e57(
        this: *mut Self,
        key: *mut Identifier,
    ) -> raw_hash_set_3ce2_iterator {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of_Identifier_ptr_ref(this, key);
        let cap = (*Self::common(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<map_slot_type<*const Node, *mut Node>>(this, cap);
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
                    if Self::equal_to_Identifier_ptr_map_slot_type_const_Node_ptr_Node_ptr_ptr(
                        this,
                        key,
                        slot_array.add(offset),
                    ) {
                        return Self::iterator_at_ptr::<map_slot_type<*const Node, *mut Node>>(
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
                return Self::end::<map_slot_type<*const Node, *mut Node>>(this);
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn equal_to_Identifier_ptr_map_slot_type_const_Node_ptr_Node_ptr_ptr(
        this: *const Self,
        key: *mut Identifier,
        slot: *mut map_slot_type<*const Node, *mut Node>,
    ) -> bool {
        hash_policy_traits_6670::apply_9d06(
            &mut {
                let mut v_1 = rt::room!(EqualElement_Identifier_ptr_Eq);
                v_1.rhs = key;
                _ = *Self::eq_ref_const::<HashEq_Eq<*const Node>>(this);
                v_1
            },
            common_policy_traits_517e::container_internal_element_T_85_aed8b(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn container_internal_find_or_prepare_insert_small_Node_ptr_Node_ptr_ref_3943_29c75(
        this: *mut Self,
        key: *const *mut Node,
    ) -> pair_9287 {
        if !Self::empty_when_small(this) {
            let a_2 = Self::single_slot::<map_slot_type<*const Node, *mut Node>>(this);
            if Self::container_internal_equal_to_T_T_const_3790_a8c05(this, *key, a_2) {
                return pair_9287::__Cr_new_T_T_155_a811d(
                    Self::single_slot::<map_slot_type<*const Node, *mut Node>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKey_Hash_Node_ptr_1_0 = {
            let mut v_3 = rt::room!(HashKey_Hash_Node_ptr_1_0);
            _ = *Self::hash_ref::<HashEq_Hash<*const Node>>(this);
            v_3.key = *key;
            v_3
        };
        pair_9287::__Cr_new_T_T_155_a811d(
            Self::to_slot::<map_slot_type<*const Node, *mut Node>>(PrepareInsertSmallNonSoo(
                Self::common(this),
                Self::container_internal_GetPolicyFunctions_8a7b1(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKey_Hash_Node_ptr_1_0::container_internal_GetHash_void_ptr_usize_eecc2),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_large_Node_ptr_Node_ptr_3960_07972(
        this: *mut Self,
        key: *mut Node,
    ) -> pair_9287 {
        Self::prefetch_heap_block(this);
        let hash = Self::container_internal_hash_of_T_const_3796_c4c1b::<Node, *const Node>(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = H2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<map_slot_type<*const Node, *mut Node>>(this, cap);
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
                    if Self::container_internal_equal_to_T_T_const_3790_a8c05(this, key, slot) {
                        return pair_9287::__Cr_new_T_T_155_a811d(slot, false);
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
                        Self::container_internal_GetPolicyFunctions_8a7b1(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        absl_FunctionRef_fn_280ac::new_HashKey_Hash_Node_ptr_1_0_void(&mut {
                            let mut v_1 = rt::room!(HashKey_Hash_Node_ptr_1_0);
                            _ = *Self::hash_ref::<HashEq_Hash<*const Node>>(this);
                            v_1.key = key;
                            v_1
                        }),
                    )
                } else {
                    PrepareInsertLarge(
                        Self::common(this),
                        Self::container_internal_GetPolicyFunctions_8a7b1(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair_9287::__Cr_new_T_T_155_a811d(
                    Self::to_slot::<map_slot_type<*const Node, *mut Node>>(slot),
                    true,
                );
            }
            probe_seq_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn container_internal_find_or_prepare_insert_Node_ptr_Node_ptr_ref_4048_4b6e6(
        this: *mut Self,
        key: *const *mut Node,
    ) -> pair_9287 {
        if Self::is_small(this) {
            Self::container_internal_find_or_prepare_insert_small_Node_ptr_Node_ptr_ref_3943_29c75(this, key)
        } else {
            Self::container_internal_find_or_prepare_insert_large_Node_ptr_Node_ptr_3960_07972(this, *key)
        }
    }

    #[inline]
    pub unsafe fn emplace_at_Node_ptr_ref_Node_ptr(
        this: *mut Self,
        slot: *mut map_slot_type<*const Node, *mut Node>,
        args: *const *mut Node,
        args_3: *mut *mut Node,
    ) {
        Self::construct_Node_ptr_ref_Node_ptr(this, slot, args, args_3);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_ad5a2(
        common: *mut CommonFields,
        old_ctrl: *const ctrl_t,
        probed_storage: *mut rt::c_void,
        old_slots: *mut rt::c_void,
        old_capacity: usize,
        encode_probed_element: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        let new_capacity = NextCapacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr = Self::to_slot::<map_slot_type<*const Node, *mut Node>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*const Node, *mut Node>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            memset(new_ctrl.add(group_index) as *mut rt::c_void, ctrl_t_::kEmpty as i32, GroupSse2Impl::kWidth);
            memset(
                new_ctrl.add(group_index).add(old_capacity).add(1) as *mut rt::c_void,
                ctrl_t_::kEmpty as i32,
                GroupSse2Impl::kWidth,
            );
            // TODO(b/382423690): try to type erase everything outside of the loop.
            // We will share a lot of code in expense of one function call per group.
            let range_1 = old_g.MaskFull();
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.container_internal_end_const_ddf3a();
            while op_ne(begin_1, end_1) {
                'next: {
                    let in_fixed_group_index = begin_1.container_internal_op_deref_const_a6164();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash = Self::container_internal_hash_of_T_const_9c1c9(set, old_slot);
                    let new_index = TryFindNewIndexWithoutProbing_void(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == kProbedElementIndexSentinel {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = H2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer_map_slot_type_const_Node_ptr_Node_ptr_ptr(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::container_internal_op_inc_2d63d(&raw mut begin_1);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::kWidth);
        }
    }

    #[inline]
    pub unsafe fn container_internal_GetPolicyFunctions_8a7b1() -> *const PolicyFunctions {
        raw_hash_set_3ce2_GetPolicyFunctions_value.p()
    }
}

impl container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<*const Binding>> {
    #[inline]
    pub unsafe fn call_Binding_ptr_Binding_ptr_ref(
        this: *const Self,
        key: *const *mut Binding,
        args: *const *mut Binding,
    ) -> pair<raw_hash_set_f1e5_iterator, bool> {
        let res = container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*const Binding>>::container_internal_find_or_prepare_insert_Binding_ptr_Binding_ptr_ref_4048_9444f((*this).s, key);
        if res.second {
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*const Binding>>::container_internal_emplace_at_T_T_4063_318f5((*this).s, res.first, *args);
        }
        pair::<raw_hash_set_f1e5_iterator, bool>::__Cr_new_T_T_155_a811d(
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*const Binding>>::non_iterable_iterator_at_slot::<
                *const Binding,
            >((*this).s, res.first),
            res.second,
        )
    }
}

impl container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<*const Node>> {
    #[inline]
    pub unsafe fn call_Node_ptr_Node_ptr_ref(
        this: *const Self,
        key: *const *mut Node,
        args: *const *mut Node,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator, bool> {
        let res = container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*const Node>>::container_internal_find_or_prepare_insert_Node_ptr_Node_ptr_ref_4048_204bd((*this).s, key);
        if res.second {
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*const Node>>::container_internal_emplace_at_T_T_4063_318f5((*this).s, res.first, *args);
        }
        pair::<raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator, bool>::__Cr_new_T_T_155_a811d(
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*const Node>>::non_iterable_iterator_at_slot::<
                *const Node,
            >((*this).s, res.first),
            res.second,
        )
    }
}

impl container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<*mut Binding>> {
    #[inline]
    pub unsafe fn call_Binding_ptr_Binding_ptr(
        this: *const Self,
        key: *const *mut Binding,
        args: *mut *mut Binding,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator, bool> {
        let res = container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut Binding>>::container_internal_find_or_prepare_insert_Binding_ptr_Binding_ptr_ref_4048_afcc6((*this).s, key);
        if res.second {
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut Binding>>::container_internal_emplace_at_T_T_4063_d08eb((*this).s, res.first, *args);
        }
        pair::<raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator, bool>::__Cr_new_T_T_155_a811d(
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut Binding>>::non_iterable_iterator_at_slot::<
                *mut Binding,
            >((*this).s, res.first),
            res.second,
        )
    }
}

impl container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy_string_view> {
    #[inline]
    pub unsafe fn call_string_view_string_view_ref(
        this: *const Self,
        key: *const basic_string_view<i8, char_traits_i8>,
        args: *const basic_string_view<i8, char_traits_i8>,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_string_view_iterator, bool> {
        let res = container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::container_internal_find_or_prepare_insert_string_view_string_view_ref_4048_ad547((*this).s, key);
        if res.second {
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::container_internal_emplace_at_T_T_4063_d08eb((*this).s, res.first, *args);
        }
        pair::<raw_hash_set_FlatHashSetPolicy_string_view_iterator, bool>::__Cr_new_T_T_155_a811d(
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::non_iterable_iterator_at_slot::<
                basic_string_view<i8, char_traits_i8>,
            >((*this).s, res.first),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn call_string_view_string_view(
        this: *const Self,
        key: *const basic_string_view<i8, char_traits_i8>,
        args: *mut basic_string_view<i8, char_traits_i8>,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_string_view_iterator, bool> {
        let res = container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::container_internal_find_or_prepare_insert_string_view_string_view_ref_4048_ad547((*this).s, key);
        if res.second {
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::container_internal_emplace_at_T_T_4063_d08eb((*this).s, res.first, *args);
        }
        pair::<raw_hash_set_FlatHashSetPolicy_string_view_iterator, bool>::__Cr_new_T_T_155_a811d(
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::non_iterable_iterator_at_slot::<
                basic_string_view<i8, char_traits_i8>,
            >((*this).s, res.first),
            res.second,
        )
    }
}

pub static raw_hash_set_ae75_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<*mut Scope, flat_hash_set_string_view_8258>>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_Hash_Scope_ptr_1_0), transfer_n: Some(raw_hash_set_ae75::container_internal_transfer_n_slots_fn_void_ptr_void_ptr_void_ptr_usize_4dbb2), alloc_policy: AllocPolicy_P_24_8_8_24_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_ae75::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_aab99) });

pub static raw_hash_set_FlatHashSetPolicy_string_view_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<basic_string_view<i8, char_traits_i8>>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_StringHash_string_view_1_0), transfer_n: Some(TransferNRelocatable_16), alloc_policy: AllocPolicy_P_16_8_16_16_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_cf189) });

pub static raw_hash_set_3ce2_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<*const Node, *mut Node>>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_Hash_const_Node_ptr_1_0), transfer_n: Some(TransferNRelocatable_16), alloc_policy: AllocPolicy_P_16_8_8_16_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_3ce2::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_ad5a2) });

pub static raw_hash_set_5e23_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type_string_view_Binding_ptr>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_StringHash_string_view_1_0), transfer_n: Some(TransferNRelocatable_24), alloc_policy: AllocPolicy_P_24_8_16_24_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_0b372) });

pub static raw_hash_set_f1e5_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<*const Binding>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_Hash_const_Binding_ptr_1_0), transfer_n: Some(TransferNRelocatable_8), alloc_policy: AllocPolicy_P_8_8_8_8_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*const Binding>>::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_a40eb) });

pub static raw_hash_set_FlatHashSetPolicy_const_Node_ptr_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<*const Node>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_Hash_const_Node_ptr_1_0), transfer_n: Some(TransferNRelocatable_8), alloc_policy: AllocPolicy_P_8_8_8_8_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*const Node>>::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_15e60) });

pub static raw_hash_set_FlatHashSetPolicy_Binding_ptr_GetPolicyFunctions_value: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<*mut Binding>() as u32, hasher_offset: 0, hash_slot: Some(TypeErasedApplyToSlotFn_Hash_Binding_ptr_1_0), transfer_n: Some(TransferNRelocatable_8), alloc_policy: AllocPolicy_P_8_8_8_8_kP_.p(), transfer_unprobed_elements_to_next_capacity: Some(container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut Binding>>::container_internal_transfer_unprobed_elements_to_next_capacity_fn_CommonFields_ref_ctrl_t_ptr_void_ptr_void_ptr_u_9fbe7) });
