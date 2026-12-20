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
// -----------------------------------------------------------------------------
// File: node_hash_map.h
// -----------------------------------------------------------------------------
//
// An `absl::node_hash_map<K, V>` is an unordered associative container of
// unique keys and associated values designed to be a more efficient replacement
// for `std::unordered_map`. Like `unordered_map`, search, insertion, and
// deletion of map elements can be done as an `O(1)` operation. However,
// `node_hash_map` (and other unordered associative containers known as the
// collection of Abseil "Swiss tables") contain other optimizations that result
// in both memory and computation advantages.
//
// In most cases, your default choice for a hash map should be a map of type
// `flat_hash_map`. However, if you need pointer stability and cannot store
// a `flat_hash_map` with `unique_ptr` elements, a `node_hash_map` may be a
// valid alternative. As well, if you are migrating your code from using
// `std::unordered_map`, a `node_hash_map` provides a more straightforward
// migration, because it guarantees pointer stability. Consider migrating to
// `node_hash_map` and perhaps converting to a more efficient `flat_hash_map`
// upon further review.
//
// `node_hash_map` is not exception-safe.
//
// From third_party/abseil-cpp/absl/container/node_hash_map.h

use crate::lib::memory::{allocator, allocator_traits};
use crate::lib::set::SetItem;
use crate::lib::tuple::{TupleUsizePairMove_2, tuple_5};
use crate::lib::utility::{PairUsizePairConstItem, pair, piecewise_construct_t};
use crate::src::base::hashing::HashUsizeSymbol;
use crate::src::torque::earley_parser::Symbol;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::Apply;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElementUsizePair, HashElementUsizePairHash, decompose_pair, decompose_pair_pair_ref,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_2;

/// -----------------------------------------------------------------------------
/// absl::node_hash_map
/// -----------------------------------------------------------------------------
///
/// An `absl::node_hash_map<K, V>` is an unordered associative container which
/// has been optimized for both speed and memory footprint in most common use
/// cases. Its interface is similar to that of `std::unordered_map<K, V>` with
/// the following notable differences:
///
/// * Supports heterogeneous lookup, through `find()`, `operator[]()` and
///   `insert()`, provided that the map is provided a compatible heterogeneous
///   hashing function and equality operator. See below for details.
/// * Contains a `capacity()` member function indicating the number of element
///   slots (open, deleted, and empty) within the hash map.
/// * Returns `void` from the `erase(iterator)` overload.
///
/// By default, `node_hash_map` uses the `absl::Hash` hashing framework.
/// All fundamental and Abseil types that support the `absl::Hash` framework have
/// a compatible equality operator for comparing insertions into `node_hash_map`.
/// If your type is not yet supported by the `absl::Hash` framework, see
/// absl/hash/hash.h for information on extending Abseil hashing to user-defined
/// types.
///
/// Using `absl::node_hash_map` at interface boundaries in dynamically loaded
/// libraries (e.g. .dll, .so) is unsupported due to way `absl::Hash` values may
/// be randomized across dynamically loaded libraries.
///
/// To achieve heterogeneous lookup for custom types either `Hash` and `Eq` type
/// parameters can be used or `T` should have public inner types
/// `absl_container_hash` and (optionally) `absl_container_eq`. In either case,
/// `typename Hash::is_transparent` and `typename Eq::is_transparent` should be
/// well-formed. Both types are basically functors:
/// * `Hash` should support `size_t operator()(U val) const` that returns a hash
/// for the given `val`.
/// * `Eq` should support `bool operator()(U lhs, V rhs) const` that returns true
/// if `lhs` is equal to `rhs`.
///
/// In most cases `T` needs only to provide the `absl_container_hash`. In this
/// case `std::equal_to<void>` will be used instead of `eq` part.
///
/// PERFORMANCE WARNING: Erasure & sparsity can negatively affect performance:
///  * Iteration takes O(capacity) time, not O(size).
///  * erase() slows down begin() and ++iterator.
///  * Capacity only shrinks on rehash() or clear() -- not on erase().
///
/// Example:
///
///   // Create a node hash map of three strings (that map to strings)
///   absl::node_hash_map<std::string, std::string> ducks =
///     {{"a", "huey"}, {"b", "dewey"}, {"c", "louie"}};
///
///   // Insert a new element into the node hash map
///   ducks.insert({"d", "donald"}};
///
///   // Force a rehash of the node hash map
///   ducks.rehash(0);
///
///   // Find the element with the key "b"
///   std::string search_key = "b";
///   auto result = ducks.find(search_key);
///   if (result != ducks.end()) {
///     std::cout << "Result: " << result->second << std::endl;
///   }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_hash_map {
    pub base: raw_hash_map_2<NodeHashMapPolicy, HashUsizeSymbol>,
}

