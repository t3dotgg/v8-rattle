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
// File: node_hash_set.h
// -----------------------------------------------------------------------------
//
// An `absl::node_hash_set<T>` is an unordered associative container designed to
// be a more efficient replacement for `std::unordered_set`. Like
// `unordered_set`, search, insertion, and deletion of set elements can be done
// as an `O(1)` operation. However, `node_hash_set` (and other unordered
// associative containers known as the collection of Abseil "Swiss tables")
// contain other optimizations that result in both memory and computation
// advantages.
//
// In most cases, your default choice for a hash table should be a map of type
// `flat_hash_map` or a set of type `flat_hash_set`. However, if you need
// pointer stability, a `node_hash_set` should be your preferred choice. As
// well, if you are migrating your code from using `std::unordered_set`, a
// `node_hash_set` should be an easy migration. Consider migrating to
// `node_hash_set` and perhaps converting to a more efficient `flat_hash_set`
// upon further review.
//
// `node_hash_set` is not exception-safe.
//
// From third_party/abseil-cpp/absl/container/node_hash_set.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__utility::pair::pair;
use crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    DecomposeValue_1f2d, DecomposeValue_EmplaceDecomposable_const_Item, DecomposeValue_d311,
};
use crate::src::torque::earley_parser::Item;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_Item_equal_to_Item, HashElement_hash_Item_0_8,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_NodeHashSetPolicy_Item_hash_Item, raw_hash_set_NodeHashSetPolicy_Item_hash_Item_EmplaceDecomposable,
    raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator,
};

/// -----------------------------------------------------------------------------
/// absl::node_hash_set
/// -----------------------------------------------------------------------------
///
/// An `absl::node_hash_set<T>` is an unordered associative container which
/// has been optimized for both speed and memory footprint in most common use
/// cases. Its interface is similar to that of `std::unordered_set<T>` with the
/// following notable differences:
///
/// * Supports heterogeneous lookup, through `find()`, `operator[]()` and
///   `insert()`, provided that the set is provided a compatible heterogeneous
///   hashing function and equality operator. See below for details.
/// * Contains a `capacity()` member function indicating the number of element
///   slots (open, deleted, and empty) within the hash set.
/// * Returns `void` from the `erase(iterator)` overload.
///
/// By default, `node_hash_set` uses the `absl::Hash` hashing framework.
/// All fundamental and Abseil types that support the `absl::Hash` framework have
/// a compatible equality operator for comparing insertions into `node_hash_set`.
/// If your type is not yet supported by the `absl::Hash` framework, see
/// absl/hash/hash.h for information on extending Abseil hashing to user-defined
/// types.
///
/// Using `absl::node_hash_set` at interface boundaries in dynamically loaded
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
///   // Create a node hash set of three strings
///   absl::node_hash_set<std::string> ducks =
///     {"huey", "dewey", "louie"};
///
///   // Insert a new element into the node hash set
///   ducks.insert("donald");
///
///   // Force a rehash of the node hash set
///   ducks.rehash(0);
///
///   // See if "dewey" is present
///   if (ducks.contains("dewey")) {
///     std::cout << "We found dewey!" << std::endl;
///   }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_hash_set_Item_hash_Item_3d6d {
    pub base: raw_hash_set_NodeHashSetPolicy_Item_hash_Item,
}

impl rt::Destroy for node_hash_set_Item_hash_Item_3d6d {
    #[inline(always)]
    unsafe fn destroy(this: *mut node_hash_set_Item_hash_Item_3d6d) { node_hash_set_Item_hash_Item_3d6d::dtor(this) }
}

impl node_hash_set_Item_hash_Item_3d6d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        raw_hash_set_NodeHashSetPolicy_Item_hash_Item::container_internal_dtor_962dc(
            this as *mut raw_hash_set_NodeHashSetPolicy_Item_hash_Item,
        );
    }

    /// Constructors and Assignment Operators
    ///
    /// A node_hash_set supports the same overload set as `std::unordered_set`
    /// for construction and assignment:
    ///
    /// *  Default constructor
    ///
    ///    // No allocation for the table's elements is made.
    ///    absl::node_hash_set<std::string> set1;
    ///
    /// * Initializer List constructor
    ///
    ///   absl::node_hash_set<std::string> set2 =
    ///       {{"huey"}, {"dewey"}, {"louie"}};
    ///
    /// * Copy constructor
    ///
    ///   absl::node_hash_set<std::string> set3(set2);
    ///
    /// * Copy assignment operator
    ///
    ///   // Hash functor and Comparator are copied as well
    ///   absl::node_hash_set<std::string> set4;
    ///   set4 = set3;
    ///
    /// * Move constructor
    ///
    ///   // Move is guaranteed efficient
    ///   absl::node_hash_set<std::string> set5(std::move(set4));
    ///
    ///   // After the move, set4 is in a valid but unspecified state. The only
    ///   // operations guaranteed to be safe on a moved-from set are destruction,
    ///   // assignment, and clear(). Any other operation (e.g. size(), empty(),
    ///   // iteration) results in undefined behavior.
    ///
    /// * Move assignment operator
    ///
    ///   // May be efficient if allocators are compatible
    ///   absl::node_hash_set<std::string> set6;
    ///   set6 = std::move(set5);
    ///
    ///   // Same moved-from guarantees apply to set5 after this operation.
    ///
    /// * Range constructor
    ///
    ///   std::vector<std::string> v = {"a", "b"};
    ///   absl::node_hash_set<std::string> set7(v.begin(), v.end());
    ///
    /// * from_range constructor (C++23)
    ///
    ///   std::vector<std::string> v = {"a", "b"};
    ///   absl::node_hash_set<std::string> set8(std::from_range, v);
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: raw_hash_set_NodeHashSetPolicy_Item_hash_Item::container_internal_new_53b1d() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeHashSetPolicy_Item {
    pub _empty: u8,
}

impl NodeHashSetPolicy_Item {
    #[inline]
    pub unsafe fn new_element_allocator_Item_const_Item(alloc_: *mut allocator<Item>, args: *const Item) -> *mut Item {
        let mut value_alloc = *alloc_;
        let res: *mut Item = allocator_traits::<allocator<Item>>::__Cr_allocate_T_usize_3aed9(&raw mut value_alloc, 1);
        allocator_traits::<allocator<Item>>::__Cr_construct_T_T_T_361_f5341(value_alloc, res, args);
        res
    }

    #[inline]
    pub unsafe fn delete_element_allocator_Item(alloc_: *mut allocator<Item>, elem: *mut Item) {
        let mut value_alloc = *alloc_;
        allocator_traits::<allocator<Item>>::__Cr_deallocate_T_T_usize_80f13(&raw mut value_alloc, elem, 1);
    }

    #[inline]
    pub unsafe fn apply_eeea(f: *mut EqualElement_Item_equal_to_Item, args: *mut Item) -> bool {
        DecomposeValue_1f2d(f, args)
    }

    #[inline]
    pub unsafe fn apply_4b81(f: *mut HashElement_hash_Item_0_8, args: *mut Item) -> usize {
        DecomposeValue_d311(f, args)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_const_Item(
        f: *mut raw_hash_set_NodeHashSetPolicy_Item_hash_Item_EmplaceDecomposable,
        args: *const Item,
    ) -> pair<raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator, bool> {
        DecomposeValue_EmplaceDecomposable_const_Item(f, args)
    }
}
