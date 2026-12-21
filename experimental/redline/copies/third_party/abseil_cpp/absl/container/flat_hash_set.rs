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
// File: flat_hash_set.h
// -----------------------------------------------------------------------------
//
// An `absl::flat_hash_set<T>` is an unordered associative container designed to
// be a more efficient replacement for `std::unordered_set`. Like
// `unordered_set`, search, insertion, and deletion of set elements can be done
// as an `O(1)` operation. However, `flat_hash_set` (and other unordered
// associative containers known as the collection of Abseil "Swiss tables")
// contain other optimizations that result in both memory and computation
// advantages.
//
// In most cases, your default choice for a hash set should be a set of type
// `flat_hash_set`.
//
// `flat_hash_set` is not exception-safe.
//
// From third_party/abseil-cpp/absl/container/flat_hash_set.h

use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::container_memory::decompose_value;
use crate::experimental::redline::fast::scope::Binding;
use crate::lib::string_view::string_view;
use crate::lib::utility::PairRawHashSetIteratorBool_3;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetBinding, FlatHashSetNode, FlatHashSetPolicy, FlatHashSetStringView,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{EmplaceDecomposable, raw_hash_set_2};
use rt::{Place as _, Ptr, Text as _};

impl FlatHashSetStringView {
    #[inline]
    pub unsafe fn destroy(&self) { raw_hash_set_2::<FlatHashSetPolicy<string_view>>::destroy::<16>(self); }
}

/// -----------------------------------------------------------------------------
/// absl::flat_hash_set
/// -----------------------------------------------------------------------------
///
/// An `absl::flat_hash_set<T>` is an unordered associative container which has
/// been optimized for both speed and memory footprint in most common use cases.
/// Its interface is similar to that of `std::unordered_set<T>` with the
/// following notable differences:
///
/// * Requires keys that are MoveConstructible
/// * Supports heterogeneous lookup, through `find()` and `insert()`, provided
///   that the set is provided a compatible heterogeneous hashing function and
///   equality operator. See below for details.
/// * Invalidates any references and pointers to elements within the table after
///   `rehash()` and when the table is moved.
/// * Contains a `capacity()` member function indicating the number of element
///   slots (open, deleted, and empty) within the hash set.
/// * Returns `void` from the `erase(iterator)` overload.
/// * Constructors accept reservation size as an optional argument instead of
///   bucket count. Reservation size is the number of elements that fits in the
///   set before rehash.
/// * insert/emplace and other modification functions return special iterator
///   that doesn't support iteration. std::next(it) for such iterators would
///   always point to the end().
///
/// By default, `flat_hash_set` uses the `absl::Hash` hashing framework. All
/// fundamental and Abseil types that support the `absl::Hash` framework have a
/// compatible equality operator for comparing insertions into `flat_hash_set`.
/// If your type is not yet supported by the `absl::Hash` framework, see
/// absl/hash/hash.h for information on extending Abseil hashing to user-defined
/// types.
///
/// Using `absl::flat_hash_set` at interface boundaries in dynamically loaded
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
/// NOTE: A `flat_hash_set` stores its keys directly inside its implementation
/// array to avoid memory indirection. Because a `flat_hash_set` is designed to
/// move data when rehashed, set keys will not retain pointer stability. If you
/// require pointer stability, consider using
/// `absl::flat_hash_set<std::unique_ptr<T>>`. If your type is not moveable and
/// you require pointer stability, consider `absl::node_hash_set` instead.
///
/// PERFORMANCE WARNING: Erasure & sparsity can negatively affect performance:
///  * Iteration takes O(capacity) time, not O(size).
///  * erase() slows down begin() and ++iterator.
///  * Capacity only shrinks on rehash() or clear() -- not on erase().
///
/// Example:
///
///   // Create a flat hash set of three strings
///   absl::flat_hash_set<std::string> ducks =
///     {"huey", "dewey", "louie"};
///
///   // Insert a new element into the flat hash set
///   ducks.insert("donald");
///
///   // Force a rehash of the flat hash set
///   ducks.rehash(0);
///
///   // See if "dewey" is present
///   if (ducks.contains("dewey")) {
///     std::cout << "We found dewey!" << std::endl;
///   }
impl rt::Destroy for FlatHashSetBinding {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashSetBinding) { FlatHashSetBinding::destroy(&*this) }
}

impl rt::Destroy for FlatHashSetNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashSetNode) { FlatHashSetNode::destroy(&*this) }
}

impl rt::Destroy for FlatHashSetStringView {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashSetStringView) { FlatHashSetStringView::destroy(&*this) }
}

impl FlatHashSetPolicy<Ptr<Binding>> {
    #[inline]
    pub unsafe fn apply_binding(
        f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<Binding>>>>>,
        args: Ptr<Ptr<Binding>>,
    ) -> PairRawHashSetIteratorBool_3 {
        decompose_value(f, args)
    }
}
