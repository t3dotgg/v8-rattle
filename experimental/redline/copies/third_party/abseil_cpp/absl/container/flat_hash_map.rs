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

use crate::experimental::redline::copies::lib::__memory::allocator::{
    allocator_8b30, allocator_f0e1, allocator_pair_const_Node_ptr_Node_ptr,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    __Cr_pair_const_Node_ptr_Node_ptr_7c215, pair_const_Scope_ptr_e19f, pair_const_string_view_Binding_ptr,
};
use crate::experimental::redline::copies::lib::tuple::tuple_Scope_ptr_ref;
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_string_view_8258;
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    DecomposePair_2be0, DecomposePair_4d98, DecomposePair_714d, DecomposePair_8e1b, DecomposePair_9735,
    DecomposePair_b83d, DecomposePair_fa82, EqualElement_Identifier_ptr_Eq, EqualElement_Node_ptr_Eq,
    EqualElement_Scope_ptr_Eq, container_internal_HashElement_Hash_1_0_638e7,
    container_internal_HashElement_Hash_1_0_fd2cf, map_slot_policy_Scope_ptr_17e0,
    map_slot_policy_const_Node_ptr_Node_ptr, map_slot_policy_string_view_Binding_ptr, map_slot_type_Scope_ptr_c694,
    map_slot_type_const_Node_ptr_Node_ptr, map_slot_type_string_view_Binding_ptr,
};
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    raw_hash_map_1f97, raw_hash_map_62c9, raw_hash_map_fb3f,
};
use crate::experimental::redline::fast::ast::Node;
use crate::experimental::redline::fast::scope::Binding;
use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string_view::string_view;
use crate::lib::tuple::tuple;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_string_view_StringEq, HashElement_StringHash_1_0,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyBase;

// -----------------------------------------------------------------------------
// absl::flat_hash_map
// -----------------------------------------------------------------------------
//
// An `absl::flat_hash_map<K, V>` is an unordered associative container which
// has been optimized for both speed and memory footprint in most common use
// cases. Its interface is similar to that of `std::unordered_map<K, V>` with
// the following notable differences:
//
// * Requires keys that are CopyConstructible
// * Requires values that are MoveConstructible
// * Supports heterogeneous lookup, through `find()`, `operator[]()` and
//   `insert()`, provided that the map is provided a compatible heterogeneous
//   hashing function and equality operator. See below for details.
// * Invalidates any references and pointers to elements within the table after
//   `rehash()` and when the table is moved.
// * Contains a `capacity()` member function indicating the number of element
//   slots (open, deleted, and empty) within the hash map.
// * Returns `void` from the `erase(iterator)` overload.
// * Constructors accept reservation size as an optional argument instead of
//   bucket count. Reservation size is the number of elements that fits in the
//   map before rehash.
// * insert/emplace and other modification functions return special iterator
//   that doesn't support iteration. std::next(it) for such iterators would
//   always point to the end().
//
// TODO(b/519468416): copy redacted version of notable differences to
// node_hash_* files.
//
// By default, `flat_hash_map` uses the `absl::Hash` hashing framework.
// All fundamental and Abseil types that support the `absl::Hash` framework have
// a compatible equality operator for comparing insertions into `flat_hash_map`.
// If your type is not yet supported by the `absl::Hash` framework, see
// absl/hash/hash.h for information on extending Abseil hashing to user-defined
// types.
//
// Using `absl::flat_hash_map` at interface boundaries in dynamically loaded
// libraries (e.g. .dll, .so) is unsupported due to way `absl::Hash` values may
// be randomized across dynamically loaded libraries.
//
// To achieve heterogeneous lookup for custom types either `Hash` and `Eq` type
// parameters can be used or `T` should have public inner types
// `absl_container_hash` and (optionally) `absl_container_eq`. In either case,
// `typename Hash::is_transparent` and `typename Eq::is_transparent` should be
// well-formed. Both types are basically functors:
// * `Hash` should support `size_t operator()(U val) const` that returns a hash
// for the given `val`.
// * `Eq` should support `bool operator()(U lhs, V rhs) const` that returns true
// if `lhs` is equal to `rhs`.
//
// In most cases `T` needs only to provide the `absl_container_hash`. In this
// case `std::equal_to<void>` will be used instead of `eq` part.
//
// NOTE: A `flat_hash_map` stores its value types directly inside its
// implementation array to avoid memory indirection. Because a `flat_hash_map`
// is designed to move data when rehashed, map values will not retain pointer
// stability. If you require pointer stability, or if your values are large,
// consider using `absl::flat_hash_map<Key, std::unique_ptr<Value>>` instead.
// If your types are not moveable or you require pointer stability for keys,
// consider `absl::node_hash_map`.
//
// PERFORMANCE WARNING: Erasure & sparsity can negatively affect performance:
//  * Iteration takes O(capacity) time, not O(size).
//  * erase() slows down begin() and ++iterator.
//  * Capacity only shrinks on rehash() or clear() -- not on erase().
//
// Example:
//
//   // Create a flat hash map of three strings (that map to strings)
//   absl::flat_hash_map<std::string, std::string> ducks =
//     {{"a", "huey"}, {"b", "dewey"}, {"c", "louie"}};
//
//   // Insert a new element into the flat hash map
//   ducks.insert({"d", "donald"});
//
//   // Force a rehash of the flat hash map
//   ducks.rehash(0);
//
//   // Find the element with the key "b"
//   std::string search_key = "b";
//   auto result = ducks.find(search_key);
//   if (result != ducks.end()) {
//     std::cout << "Result: " << result->second << std::endl;
//   }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_const_Node_ptr_6420 {
    pub base: raw_hash_map_62c9,
}

