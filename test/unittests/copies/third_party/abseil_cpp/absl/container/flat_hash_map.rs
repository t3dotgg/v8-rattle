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
// File: flat_hash_map.h
// -----------------------------------------------------------------------------
//
// An `absl::flat_hash_map<K, V>` is an unordered associative container of
// unique keys and associated values designed to be a more efficient replacement
// for `std::unordered_map`. Like `unordered_map`, search, insertion, and
// deletion of map elements can be done as an `O(1)` operation. However,
// `flat_hash_map` (and other unordered associative containers known as the
// collection of Abseil "Swiss tables") contain other optimizations that result
// in both memory and computation advantages.
//
// In most cases, your default choice for a hash map should be a map of type
// `flat_hash_map`.
//
// `flat_hash_map` is not exception-safe.
//
// From third_party/abseil-cpp/absl/container/flat_hash_map.h

use crate::lib::memory::allocator;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{tuple_0, tuple_1_2};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{PairStringBasicStringMoveOnlyAny, piecewise_construct_t};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapASTNode, FlatHashMapFn, FlatHashMapI32DFAState, FlatHashMapI32I32, FlatHashMapPolicyMoveOnlyAny,
    FlatHashMapSnapshotSourceScopeData,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    MapSlotPolicyMoveOnlyAny, MapSlotTypeMoveOnlyAny,
};

/// -----------------------------------------------------------------------------
/// absl::flat_hash_map
/// -----------------------------------------------------------------------------
///
/// An `absl::flat_hash_map<K, V>` is an unordered associative container which
/// has been optimized for both speed and memory footprint in most common use
/// cases. Its interface is similar to that of `std::unordered_map<K, V>` with
/// the following notable differences:
///
/// * Requires keys that are CopyConstructible
/// * Requires values that are MoveConstructible
/// * Supports heterogeneous lookup, through `find()`, `operator[]()` and
///   `insert()`, provided that the map is provided a compatible heterogeneous
///   hashing function and equality operator. See below for details.
/// * Invalidates any references and pointers to elements within the table after
///   `rehash()` and when the table is moved.
/// * Contains a `capacity()` member function indicating the number of element
///   slots (open, deleted, and empty) within the hash map.
/// * Returns `void` from the `erase(iterator)` overload.
/// * Constructors accept reservation size as an optional argument instead of
///   bucket count. Reservation size is the number of elements that fits in the
///   map before rehash.
/// * insert/emplace and other modification functions return special iterator
///   that doesn't support iteration. std::next(it) for such iterators would
///   always point to the end().
///
/// TODO(b/519468416): copy redacted version of notable differences to
/// node_hash* files.
///
/// By default, `flat_hash_map` uses the `absl::Hash` hashing framework.
/// All fundamental and Abseil types that support the `absl::Hash` framework have
/// a compatible equality operator for comparing insertions into `flat_hash_map`.
/// If your type is not yet supported by the `absl::Hash` framework, see
/// absl/hash/hash.h for information on extending Abseil hashing to user-defined
/// types.
///
/// Using `absl::flat_hash_map` at interface boundaries in dynamically loaded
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
/// NOTE: A `flat_hash_map` stores its value types directly inside its
/// implementation array to avoid memory indirection. Because a `flat_hash_map`
/// is designed to move data when rehashed, map values will not retain pointer
/// stability. If you require pointer stability, or if your values are large,
/// consider using `absl::flat_hash_map<Key, std::unique_ptr<Value>>` instead.
/// If your types are not moveable or you require pointer stability for keys,
/// consider `absl::node_hash_map`.
///
/// PERFORMANCE WARNING: Erasure & sparsity can negatively affect performance:
///  * Iteration takes O(capacity) time, not O(size).
///  * erase() slows down begin() and ++iterator.
///  * Capacity only shrinks on rehash() or clear() -- not on erase().
///
/// Example:
///
///   // Create a flat hash map of three strings (that map to strings)
///   absl::flat_hash_map<std::string, std::string> ducks =
///     {{"a", "huey"}, {"b", "dewey"}, {"c", "louie"}};
///
///   // Insert a new element into the flat hash map
///   ducks.insert({"d", "donald"});
///
///   // Force a rehash of the flat hash map
///   ducks.rehash(0);
///
///   // Find the element with the key "b"
///   std::string search_key = "b";
///   auto result = ducks.find(search_key);
///   if (result != ducks.end()) {
///     std::cout << "Result: " << result->second << std::endl;
///   }
impl rt::Destroy for FlatHashMapFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashMapFn) { FlatHashMapFn::destroy::<16>(this) }
}

impl rt::Destroy for FlatHashMapI32I32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashMapI32I32) { FlatHashMapI32I32::destroy_3(this) }
}

impl rt::Destroy for FlatHashMapASTNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashMapASTNode) { FlatHashMapASTNode::destroy_2(this) }
}

impl rt::Destroy for FlatHashMapI32DFAState {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashMapI32DFAState) { FlatHashMapI32DFAState::destroy::<16>(this) }
}

impl rt::Destroy for FlatHashMapSnapshotSourceScopeData {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashMapSnapshotSourceScopeData) {
        FlatHashMapSnapshotSourceScopeData::destroy::<16>(this)
    }
}

impl FlatHashMapPolicyMoveOnlyAny {
    #[inline]
    pub unsafe fn construct_string(
        alloc_: *mut allocator<PairStringBasicStringMoveOnlyAny>,
        slot: *mut MapSlotTypeMoveOnlyAny,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1_2<*mut string_view>,
        args_3: *mut tuple_0,
    ) {
        MapSlotPolicyMoveOnlyAny::construct_ptr(alloc_, slot, args, args_2, args_3);
    }

    /// Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_move_only_any(
        alloc_: *mut allocator<PairStringBasicStringMoveOnlyAny>,
        slot: *mut MapSlotTypeMoveOnlyAny,
    ) -> false_type {
        MapSlotPolicyMoveOnlyAny::destroy_string_basic_string(alloc_, slot)
    }

    #[inline]
    pub unsafe fn transfer_string_basic_string(
        alloc_: *mut allocator<PairStringBasicStringMoveOnlyAny>,
        new_slot: *mut MapSlotTypeMoveOnlyAny,
        old_slot: *mut MapSlotTypeMoveOnlyAny,
    ) -> false_type {
        MapSlotPolicyMoveOnlyAny::transfer_string_basic_string(alloc_, new_slot, old_slot)
    }
}
