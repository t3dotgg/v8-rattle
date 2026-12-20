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
// From third_party/abseil-cpp/absl/container/internal/raw_hash_set.cc, third_party/abseil-cpp/absl/container/internal/raw_hash_set.h
// What libv8.so has in another form than third_party/abseil_cpp/absl/container/internal/raw_hash_set.rs, or alone.

use super::*;
use crate::lib::utility::pair_2;

impl<T: Copy> EmplaceDecomposable<T> {
    #[inline]
    pub unsafe fn call_3<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>(
        this: *const Self,
        key: *const U,
        args: *mut U,
    ) -> pair<V, bool>
    where
        T: raw_hash_map::FindOrPrepareInsert<U, U, T2, T2_3> + EmplaceAt<U, U, X> + NonIterableIteratorAtSlot<U, V>,
    {
        let res = <T as raw_hash_map::FindOrPrepareInsert<U, U, T2, T2_3>>::find_or_prepare_insert((*this).s, key);
        if res.second {
            <T as EmplaceAt<U, U, X>>::emplace_at((*this).s, res.first, *args);
        }
        pair::with_u1(
            <T as NonIterableIteratorAtSlot<U, V>>::non_iterable_iterator_at_slot((*this).s, res.first),
            res.second,
        )
    }
}

impl<K: Copy, Args1: Copy, Params0: Copy, Params1: Copy>
    EmplaceDecomposable<raw_hash_set<FlatHashMapPolicy<K, Args1>, Params0, Params1, ZoneAllocator<pair<K, Args1>>>>
{
    #[inline]
    pub unsafe fn call_move<Args0: Copy>(
        this: *const Self,
        key: *const K,
        args: *mut K,
        args_2: *mut Args1,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<K, Args1>,
            Params0,
            Params1,
            ZoneAllocator<pair<K, Args1>>,
            map_slot_type<K, Args1>,
        >,
        bool,
    >
    where
        raw_hash_set<FlatHashMapPolicy<K, Args1>, Params0, Params1, ZoneAllocator<pair<K, Args1>>>:
            FindOrPrepareInsertSmall<K, map_slot_type<K, Args1>, ()> + ToSlot<map_slot_type<K, Args1>>,
        HashElement<Params0, true, 0>: container_memory::Call<K, K>,
        EqualElement<K, Params1>: CallWith2Args<K, *const K, Args1, bool, K, *const K, *mut Args1, (), ()>,
        FlatHashMapPolicy<K, Args1>: Value_2<Params0, Params1, ZoneAllocator<pair<K, Args1>>>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<*mut HashKey<Params0, K, true, 0>, HashKey<Params0, K, true, 0>>,
        *mut pair<K, Args1>: ConstructAt<K, *mut Args1, Args0, Args1> + ConstructAt<K, *mut Args1, Args0, Args1>,
    {
        let res = raw_hash_set::<FlatHashMapPolicy<K, Args1>, Params0, Params1, ZoneAllocator<pair<K, Args1>>>::find_or_prepare_insert::<K, map_slot_type<K, Args1>, (), FlatHashMapPolicyBase>((*this).s, key);
        if res.second {
            raw_hash_set::<FlatHashMapPolicy<K, Args1>, Params0, Params1, ZoneAllocator<pair<K, Args1>>>::emplace_at_move::<Args1, Args0>((*this).s, res.first, args, args_2);
        }
        pair::with_u1(raw_hash_set::<FlatHashMapPolicy<K, Args1>, Params0, Params1, ZoneAllocator<pair<K, Args1>>>::non_iterable_iterator_at_slot::<map_slot_type<K, Args1>>((*this).s, res.first), res.second)
    }
}

impl<Policy: Copy> raw_hash_set_2<Policy> {
    #[inline]
    pub unsafe fn find_mut_string<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        key: *const string,
    ) -> raw_hash_set_iterator<Policy, T>
    where
        Self: EqualTo<*const string, T, string, (), ()>,
        V: Apply<
                EqualElement<string_view, StringEq>,
                *mut U,
                bool,
                EqualElement<string_view, StringEq>,
                *mut U,
                (),
                (),
                (),
                (),
            >,
        Policy: Element<T, U>,
    {
        if Self::is_small(this) {
            return Self::find_small::<string, T>(this, key);
        }
        Self::find_large::<string_view, T, StringHash, U, V>(this, string::to_string_view(key))
    }

    #[inline(always)]
    pub unsafe fn equal_to_2<K: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *const Self,
        key: K,
        slot: *mut T,
    ) -> bool
    where
        W: Apply<EqualElement<K, U>, *mut V, bool, EqualElement<K, U>, *mut V, (), (), (), ()>,
        Policy: Element<T, V>,
    {
        hash_policy_traits::<Policy>::apply::<
            EqualElement<K, U>,
            *mut V,
            bool,
            W,
            EqualElement<K, U>,
            *mut V,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            {
                let mut v = rt::room::<EqualElement<K, U>>();
                v.rhs = key;
                _ = *Self::eq_ref::<U>(this);
                v
            },
            common_policy_traits::<Policy>::element::<T, V, Policy>(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_small_string_view<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        key: *const string_view,
    ) -> pair<*mut T, bool>
    where
        Policy: Value + Element<T, U>,
        V: Apply<
                EqualElement<string_view, StringEq>,
                *mut U,
                bool,
                EqualElement<string_view, StringEq>,
                *mut U,
                (),
                (),
                (),
                (),
            >,
    {
        if !Self::empty_when_small(this) {
            let a = Self::single_slot::<T>(this);
            if Self::equal_to_2::<string_view, T, StringEq, U, V>(this, *key, a) {
                return pair::with_u1(Self::single_slot::<T>(this), false);
            }
        }
        let mut hash_key: HashKey<StringHash, string_view, true, 0> = {
            let mut v = rt::room!(HashKey<StringHash, string_view, true, 0>);
            _ = *Self::hash_ref_mut::<StringHash>(this);
            v.key = *key;
            v
        };
        pair::with_u1(
            Self::to_slot::<T>(prepare_insert_small_non_soo(
                Self::common_mut(this),
                Self::get_policy_functions(),
                &raw mut hash_key as *mut rt::c_void,
                Some(<HashKey<StringHash, string_view, true, 0>>::get_hash),
            )),
            true,
        )
    }

    /// Attempts to find `key` in the table; if it isn't found, returns an iterator
    /// where the value can be inserted into, with the control byte already set to
    /// `key`'s H2. Returns a bool indicating whether an insertion can take place.
    #[inline]
    pub unsafe fn find_or_prepare_insert<K: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        key: *const K,
    ) -> pair<*mut T, bool>
    where
        Self: FindOrPrepareInsertSoo<K, T, U, W> + EqualTo<K, T, K, X, Y>,
        HashElement<V, true, 0>: container_memory::Call<K, K>,
        Policy: Value,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<*mut HashKey<V, K, true, 0>, HashKey<V, K, true, 0>>,
    {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small::<K, T, U, W>(this, key)
        } else {
            Self::find_or_prepare_insert_large::<K, T, V, K, X, Y>(this, *key)
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_string_view<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        key: *const string_view,
    ) -> pair<*mut T, bool>
    where
        Policy: Value + Element<T, U>,
        V: Apply<
                EqualElement<string_view, StringEq>,
                *mut U,
                bool,
                EqualElement<string_view, StringEq>,
                *mut U,
                (),
                (),
                (),
                (),
            >,
    {
        if Self::is_small(this) {
            Self::find_or_prepare_insert_small_string_view::<T, U, V>(this, key)
        } else {
            Self::find_or_prepare_insert_large::<string_view, T, StringHash, string_view, U, V>(this, *key)
        }
    }
}