impl rt::Destroy for flat_hash_map_const_Node_ptr_6420 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_const_Node_ptr_6420) { flat_hash_map_const_Node_ptr_6420::dtor(this) }
}

impl flat_hash_map_const_Node_ptr_6420 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_62c9::dtor(this as *mut raw_hash_map_62c9); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_Scope_ptr_48fa {
    pub base: raw_hash_map_1f97,
}

impl flat_hash_map_Scope_ptr_48fa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_1f97::dtor(this as *mut raw_hash_map_1f97); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_string_view_c067 {
    pub base: raw_hash_map_fb3f,
}

impl flat_hash_map_string_view_c067 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_fb3f::dtor(this as *mut raw_hash_map_fb3f); }
}

impl flat_hash_map_const_Node_ptr_6420 {
    // Constructors and Assignment Operators
    //
    // A flat_hash_map supports the same overload set as `std::unordered_map`
    // for construction and assignment:
    //
    // *  Default constructor
    //
    //    // No allocation for the table's elements is made.
    //    absl::flat_hash_map<int, std::string> map1;
    //
    // * Initializer List constructor
    //
    //   absl::flat_hash_map<int, std::string> map2 =
    //       {{1, "huey"}, {2, "dewey"}, {3, "louie"},};
    //
    // * Copy constructor
    //
    //   absl::flat_hash_map<int, std::string> map3(map2);
    //
    // * Copy assignment operator
    //
    //   // Hash functor and Comparator are copied as well
    //   absl::flat_hash_map<int, std::string> map4;
    //   map4 = map3;
    //
    // * Move constructor
    //
    //   // Move is guaranteed efficient
    //   absl::flat_hash_map<int, std::string> map5(std::move(map4));
    //
    //   // After the move, map4 is in a valid but unspecified state. The only
    //   // operations guaranteed to be safe on a moved-from map are destruction,
    //   // assignment, and clear(). Any other operation (e.g. size(), empty(),
    //   // iteration) results in undefined behavior.
    //
    // * Move assignment operator
    //
    //   // May be efficient if allocators are compatible
    //   absl::flat_hash_map<int, std::string> map6;
    //   map6 = std::move(map5);
    //
    //   // Same moved-from guarantees apply to map5 after this operation.
    //
    // * Range constructor
    //
    //   std::vector<std::pair<int, std::string>> v = {{1, "a"}, {2, "b"}};
    //   absl::flat_hash_map<int, std::string> map7(v.begin(), v.end());
    //
    // * from_range constructor (C++23)
    //
    //   std::vector<std::pair<int, std::string>> v = {{1, "a"}, {2, "b"}};
    //   absl::flat_hash_map<int, std::string> map8(std::from_range, v);
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_62c9::new() } }
}

impl flat_hash_map_Scope_ptr_48fa {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_1f97::new() } }
}

impl flat_hash_map_string_view_c067 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_fb3f::new() } }
}

impl FlatHashMapPolicyBase {
    #[inline]
    pub unsafe fn apply_e5db(
        f: *mut EqualElement_Identifier_ptr_Eq,
        args: *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215,
    ) -> bool {
        DecomposePair_9735(f, args)
    }

    #[inline]
    pub unsafe fn apply_fbba(
        f: *mut EqualElement_Node_ptr_Eq,
        args: *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215,
    ) -> bool {
        DecomposePair_8e1b(f, args)
    }

    #[inline]
    pub unsafe fn apply_baa7(f: *mut EqualElement_Scope_ptr_Eq, args: *mut pair_const_Scope_ptr_e19f) -> bool {
        DecomposePair_4d98(f, args)
    }

    #[inline]
    pub unsafe fn apply_4cad(
        f: EqualElement_string_view_StringEq,
        args: *mut pair_const_string_view_Binding_ptr,
    ) -> bool {
        DecomposePair_2be0(f, args)
    }

