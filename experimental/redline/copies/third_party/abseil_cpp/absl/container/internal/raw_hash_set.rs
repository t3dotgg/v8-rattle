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

use std::marker::PhantomData;
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    type_erased_apply_to_slot_fn_plain_binding, type_erased_apply_to_slot_fn_plain_binding_2,
    type_erased_apply_to_slot_fn_plain_node, type_erased_apply_to_slot_fn_plain_scope,
    type_erased_apply_to_slot_fn_plain_string_view,
};
use crate::experimental::redline::fast::ast::{Identifier, Node};
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::lib::absl::base::prefetch::prefetch_to_local_cache;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::iterator::distance_2;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::type_traits::false_type;
use crate::lib::utility::{PairRawHashSetIteratorBool_3, pair};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    P_16_8_STATIC, P_24_16_STATIC, P_24_8_STATIC, P_8_STATIC, transfer_n_relocatable_plain_16,
    transfer_n_relocatable_plain_24,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, FlatHashSetStringView};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKeyBinding, HashKeyNode, HashKeyScope, HashtableTypeInfo, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::{GroupSse2Impl, ctrl_t};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    AllocPolicy, AllocPolicyP, CommonFields, DtorPolicy, EmplaceDecomposable, PolicyFunctions, ProbeCapacity,
    grow_soo_table_to_next_capacity_and_prepare_insert, ne_const_iterator_2, prepare_insert_large,
    prepare_insert_large_generations_enabled, prepare_insert_small_non_soo, probe, raw_hash_set_2,
    raw_hash_set_const_iterator, swisstable_generations_enabled, transfer_n_relocatable_plain,
};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn select_reservation_size_for_iter_range(
    first: raw_hash_set_const_iterator<FlatHashSetPolicy<string_view>, string_view>,
    last: raw_hash_set_const_iterator<FlatHashSetPolicy<string_view>, string_view>,
    reservation_size: usize,
) -> usize {
    if reservation_size != 0 {
        return reservation_size;
    }
    if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
        return distance_2(first, last) as usize;
    }
    0
}

impl AllocPolicyP<16, 16, 16> {
    pub const P: AllocPolicy = AllocPolicy {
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

pub static P_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP::<16, 16, 16>::P);

pub static R_P: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<Ptr<Scope>, FlatHashSetStringView>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<Ptr<Scope>, FlatHashSetStringView>>() - 1) as u16,
    destroy_slot: Some(
        raw_hash_set_2::<FlatHashMapPolicy<Ptr<Scope>, FlatHashSetStringView>>::destroy_slot_fn_impl_plain,
    ),
});

