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

use crate::lib::memory::allocator_traits;
use crate::lib::utility::{PairRawHashSetIteratorBool_8, pair};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    decompose_value_emplace_decomposable, decompose_value_i32, decompose_value_insert_slot, decompose_value_u32,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::InsertSlot;
use crate::src::heap::cppgc_internal::heap_base::FilterSampledObjectsClosure;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::maglev::maglev_ir::{Phi, ValueNode};
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetHeapObjectHeader_2, FlatHashSetI32Allocator, FlatHashSetJSObject, FlatHashSetPackNode,
    FlatHashSetPolicy, FlatHashSetVirtualObject,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::HashElement;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    EmplaceDecomposable, RawHashSetIteratorValueNodeFlatHashSetPolicy, RawHashSetValueNodeValueNodeFlatHashSetPolicy,
    raw_hash_set_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

impl FlatHashSetHeapObjectHeader_2 {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        raw_hash_set_2::<FlatHashSetPolicy<*mut HeapObjectHeader>>::assign_move(
            this as *mut raw_hash_set_2<FlatHashSetPolicy<*mut HeapObjectHeader>>,
            other as *mut raw_hash_set_2<FlatHashSetPolicy<*mut HeapObjectHeader>>,
        );
        this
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
    unsafe fn destroy(this: *mut FlatHashSetPackNode) { FlatHashSetPackNode::destroy(this) }
}

impl rt::Destroy for FlatHashSetHeapObjectHeader_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashSetHeapObjectHeader_2) { FlatHashSetHeapObjectHeader_2::destroy(this) }
}

impl rt::Destroy for FlatHashSetI32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashSetI32Allocator) { FlatHashSetI32Allocator::destroy::<4, 4>(this) }
}

impl rt::Destroy for FlatHashSetJSObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashSetJSObject) { FlatHashSetJSObject::destroy_2::<0>(this) }
}

impl rt::Destroy for FlatHashSetVirtualObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashSetVirtualObject) { FlatHashSetVirtualObject::destroy(this) }
}

/// erase_if(flat_hash_set<>, Pred)
///
/// Erases all elements that satisfy the predicate `pred` from the container `c`.
/// Returns the number of erased elements.
pub unsafe fn erase_if(c: *mut FlatHashSetHeapObjectHeader_2, mut pred: FilterSampledObjectsClosure) -> usize {
    raw_hash_set::erase_if(&raw mut pred, c as *mut raw_hash_set_2<FlatHashSetPolicy<*mut HeapObjectHeader>>)
}

impl FlatHashSetPolicy<*mut ValueNode> {
    #[inline]
    pub unsafe fn construct_value_node(
        alloc_: *mut ZoneAllocator<*mut ValueNode>,
        slot: *mut *mut ValueNode,
        args: *mut Phi,
    ) {
        allocator_traits::<ZoneAllocator<*mut ValueNode>>::construct_ptr_2::<
            *mut ZoneAllocator<*mut ValueNode>,
            ValueNode,
            Phi,
        >(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn apply_emplace_decomposable(
        f: *mut EmplaceDecomposable<RawHashSetValueNodeValueNodeFlatHashSetPolicy>,
        args: *const *mut Phi,
    ) -> pair<RawHashSetIteratorValueNodeFlatHashSetPolicy, bool> {
        decompose_value_emplace_decomposable(f, args)
    }
}

impl FlatHashSetPolicy<i32> {
    #[inline]
    pub unsafe fn apply_i32(f: *mut HashElement<Hash<i32>, true, 0>, args: *mut i32) -> usize {
        decompose_value_i32(f, args)
    }

    #[inline]
    pub unsafe fn apply_insert_slot(f: *mut InsertSlot, args: *mut i32) -> PairRawHashSetIteratorBool_8 {
        decompose_value_insert_slot(f, args)
    }
}

impl FlatHashSetPolicy<u32> {
    #[inline]
    pub unsafe fn apply_u32(f: *mut HashElement<Hash<u32>, true, 0>, args: *mut u32) -> usize {
        decompose_value_u32(f, args)
    }
}