    #[inline]
    pub unsafe fn apply_f425(
        f: *mut container_internal_HashElement_Hash_1_0_fd2cf,
        args: *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215,
    ) -> usize {
        DecomposePair_fa82(f, args)
    }

    #[inline]
    pub unsafe fn apply_9711(
        f: *mut container_internal_HashElement_Hash_1_0_638e7,
        args: *mut pair_const_Scope_ptr_e19f,
    ) -> usize {
        DecomposePair_714d(f, args)
    }

    #[inline]
    pub unsafe fn apply_9763(
        f: *mut HashElement_StringHash_1_0,
        args: *mut pair_const_string_view_Binding_ptr,
    ) -> usize {
        DecomposePair_b83d(f, args)
    }

    #[inline]
    pub unsafe fn value_const_Node_ptr_Node_ptr(kv: *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215) -> *mut *mut Node {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_Scope_ptr_3fa3(kv: *mut pair_const_Scope_ptr_e19f) -> *mut flat_hash_set_string_view_8258 {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_string_view_Binding_ptr(kv: *mut pair_const_string_view_Binding_ptr) -> *mut *mut Binding {
        &raw mut (*kv).second
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_const_Node_ptr_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_Scope_ptr_52c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_string_view_Binding_ptr {
    pub _empty: u8,
}

impl FlatHashMapPolicy_const_Node_ptr_Node_ptr {
    #[inline]
    pub unsafe fn construct_53dc(
        alloc_: *mut allocator_pair_const_Node_ptr_Node_ptr,
        slot: *mut map_slot_type_const_Node_ptr_Node_ptr,
        args: *const *mut Node,
        args_4: *mut *mut Node,
    ) {
        map_slot_policy_const_Node_ptr_Node_ptr::construct_c03c(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_Scope_ptr_52c5 {
    #[inline]
    pub unsafe fn construct_88a5(
        alloc_: *mut allocator_8b30,
        slot: *mut map_slot_type_Scope_ptr_c694,
        args: *const piecewise_construct_t,
        args_4: *mut tuple_Scope_ptr_ref,
        args_5: *mut tuple,
    ) {
        map_slot_policy_Scope_ptr_17e0::construct_69f9(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy_string_view_Binding_ptr {
    #[inline]
    pub unsafe fn construct_e2f6(
        alloc_: *mut allocator_f0e1,
        slot: *mut map_slot_type_string_view_Binding_ptr,
        args: *const string_view,
        args_4: *mut *mut Binding,
    ) {
        map_slot_policy_string_view_Binding_ptr::construct_353b(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_Scope_ptr_52c5 {
    // Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_7434(alloc_: *mut allocator_8b30, slot: *mut map_slot_type_Scope_ptr_c694) -> false_type {
        map_slot_policy_Scope_ptr_17e0::destroy_2987(alloc_, slot)
    }
}

impl FlatHashMapPolicy_const_Node_ptr_Node_ptr {
    #[inline]
    pub unsafe fn transfer_fa57(
        alloc_: *mut allocator_pair_const_Node_ptr_Node_ptr,
        new_slot: *mut map_slot_type_const_Node_ptr_Node_ptr,
        old_slot: *mut map_slot_type_const_Node_ptr_Node_ptr,
    ) -> true_type {
        map_slot_policy_const_Node_ptr_Node_ptr::transfer_a1ae(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_Scope_ptr_52c5 {
    #[inline]
    pub unsafe fn transfer_62b8(
        alloc_: *mut allocator_8b30,
        new_slot: *mut map_slot_type_Scope_ptr_c694,
        old_slot: *mut map_slot_type_Scope_ptr_c694,
    ) -> false_type {
        map_slot_policy_Scope_ptr_17e0::transfer_9dfc(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_string_view_Binding_ptr {
    #[inline]
    pub unsafe fn transfer_8e34(
        alloc_: *mut allocator_f0e1,
        new_slot: *mut map_slot_type_string_view_Binding_ptr,
        old_slot: *mut map_slot_type_string_view_Binding_ptr,
    ) -> true_type {
        map_slot_policy_string_view_Binding_ptr::transfer_2377(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_const_Node_ptr_Node_ptr {
    #[inline]
    pub unsafe fn element(
        slot: *mut map_slot_type_const_Node_ptr_Node_ptr,
    ) -> *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215 {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_Scope_ptr_52c5 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_Scope_ptr_c694) -> *mut pair_const_Scope_ptr_e19f {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_string_view_Binding_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_string_view_Binding_ptr) -> *mut pair_const_string_view_Binding_ptr {
        &raw mut (*slot).value
    }
}