impl<Policy: Copy, Params0: Copy, Params1: Copy, T: Copy> raw_hash_set<Policy, Params0, Params1, ZoneAllocator<T>> {
    #[inline]
    pub unsafe fn erase<K: Copy, U: Copy, V: Copy>(this: *mut Self, key: *const K) -> usize
    where
        Policy: Element<U, T>,
        V: Apply<*mut EqualElement<K, Params1>, *mut T, bool, EqualElement<K, Params1>, *mut T, (), (), (), ()>,
        Self: ToSlot<U>,
        HashElement<Params0, true, 0>: container_memory::Call<K, K>,
    {
        let it = Self::find_mut::<K, U, V>(this, key);
        if it.unchecked_equals(Self::end_mut::<U>(this)) {
            return 0;
        }
        Self::erase_raw_hash_set_iterator::<U>(this, it);
        1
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
    pub unsafe fn count<K: Copy, U: Copy, V: Copy>(this: *const Self, key: *const K) -> usize
    where
        Policy: Element<U, T>,
        V: Apply<*mut EqualElement<K, Params1>, *mut T, bool, EqualElement<K, Params1>, *mut T, (), (), (), ()>,
        Self: ToSlot<U>,
        HashElement<Params0, true, 0>: container_memory::Call<K, K>,
    {
        (if Self::contains::<K, U, V>(this, key) { 1i32 } else { 0i32 }) as usize
    }

    #[inline]
    pub unsafe fn find_mut<K: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        key: *const K,
    ) -> RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
    where
        Policy: Element<U, T>,
        V: Apply<*mut EqualElement<K, Params1>, *mut T, bool, EqualElement<K, Params1>, *mut T, (), (), (), ()>,
        Self: ToSlot<U>,
        HashElement<Params0, true, 0>: container_memory::Call<K, K>,
    {
        if Self::is_small(this) {
            return Self::find_small::<K, U, V>(this, key);
        }
        Self::find_large::<K, U, K, V>(this, *key)
    }

    #[inline]
    pub unsafe fn find<K: Copy, U: Copy, V: Copy>(
        this: *const Self,
        key: *const K,
    ) -> raw_hash_set_const_iterator<RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>>
    where
        Policy: Element<U, T>,
        V: Apply<*mut EqualElement<K, Params1>, *mut T, bool, EqualElement<K, Params1>, *mut T, (), (), (), ()>,
        Self: ToSlot<U>,
        HashElement<Params0, true, 0>: container_memory::Call<K, K>,
    {
        raw_hash_set_const_iterator::<RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>>::new(Self::find_mut::<K, U, V>(this as *mut Self, key))
    }

