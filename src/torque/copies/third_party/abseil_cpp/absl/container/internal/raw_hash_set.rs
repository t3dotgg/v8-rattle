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

use crate::lib::absl::base::prefetch::prefetch_to_local_cache;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::functional::equal_to;
use crate::lib::memory::{AllocatorUsizePairItem, allocator};
use crate::lib::set::SetItem;
use crate::lib::tuple::{tuple_0, tuple_1_2};
use crate::lib::utility::{PairRawHashSetIteratorBool_18, PairUsizePairPtr, pair, piecewise_construct_t};
use crate::src::base::hashing::hash;
use crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    type_erased_deref_and_apply_to_slot_fn_item, type_erased_deref_and_apply_to_slot_fn_usize,
};
use crate::src::torque::earley_parser::{Item, Symbol};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::common_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKeyItem, HashKeyUsizePair, HashtableTypeInfo,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::hash_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::{
    BitMask, GroupSse2Impl, NonIterableBitMask, ctrl_t, ctrl_t_, ne_u32,
};
use crate::third_party::abseil_cpp::absl::container::internal::node_slot_policy::{NodeSlotPolicyUsize, node_slot_policy};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    AllocPolicy, AllocPolicyP, CommonFields, DtorPolicy, EmplaceDecomposable, PROBED_ELEMENT_INDEX_SENTINEL,
    PolicyFunctions, ProbeCapacity, RawHashSetHash, RawHashSetIteratorHash, RawHashSetIteratorUsizePair,
    RawHashSetUsize, grow_soo_table_to_next_capacity_and_prepare_insert, h2, next_capacity, prepare_insert_large,
    prepare_insert_large_generations_enabled, probe, probe_seq, swisstable_generations_enabled, transfer_n_relocatable,
    try_find_new_index_without_probing,
};
use crate::third_party::abseil_cpp::absl::container::node_hash_map::NodeHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::node_hash_set::NodeHashSetPolicy;

impl AllocPolicyP<8, 16, 40> {
    pub const P: AllocPolicy = AllocPolicy {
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

pub static P_16_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP::<8, 16, 40>::P);

impl AllocPolicyP<8, 48, 48> {
    pub const P: AllocPolicy = AllocPolicy {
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

pub static P_48_STATIC: rt::Const<AllocPolicy> = rt::Const::new(AllocPolicyP::<8, 48, 48>::P);

pub static R_P_USIZE: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<*mut pair<pair<usize, *mut Symbol>, SetItem>>() as u32,
    slot_align_mask: (align_of::<*mut pair<pair<usize, *mut Symbol>, SetItem>>() - 1) as u16,
    destroy_slot: Some(RawHashSetUsize::destroy_slot_fn_impl),
});

pub static R_P_ITEM: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<*mut Item>() as u32,
    slot_align_mask: (align_of::<*mut Item>() - 1) as u16,
    destroy_slot: Some(RawHashSetHash::<NodeHashSetPolicy, hash<Item>>::destroy_slot_fn_impl),
});

impl RawHashSetIteratorHash<NodeHashSetPolicy, hash<Item>, *mut Item> {
    /// PRECONDITION: not an end() iterator.
    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const Item {
        Self::assert_is_full(this, c"operator*()".as_ptr());
        (*this).unchecked_deref_item()
    }

    /// Dereferences the iterator without ABSL Hardening iterator invalidation
    /// checks.
    #[inline]
    pub unsafe fn unchecked_deref_item(self) -> *const Item {
        common_policy_traits::<NodeHashSetPolicy>::element::<
            *mut Item,
            Item,
            node_slot_policy<*mut Item, NodeHashSetPolicy>,
        >(self.slot)
    }
}

impl EmplaceDecomposable<RawHashSetHash<NodeHashSetPolicy, hash<Item>>> {
    #[inline]
    pub unsafe fn call_item(this: *const Self, key: *const Item, args: *const Item) -> PairRawHashSetIteratorBool_18 {
        let res: pair<*mut *mut Item, bool> =
            RawHashSetHash::<NodeHashSetPolicy, hash<Item>>::find_or_prepare_insert_item((*this).s, key);
        if res.second {
            RawHashSetHash::<NodeHashSetPolicy, hash<Item>>::emplace_at((*this).s, res.first, args);
        }
        PairRawHashSetIteratorBool_18::with_u1(
            RawHashSetHash::<NodeHashSetPolicy, hash<Item>>::non_iterable_iterator_at_slot::<*mut Item>(
                (*this).s,
                res.first,
            ),
            res.second,
        )
    }
}

