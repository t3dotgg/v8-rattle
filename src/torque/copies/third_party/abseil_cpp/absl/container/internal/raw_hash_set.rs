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
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::utility::{PairRawHashSetIteratorBool_17, PairUsizePairPtr, pair, piecewise_construct_t};
use crate::src::base::hashing::hash;
use crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    type_erased_deref_and_apply_to_slot_fn_plain_item, type_erased_deref_and_apply_to_slot_fn_plain_usize,
};
use crate::src::torque::earley_parser::{Item, Symbol};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::common_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKeyItem, HashKeyUsizePair, HashtableTypeInfo,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::hash_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::{
    BitMask, GroupSse2Impl, NonIterableBitMask, ctrl_t,
};
use crate::third_party::abseil_cpp::absl::container::internal::node_slot_policy::{NodeSlotPolicyUsize, node_slot_policy};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    AllocPolicy, AllocPolicyP, CommonFields, DtorPolicy, EmplaceDecomposable, PolicyFunctions, ProbeCapacity,
    RawHashSetHash, RawHashSetIteratorHash, RawHashSetIteratorUsizePair, RawHashSetUsize,
    grow_soo_table_to_next_capacity_and_prepare_insert, prepare_insert_large, prepare_insert_large_generations_enabled,
    probe, probe_seq, swisstable_generations_enabled, transfer_n_relocatable_plain,
};
use crate::third_party::abseil_cpp::absl::container::node_hash_map::NodeHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::node_hash_set::NodeHashSetPolicy;
use rt::{Place as _, Ptr, Text as _};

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
    slot_size: size_of::<Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>>>() as u32,
    slot_align_mask: (align_of::<Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>>>() - 1) as u16,
    destroy_slot: Some(RawHashSetUsize::destroy_slot_fn_impl_plain),
});

pub static R_P_ITEM: rt::Const<DtorPolicy> = rt::Const::new(DtorPolicy {
    slot_size: size_of::<Ptr<Item>>() as u32,
    slot_align_mask: (align_of::<Ptr<Item>>() - 1) as u16,
    destroy_slot: Some(RawHashSetHash::<NodeHashSetPolicy, hash<Item>>::destroy_slot_fn_impl_plain),
});

rt::leads!(RawHashSetIteratorHash<NodeHashSetPolicy, hash<Item>, Ptr<Item>> => Item, |this| this.arrow::<Item, node_slot_policy<Ptr<Item>, NodeHashSetPolicy>>());

impl EmplaceDecomposable<RawHashSetHash<NodeHashSetPolicy, hash<Item>>> {
    #[inline]
    pub unsafe fn call(&self, key: Ptr<Item>, args: Ptr<Item>) -> PairRawHashSetIteratorBool_17 {
        let res: pair<Ptr<Ptr<Item>>, bool> = self.s.find_or_prepare_insert_item(key);
        if res.second {
            self.s.emplace_at(res.first, args);
        }
        PairRawHashSetIteratorBool_17::with_u1(self.s.non_iterable_iterator_at_slot(res.first), res.second)
    }
}

impl RawHashSetHash<NodeHashSetPolicy, hash<Item>> {
    /// This overload kicks in when the argument is an rvalue of init_type. Its
    /// purpose is to handle brace-init-list arguments.
    ///
    ///   flat_hash_map<std::string, int> s;
    ///   s.insert({"abc", 42});
    #[inline]
    pub unsafe fn insert(&self, value: Ptr<Item>) -> PairRawHashSetIteratorBool_17 { self.emplace(value) }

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
    pub unsafe fn emplace(&self, args: Ptr<Item>) -> PairRawHashSetIteratorBool_17 {
        hash_policy_traits::<NodeHashSetPolicy>::apply::<
            EmplaceDecomposable<RawHashSetHash<NodeHashSetPolicy, hash<Item>>>,
            Item,
            Ptr<EmplaceDecomposable<RawHashSetHash<NodeHashSetPolicy, hash<Item>>>>,
            _,
            _,
            NodeHashSetPolicy,
            _,
        >(
            Ptr::to(&mut EmplaceDecomposable::<RawHashSetHash<NodeHashSetPolicy, hash<Item>>> { s: self.p() }), args
        )
    }

