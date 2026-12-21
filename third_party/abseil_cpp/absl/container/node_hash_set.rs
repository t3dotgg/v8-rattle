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

use crate::lib::functional::equal_to;
use crate::lib::memory::{allocator, allocator_traits};
use crate::lib::utility::PairRawHashSetIteratorBool_17;
use crate::src::base::hashing::hash;
use crate::src::torque::earley_parser::Item;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement, HashElement, decompose_value, decompose_value_equal_element, decompose_value_hash_element,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::Apply;
use crate::third_party::abseil_cpp::absl::container::internal::node_slot_policy::DeleteElement;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{EmplaceDecomposable, RawHashSetHash};
use rt::{Place as _, Ptr, Text as _};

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
pub struct node_hash_set {
    pub base: RawHashSetHash<NodeHashSetPolicy, hash<Item>>,
}

rt::derives!(node_hash_set, base: RawHashSetHash<NodeHashSetPolicy, hash<Item>>);

impl node_hash_set {
    #[inline]
    pub unsafe fn destroy(&self) { RawHashSetHash::<NodeHashSetPolicy, hash<Item>>::destroy(self); }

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
    pub unsafe fn new() -> Self { Self { base: RawHashSetHash::new::<true>() } }
}

impl rt::Destroy for node_hash_set {
    #[inline(always)]
    unsafe fn destroy(this: *mut node_hash_set) { node_hash_set::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeHashSetPolicy {
    pub _empty: u8,
}

impl NodeHashSetPolicy {
    #[inline]
    pub unsafe fn new_element(alloc_: Ptr<allocator<Item>>, args: Ptr<Item>) -> Ptr<Item> {
        let mut value_alloc = *alloc_;
        let res: Ptr<Item> = allocator_traits::allocate_2(value_alloc.p(), 1);
        allocator_traits::<allocator<Item>>::construct_with_arg_2(value_alloc, res, args);
        res
    }

    #[inline]
    pub unsafe fn delete_element(alloc_: Ptr<allocator<Item>>, elem: Ptr<Item>) {
        let mut value_alloc = *alloc_;
        allocator_traits::deallocate_2(value_alloc.p(), elem, 1);
    }

    #[inline]
    pub unsafe fn apply_item_equal_element(
        f: Ptr<EqualElement<Item, equal_to<Item>, Ptr<Item>>>,
        args: Ptr<Item>,
    ) -> bool {
        decompose_value_equal_element(f, args)
    }

    #[inline]
    pub unsafe fn apply_item_hash(f: Ptr<HashElement<hash<Item>, false, 8>>, args: Ptr<Item>) -> usize {
        decompose_value_hash_element(f, args)
    }

    #[inline]
    pub unsafe fn apply_emplace_decomposable(
        f: Ptr<EmplaceDecomposable<RawHashSetHash<Self, hash<Item>>>>,
        args: Ptr<Item>,
    ) -> PairRawHashSetIteratorBool_17 {
        decompose_value(f, args)
    }
}

rt::forward!(NodeHashSetPolicy as DeleteElement<Item, allocator<Item>>: delete_element(alloc_: Ptr<allocator<Item>>, elem: Ptr<Item>) = Self::delete_element);
rt::forward!(NodeHashSetPolicy as Apply<Ptr<EqualElement<Item, equal_to<Item>, Ptr<Item>>>, Item, bool, EqualElement<Item, equal_to<Item>, Ptr<Item>>, Ptr<Item>, ()>: apply(f: Ptr<EqualElement<Item, equal_to<Item>, Ptr<Item>>>, args: Ptr<Item>) -> bool = Self::apply_item_equal_element);
rt::forward!(NodeHashSetPolicy as Apply<Ptr<HashElement<hash<Item>, false, 8>>, Item, usize, HashElement<hash<Item>, false, 8>, Ptr<Item>, ()>: apply(f: Ptr<HashElement<hash<Item>, false, 8>>, args: Ptr<Item>) -> usize = Self::apply_item_hash);
rt::forward!(NodeHashSetPolicy as Apply<Ptr<EmplaceDecomposable<RawHashSetHash<NodeHashSetPolicy, hash<Item>>>>, Item, PairRawHashSetIteratorBool_17, EmplaceDecomposable<RawHashSetHash<NodeHashSetPolicy, hash<Item>>>, Item, ()>: apply(f: Ptr<EmplaceDecomposable<RawHashSetHash<NodeHashSetPolicy, hash<Item>>>>, args: Ptr<Item>) -> PairRawHashSetIteratorBool_17 = Self::apply_emplace_decomposable);
