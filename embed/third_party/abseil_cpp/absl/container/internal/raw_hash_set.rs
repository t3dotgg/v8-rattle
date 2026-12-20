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
use crate::lib::memory::DestroyAt;
use crate::lib::utility::pair_2;

/// Allocates `n` bytes for a backing array.
pub unsafe fn allocate_backing_array(alloc_: *mut rt::c_void, n: usize) -> *mut rt::c_void {
    allocate::<_, allocator<AlignedType<8>>, _, AlignedType<8>>(alloc_ as *mut allocator<i8>, n)
}

impl<T: Copy> raw_hash_set_2<FlatHashSetPolicy<T>> {
    #[inline]
    pub unsafe fn transfer_2(this: *mut Self, to: *mut T, from: *mut T)
    where
        T: NewWithZone<*mut T, (), false, (), (), false>,
        *mut T: DestroyAt<(), 0>,
    {
        let mut alloc_ = allocator::<T>::new(*Self::char_alloc_ref_mut(this));
        common_policy_traits::<FlatHashSetPolicy<T>>::transfer_ptr(&raw mut alloc_, to, from);
    }
}

impl<T: Copy> raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn erase_mutrtcvoid(this: *mut Self, key: *const *mut rt::c_void) -> usize
    where
        *mut T: DestroyAt<(), 0>,
    {
        let it = Self::find_mut_mutrtcvoid(this, key);
        if it.unchecked_equals(Self::end_mut::<map_slot_type<*mut Isolate, vector<T, allocator<T>>>>(this)) {
            return 0;
        }
        Self::erase_raw_hash_set_iterator_2(this, it);
        1
    }

    #[inline]
    pub unsafe fn erase_raw_hash_set_iterator_2(
        this: *mut Self,
        it: raw_hash_set_iterator<
            FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>,
            map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
        >,
    ) where
        *mut T: DestroyAt<(), 0>,
    {
        raw_hash_set_iterator::assert_is_full(&raw const it, c"erase()".as_ptr());
        Self::destroy_with_slot::<_, pair<*mut Isolate, vector<T, allocator<T>>>>(this, it.slot());
        Self::erase_meta_only(this, raw_hash_set_const_iterator::new(it));
    }

    /// Requires that lhs does not have a full SOO slot.
    #[inline]
    pub unsafe fn move_common(
        rhs_is_full_soo: bool,
        rhs_alloc: *mut allocator<i8>,
        lhs: *mut CommonFields,
        rhs: *mut CommonFields,
    ) where
        *mut T: DestroyAt<(), 0>,
    {
        if common_policy_traits::<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>::transfer_uses_memcpy::<false>(
        ) || !rhs_is_full_soo
        {
            *lhs = *rhs;
        } else {
            CommonFields::move_non_heap_or_soo_fields(lhs, rhs);
            common_policy_traits::<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>::transfer::<
                _,
                _,
                FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>,
                false,
            >(
                rhs_alloc,
                Self::to_slot::<map_slot_type<*mut Isolate, vector<T, allocator<T>>>>(CommonFields::soo_data_mut(lhs)),
                Self::to_slot::<map_slot_type<*mut Isolate, vector<T, allocator<T>>>>(CommonFields::soo_data_mut(rhs)),
            );
        }
    }

    #[inline]
    pub unsafe fn assign_impl(this: *mut Self, that: *mut Self) -> *mut Self
    where
        Self: POf,
        *mut T: DestroyAt<(), 0>,
    {
        // We don't bother checking for this/that aliasing. We just need to avoid
        // breaking the invariants in that case.
        Self::destructor_impl(this);
        Self::move_common(
            Self::is_full_soo::<map_slot_type<*mut Isolate, vector<T, allocator<T>>>>(that),
            Self::char_alloc_ref_mut(that),
            Self::common_mut(this),
            Self::common_mut(that),
        );
        copy_alloc(Self::char_alloc_ref_mut(this), Self::char_alloc_ref_mut(that), rt::zeroed!(false_type));
        *Self::common_mut(that) = CommonFields::create_default_no_soo_enabled();
        this
    }
}

pub type RawHashSetIteratorStringFlatHashMapPolicyFn = raw_hash_set_iterator<
    FlatHashMapPolicy<string, pair_2<Option<unsafe extern "C" fn()>>>,
    map_slot_type<string, pair_2<Option<unsafe extern "C" fn()>>>,
>;

impl<T: Copy>
    Erase<
        FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>,
        map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
    > for raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>
where
    *mut T: DestroyAt<(), 0>,
{
    #[inline(always)]
    unsafe fn erase(
        this: *mut Self,
        it: raw_hash_set_iterator<
            FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>,
            map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
        >,
    ) {
        raw_hash_set_2::<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>::erase_raw_hash_set_iterator_2(
            this, it,
        )
    }
}

impl<T: Copy> AssignImpl for raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>
where
    Self: POf,
    *mut T: DestroyAt<(), 0>,
{
    #[inline(always)]
    unsafe fn assign_impl(this: *mut Self, that: *mut Self) -> *mut Self {
        raw_hash_set_2::<FlatHashMapPolicy<*mut Isolate, vector<T, allocator<T>>>>::assign_impl(this, that)
    }
}