impl EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Binding>>>> {
    #[inline]
    pub unsafe fn call_binding(&self, key: Ptr<Ptr<Binding>>, args: Ptr<Ptr<Binding>>) -> PairRawHashSetIteratorBool_3 {
        let res = self.s.find_or_prepare_insert_binding(key);
        if res.second {
            self.s.emplace_at::<Ptr<Binding>, _>(res.first, *args);
        }
        PairRawHashSetIteratorBool_3::with_u1(self.s.non_iterable_iterator_at_slot(res.first), res.second)
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<string_view>> {
    #[inline]
    pub unsafe fn construct_with_first_const_iterator(
        &self,
        first: raw_hash_set_const_iterator<FlatHashSetPolicy<string_view>, string_view>,
        last: raw_hash_set_const_iterator<FlatHashSetPolicy<string_view>, string_view>,
        reservation_size: usize,
        hash: Ptr<StringHash>,
        eq: Ptr<StringEq>,
        alloc_: Ptr<allocator<string_view>>,
    ) {
        self.construct_with_reservation_size::<_, _, false>(
            select_reservation_size_for_iter_range(first, last, reservation_size),
            *hash,
            *eq,
            *alloc_,
        );
        self.insert_with_last(first, last);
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
    pub unsafe fn count(&self, key: Ptr<string>) -> usize {
        (if self.contains::<_, string_view, ()>(key) { 1i32 } else { 0i32 }) as usize
    }

    #[inline]
    pub unsafe fn count_string_view(&self, key: Ptr<string_view>) -> usize {
        (if self.contains::<_, string_view, ()>(key) { 1i32 } else { 0i32 }) as usize
    }

    #[inline]
    pub unsafe fn insert_range_const_iterator(
        &self,
        first: raw_hash_set_const_iterator<FlatHashSetPolicy<string_view>, string_view>,
        last: raw_hash_set_const_iterator<FlatHashSetPolicy<string_view>, string_view>,
    ) {
        while ne_const_iterator_2(first.p(), last.p()) {
            self.emplace_2::<Ptr<string_view>, _, string_view, StringHash>(first.deref::<string_view>());
            first.inc();
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_string_view_flat_hash_set_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<string_view, StringHash, string_view, ()>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<Ptr<Node>>> {
    #[inline]
    pub unsafe fn count(&self, key: Ptr<Ptr<Identifier>>) -> usize {
        (if self.contains::<_, Ptr<Node>, Node>(key) { 1i32 } else { 0i32 }) as usize
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_node(&self, key: Ptr<Ptr<Node>>) -> pair<Ptr<Ptr<Node>>, bool> {
        let mut slot = self.single_slot::<Ptr<Node>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<Ptr<Node>, _, _, HashEqEq<Ptr<Node>>, Ptr<Node>, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyNode = {
            let mut v = rt::room!(HashKeyNode);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<Node>>>();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<Ptr<Node>>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyNode::get_hash_plain_node),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_node_flat_hash_set_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn_2::<Ptr<Node>, HashEqHash<Ptr<Node>>, Ptr<Node>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl raw_hash_set_2<FlatHashSetPolicy<Ptr<Binding>>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_binding(&self, key: Ptr<Ptr<Binding>>) -> pair<Ptr<Ptr<Binding>>, bool> {
        let mut slot = self.single_slot::<Ptr<Binding>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<Ptr<Binding>, _, _, HashEqEq<Ptr<Binding>>, Ptr<Binding>, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyBinding = {
            let mut v = rt::room!(HashKeyBinding);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<Binding>>>();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<Ptr<Binding>>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyBinding::get_hash_plain_binding),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_binding_2(&self, key: Ptr<Ptr<Binding>>) -> pair<Ptr<Ptr<Binding>>, bool> {
        let mut slot = self.single_slot::<Ptr<Binding>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<Ptr<Binding>, _, _, HashEqEq<Ptr<Binding>>, Ptr<Binding>, ()>(*key, slot) {
            return pair::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyBinding = {
            let mut v = rt::room!(HashKeyBinding);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<Binding>>>();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<Ptr<Binding>>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions_binding(),
            hash_key.p().cast(),
            Some(HashKeyBinding::get_hash_plain_binding_2),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_binding(&self, key: Ptr<Ptr<Binding>>) -> pair<Ptr<Ptr<Binding>>, bool> {
        self.find_or_prepare_insert_soo_binding_2(key)
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large_binding(&self, key: Ptr<Binding>) -> pair<Ptr<Ptr<Binding>>, bool> {
        self.prefetch_heap_block();
        let hash = self.hash_of::<Ptr<Binding>, _, HashEqHash<Ptr<Binding>>>(key);
        let cap = self.capacity();
        let seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = raw_hash_set::h2(hash);
        let ctrl = self.control();
        let slot_array = self.slot_array::<Ptr<Binding>>(cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(seq.offset()));
            prefetch_to_local_cache(slot_array.add(seq.offset()).cast());
            // Predict one iteration (common case for insert-hit).
            let match_ = g.match_(h2);
            if match_.to_bool() {
                loop {
                    let slot = slot_array.add(seq.offset_with_usize(match_.deref() as usize));
                    if self.equal_to::<Ptr<Binding>, _, _, HashEqEq<Ptr<Binding>>, Ptr<Binding>, ()>(key, slot) {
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
                        Self::get_policy_functions_binding(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        FunctionRef::<unsafe fn(usize, usize) -> usize>::from_hash_eq_hash_3(Ptr::to(&mut {
                            let mut v = rt::room!(HashKeyBinding);
                            _ = *self.hash_ref_mut::<HashEqHash<Ptr<Binding>>>();
                            v.key = key;
                            v
                        })),
                    )
                } else {
                    prepare_insert_large(
                        self.common_mut(),
                        Self::get_policy_functions_binding(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::with_u1(Self::to_slot::<Ptr<Binding>>(slot), true);
            }
            seq.next();
        }
    }

    /// Attempts to find `key` in the table; if it isn't found, returns an iterator
    /// where the value can be inserted into, with the control byte already set to
    /// `key`'s H2. Returns a bool indicating whether an insertion can take place.
    #[inline]
    pub unsafe fn find_or_prepare_insert_binding(&self, key: Ptr<Ptr<Binding>>) -> pair<Ptr<Ptr<Binding>>, bool> {
        if self.is_small() {
            self.find_or_prepare_insert_small_binding(key)
        } else {
            self.find_or_prepare_insert_large_binding(*key)
        }
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_binding(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn_2::<Ptr<Binding>, HashEqHash<Ptr<Binding>>, Ptr<Binding>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_binding_2(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn::<Ptr<Binding>, HashEqHash<Ptr<Binding>>, Ptr<Binding>, ()>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }

    #[inline]
    pub unsafe fn get_policy_functions_binding() -> Ptr<PolicyFunctions> { GET_POLICY_FUNCTIONS_VALUE_BINDING.p() }
}

impl raw_hash_set_2<FlatHashMapPolicy<Ptr<Node>, Ptr<Node>>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_node(
        &self,
        key: Ptr<Ptr<Node>>,
    ) -> pair<Ptr<map_slot_type<Ptr<Node>, Ptr<Node>>>, bool> {
        if !self.empty_when_small() {
            let a = self.single_slot::<map_slot_type<Ptr<Node>, Ptr<Node>>>();
            if self.equal_to::<Ptr<Node>, _, _, HashEqEq<Ptr<Node>>, pair<Ptr<Node>, Ptr<Node>>, ()>(*key, a) {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<Node>, Ptr<Node>>>(), false);
            }
        }
        let mut hash_key: HashKeyNode = {
            let mut v = rt::room!(HashKeyNode);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<Node>>>();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<Ptr<Node>, Ptr<Node>>>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyNode::get_hash_plain_node),
            )),
            true,
        )
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_node_flat_hash_map_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn_2::<
            map_slot_type<Ptr<Node>, Ptr<Node>>,
            HashEqHash<Ptr<Node>>,
            pair<Ptr<Node>, Ptr<Node>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<Ptr<Scope>, FlatHashSetStringView>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_scope(
        &self,
        key: Ptr<Ptr<Scope>>,
    ) -> pair<Ptr<map_slot_type<Ptr<Scope>, FlatHashSetStringView>>, bool> {
        if !self.empty_when_small() {
            let a = self.single_slot::<map_slot_type<Ptr<Scope>, FlatHashSetStringView>>();
            if self.equal_to::<Ptr<Scope>, _, _, HashEqEq<Ptr<Scope>>, pair<Ptr<Scope>, FlatHashSetStringView>, ()>(
                *key, a,
            ) {
                return pair::with_u1(self.single_slot::<map_slot_type<Ptr<Scope>, FlatHashSetStringView>>(), false);
            }
        }
        let mut hash_key: HashKeyScope = {
            let mut v = rt::room!(HashKeyScope);
            _ = *self.hash_ref_mut::<HashEqHash<Ptr<Scope>>>();
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<map_slot_type<Ptr<Scope>, FlatHashSetStringView>>(prepare_insert_small_non_soo(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyScope::get_hash_plain_scope),
            )),
            true,
        )
    }

    pub unsafe fn transfer_n_slots_fn_plain(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: usize) {
        Self::transfer_n_slots_fn::<
            map_slot_type<Ptr<Scope>, FlatHashSetStringView>,
            pair<Ptr<Scope>, FlatHashSetStringView>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl::<
            map_slot_type<Ptr<Scope>, FlatHashSetStringView>,
            pair<Ptr<Scope>, FlatHashSetStringView>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_scope(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn_2::<
            map_slot_type<Ptr<Scope>, FlatHashSetStringView>,
            HashEqHash<Ptr<Scope>>,
            pair<Ptr<Scope>, FlatHashSetStringView>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

impl raw_hash_set_2<FlatHashMapPolicy<string_view, Ptr<Binding>>> {
    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain_string_view_flat_hash_map_policy(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn_2::<
            map_slot_type<string_view, Ptr<Binding>>,
            StringHash,
            pair<string_view, Ptr<Binding>>,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), p4, p5)
    }
}

pub static GET_POLICY_FUNCTIONS_VALUE_SCOPE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<Ptr<Scope>, FlatHashSetStringView>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_scope), transfer_n: Some(raw_hash_set_2::<FlatHashMapPolicy<Ptr<Scope>, FlatHashSetStringView>>::transfer_n_slots_fn_plain), alloc_policy: P_24_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<Ptr<Scope>, FlatHashSetStringView>>::transfer_unprobed_elements_to_next_capacity_fn_plain_scope) });

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_VIEW_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<string_view>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_string_view), transfer_n: Some(transfer_n_relocatable_plain_16), alloc_policy: P_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<string_view>>::transfer_unprobed_elements_to_next_capacity_fn_plain_string_view_flat_hash_set_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_NODE_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<Ptr<Node>, Ptr<Node>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_node), transfer_n: Some(transfer_n_relocatable_plain_16), alloc_policy: P_16_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<Ptr<Node>, Ptr<Node>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_node_flat_hash_map_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_VIEW_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<map_slot_type<string_view, Ptr<Binding>>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_string_view), transfer_n: Some(transfer_n_relocatable_plain_24), alloc_policy: P_24_16_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_string_view_flat_hash_map_policy) });

pub static GET_POLICY_FUNCTIONS_VALUE_BINDING_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<Ptr<Binding>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_plain_binding),
    transfer_n: Some(transfer_n_relocatable_plain),
    alloc_policy: P_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set_2::<FlatHashSetPolicy<Ptr<Binding>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_binding,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_BINDING: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<Ptr<Binding>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_binding_2), transfer_n: Some(transfer_n_relocatable_plain), alloc_policy: P_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<Ptr<Binding>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_binding_2) });

pub static GET_POLICY_FUNCTIONS_VALUE_NODE_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions { slot_size: size_of::<Ptr<Node>>() as u32, hasher_offset: 0, hash_slot: Some(type_erased_apply_to_slot_fn_plain_node), transfer_n: Some(transfer_n_relocatable_plain), alloc_policy: P_8_STATIC.p(), transfer_unprobed_elements_to_next_capacity: Some(raw_hash_set_2::<FlatHashSetPolicy<Ptr<Node>>>::transfer_unprobed_elements_to_next_capacity_fn_plain_node_flat_hash_set_policy) });