    #[inline]
    pub unsafe fn contains<K: Copy, U: Copy, V: Copy>(this: *const Self, key: *const K) -> bool
    where
        Policy: Element<U, T>,
        V: Apply<*mut EqualElement<K, Params1>, *mut T, bool, EqualElement<K, Params1>, *mut T, (), (), (), ()>,
        Self: ToSlot<U>,
        HashElement<Params0, true, 0>: container_memory::Call<K, K>,
    {
        // Here neither the iterator returned by `find()` nor `end()` can be invalid
        // outside of potential thread-safety issues.
        // `find()`'s return value is constructed, used, and then destructed
        // all in this context.
        !Self::find::<K, U, V>(this, key).unchecked_equals(Self::end::<U>(this))
    }

    #[inline(always)]
    pub unsafe fn find_small<K: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        key: *const K,
    ) -> RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
    where
        Policy: Element<U, T>,
        V: Apply<*mut EqualElement<K, Params1>, *mut T, bool, EqualElement<K, Params1>, *mut T, (), (), (), ()>,
        Self: ToSlot<U>,
    {
        if Self::empty_when_small(this) || !Self::equal_to::<K, U, K, V>(this, *key, Self::single_slot::<U>(this)) {
            Self::end_mut::<U>(this)
        } else {
            Self::single_iterator::<U>(this)
        }
    }

    #[inline]
    pub unsafe fn find_large<K: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        key: K,
    ) -> RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>
    where
        HashElement<Params0, true, 0>: container_memory::Call<K, V>,
        Policy: Element<U, T>,
        W: Apply<*mut EqualElement<V, Params1, K>, *mut T, bool, EqualElement<V, Params1, K>, *mut T, (), (), (), ()>,
        Self: ToSlot<U>,
    {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of::<K, V>(this, key);
        let cap = (*Self::common_mut(this)).capacity();
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = Self::control(this);
        let slot_array = Self::slot_array::<U>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq::offset(&raw const seq)));
            prefetch_to_local_cache(slot_array.add(probe_seq::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for find-hit).
            let mut match_ = g.match_(h2);
            if match_.base.to_bool() {
                loop {
                    let offset = probe_seq::offset_with_i(&raw const seq, match_.deref() as usize);
                    if Self::equal_to::<K, U, V, W>(this, key, slot_array.add(offset)) {
                        return Self::iterator_at_ptr::<U>(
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
                return Self::end_mut::<U>(this);
            }
            probe_seq::next(&raw mut seq);
        }
    }

    #[inline(always)]
    pub unsafe fn equal_to<U: Copy, V: Copy, K: Copy, W: Copy>(this: *const Self, key: U, slot: *mut V) -> bool
    where
        Policy: Element<V, T>,
        W: Apply<*mut EqualElement<K, Params1, U>, *mut T, bool, EqualElement<K, Params1, U>, *mut T, (), (), (), ()>,
    {
        hash_policy_traits::<Policy>::apply::<
            *mut EqualElement<K, Params1, U>,
            *mut T,
            bool,
            W,
            EqualElement<K, Params1, U>,
            *mut T,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            &mut {
                let mut v = rt::room::<EqualElement<K, Params1, U>>();
                v.rhs = key;
                _ = *Self::eq_ref(this);
                v
            },
            common_policy_traits::<Policy>::element::<V, T, Policy>(slot),
        )
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert_large<K: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        key: K,
    ) -> pair<*mut U, bool>
    where
        HashElement<Params0, true, 0>: container_memory::Call<K, V>,
        Policy: Element<U, T> + Value_2<Params0, Params1, ZoneAllocator<T>>,
        W: Apply<*mut EqualElement<V, Params1, K>, *mut T, bool, EqualElement<V, Params1, K>, *mut T, (), (), (), ()>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<*mut HashKey<Params0, V, true, 0, K>, HashKey<Params0, V, true, 0, K>>,
        Self: ToSlot<U>,
    {
        Self::prefetch_heap_block(this);
        let hash = Self::hash_of::<K, V>(this, key);
        let cap = Self::capacity(this);
        let mut seq = probe(ProbeCapacity { capacity: cap }, hash);
        let h2 = self::h2(hash);
        let ctrl = Self::control(this) as *const ctrl_t;
        let slot_array = Self::slot_array::<U>(this, cap);
        loop {
            // Loading the group before slot prefetch decreases critical path latency.
            let g = GroupSse2Impl::new(ctrl.add(probe_seq::offset(&raw const seq)));
            prefetch_to_local_cache(slot_array.add(probe_seq::offset(&raw const seq)) as *const rt::c_void);
            // Predict one iteration (common case for insert-hit).
            let mut match_ = g.match_(h2);
            if match_.base.to_bool() {
                loop {
                    let slot = slot_array.add(probe_seq::offset_with_i(&raw const seq, match_.deref() as usize));
                    if Self::equal_to::<K, U, V, W>(this, key, slot) {
                        return pair::with_u1(slot, false);
                    }
                    if !(*<BitMask<u32, 16>>::inc(&raw mut match_)).base.to_bool() {
                        break;
                    }
                }
            }
            let mask_empty = g.mask_empty();
            if mask_empty.to_bool() {
                let target_group_offset = probe_seq::offset(&raw const seq);
                let slot: *mut rt::c_void = if swisstable_generations_enabled() {
                    prepare_insert_large_generations_enabled(
                        Self::common_mut(this),
                        Self::get_policy_functions(),
                        hash,
                        mask_empty,
                        target_group_offset,
                        FunctionRef::<unsafe fn(usize, usize) -> usize>::new::<
                            *mut HashKey<Params0, V, true, 0, K>,
                            HashKey<Params0, V, true, 0, K>,
                        >(&mut {
                            let mut v = rt::room::<HashKey<Params0, V, true, 0, K>>();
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
                return pair::with_u1(<Self as ToSlot<U>>::to_slot(slot), true);
            }
            probe_seq::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn find_or_prepare_insert<K: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        key: *const K,
    ) -> pair<*mut U, bool>
    where
        Self: FindOrPrepareInsertSmall<K, U, V> + ToSlot<U>,
        HashElement<Params0, true, 0>: container_memory::Call<K, K>,
        Policy: Element<U, T> + Value_2<Params0, Params1, ZoneAllocator<T>>,
        W: Apply<*mut EqualElement<K, Params1>, *mut T, bool, EqualElement<K, Params1>, *mut T, (), (), (), ()>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<*mut HashKey<Params0, K, true, 0>, HashKey<Params0, K, true, 0>>,
    {
        if Self::is_small(this) {
            <Self as FindOrPrepareInsertSmall<K, U, V>>::find_or_prepare_insert_small(this, key)
        } else {
            Self::find_or_prepare_insert_large::<K, U, K, W>(this, *key)
        }
    }
}

impl<T: Copy> raw_hash_set_2<FlatHashSetPolicy<T>> {
    #[inline(always)]
    pub unsafe fn hash_of_ptr_ptr<U: Copy>(this: *const Self, slot: *mut T) -> usize
    where
        HashElement<U, true, 0>: CallWithArgs<*const T, T, usize, *mut T, (), (), (), (), (), ()>,
    {
        hash_policy_traits::<FlatHashSetPolicy<T>>::apply_flat_hash_set_policy::<
            HashElement<U, true, 0>,
            usize,
            *mut T,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            &mut HashElement::<U, true, 0>::new(*Self::hash_ref::<U>(this), (*Self::common(this)).seed().seed()),
            common_policy_traits::<FlatHashSetPolicy<T>>::element::<T, T, FlatHashSetPolicy<T>>(slot),
        )
    }
}

impl<T: Copy, U: Copy, Params0: Copy, Params1: Copy>
    raw_hash_set<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>
{
    #[inline]
    pub unsafe fn construct_ptr_tuple<Args1: Copy>(
        this: *mut Self,
        slot: *mut map_slot_type<T, U>,
        args: *const piecewise_construct_t,
        args_2: *mut Args1,
        args_3: *mut tuple_0,
    ) where
        map_slot_policy<T, U>: ConstructBasicBlock<ZoneAllocator<pair<T, U>>, T, U, Args1, tuple_0>,
    {
        let mut alloc_ = ZoneAllocator::<pair<T, U>>::from_other::<i8>(*Self::char_alloc_ref_mut(this));
        common_policy_traits::<FlatHashMapPolicy<T, U>>::construct_tuple::<
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
            *const piecewise_construct_t,
            *mut Args1,
            *mut tuple_0,
            FlatHashMapPolicy<T, U>,
            Args1,
            tuple_0,
        >(&raw mut alloc_, slot, args, args_2, args_3);
    }

    #[inline]
    pub unsafe fn transfer_map_slot_type_ptr(
        this: *mut Self,
        to: *mut map_slot_type<T, U>,
        from: *mut map_slot_type<T, U>,
    ) where
        pair<T, U>: ConstructMove<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), ()>
            + ConstructMove<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let mut alloc_ = ZoneAllocator::<pair<T, U>>::from_other::<i8>(*Self::char_alloc_ref_mut(this));
        common_policy_traits::<FlatHashMapPolicy<T, U>>::transfer_zone_allocator(&raw mut alloc_, to, from);
    }

    #[inline]
    pub unsafe fn emplace_at_piecewise_construct_t<Args1: Copy>(
        this: *mut Self,
        slot: *mut map_slot_type<T, U>,
        args: *const piecewise_construct_t,
        args_2: *mut Args1,
        args_3: *mut tuple_0,
    ) where
        map_slot_policy<T, U>: ConstructBasicBlock<ZoneAllocator<pair<T, U>>, T, U, Args1, tuple_0>,
    {
        Self::construct_ptr_tuple::<Args1>(this, slot, args, args_2, args_3);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

impl<T: Copy, Params0: Copy, Params1: Copy> raw_hash_set_2_2<FlatHashSetPolicy<T>, Params0, Params1> {
    #[inline]
    pub unsafe fn emplace<Args0: Copy>(
        this: *mut Self,
        args: *mut T,
    ) -> pair<raw_hash_set_iterator_2<FlatHashSetPolicy<T>, Params0, Params1, T>, bool>
    where
        Self: FindOrPrepareInsertSooDfaState<T, T> + HashOfWithKey<T> + ConstructJsObject<T, T, Args0>,
        FlatHashSetPolicy<T>: Value_3<Params0, Params1>,
        EqualElement<T, Params1>: DecomposeValue<*mut T, bool, EqualElement<T, Params1>, *mut T, (), (), (), ()>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<*mut HashKey<Params0, T, false, 8>, HashKey<Params0, T, false, 8>>,
    {
        hash_policy_traits::<FlatHashSetPolicy<T>>::apply_flat_hash_set_policy::<
            EmplaceDecomposable<raw_hash_set_2_2<FlatHashSetPolicy<T>, Params0, Params1>>,
            pair<raw_hash_set_iterator_2<FlatHashSetPolicy<T>, Params0, Params1, T>, bool>,
            Args0,
            T,
            T,
            FlatHashSetPolicy<T>,
            T,
            FlatHashSetPolicy<T>,
            FlatHashSetPolicy<T>,
        >(&mut EmplaceDecomposable::<raw_hash_set_2_2<FlatHashSetPolicy<T>, Params0, Params1>> { s: this }, args)
    }
}

impl<T: Copy, Params0: Copy, Params1: Copy> raw_hash_set<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>> {
    #[inline]
    pub unsafe fn insert_value(
        this: *mut Self,
        value: *const T,
    ) -> pair<RawHashSetIteratorZoneAllocator<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>, T>, bool>
    where
        Self: FindOrPrepareInsertSooU32<T, T, ()>,
        HashElement<Params0, true, 0>: container_memory::Call<T, T>,
        EqualElement<T, Params1>: CallWithArgs<T, T, bool, *mut T, (), (), (), (), (), ()>,
        FlatHashSetPolicy<T>: Value_2<Params0, Params1, ZoneAllocator<T>>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<*mut HashKey<Params0, T, true, 0>, HashKey<Params0, T, true, 0>>,
    {
        Self::emplace_2::<*const T, T, FlatHashSetPolicy<T>, *const T, T, FlatHashSetPolicy<T>, T, ()>(this, value)
    }

    #[inline]
    pub unsafe fn insert_move<U: Copy>(
        this: *mut Self,
        value: *mut T,
    ) -> pair<RawHashSetIteratorZoneAllocator<FlatHashSetPolicy<T>, Params0, Params1, ZoneAllocator<T>, T>, bool>
    where
        Self: FindOrPrepareInsertSooU32<T, T, U>,
        HashElement<Params0, true, 0>: container_memory::Call<T, T>,
        EqualElement<T, Params1>: CallWithArgs<T, T, bool, *mut T, (), (), (), (), (), ()>,
        FlatHashSetPolicy<T>: Value_2<Params0, Params1, ZoneAllocator<T>>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<*mut HashKey<Params0, T, true, 0>, HashKey<Params0, T, true, 0>>,
    {
        Self::emplace::<U>(this, value)
    }
}

impl<T: Copy, U: Copy> raw_hash_set_2<FlatHashMapPolicy<T, U>> {
    #[inline]
    pub unsafe fn construct_ptr<Args1: Copy, Args2: Copy>(
        this: *mut Self,
        slot: *mut map_slot_type<T, U>,
        args: *const piecewise_construct_t,
        args_2: *mut Args1,
        args_3: *mut Args2,
    ) where
        map_slot_policy<T, U>: ConstructBasicBlock<allocator<pair<T, U>>, T, U, Args1, Args2>,
    {
        let mut alloc_ = allocator::<pair<T, U>>::new::<i8>(*Self::char_alloc_ref_mut(this));
        common_policy_traits::<FlatHashMapPolicy<T, U>>::construct_tuple::<
            allocator<pair<T, U>>,
            map_slot_type<T, U>,
            *const piecewise_construct_t,
            *mut Args1,
            *mut Args2,
            FlatHashMapPolicy<T, U>,
            Args1,
            Args2,
        >(&raw mut alloc_, slot, args, args_2, args_3);
    }

    #[inline]
    pub unsafe fn emplace_at_2<Args1: Copy, Args2: Copy>(
        this: *mut Self,
        slot: *mut map_slot_type<T, U>,
        args: *const piecewise_construct_t,
        args_2: *mut Args1,
        args_3: *mut Args2,
    ) where
        map_slot_policy<T, U>: ConstructBasicBlock<allocator<pair<T, U>>, T, U, Args1, Args2>,
    {
        Self::construct_ptr::<Args1, Args2>(this, slot, args, args_2, args_3);
        // When is_small, find calls find_small and if size is 0, then it will
        // return an end iterator. This can happen in the raw_hash_set copy ctor.
    }
}

impl<Args0: Copy> raw_hash_set_2<FlatHashSetPolicy<Args0>> {
    #[inline]
    pub unsafe fn emplace<T: Copy, U: Copy>(
        this: *mut Self,
        args: *mut Args0,
    ) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<Args0>, Args0>, bool>
    where
        Self: raw_hash_map::FindOrPrepareInsert<Args0, Args0, T, U> + Construct<Args0, Args0, Args0>,
    {
        hash_policy_traits::<FlatHashSetPolicy<Args0>>::apply_flat_hash_set_policy::<
            EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Args0>>>,
            pair<raw_hash_set_iterator<FlatHashSetPolicy<Args0>, Args0>, bool>,
            Args0,
            (),
            (),
            (),
            T,
            U,
            U,
        >(&mut EmplaceDecomposable::<raw_hash_set_2<FlatHashSetPolicy<Args0>>> { s: this }, args)
    }
}

impl<Args0: Copy, Params0: Copy, Params1: Copy>
    raw_hash_set<FlatHashSetPolicy<Args0>, Params0, Params1, ZoneAllocator<Args0>>
{
    #[inline]
    pub unsafe fn emplace<T: Copy>(
        this: *mut Self,
        args: *mut Args0,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<FlatHashSetPolicy<Args0>, Params0, Params1, ZoneAllocator<Args0>, Args0>,
        bool,
    >
    where
        Self: FindOrPrepareInsertSooU32<Args0, Args0, T>,
        HashElement<Params0, true, 0>: container_memory::Call<Args0, Args0>,
        EqualElement<Args0, Params1>: CallWithArgs<Args0, Args0, bool, *mut Args0, (), (), (), (), (), ()>,
        FlatHashSetPolicy<Args0>: Value_2<Params0, Params1, ZoneAllocator<Args0>>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<*mut HashKey<Params0, Args0, true, 0>, HashKey<Params0, Args0, true, 0>>,
    {
        hash_policy_traits::<FlatHashSetPolicy<Args0>>::apply_flat_hash_set_policy::<
            EmplaceDecomposable<raw_hash_set<FlatHashSetPolicy<Args0>, Params0, Params1, ZoneAllocator<Args0>>>,
            pair<
                RawHashSetIteratorZoneAllocator<
                    FlatHashSetPolicy<Args0>,
                    Params0,
                    Params1,
                    ZoneAllocator<Args0>,
                    Args0,
                >,
                bool,
            >,
            Args0,
            (),
            T,
            (),
            T,
            (),
            FlatHashSetPolicy<Args0>,
        >(
            &mut EmplaceDecomposable::<raw_hash_set<FlatHashSetPolicy<Args0>, Params0, Params1, ZoneAllocator<Args0>>> {
                s: this,
            },
            args,
        )
    }
}

impl<T: Copy> raw_hash_set_2<FlatHashMapPolicy<i32, T>> {
    #[inline]
    pub unsafe fn transfer_i32(this: *mut Self, to: *mut map_slot_type<i32, T>, from: *mut map_slot_type<i32, T>)
    where
        T: ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()> + v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        let mut alloc_ = allocator::<pair<i32, T>>::new::<i8>(*Self::char_alloc_ref_mut(this));
        common_policy_traits::<FlatHashMapPolicy<i32, T>>::transfer_allocator(&raw mut alloc_, to, from);
    }
}

impl<T: Copy, Params0: Copy, Params1: Copy> raw_hash_set_2_2<FlatHashSetPolicy<*mut T>, Params0, Params1> {
    #[inline(always)]
    pub unsafe fn hash_of_ptr_2(this: *const Self, slot: *mut *mut T) -> usize
    where
        HashElement<Params0, false, 8>: CallWithArgs<*mut T, *mut T, usize, *mut *mut T, (), (), (), (), (), ()>,
    {
        hash_policy_traits::<FlatHashSetPolicy<*mut T>>::apply::<
            *mut HashElement<Params0, false, 8>,
            *mut *mut T,
            usize,
            FlatHashSetPolicy<*mut T>,
            HashElement<Params0, false, 8>,
            *mut *mut T,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            &mut HashElement::<Params0, false, 8>::new(*Self::hash_ref(this), (*Self::common(this)).seed().seed()),
            common_policy_traits::<FlatHashSetPolicy<*mut T>>::element::<*mut T, *mut T, FlatHashSetPolicy<*mut T>>(
                slot,
            ),
        )
    }
}

impl<K: Copy> raw_hash_set_2<FlatHashSetPolicy<K>> {
    #[inline(always)]
    pub unsafe fn equal_to_3<T: Copy>(this: *const Self, key: *const K, slot: *mut K) -> bool
    where
        EqualElement<K, T, *const K>: CallWithArgs<*const K, K, bool, *mut K, (), (), (), (), (), ()>,
    {
        hash_policy_traits::<FlatHashSetPolicy<K>>::apply_flat_hash_set_policy::<
            EqualElement<K, T, *const K>,
            bool,
            *mut K,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            &mut {
                let mut v = rt::room::<EqualElement<K, T, *const K>>();
                v.rhs = key;
                _ = *Self::eq_ref::<T>(this);
                v
            },
            common_policy_traits::<FlatHashSetPolicy<K>>::element::<K, K, FlatHashSetPolicy<K>>(slot),
        )
    }
}

impl<Policy: Copy, T: Copy> raw_hash_set<Policy, Hash<u32>, equal_to<u32>, ZoneAllocator<T>> {
    #[inline(always)]
    pub unsafe fn find_or_prepare_insert_soo<U: Copy, V: Copy>(this: *mut Self, key: *const u32) -> pair<*mut U, bool>
    where
        Self: ToSlot<U>,
        Policy: Element<U, T> + Value_2<Hash<u32>, equal_to<u32>, ZoneAllocator<T>>,
        V: Apply<
                *mut EqualElement<u32, equal_to<u32>>,
                *mut T,
                bool,
                EqualElement<u32, equal_to<u32>>,
                *mut T,
                (),
                (),
                (),
                (),
            >,
    {
        let mut slot = Self::single_slot::<U>(this);
        let force_sampling: bool = if Self::empty_when_small(this) {
            if !Self::should_sample_soo(this) {
                CommonFields::set_full_soo(Self::common_mut(this));
                return pair::with_u1(slot, true);
            }
            true
        } else if Self::equal_to::<u32, U, u32, V>(this, *key, slot) {
            return pair::<*mut U, bool>::with_u1(slot, false);
        } else {
            false
        };
        let mut hash_key: HashKeyU32 = {
            let mut v = rt::room!(HashKeyU32);
            _ = *Self::hash_ref_mut(this);
            v.key = *key;
            v
        };
        slot = <Self as ToSlot<U>>::to_slot(grow_soo_table_to_next_capacity_and_prepare_insert::<8>(
            Self::common_mut(this),
            Self::get_policy_functions(),
            &raw mut hash_key as *mut rt::c_void,
            Some(HashKeyU32::get_hash),
            force_sampling,
        ));
        pair::with_u1(slot, true)
    }
}

pub type RawHashSetIteratorStringFlatHashMapPolicyFn = raw_hash_set_iterator<
    FlatHashMapPolicy<string, pair_2<Option<unsafe extern "C" fn()>>>,
    map_slot_type<string, pair_2<Option<unsafe extern "C" fn()>>>,
>;

impl<K: Copy, Policy: Copy, Params0: Copy, Params1: Copy, T: Copy, U: Copy, V: Copy>
    Find<K, RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>, V, (), ()>
    for raw_hash_set<Policy, Params0, Params1, ZoneAllocator<T>>
where
    Policy: Element<U, T>,
    V: Apply<*mut EqualElement<K, Params1>, *mut T, bool, EqualElement<K, Params1>, *mut T, (), (), (), ()>,
    Self: ToSlot<U>,
    HashElement<Params0, true, 0>: container_memory::Call<K, K>,
{
    #[inline(always)]
    unsafe fn find(
        this: *mut Self,
        key: *const K,
    ) -> RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U> {
        raw_hash_set::<Policy, Params0, Params1, ZoneAllocator<T>>::find_mut::<K, U, V>(this, key)
    }
}

impl<K: Copy, Policy: Copy, Params0: Copy, Params1: Copy, T: Copy, U: Copy, V: Copy>
    FindInstruction<K, RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>, V, (), ()>
    for raw_hash_set<Policy, Params0, Params1, ZoneAllocator<T>>
where
    Policy: Element<U, T>,
    V: Apply<*mut EqualElement<K, Params1>, *mut T, bool, EqualElement<K, Params1>, *mut T, (), (), (), ()>,
    Self: ToSlot<U>,
    HashElement<Params0, true, 0>: container_memory::Call<K, K>,
{
    #[inline(always)]
    unsafe fn find(
        this: *const Self,
        key: *const K,
    ) -> raw_hash_set_const_iterator<RawHashSetIteratorZoneAllocator<Policy, Params0, Params1, ZoneAllocator<T>, U>>
    {
        raw_hash_set::<Policy, Params0, Params1, ZoneAllocator<T>>::find::<K, U, V>(this, key)
    }
}

impl<U: Copy, V: Copy, X: Copy, T: Copy, W: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>
    CallWithArgs<*const U, U, pair<V, bool>, X, W, Y, Z, T2, T2_2, T2_3> for EmplaceDecomposable<T>
where
    T: raw_hash_map::FindOrPrepareInsert<U, U, T2, T2_3> + EmplaceAt<U, U, X> + NonIterableIteratorAtSlot<U, V>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const U, args: *mut U) -> pair<V, bool> {
        EmplaceDecomposable::<T>::call_3::<U, V, W, X, Y, Z, T2, T2_2, T2_3>(this, key, args)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> EqualTo<string_view, T, string_view, V, W> for raw_hash_set_2<U>
where
    W: Apply<
            EqualElement<string_view, StringEq>,
            *mut V,
            bool,
            EqualElement<string_view, StringEq>,
            *mut V,
            (),
            (),
            (),
            (),
        >,
    U: Element<T, V>,
{
    #[inline(always)]
    unsafe fn equal_to(this: *const Self, key: string_view, slot: *mut T) -> bool {
        raw_hash_set_2::<U>::equal_to_2::<string_view, T, StringEq, V, W>(this, key, slot)
    }
}

impl<U: Copy, Policy: Copy, T: Copy, V: Copy> FindOrPrepareInsertSooU32<u32, U, V>
    for raw_hash_set<Policy, Hash<u32>, equal_to<u32>, ZoneAllocator<T>>
where
    Self: ToSlot<U>,
    Policy: Element<U, T> + Value_2<Hash<u32>, equal_to<u32>, ZoneAllocator<T>>,
    V: Apply<
            *mut EqualElement<u32, equal_to<u32>>,
            *mut T,
            bool,
            EqualElement<u32, equal_to<u32>>,
            *mut T,
            (),
            (),
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert_soo(this: *mut Self, key: *const u32) -> pair<*mut U, bool> {
        raw_hash_set::<Policy, Hash<u32>, equal_to<u32>, ZoneAllocator<T>>::find_or_prepare_insert_soo::<U, V>(
            this, key,
        )
    }
}

impl<K: Copy, U: Copy, Policy: Copy, Params0: Copy, Params1: Copy, T: Copy, V: Copy, W: Copy>
    raw_hash_map::FindOrPrepareInsert<K, U, V, W> for raw_hash_set<Policy, Params0, Params1, ZoneAllocator<T>>
where
    Self: FindOrPrepareInsertSmall<K, U, V> + ToSlot<U>,
    HashElement<Params0, true, 0>: container_memory::Call<K, K>,
    Policy: Element<U, T> + Value_2<Params0, Params1, ZoneAllocator<T>>,
    W: Apply<*mut EqualElement<K, Params1>, *mut T, bool, EqualElement<K, Params1>, *mut T, (), (), (), ()>,
    FunctionRef<unsafe fn(usize, usize) -> usize>:
        function_ref::New<*mut HashKey<Params0, K, true, 0>, HashKey<Params0, K, true, 0>>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const K) -> pair<*mut U, bool> {
        raw_hash_set::<Policy, Params0, Params1, ZoneAllocator<T>>::find_or_prepare_insert::<K, U, V, W>(this, key)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> raw_hash_map::FindOrPrepareInsert<T, *const U, V, W>
    for raw_hash_set_2<FlatHashSetPolicy<*const U>>
where
    Self: FindOrPrepareInsertSoo<T, *const U, (), ()> + EqualTo<T, *const U, T, V, W>,
    HashElement<HashEqHash<*const U>, true, 0>: container_memory::Call<T, T>,
    FlatHashSetPolicy<*const U>: Value,
    FunctionRef<unsafe fn(usize, usize) -> usize>:
        function_ref::New<*mut HashKey<HashEqHash<*const U>, T, true, 0>, HashKey<HashEqHash<*const U>, T, true, 0>>,
{
    #[inline(always)]
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const T) -> pair<*mut *const U, bool> {
        raw_hash_set_2::<FlatHashSetPolicy<*const U>>::find_or_prepare_insert::<
            T,
            *const U,
            (),
            HashEqHash<*const U>,
            (),
            V,
            W,
        >(this, key)
    }
}

