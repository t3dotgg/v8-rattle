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

use crate::lib::memory::{AllocatorU32PairRegallocLoopInfo, allocator};
use crate::lib::tuple::{tuple, tuple_5};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{
    PairBlockIndex, PairHeapObjectTaggedConstHeapObject, PairStringBasicStringConstHeapEntry, piecewise_construct_t,
};
use crate::src::maglev::maglev_regalloc::RegallocLoopInfo;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapElidedStringPart, FlatHashMapHeapNumber, FlatHashMapIsizeBasePage, FlatHashMapPolicy,
    FlatHashMapPolicyHeapEntry, FlatHashMapPolicyHeapObject, FlatHashMapPolicyVariable, FlatHashMapPooledPage,
    FlatHashMapPooledVirtualMemory, FlatHashMapU32WasmCodePointer,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    MapSlotPolicyHeapEntry, MapSlotPolicyHeapObject, MapSlotPolicyVariable, MapSlotTypeHeapEntry,
    MapSlotTypeHeapObject, MapSlotTypeVariable, map_slot_policy, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::RawHashMapString;

impl FlatHashMapElidedStringPart {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) { RawHashMapString::destroy_string(this as *mut RawHashMapString); }
}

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
impl rt::Destroy for FlatHashMapIsizeBasePage {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashMapIsizeBasePage) { FlatHashMapIsizeBasePage::destroy::<0>(this) }
}

impl rt::Destroy for FlatHashMapHeapNumber {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashMapHeapNumber) { FlatHashMapHeapNumber::destroy::<16>(this) }
}

impl rt::Destroy for FlatHashMapPooledVirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashMapPooledVirtualMemory) { FlatHashMapPooledVirtualMemory::destroy_3(this) }
}

impl rt::Destroy for FlatHashMapPooledPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashMapPooledPage) { FlatHashMapPooledPage::destroy_3(this) }
}

impl rt::Destroy for FlatHashMapU32WasmCodePointer {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatHashMapU32WasmCodePointer) { FlatHashMapU32WasmCodePointer::destroy_2(this) }
}

impl FlatHashMapPolicyHeapObject {
    #[inline]
    pub unsafe fn construct_tuple_heap_object(
        alloc_: *mut allocator<PairHeapObjectTaggedConstHeapObject>,
        slot: *mut MapSlotTypeHeapObject,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<*const TaggedHeapObject>,
        args_5: *mut tuple_5,
    ) {
        MapSlotPolicyHeapObject::construct_ptr(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicyHeapEntry {
    /// Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_heap_entry(
        alloc_: *mut allocator<PairStringBasicStringConstHeapEntry>,
        slot: *mut MapSlotTypeHeapEntry,
    ) -> integral_constant<bool> {
        MapSlotPolicyHeapEntry::destroy_string_pair_allocator_ptr(alloc_, slot)
    }
}

impl FlatHashMapPolicy<u32, RegallocLoopInfo> {
    #[inline]
    pub unsafe fn transfer_u32(
        alloc_: *mut AllocatorU32PairRegallocLoopInfo,
        new_slot: *mut map_slot_type<u32, RegallocLoopInfo>,
        old_slot: *mut map_slot_type<u32, RegallocLoopInfo>,
    ) -> integral_constant<bool> {
        map_slot_policy::<u32, RegallocLoopInfo>::transfer_u32(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicyVariable {
    #[inline]
    pub unsafe fn transfer_block_index(
        alloc_: *mut ZoneAllocator<PairBlockIndex>,
        new_slot: *mut MapSlotTypeVariable,
        old_slot: *mut MapSlotTypeVariable,
    ) -> integral_constant<bool> {
        MapSlotPolicyVariable::transfer_block_index(alloc_, new_slot, old_slot)
    }
}