impl node_hash_map {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        raw_hash_map_2::<NodeHashMapPolicy, HashUsizeSymbol>::destroy_usize(
            this as *mut raw_hash_map_2<NodeHashMapPolicy, HashUsizeSymbol>,
        );
    }

    /// Constructors and Assignment Operators
    ///
    /// A node_hash_map supports the same overload set as `std::unordered_map`
    /// for construction and assignment:
    ///
    /// *  Default constructor
    ///
    ///    // No allocation for the table's elements is made.
    ///    absl::node_hash_map<int, std::string> map1;
    ///
    /// * Initializer List constructor
    ///
    ///   absl::node_hash_map<int, std::string> map2 =
    ///       {{1, "huey"}, {2, "dewey"}, {3, "louie"},};
    ///
    /// * Copy constructor
    ///
    ///   absl::node_hash_map<int, std::string> map3(map2);
    ///
    /// * Copy assignment operator
    ///
    ///   // Hash functor and Comparator are copied as well
    ///   absl::node_hash_map<int, std::string> map4;
    ///   map4 = map3;
    ///
    /// * Move constructor
    ///
    ///   // Move is guaranteed efficient
    ///   absl::node_hash_map<int, std::string> map5(std::move(map4));
    ///
    ///   // After the move, map4 is in a valid but unspecified state. The only
    ///   // operations guaranteed to be safe on a moved-from map are destruction,
    ///   // assignment, and clear(). Any other operation (e.g. size(), empty(),
    ///   // iteration) results in undefined behavior.
    ///
    /// * Move assignment operator
    ///
    ///   // May be efficient if allocators are compatible
    ///   absl::node_hash_map<int, std::string> map6;
    ///   map6 = std::move(map5);
    ///
    ///   // Same moved-from guarantees apply to map5 after this operation.
    ///
    /// * Range constructor
    ///
    ///   std::vector<std::pair<int, std::string>> v = {{1, "a"}, {2, "b"}};
    ///   absl::node_hash_map<int, std::string> map7(v.begin(), v.end());
    ///
    /// * from_range constructor (C++23)
    ///
    ///   std::vector<std::pair<int, std::string>> v = {{1, "a"}, {2, "b"}};
    ///   absl::node_hash_map<int, std::string> map8(std::from_range, v);
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_2::<NodeHashMapPolicy, HashUsizeSymbol>::new::<true>() } }
}

impl rt::Destroy for node_hash_map {
    #[inline(always)]
    unsafe fn destroy(this: *mut node_hash_map) { node_hash_map::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeHashMapPolicy {
    pub _empty: u8,
}

impl NodeHashMapPolicy {
    #[inline]
    pub unsafe fn new_element(
        alloc_: *mut allocator<PairUsizePairConstItem>,
        args: piecewise_construct_t,
        args_3: TupleUsizePairMove_2,
        args_4: tuple_5,
    ) -> *mut PairUsizePairConstItem {
        let mut pair_alloc = *alloc_;
        let res: *mut PairUsizePairConstItem =
            allocator_traits::<allocator<PairUsizePairConstItem>>::allocate_allocator_ref_2(&raw mut pair_alloc, 1);
        allocator_traits::<allocator<PairUsizePairConstItem>>::construct_allocator_ref_tuple_pair_8::<
            pair<usize, *mut Symbol>,
            SetItem,
            *mut pair<usize, *mut Symbol>,
        >(pair_alloc, res, args, args_3, args_4);
        res
    }

    #[inline]
    pub unsafe fn delete_element(alloc_: *mut allocator<PairUsizePairConstItem>, pair: *mut PairUsizePairConstItem) {
        let mut pair_alloc = *alloc_;
        allocator_traits::<allocator<PairUsizePairConstItem>>::destroy_usize(pair_alloc, pair);
        allocator_traits::<allocator<PairUsizePairConstItem>>::deallocate_allocator_ref(&raw mut pair_alloc, pair, 1);
    }

    #[inline]
    pub unsafe fn apply_usize_pair_equal_element(
        f: *mut EqualElementUsizePair,
        args: *mut PairUsizePairConstItem,
    ) -> bool {
        decompose_pair_pair_ref::<EqualElementUsizePair, pair<usize, *mut Symbol>, SetItem, bool>(f, args)
    }

    #[inline]
    pub unsafe fn apply_usize_pair_hash_hash_element(
        f: *mut HashElementUsizePairHash,
        args: *mut PairUsizePairConstItem,
    ) -> usize {
        decompose_pair::<
            HashElementUsizePairHash,
            pair<usize, *mut Symbol>,
            SetItem,
            usize,
            *const pair<usize, *mut Symbol>,
            *mut SetItem,
        >(f, args)
    }

    #[inline]
    pub unsafe fn value(elem: *mut PairUsizePairConstItem) -> *mut SetItem { &raw mut (*elem).second }
}

pub trait DeleteElement<T, Allocator>: Sized {
    unsafe fn delete_element(alloc_: *mut Allocator, pair: *mut T);
}

impl DeleteElement<PairUsizePairConstItem, allocator<PairUsizePairConstItem>> for NodeHashMapPolicy {
    #[inline(always)]
    unsafe fn delete_element(alloc_: *mut allocator<PairUsizePairConstItem>, pair: *mut PairUsizePairConstItem) {
        NodeHashMapPolicy::delete_element(alloc_, pair)
    }
}

impl
    Apply<
        *mut EqualElementUsizePair,
        *mut PairUsizePairConstItem,
        bool,
        EqualElementUsizePair,
        *mut PairUsizePairConstItem,
    > for NodeHashMapPolicy
{
    #[inline(always)]
    unsafe fn apply(f: *mut EqualElementUsizePair, args: *mut PairUsizePairConstItem) -> bool {
        NodeHashMapPolicy::apply_usize_pair_equal_element(f, args)
    }
}

impl
    Apply<
        *mut HashElementUsizePairHash,
        *mut PairUsizePairConstItem,
        usize,
        HashElementUsizePairHash,
        *mut PairUsizePairConstItem,
    > for NodeHashMapPolicy
{
    #[inline(always)]
    unsafe fn apply(f: *mut HashElementUsizePairHash, args: *mut PairUsizePairConstItem) -> usize {
        NodeHashMapPolicy::apply_usize_pair_hash_hash_element(f, args)
    }
}
