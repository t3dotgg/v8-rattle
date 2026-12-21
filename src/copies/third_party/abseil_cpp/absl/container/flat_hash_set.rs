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

use crate::lib::utility::PairRawHashSetIteratorBool_2;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    decompose_value_heap_object_header, decompose_value_heap_object_header_move,
};
use crate::src::heap::cppgc_internal::heap_base::FilterSampledObjectsClosure;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetHeapObjectHeader, FlatHashSetI32Allocator, FlatHashSetJSObject, FlatHashSetPackNode, FlatHashSetPolicy,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{EmplaceDecomposable, raw_hash_set_2};
use rt::{Place as _, Ptr, Text as _};

impl FlatHashSetHeapObjectHeader {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        raw_hash_set_2::<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>::assign_move(self, other.cast());
        self.p()
    }
}

impl FlatHashSetI32Allocator {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        raw_hash_set_2::<FlatHashSetPolicy<i32>>::construct_copy(self, other.cast());
    }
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
impl rt::Destroy for FlatHashSetPackNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashSetPackNode) { FlatHashSetPackNode::destroy(&*this) }
}

impl rt::Destroy for FlatHashSetHeapObjectHeader {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashSetHeapObjectHeader) { FlatHashSetHeapObjectHeader::destroy(&*this) }
}

impl rt::Destroy for FlatHashSetI32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashSetI32Allocator) { FlatHashSetI32Allocator::destroy::<4, 4>(&*this) }
}

impl rt::Destroy for FlatHashSetJSObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashSetJSObject) { FlatHashSetJSObject::destroy(&*this) }
}

/// erase_if(flat_hash_set<>, Pred)
///
/// Erases all elements that satisfy the predicate `pred` from the container `c`.
/// Returns the number of erased elements.
pub unsafe fn erase_if(c: Ptr<FlatHashSetHeapObjectHeader>, mut pred: FilterSampledObjectsClosure) -> usize {
    raw_hash_set::erase_if(pred.p(), c.cast())
}

impl FlatHashSetPolicy<Ptr<HeapObjectHeader>> {
    #[inline]
    pub unsafe fn apply_heap_object_header(
        f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>>>,
        args: Ptr<Ptr<HeapObjectHeader>>,
    ) -> PairRawHashSetIteratorBool_2 {
        decompose_value_heap_object_header(f, args)
    }

    #[inline]
    pub unsafe fn apply_heap_object_header_move(
        f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>>>,
        args: Ptr<Ptr<HeapObjectHeader>>,
    ) -> PairRawHashSetIteratorBool_2 {
        decompose_value_heap_object_header_move(f, args)
    }
}