    /// The API of find() has one extension: the type of the key argument doesn't
    /// have to be key_type. This is so called heterogeneous key support.
    #[inline]
    pub unsafe fn find(&self, key: Ptr<Item>) -> RawHashSetIteratorHash<NodeHashSetPolicy, hash<Item>, Ptr<Item>> {
        if self.is_small() {
            return self.find_small(key);
        }
        self.find_large(key)
    }

    #[inline]
    pub unsafe fn construct(&self, slot: Ptr<Ptr<Item>>, args: Ptr<Item>) {
        let mut alloc_: allocator<Item> = allocator::<Item>::new(*self.char_alloc_ref());
        common_policy_traits::<NodeHashSetPolicy>::construct::<
            _,
            Item,
            _,
            _,
            node_slot_policy<Ptr<Item>, NodeHashSetPolicy>,
        >(alloc_.p(), slot, args);
    }

    /// TODO(b/289225379): consider having a helper class that has the impls for
    /// SOO functionality.
    #[inline(always)]
    pub unsafe fn find_small(
        &self,
        key: Ptr<Item>,
    ) -> RawHashSetIteratorHash<NodeHashSetPolicy, hash<Item>, Ptr<Item>> {
        if self.empty_when_small() || !self.equal_to::<Item, _, Ptr<Item>, equal_to<Item>, Item, node_slot_policy<Ptr<Item>, NodeHashSetPolicy>, NodeHashSetPolicy>(key, self.single_slot::<Ptr<Item>>()) { self.end::<Ptr<Item>>() } else { self.single_iterator::<Ptr<Item>>() }
    }