rt::forward!(raw_hash_set_2<FlatHashSetPolicy<i32>> as raw_hash_map::FindOrPrepareInsert<i32, i32, (), ()>: find_or_prepare_insert(this: *mut Self, key: *const i32) -> pair<*mut i32, bool> = Self::find_or_prepare_insert::<i32, i32, i32, Hash<i32>, FlatHashSetPolicy<i32>, (), ()>);

impl<T: Copy, U: Copy> raw_hash_map::EmplaceAt<*mut T, *mut BasicBlock, U, tuple_0>
    for raw_hash_set<
        FlatHashMapPolicy<*mut T, *mut BasicBlock>,
        HashEqHash<*mut T>,
        HashEqEq<*mut T>,
        ZoneAllocator<pair<*mut T, *mut BasicBlock>>,
    >
where
    map_slot_policy<*mut T, *mut BasicBlock>:
        ConstructBasicBlock<ZoneAllocator<pair<*mut T, *mut BasicBlock>>, *mut T, *mut BasicBlock, U, tuple_0>,
{
    #[inline(always)]
    unsafe fn emplace_at(
        this: *mut Self,
        slot: *mut map_slot_type<*mut T, *mut BasicBlock>,
        args: *const piecewise_construct_t,
        args_2: *mut U,
        args_3: *mut tuple_0,
    ) {
        raw_hash_set::<
            FlatHashMapPolicy<*mut T, *mut BasicBlock>,
            HashEqHash<*mut T>,
            HashEqEq<*mut T>,
            ZoneAllocator<pair<*mut T, *mut BasicBlock>>,
        >::emplace_at_piecewise_construct_t::<U>(this, slot, args, args_2, args_3)
    }
}

impl<T: Copy> raw_hash_map::EmplaceAt<*mut Phi, *mut Phi, T, tuple_0> for RawHashSetPhiFlatHashMapPolicy
where
    map_slot_policy<*mut Phi, *mut Phi>:
        ConstructBasicBlock<ZoneAllocator<pair<*mut Phi, *mut Phi>>, *mut Phi, *mut Phi, T, tuple_0>,
{
    #[inline(always)]
    unsafe fn emplace_at(
        this: *mut Self,
        slot: *mut map_slot_type<*mut Phi, *mut Phi>,
        args: *const piecewise_construct_t,
        args_2: *mut T,
        args_3: *mut tuple_0,
    ) {
        RawHashSetPhiFlatHashMapPolicy::emplace_at_piecewise_construct_t::<T>(this, slot, args, args_2, args_3)
    }
}
