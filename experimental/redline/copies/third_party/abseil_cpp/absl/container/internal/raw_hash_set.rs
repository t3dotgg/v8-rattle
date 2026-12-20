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

use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    type_erased_apply_to_slot_fn_binding, type_erased_apply_to_slot_fn_binding_2, type_erased_apply_to_slot_fn_node,
    type_erased_apply_to_slot_fn_scope, type_erased_apply_to_slot_fn_string_view,
};
use crate::experimental::redline::fast::ast::{Identifier, Node};
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::lib::iterator::{__wrap_iter, distance_2, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{AllocatorNodePtrPair, AllocatorScopeStringView, AllocatorStringViewBasicStringView, allocator};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{
    PairNodePtrMapSlotTypePtr, PairScopePtrMapSlotTypePtr, PairStringViewBasicStringViewConstBinding, pair,
};
use crate::lib::x86_64_linux_gnu::bits::string_fortified::memset;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    P_16_8_STATIC, P_8_STATIC, transfer_n_relocatable_16, transfer_n_relocatable_24,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicyBase, FlatHashMapPolicyBinding};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetPolicyStringView, FlatHashSetStringView,
};
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    CommonPolicyTraitsNode, CommonPolicyTraitsStringView, common_policy_traits,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElementIdentifier, HashKeyBinding, HashKeyBinding_2, HashKeyNode, HashKeyScope, HashtableTypeInfo,
    MapSlotTypeBinding, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::hash_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::{
    BitMask, GroupSse2Impl, ctrl_t, ctrl_t_, ne_u32,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    AllocPolicy, AllocPolicyP16_16, AllocPolicyP24_16, CommonFields, DtorPolicy, PROBED_ELEMENT_INDEX_SENTINEL,
    PolicyFunctions, RawHashSetConstIteratorStringView, RawHashSetIteratorStringView, RawHashSetNode,
    RawHashSetStringView, grow_soo_table_to_next_capacity_and_prepare_insert, h2, ne_const_iterator_2, next_capacity,
    prepare_insert_small_non_soo, raw_hash_set, transfer_n_relocatable, try_find_new_index_without_probing,
};

pub unsafe fn select_reservation_size_for_iter_range(
    first: RawHashSetConstIteratorStringView,
    last: RawHashSetConstIteratorStringView,
    reservation_size: usize,
) -> usize {
    if reservation_size != 0 {
        return reservation_size;
    }
    if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
        return distance_2::<RawHashSetConstIteratorStringView>(first, last) as usize;
    }
    0
}

impl AllocPolicyP16_16 {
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

pub static P_16_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP16_16::P);

impl AllocPolicyP24_16 {
    pub const P: AllocPolicy = AllocPolicy {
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

pub static P_24_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP24_16::P);

pub static R_P: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<map_slot_type<*mut Scope, FlatHashSetStringView>>() as u32,
    slot_align_mask: (align_of::<map_slot_type<*mut Scope, FlatHashSetStringView>>() - 1) as u16,
    destroy_slot: Some(RawHashSetStringView::destroy_slot_fn_impl),
});

impl RawHashSetConstIteratorStringView {
    #[inline]
    pub unsafe fn deref_string_view(this: *const Self) -> *const basic_string_view<i8, CharTraitsI8> {
        RawHashSetIteratorStringView::deref(&raw const (*this).inner)
    }
}