impl RawHashSetHash<NodeHashSetPolicy, hash<Item>> {
    /// This overload kicks in when the argument is an rvalue of init_type. Its
    /// purpose is to handle brace-init-list arguments.
    ///
    ///   flat_hash_map<std::string, int> s;
    ///   s.insert({"abc", 42});
    #[inline]
    pub unsafe fn insert(this: *mut Self, value: *const Item) -> PairRawHashSetIteratorBool_18 {
        Self::emplace(this, value)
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
    pub unsafe fn emplace(this: *mut Self, args: *const Item) -> PairRawHashSetIteratorBool_18 {
        hash_policy_traits::<NodeHashSetPolicy>::apply::<
            *mut EmplaceDecomposable<RawHashSetHash<NodeHashSetPolicy, hash<Item>>>,
            *const Item,
            PairRawHashSetIteratorBool_18,
            NodeHashSetPolicy,
            EmplaceDecomposable<RawHashSetHash<NodeHashSetPolicy, hash<Item>>>,
            Item,
            (),
            (),
            (),
            (),
            (),
            (),
        >(&mut EmplaceDecomposable::<RawHashSetHash<NodeHashSetPolicy, hash<Item>>> { s: this }, args)
    }

    /// The API of find() has one extension: the type of the key argument doesn't
    /// have to be key_type. This is so called heterogeneous key support.
    #[inline]
    pub unsafe fn find(
        this: *mut Self,
        key: *const Item,
    ) -> RawHashSetIteratorHash<NodeHashSetPolicy, hash<Item>, *mut Item> {
        if Self::is_small(this) {
            return Self::find_small(this, key);
        }
        Self::find_large(this, key)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, slot: *mut *mut Item, args: *const Item) {
        let mut alloc_: allocator<Item> = allocator::<Item>::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<NodeHashSetPolicy>::construct::<
            allocator<Item>,
            *mut Item,
            *const Item,
            node_slot_policy<*mut Item, NodeHashSetPolicy>,
            Item,
        >(&raw mut alloc_, slot, args);
    }

    /// TODO(b/289225379): consider having a helper class that has the impls for
    /// SOO functionality.
    #[inline(always)]
    pub unsafe fn find_small(
        this: *mut Self,
        key: *const Item,
    ) -> RawHashSetIteratorHash<NodeHashSetPolicy, hash<Item>, *mut Item> {
        if Self::empty_when_small(this)
            || !Self::equal_to::<
                *const Item,
                *mut Item,
                Item,
                equal_to<Item>,
                Item,
                node_slot_policy<*mut Item, NodeHashSetPolicy>,
                NodeHashSetPolicy,
            >(this, key, Self::single_slot::<*mut Item>(this))
        {
            Self::end::<*mut Item>(this)
        } else {
            Self::single_iterator::<*mut Item>(this)
        }
    }

    #[inline]
    pub unsafe fn find_large(
        this: *mut Self,
        key: *const Item,
    ) -> RawHashSetIteratorHash<NodeHashSetPolicy, hash<Item>, *mut Item> {
        Self::prefetch_heap_block(this);
        let hash: usize = Self::hash_of::<*const Item>(this, key);
        let cap: usize = (*Self::common_mut(this)).capacity();
        let mut seq: probe_seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2: u8 = raw_hash_set::h2(hash);
        let ctrl: *mut ctrl_t = Self::control(this);
        let slot_array: *mut *mut Item = Self::slot_array::<*mut Item>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g: GroupSse2Impl = GroupSse2Impl::new(ctrl.add(probe_seq::offset(&raw const seq)));
            prefetch_to_local_cache(slot_array.add(probe_seq::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_: BitMask<u32, 16> = g.match_(h2);
            if match_.base.to_bool() {
                loop {
                    let offset: usize = probe_seq::offset_with_i(&raw const seq, match_.deref() as usize);
                    if Self::equal_to::<
                        *const Item,
                        *mut Item,
                        Item,
                        equal_to<Item>,
                        Item,
                        node_slot_policy<*mut Item, NodeHashSetPolicy>,
                        NodeHashSetPolicy,
                    >(this, key, slot_array.add(offset))
                    {
                        return Self::iterator_at_ptr::<*mut Item>(
                            this,
                            ctrl.add(offset),
                            slot_array.add(offset) as *mut rt::c_void,
                        );
                    }
                    if !(*<BitMask<u32, 16>>::inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            if g.mask_empty().to_bool() {
                return Self::end::<*mut Item>(this);
            }
            probe_seq::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const Item) -> pair<*mut *mut Item, bool> {
        let mut slot: *mut *mut Item = Self::single_slot::<*mut Item>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            *const Item,
            *mut Item,
            Item,
            equal_to<Item>,
            Item,
            node_slot_policy<*mut Item, NodeHashSetPolicy>,
            NodeHashSetPolicy,
        >(this, key, slot)
        {
            return pair::<*mut *mut Item, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyItem = {
            let mut v = rt::room!(HashKeyItem);
            _ = *Self::hash_ref_mut(this);
            v.key = key;
            v
        };
        slot = Self::to_slot::<*mut Item>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyItem::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large(this: *mut Self, key: *const Item) -> pair<*mut *mut Item, bool> {
        Self::prefetch_heap_block(this);
        let hash: usize = Self::hash_of::<*const Item>(this, key);
        let cap: usize = Self::capacity_2(this);
        let mut seq: probe_seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2: u8 = raw_hash_set::h2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array: *mut *mut Item = Self::slot_array::<*mut Item>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g: GroupSse2Impl = GroupSse2Impl::new(ctrl.add(probe_seq::offset(&raw const seq)));
            prefetch_to_local_cache(slot_array.add(probe_seq::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask<u32, 16> = g.match_(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq::offset_with_i(&raw const seq, match_.deref() as usize));
                    if Self::equal_to::<
                        *const Item,
                        *mut Item,
                        Item,
                        equal_to<Item>,
                        Item,
                        node_slot_policy<*mut Item, NodeHashSetPolicy>,
                        NodeHashSetPolicy,
                    >(this, key, slot)
                    {
                        return pair::with_u1(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask<u32, 16> = g.mask_empty();
            if mask_empty.to_bool() {
                let target_group_offset: usize = probe_seq::offset(&raw const seq);
                let slot: *mut rt::c_void = if swisstable_generations_enabled() {
                    prepare_insert_large_generations_enabled(
                        Self::common_mut(this),
                        Self::get_policy_functions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        FunctionRef::<unsafe fn(usize, usize) -> usize>::new::<*mut HashKeyItem, HashKeyItem>(&mut {
                            let mut v = rt::room!(HashKeyItem);
                            _ = *Self::hash_ref_mut(this);
                            v.key = key;
                            v
                        }),
                    )
                } else {
                    prepare_insert_large(
                        Self::common_mut(this),
                        Self::get_policy_functions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::with_u1(Self::to_slot::<*mut Item>(slot), true);
            }
            probe_seq::next(&raw mut seq);
        }
    }

    /// Attempts to find `key` in the table; if it isn't found, returns an iterator
    /// where the value can be inserted into, with the control byte already set to
    /// `key`'s H2. Returns a bool indicating whether an insertion can take place.
    #[inline]
    pub unsafe fn find_or_prepare_insert_item(this: *mut Self, key: *const Item) -> pair<*mut *mut Item, bool> {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small::<Item>(this, key)
        } else {
            Self::find_or_prepare_insert_large(this, key)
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
    pub unsafe fn emplace_at(this: *mut Self, slot: *mut *mut Item, args: *const Item) {
        Self::construct(this, slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<Item>(h, Self::to_slot::<*mut Item>(slot));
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
        let new_capacity: usize = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr: *mut *mut Item = Self::to_slot::<*mut Item>(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots: *mut *mut Item = Self::slot_array::<*mut Item>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g: GroupSse2Impl = GroupSse2Impl::new(old_ctrl.add(group_index));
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
            let range: BitMask<u32, 16> = old_g.mask_full();
            let mut begin: BitMask<u32, 16> = range.begin();
            let end: BitMask<u32, 16> = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index: u32 = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash: usize = Self::hash_of_ptr::<
                        *mut Item,
                        Item,
                        NodeHashSetPolicy,
                        node_slot_policy<*mut Item, NodeHashSetPolicy>,
                    >(set, old_slot);
                    let new_index: usize =
                        try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer::<Item>(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

impl RawHashSetUsize {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        slot: *mut *mut pair<pair<usize, *mut Symbol>, SetItem>,
        args: piecewise_construct_t,
        args_2: tuple_1_2<*mut pair<usize, *mut Symbol>>,
        args_3: tuple_0,
    ) {
        let mut alloc_: AllocatorUsizePairItem = AllocatorUsizePairItem::new::<i8>(*Self::char_alloc_ref(this));
        common_policy_traits::<NodeHashMapPolicy>::construct_tuple::<
            AllocatorUsizePairItem,
            *mut pair<pair<usize, *mut Symbol>, SetItem>,
            piecewise_construct_t,
            tuple_1_2<*mut pair<usize, *mut Symbol>>,
            tuple_0,
            NodeSlotPolicyUsize,
            tuple_1_2<*mut pair<usize, *mut Symbol>>,
            tuple_0,
            (),
        >(&raw mut alloc_, slot, args, args_2, args_3);
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo(
        this: *mut Self,
        key: *const pair<usize, *mut Symbol>,
    ) -> PairUsizePairPtr {
        let mut slot: *mut *mut pair<pair<usize, *mut Symbol>, SetItem> =
            Self::single_slot::<*mut pair<pair<usize, *mut Symbol>, SetItem>>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
                return PairUsizePairPtr::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<
            pair<usize, *mut Symbol>,
            *mut pair<pair<usize, *mut Symbol>, SetItem>,
            pair<usize, *mut Symbol>,
            equal_to<pair<usize, *mut Symbol>>,
            pair<pair<usize, *mut Symbol>, SetItem>,
            NodeSlotPolicyUsize,
            NodeHashMapPolicy,
        >(this, *key, slot)
        {
            return PairUsizePairPtr::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyUsizePair = {
            let mut v = rt::room!(HashKeyUsizePair);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        slot = Self::to_slot::<*mut pair<pair<usize, *mut Symbol>, SetItem>>(
            grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(HashKeyUsizePair::get_hash),
                force_sampling,
            ),
        );
        PairUsizePairPtr::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large(this: *mut Self, key: pair<usize, *mut Symbol>) -> PairUsizePairPtr {
        Self::prefetch_heap_block(this);
        let hash: usize = Self::hash_of::<*const pair<usize, *mut Symbol>>(this, &raw const key);
        let cap: usize = Self::capacity_2(this);
        let mut seq: probe_seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2: u8 = raw_hash_set::h2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array: *mut *mut pair<pair<usize, *mut Symbol>, SetItem> =
            Self::slot_array::<*mut pair<pair<usize, *mut Symbol>, SetItem>>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g: GroupSse2Impl = GroupSse2Impl::new(ctrl.add(probe_seq::offset(&raw const seq)));
            prefetch_to_local_cache(slot_array.add(probe_seq::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_: BitMask<u32, 16> = g.match_(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq::offset_with_i(&raw const seq, match_.deref() as usize));
                    if Self::equal_to::<
                        pair<usize, *mut Symbol>,
                        *mut pair<pair<usize, *mut Symbol>, SetItem>,
                        pair<usize, *mut Symbol>,
                        equal_to<pair<usize, *mut Symbol>>,
                        pair<pair<usize, *mut Symbol>, SetItem>,
                        NodeSlotPolicyUsize,
                        NodeHashMapPolicy,
                    >(this, key, slot)
                    {
                        return PairUsizePairPtr::with_u1(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask<u32, 16> = g.mask_empty();
            if mask_empty.to_bool() {
                let target_group_offset: usize = probe_seq::offset(&raw const seq);
                let slot: *mut rt::c_void = if swisstable_generations_enabled() {
                    prepare_insert_large_generations_enabled(
                        Self::common_mut(this),
                        Self::get_policy_functions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        FunctionRef::<unsafe fn(usize, usize) -> usize>::new::<*mut HashKeyUsizePair, HashKeyUsizePair>(
                            &mut {
                                let mut v = rt::room!(HashKeyUsizePair);
                                _ = *Self::hash_ref_mut(this);
                                v.key = key;
                                v
                            },
                        ),
                    )
                } else {
                    prepare_insert_large(
                        Self::common_mut(this),
                        Self::get_policy_functions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return PairUsizePairPtr::with_u1(
                    Self::to_slot::<*mut pair<pair<usize, *mut Symbol>, SetItem>>(slot),
                    true,
                );
            }
            probe_seq::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn emplace_at(
        this: *mut Self,
        slot: *mut *mut pair<pair<usize, *mut Symbol>, SetItem>,
        args: piecewise_construct_t,
        args_2: tuple_1_2<*mut pair<usize, *mut Symbol>>,
        args_3: tuple_0,
    ) {
        Self::construct(this, slot, args, args_2, args_3);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    /// For use in raw_hash_map and friend functions.
    #[inline]
    pub unsafe fn unchecked_deref(it: RawHashSetIteratorUsizePair) -> *mut pair<pair<usize, *mut Symbol>, SetItem> {
        it.unchecked_deref::<pair<usize, *mut Symbol>, SetItem, NodeSlotPolicyUsize>()
    }

    #[inline]
    pub unsafe fn destroy_slot_fn_impl(set: *mut rt::c_void, slot: *mut rt::c_void) {
        let h = set as *mut Self;
        Self::destroy_with_slot::<pair<pair<usize, *mut Symbol>, SetItem>>(
            h,
            Self::to_slot::<*mut pair<pair<usize, *mut Symbol>, SetItem>>(slot),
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
        let new_capacity: usize = next_capacity(old_capacity);
        let set = common as *mut Self;
        let old_slots_ptr: *mut *mut pair<pair<usize, *mut Symbol>, SetItem> =
            Self::to_slot::<*mut pair<pair<usize, *mut Symbol>, SetItem>>(old_slots);
        let new_ctrl: *mut ctrl_t = (*common).control();
        let new_slots: *mut *mut pair<pair<usize, *mut Symbol>, SetItem> =
            Self::slot_array::<*mut pair<pair<usize, *mut Symbol>, SetItem>>(set, new_capacity);
        let mut group_index: usize = 0;
        while group_index < old_capacity {
            let old_g: GroupSse2Impl = GroupSse2Impl::new(old_ctrl.add(group_index));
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
            let range: BitMask<u32, 16> = old_g.mask_full();
            let mut begin: BitMask<u32, 16> = range.begin();
            let end: BitMask<u32, 16> = range.end();
            while ne_u32(begin, end) {
                'next: {
                    let in_fixed_group_index: u32 = begin.deref();
                    let old_index = group_index.wrapping_add(in_fixed_group_index as usize);
                    let old_slot = old_slots_ptr.add(old_index);
                    // TODO(b/382423690): try to avoid entire hash calculation since we need
                    // only one new bit of h1.
                    let hash: usize = Self::hash_of_ptr::<
                        *mut pair<pair<usize, *mut Symbol>, SetItem>,
                        pair<pair<usize, *mut Symbol>, SetItem>,
                        NodeHashMapPolicy,
                        NodeSlotPolicyUsize,
                    >(set, old_slot);
                    let new_index: usize =
                        try_find_new_index_without_probing(hash, old_index, old_capacity, new_capacity);
                    // Note that encode_probed_element is allowed to use old_ctrl buffer
                    // till and included the old_index.
                    if new_index == PROBED_ELEMENT_INDEX_SENTINEL {
                        rt::known(encode_probed_element)(probed_storage, hash, old_index);
                        break 'next;
                    }
                    *new_ctrl.add(new_index) = h2(hash) as ctrl_t;
                    let new_slot = new_slots.add(new_index);
                    Self::transfer::<pair<pair<usize, *mut Symbol>, SetItem>>(set, new_slot, old_slot);
                }
                <BitMask<u32, 16>>::inc(&raw mut begin);
            }
            group_index = group_index.wrapping_add(GroupSse2Impl::WIDTH);
        }
    }
}

pub static GET_POLICY_FUNCTIONS_VALUE_USIZE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<*mut pair<pair<usize, *mut Symbol>, SetItem>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_deref_and_apply_to_slot_fn_usize),
    transfer_n: Some(transfer_n_relocatable),
    alloc_policy: P_16_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(RawHashSetUsize::transfer_unprobed_elements_to_next_capacity_fn),
});

pub static GET_POLICY_FUNCTIONS_VALUE_ITEM: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<*mut Item>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_deref_and_apply_to_slot_fn_item),
    transfer_n: Some(transfer_n_relocatable),
    alloc_policy: P_48_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetHash::<NodeHashSetPolicy, hash<Item>>::transfer_unprobed_elements_to_next_capacity_fn,
    ),
});