    #[inline]
    pub unsafe fn find_large(
        &self,
        key: Ptr<Item>,
    ) -> RawHashSetIteratorHash<NodeHashSetPolicy, hash<Item>, Ptr<Item>> {
        self.prefetch_heap_block();
        let hash: usize = self.hash_of::<Item, _>(key);
        let cap: usize = self.common_mut().capacity();
        let seq: probe_seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2: u8 = raw_hash_set::h2(hash);
        let ctrl: Ptr<ctrl_t> = self.control();
        let slot_array: Ptr<Ptr<Item>> = self.slot_array::<Ptr<Item>>(cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g: GroupSse2Impl = GroupSse2Impl::new(ctrl.add(seq.offset()));
            prefetch_to_local_cache(slot_array.add(seq.offset()).cast());
            // Predict one iteration (common case for find-hit).
            let match_: BitMask<u32, 16> = g.match_(h2);
            if match_.to_bool() {
                loop {
                    let offset: usize = seq.offset_with_usize(match_.deref() as usize);
                    if self.equal_to::<Item, _, _, equal_to<Item>, Item, node_slot_policy<Ptr<Item>, NodeHashSetPolicy>, NodeHashSetPolicy>(key, slot_array.add(offset)) {
                        return self.iterator_at_ptr::<Ptr<Item>>(ctrl.add(offset), slot_array.add(offset).cast());
                    }
                    if !match_.inc().to_bool() {
                        break;
                    }
                }
            }
            if g.mask_empty().to_bool() {
                return self.end::<Ptr<Item>>();
            }
            seq.next();
        }
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo(&self, key: Ptr<Item>) -> pair<Ptr<Ptr<Item>>, bool> {
        let mut slot: Ptr<Ptr<Item>> = self.single_slot::<Ptr<Item>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return pair::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<Item, _, _, equal_to<Item>, Item, node_slot_policy<Ptr<Item>, NodeHashSetPolicy>, NodeHashSetPolicy>(key, slot) { return pair::with_u1(slot, false) } else { false };
        let mut hash_key: HashKeyItem = {
            let mut v = rt::room!(HashKeyItem);
            _ = *self.hash_ref_mut();
            v.key = key;
            v
        };
        slot = Self::to_slot::<Ptr<Item>>(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            self.common_mut(),
            Self::get_policy_functions(),
            hash_key.p().cast(),
            Some(HashKeyItem::get_hash_plain_item),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large(&self, key: Ptr<Item>) -> pair<Ptr<Ptr<Item>>, bool> {
        self.prefetch_heap_block();
        let hash: usize = self.hash_of::<Item, _>(key);
        let cap: usize = self.capacity_2();
        let seq: probe_seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2: u8 = raw_hash_set::h2(hash);
        let ctrl: Ptr<ctrl_t> = self.control();
        let slot_array: Ptr<Ptr<Item>> = self.slot_array::<Ptr<Item>>(cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g: GroupSse2Impl = GroupSse2Impl::new(ctrl.add(seq.offset()));
            prefetch_to_local_cache(slot_array.add(seq.offset()).cast());
            // Predict one iteration (common case for insert-hit).
            let match_: BitMask<u32, 16> = g.match_(h2);
            if match_.to_bool() {
                loop {
                    let slot = slot_array.add(seq.offset_with_usize(match_.deref() as usize));
                    if self.equal_to::<Item, _, _, equal_to<Item>, Item, node_slot_policy<Ptr<Item>, NodeHashSetPolicy>, NodeHashSetPolicy>(key, slot) {
                        return pair::with_u1(slot, false);
                    }
                    if !match_.inc().to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask<u32, 16> = g.mask_empty();
            if mask_empty.to_bool() {
                let target_group_offset: usize = seq.offset();
                let slot: Ptr<rt::c_void> = if swisstable_generations_enabled() {
                    prepare_insert_large_generations_enabled(
                        self.common_mut(),
                        Self::get_policy_functions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        FunctionRef::new::<HashKeyItem, HashKeyItem>(Ptr::to(&mut {
                            let mut v = rt::room!(HashKeyItem);
                            _ = *self.hash_ref_mut();
                            v.key = key;
                            v
                        })),
                    )
                } else {
                    prepare_insert_large(
                        self.common_mut(),
                        Self::get_policy_functions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return pair::with_u1(Self::to_slot::<Ptr<Item>>(slot), true);
            }
            seq.next();
        }
    }

    /// Attempts to find `key` in the table; if it isn't found, returns an iterator
    /// where the value can be inserted into, with the control byte already set to
    /// `key`'s H2. Returns a bool indicating whether an insertion can take place.
    #[inline]
    pub unsafe fn find_or_prepare_insert_item(&self, key: Ptr<Item>) -> pair<Ptr<Ptr<Item>>, bool> {
        if self.is_small() {
            self.find_or_prepare_insert_small::<Item>(key)
        } else {
            self.find_or_prepare_insert_large(key)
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
    pub unsafe fn emplace_at(&self, slot: Ptr<Ptr<Item>>, args: Ptr<Item>) {
        self.construct(slot, args);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl::<Ptr<Item>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn_2::<Item>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

impl RawHashSetUsize {
    #[inline]
    pub unsafe fn construct(
        &self,
        slot: Ptr<Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>>>,
        args: piecewise_construct_t,
        args_2: tuple_1<Ptr<pair<usize, Ptr<Symbol>>>>,
        args_3: tuple_0,
    ) {
        let mut alloc_: AllocatorUsizePairItem = AllocatorUsizePairItem::new(*self.char_alloc_ref());
        common_policy_traits::<NodeHashMapPolicy>::construct_2::<_, tuple_0, _, _, _, _, NodeSlotPolicyUsize, _>(
            alloc_.p(),
            slot,
            args,
            args_2,
            args_3,
        );
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo(&self, key: Ptr<pair<usize, Ptr<Symbol>>>) -> PairUsizePairPtr {
        let mut slot: Ptr<Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>>> =
            self.single_slot::<Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>>>();
        let force_sampling: bool = if self.empty_when_small() {
            if !self.should_sample_soo() {
                self.common_mut().set_full_soo();
                return PairUsizePairPtr::with_u1(slot, true);
            }
            true
        } else if self.equal_to::<pair<usize, Ptr<Symbol>>, _, _, equal_to<pair<usize, Ptr<Symbol>>>, pair<pair<usize, Ptr<Symbol>>, SetItem>, NodeSlotPolicyUsize, NodeHashMapPolicy>(*key, slot) { return PairUsizePairPtr::with_u1(slot, false) } else { false };
        let mut hash_key: HashKeyUsizePair = {
            let mut v = rt::room!(HashKeyUsizePair);
            _ = *self.hash_ref_mut();
            v.key = *key;
            v
        };
        slot = Self::to_slot::<Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>>>(
            grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
                self.common_mut(),
                Self::get_policy_functions(),
                hash_key.p().cast(),
                Some(HashKeyUsizePair::get_hash_plain_usize_pair),
                force_sampling,
            ),
        );
        PairUsizePairPtr::with_u1(slot, true)
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large(&self, key: pair<usize, Ptr<Symbol>>) -> PairUsizePairPtr {
        self.prefetch_heap_block();
        let hash: usize = self.hash_of::<pair<usize, Ptr<Symbol>>, _>(key.p());
        let cap: usize = self.capacity_2();
        let seq: probe_seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2: u8 = raw_hash_set::h2(hash);
        let ctrl: Ptr<ctrl_t> = self.control();
        let slot_array: Ptr<Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>>> =
            self.slot_array::<Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>>>(cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g: GroupSse2Impl = GroupSse2Impl::new(ctrl.add(seq.offset()));
            prefetch_to_local_cache(slot_array.add(seq.offset()).cast());
            // Predict one iteration (common case for insert-hit).
            let match_: BitMask<u32, 16> = g.match_(h2);
            if match_.to_bool() {
                loop {
                    let slot = slot_array.add(seq.offset_with_usize(match_.deref() as usize));
                    if self.equal_to::<pair<usize, Ptr<Symbol>>, _, _, equal_to<pair<usize, Ptr<Symbol>>>, pair<pair<usize, Ptr<Symbol>>, SetItem>, NodeSlotPolicyUsize, NodeHashMapPolicy>(key, slot) {
                        return PairUsizePairPtr::with_u1(slot, false);
                    }
                    if !match_.inc().to_bool() {
                        break;
                    }
                }
            }
            let mask_empty: NonIterableBitMask<u32, 16> = g.mask_empty();
            if mask_empty.to_bool() {
                let target_group_offset: usize = seq.offset();
                let slot: Ptr<rt::c_void> = if swisstable_generations_enabled() {
                    prepare_insert_large_generations_enabled(
                        self.common_mut(),
                        Self::get_policy_functions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        FunctionRef::new::<HashKeyUsizePair, HashKeyUsizePair>(Ptr::to(&mut {
                            let mut v = rt::room!(HashKeyUsizePair);
                            _ = *self.hash_ref_mut();
                            v.key = key;
                            v
                        })),
                    )
                } else {
                    prepare_insert_large(
                        self.common_mut(),
                        Self::get_policy_functions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                    )
                };
                return PairUsizePairPtr::with_u1(
                    Self::to_slot::<Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>>>(slot),
                    true,
                );
            }
            seq.next();
        }
    }

    #[inline]
    pub unsafe fn emplace_at(
        &self,
        slot: Ptr<Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>>>,
        args: piecewise_construct_t,
        args_2: tuple_1<Ptr<pair<usize, Ptr<Symbol>>>>,
        args_3: tuple_0,
    ) {
        self.construct(slot, args, args_2, args_3);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }

    /// For use in raw_hash_map and friend functions.
    #[inline]
    pub unsafe fn unchecked_deref(it: RawHashSetIteratorUsizePair) -> Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>> {
        it.unchecked_deref::<pair<pair<usize, Ptr<Symbol>>, SetItem>, NodeSlotPolicyUsize>()
    }

    pub unsafe fn destroy_slot_fn_impl_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) {
        Self::destroy_slot_fn_impl::<Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn transfer_unprobed_elements_to_next_capacity_fn_plain(
        p0: *mut CommonFields,
        p1: *const ctrl_t,
        p2: *mut rt::c_void,
        p3: *mut rt::c_void,
        p4: usize,
        p5: Option<unsafe fn(*mut rt::c_void, usize, usize)>,
    ) {
        Self::transfer_unprobed_elements_to_next_capacity_fn_2::<pair<pair<usize, Ptr<Symbol>>, SetItem>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
            Ptr::new(p3),
            p4,
            p5,
        )
    }
}

pub static GET_POLICY_FUNCTIONS_VALUE_USIZE: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_deref_and_apply_to_slot_fn_plain_usize),
    transfer_n: Some(transfer_n_relocatable_plain),
    alloc_policy: P_16_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetUsize::transfer_unprobed_elements_to_next_capacity_fn_plain,
    ),
});

pub static GET_POLICY_FUNCTIONS_VALUE_ITEM: rt::Const<PolicyFunctions> = rt::Const::new(PolicyFunctions {
    slot_size: size_of::<Ptr<Item>>() as u32,
    hasher_offset: 0,
    hash_slot: Some(type_erased_deref_and_apply_to_slot_fn_plain_item),
    transfer_n: Some(transfer_n_relocatable_plain),
    alloc_policy: P_48_STATIC.p(),
    transfer_unprobed_elements_to_next_capacity: Some(
        RawHashSetHash::<NodeHashSetPolicy, hash<Item>>::transfer_unprobed_elements_to_next_capacity_fn_plain,
    ),
});