impl raw_hash_set<FlatHashSetPolicyStringView> {
    #[inline]
    pub unsafe fn construct_with_first_const_iterator(
        this: *mut Self,
        first: RawHashSetConstIteratorStringView,
        last: RawHashSetConstIteratorStringView,
        reservation_size: usize,
        hash: *const StringHash,
        eq: *const StringEq,
        alloc_: *const AllocatorStringViewBasicStringView,
    ) {
        Self::construct_with_reservation_size::<StringHash, StringEq, false>(
            this,
            select_reservation_size_for_iter_range(first, last, reservation_size),
            *hash,
            *eq,
            *alloc_,
        );
        Self::insert_with_last::<RawHashSetConstIteratorStringView>(this, first, last);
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
    pub unsafe fn count_string(this: *const Self, key: *const basic_string<i8>) -> usize {
        (if Self::contains_string(this, key) { 1i32 } else { 0i32 }) as usize
    }

    #[inline]
    pub unsafe fn transfer_string_view_flat_hash_set_policy(
        this: *mut Self,
        to: *mut basic_string_view<i8, CharTraitsI8>,
        from: *mut basic_string_view<i8, CharTraitsI8>,
    ) {
        let mut alloc_ = AllocatorStringViewBasicStringView::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashSetPolicyStringView>::transfer_ptr_2::<AllocatorStringViewBasicStringView>(
            &raw mut alloc_,
            to,
            from,
        );
    }

    #[inline]
    pub unsafe fn insert_range_const_iterator(
        this: *mut Self,
        mut first: RawHashSetConstIteratorStringView,
        last: RawHashSetConstIteratorStringView,
    ) {
        while ne_const_iterator_2::<FlatHashSetPolicyStringView, basic_string_view<i8, CharTraitsI8>>(
            &raw const first,
            &raw const last,
        ) {
            Self::emplace_2::<
                *const basic_string_view<i8, CharTraitsI8>,
                basic_string_view<i8, CharTraitsI8>,
                FlatHashSetPolicyStringView,
                *const basic_string_view<i8, CharTraitsI8>,
            >(this, RawHashSetConstIteratorStringView::deref_string_view(&raw const first));
            RawHashSetConstIteratorStringView::inc(&raw mut first);
        }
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
        let old_slots_ptr = Self::to_slot::<basic_string_view<i8, CharTraitsI8>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<basic_string_view<i8, CharTraitsI8>>(set, new_capacity);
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
                        basic_string_view<i8, CharTraitsI8>,
                        StringHash,
                        basic_string_view<i8, CharTraitsI8>,
                        FlatHashSetPolicyStringView,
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
                    Self::transfer_string_view_flat_hash_set_policy(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetNode {
    #[inline]
    pub unsafe fn transfer_node(
        this: *mut Self,
        to: *mut map_slot_type<*const Node, *mut Node>,
        from: *mut map_slot_type<*const Node, *mut Node>,
    ) {
        let mut alloc_ = AllocatorNodePtrPair::new::<i8>(*Self::char_alloc_ref(this));
        CommonPolicyTraitsNode::transfer_node(&raw mut alloc_, to, from);
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_node(
        this: *mut Self,
        key: *const *mut Node,
    ) -> PairNodePtrMapSlotTypePtr {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<map_slot_type<*const Node, *mut Node>>(this);
            if Self::equal_to::<
                *mut Node,
                map_slot_type<*const Node, *mut Node>,
                *mut Node,
                HashEqEq<*const Node>,
                pair<*const Node, *mut Node>,
                FlatHashMapPolicyBase,
            >(this, *key, a)
            {
                return PairNodePtrMapSlotTypePtr::with_u1(
                    Self::single_slot::<map_slot_type<*const Node, *mut Node>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyNode = {
            let mut v = rt::room!(HashKeyNode);
            _ = *Self::hash_ref::<HashEqHash<*const Node>>(this);
            v.key = *key;
            v
        };
        PairNodePtrMapSlotTypePtr::with_u1(
            Self::to_slot::<map_slot_type<*const Node, *mut Node>>(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyNode::get_hash),
            )),
            true,
        )
    }

    /// Attempts to find `key` in the table; if it isn't found, returns an iterator
    /// where the value can be inserted into, with the control byte already set to
    /// `key`'s H2. Returns a bool indicating whether an insertion can take place.
    #[inline]
    pub unsafe fn find_or_prepare_insert_node(this: *mut Self, key: *const *mut Node) -> PairNodePtrMapSlotTypePtr {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_node(this, key)
        } else {
            Self::find_or_prepare_insert_large::<
                *mut Node,
                map_slot_type<*const Node, *mut Node>,
                HashEqHash<*const Node>,
                *mut Node,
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
        let old_slots_ptr = Self::to_slot::<map_slot_type<*const Node, *mut Node>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*const Node, *mut Node>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            memset(new_ctrl.add(group_index) as *mut rt::c_void, ctrl_t_::EMPTY as i32, GroupSse2Impl::WIDTH);
            memset(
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
                        map_slot_type<*const Node, *mut Node>,
                        HashEqHash<*const Node>,
                        pair<*const Node, *mut Node>,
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
                    Self::transfer_node(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetStringView {
    #[inline]
    pub unsafe fn transfer_scope(
        this: *mut Self,
        to: *mut map_slot_type<*mut Scope, FlatHashSetStringView>,
        from: *mut map_slot_type<*mut Scope, FlatHashSetStringView>,
    ) {
        let mut alloc_ = AllocatorScopeStringView::new::<i8>(*Self::char_alloc_ref(this));
        CommonPolicyTraitsStringView::transfer_scope(&raw mut alloc_, to, from);
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_scope(
        this: *mut Self,
        key: *const *mut Scope,
    ) -> PairScopePtrMapSlotTypePtr {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<map_slot_type<*mut Scope, FlatHashSetStringView>>(this);
            if Self::equal_to::<
                *mut Scope,
                map_slot_type<*mut Scope, FlatHashSetStringView>,
                *mut Scope,
                HashEqEq<*mut Scope>,
                pair<*mut Scope, FlatHashSetStringView>,
                FlatHashMapPolicyBase,
            >(this, *key, a)
            {
                return PairScopePtrMapSlotTypePtr::with_u1(
                    Self::single_slot::<map_slot_type<*mut Scope, FlatHashSetStringView>>(this),
                    false,
                );
            }
        }
        let mut hash_key: HashKeyScope = {
            let mut v = rt::room!(HashKeyScope);
            _ = *Self::hash_ref::<HashEqHash<*mut Scope>>(this);
            v.key = *key;
            v
        };
        PairScopePtrMapSlotTypePtr::with_u1(
            Self::to_slot::<map_slot_type<*mut Scope, FlatHashSetStringView>>(prepare_insert_small_non_soo(
                Self::common(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyScope::get_hash),
            )),
            true,
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_scope(this: *mut Self, key: *const *mut Scope) -> PairScopePtrMapSlotTypePtr {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_scope(this, key)
        } else {
            Self::find_or_prepare_insert_large::<
                *mut Scope,
                map_slot_type<*mut Scope, FlatHashSetStringView>,
                HashEqHash<*mut Scope>,
                *mut Scope,
                (),
                (),
            >(this, *key)
        }
    }

    #[inline]
    pub unsafe fn transfer_n_slots_fn(
        set: *mut rt::c_void,
        dst: *mut rt::c_void,
        src: *mut rt::c_void,
        mut count: usize,
    ) {
        let mut src_slot = Self::to_slot::<map_slot_type<*mut Scope, FlatHashSetStringView>>(src);
        let mut dst_slot = Self::to_slot::<map_slot_type<*mut Scope, FlatHashSetStringView>>(dst);
        let h = set as *mut Self;
        while count > 0 {
            Self::transfer_scope(h, dst_slot, src_slot);
            count -= 1;
            src_slot = src_slot.add(1);
            dst_slot = dst_slot.add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<
            map_slot_type<*mut Scope, FlatHashSetStringView>,
            pair<*mut Scope, FlatHashSetStringView>,
        >(h, Self::to_slot::<map_slot_type<*mut Scope, FlatHashSetStringView>>(slot));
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
        let old_slots_ptr = Self::to_slot::<map_slot_type<*mut Scope, FlatHashSetStringView>>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<map_slot_type<*mut Scope, FlatHashSetStringView>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            memset(new_ctrl.add(group_index) as *mut rt::c_void, ctrl_t_::EMPTY as i32, GroupSse2Impl::WIDTH);
            memset(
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
                        map_slot_type<*mut Scope, FlatHashSetStringView>,
                        HashEqHash<*mut Scope>,
                        pair<*mut Scope, FlatHashSetStringView>,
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
                    Self::transfer_scope(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl raw_hash_set<FlatHashMapPolicyBinding> {
    #[inline]
    pub unsafe fn transfer_string_view_flat_hash_map_policy(
        this: *mut Self,
        to: *mut MapSlotTypeBinding,
        from: *mut MapSlotTypeBinding,
    ) {
        let mut alloc_ = allocator::<PairStringViewBasicStringViewConstBinding>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<FlatHashMapPolicyBinding>::transfer_string_view(&raw mut alloc_, to, from);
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
        let old_slots_ptr = Self::to_slot::<MapSlotTypeBinding>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<MapSlotTypeBinding>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            memset(new_ctrl.add(group_index) as *mut rt::c_void, ctrl_t_::EMPTY as i32, GroupSse2Impl::WIDTH);
            memset(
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
                        MapSlotTypeBinding,
                        StringHash,
                        PairStringViewBasicStringViewConstBinding,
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
                    Self::transfer_string_view_flat_hash_map_policy(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl raw_hash_set<FlatHashSetPolicy<*const Node>> {
    #[inline(always)]
    pub unsafe fn equal_to_identifier(this: *const Self, key: *mut Identifier, slot: *mut *const Node) -> bool {
        hash_policy_traits::<FlatHashSetPolicy<*const Node>>::apply_node(
            &mut {
                let mut v = rt::room!(EqualElementIdentifier);
                v.rhs = key;
                _ = *Self::eq_ref_const::<HashEqEq<*const Node>>(this);
                v
            },
            common_policy_traits::<FlatHashSetPolicy<*const Node>>::element::<
                *const Node,
                *const Node,
                FlatHashSetPolicy<*const Node>,
            >(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_node(
        this: *mut Self,
        key: *const *mut Node,
    ) -> pair<*mut *const Node, bool> {
        let mut slot = Self::single_slot::<*const Node>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            *mut Node,
            *const Node,
            *mut Node,
            HashEqEq<*const Node>,
            *const Node,
            FlatHashSetPolicy<*const Node>,
        >(this, *key, slot)
        {
            return pair::<*mut *const Node, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyNode = {
            let mut v = rt::room!(HashKeyNode);
            _ = *Self::hash_ref::<HashEqHash<*const Node>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*const Node>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyNode::get_hash),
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
        let old_slots_ptr = Self::to_slot::<*const Node>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*const Node>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            memset(new_ctrl.add(group_index) as *mut rt::c_void, ctrl_t_::EMPTY as i32, GroupSse2Impl::WIDTH);
            memset(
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
                        *const Node,
                        HashEqHash<*const Node>,
                        *const Node,
                        FlatHashSetPolicy<*const Node>,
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
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl raw_hash_set<FlatHashSetPolicy<*const Binding>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_binding(
        this: *mut Self,
        key: *const *mut Binding,
    ) -> pair<*mut *const Binding, bool> {
        let mut slot = Self::single_slot::<*const Binding>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            *mut Binding,
            *const Binding,
            *mut Binding,
            HashEqEq<*const Binding>,
            *const Binding,
            FlatHashSetPolicy<*const Binding>,
        >(this, *key, slot)
        {
            return pair::<*mut *const Binding, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyBinding = {
            let mut v = rt::room!(HashKeyBinding);
            _ = *Self::hash_ref::<HashEqHash<*const Binding>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*const Binding>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyBinding::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn insert_range_binding(
        this: *mut Self,
        mut first: __wrap_iter<*const *mut Binding>,
        last: __wrap_iter<*const *mut Binding>,
    ) {
        while !eq_wrap_iter_wrap_iter::<*mut Binding>(first, last) {
            Self::emplace_2::<
                *const *mut Binding,
                *const Binding,
                FlatHashSetPolicy<*const Binding>,
                *const *mut Binding,
            >(this, first.deref());
            __wrap_iter::<*const *mut Binding>::inc(&raw mut first);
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
        let old_slots_ptr = Self::to_slot::<*const Binding>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*const Binding>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g = GroupSse2Impl::new(old_ctrl.add(group_index));
            memset(new_ctrl.add(group_index) as *mut rt::c_void, ctrl_t_::EMPTY as i32, GroupSse2Impl::WIDTH);
            memset(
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
                        *const Binding,
                        HashEqHash<*const Binding>,
                        *const Binding,
                        FlatHashSetPolicy<*const Binding>,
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
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl raw_hash_set<FlatHashSetPolicy<*mut Binding>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo_binding(
        this: *mut Self,
        key: *const *mut Binding,
    ) -> pair<*mut *mut Binding, bool> {
        let mut slot = Self::single_slot::<*mut Binding>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            *mut Binding,
            *mut Binding,
            *mut Binding,
            HashEqEq<*mut Binding>,
            *mut Binding,
            FlatHashSetPolicy<*mut Binding>,
        >(this, *key, slot)
        {
            return pair::<*mut *mut Binding, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyBinding_2 = {
            let mut v = rt::room!(HashKeyBinding_2);
            _ = *Self::hash_ref::<HashEqHash<*mut Binding>>(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*mut Binding>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyBinding_2::get_hash),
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
        let old_slots_ptr = Self::to_slot::<*mut Binding>(old_slots);
        let new_ctrl = (*common).control();
        let new_slots = Self::slot_array::<*mut Binding>(set, new_capacity);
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
                        *mut Binding,
                        HashEqHash<*mut Binding>,
                        *mut Binding,
                        FlatHashSetPolicy<*mut Binding>,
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
                    Self::transfer(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

pub static GET_POLICY_FUNCTIONS_VALUE_SCOPE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<map_slot_type<*mut Scope, FlatHashSetStringView>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_scope),
    transfer_n: Some(RawHashSetStringView::transfer_n_slots_fn),
    alloc_policy: crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::P_24_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetStringView::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_VIEW_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<basic_string_view<i8, CharTraitsI8>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_string_view),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: P_16_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set::<FlatHashSetPolicyStringView>::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_NODE_PTR_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<map_slot_type<*const Node, *mut Node>>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_node),
        transfer_n: Some(transfer_n_relocatable_16),
        alloc_policy: P_16_8_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            RawHashSetNode::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_STRING_VIEW_FLAT_HASH_MAP_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<MapSlotTypeBinding>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_string_view),
        transfer_n: Some(transfer_n_relocatable_24),
        alloc_policy: P_24_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set::<FlatHashMapPolicyBinding>::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_BINDING_2: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<*const Binding>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_binding),
    transfer_n: Some(transfer_n_relocatable),
    alloc_policy: P_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set::<FlatHashSetPolicy<*const Binding>>::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_NODE_PTR_FLAT_HASH_SET_POLICY: rt::Const<PolicyFunctions> =
    rt::Const::new(PolicyFunctions {
        slot_size: size_of::<*const Node>() as u32,
        hasher_offset: 0,
        hash_slot: Some(type_erased_apply_to_slot_fn_node),
        transfer_n: Some(transfer_n_relocatable),
        alloc_policy: P_8_STATIC.p(),
        transfer_unprobed_elements_to_next_capacity: Some(
            raw_hash_set::<FlatHashSetPolicy<*const Node>>::transfer_unprobed_elements_to_next_capacity_fn,
        ),
    });

pub static GET_POLICY_FUNCTIONS_VALUE_BINDING: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<*mut Binding>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_apply_to_slot_fn_binding_2),
    transfer_n: Some(transfer_n_relocatable),
    alloc_policy: P_8_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        raw_hash_set::<FlatHashSetPolicy<*mut Binding>>::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});
