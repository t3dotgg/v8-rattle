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

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__utility::pair::pair_61bd;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::set::set_const_Item_ptr;
use crate::lib::tuple::{__Cr_tuple_ae173, tuple_pair_usize_Symbol_ptr_ref};
use crate::src::base::hashing::hash_pair_usize_Symbol_ptr;
use crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    DecomposePair_2599, DecomposePair_bc10,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_9964, HashElement_hash_pair_usize_Symbol_ptr_0_8,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::container_internal_raw_hash_map_e1163;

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
pub struct node_hash_map_3b20 {
    pub base: container_internal_raw_hash_map_e1163<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr>,
}

impl rt::Destroy for node_hash_map_3b20 {
    #[inline(always)]
    unsafe fn destroy(this: *mut node_hash_map_3b20) { node_hash_map_3b20::dtor(this) }
}

impl node_hash_map_3b20 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        container_internal_raw_hash_map_e1163::<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr>::container_internal_dtor_31a7a(this as *mut container_internal_raw_hash_map_e1163<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr>);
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
    pub unsafe fn new() -> Self {
        Self { base: container_internal_raw_hash_map_e1163::<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr>::container_internal_new_2edac() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeHashMapPolicy_5927 {
    pub _empty: u8,
}

impl NodeHashMapPolicy_5927 {
    #[inline]
    pub unsafe fn new_element_32a3(
        alloc_: *mut allocator<pair_61bd>,
        args: piecewise_construct_t,
        args_3: tuple_pair_usize_Symbol_ptr_ref,
        args_4: __Cr_tuple_ae173,
    ) -> *mut pair_61bd {
        let mut pair_alloc = *alloc_;
        let res: *mut pair_61bd =
            allocator_traits::<allocator<pair_61bd>>::__Cr_allocate_T_usize_3aed9(&raw mut pair_alloc, 1);
        allocator_traits::<allocator<pair_61bd>>::construct_55c0(pair_alloc, res, args, args_3, args_4);
        res
    }

    #[inline]
    pub unsafe fn delete_element_e3e2(alloc_: *mut allocator<pair_61bd>, pair: *mut pair_61bd) {
        let mut pair_alloc = *alloc_;
        allocator_traits::<allocator<pair_61bd>>::destroy_162c(pair_alloc, pair);
        allocator_traits::<allocator<pair_61bd>>::__Cr_deallocate_T_T_usize_80f13(&raw mut pair_alloc, pair, 1);
    }

    #[inline]
    pub unsafe fn apply_b59d(f: *mut EqualElement_9964, args: *mut pair_61bd) -> bool { DecomposePair_bc10(f, args) }

    #[inline]
    pub unsafe fn apply_5ec1(f: *mut HashElement_hash_pair_usize_Symbol_ptr_0_8, args: *mut pair_61bd) -> usize {
        DecomposePair_2599(f, args)
    }

    #[inline]
    pub unsafe fn value(elem: *mut pair_61bd) -> *mut set_const_Item_ptr { &raw mut (*elem).second }
}
