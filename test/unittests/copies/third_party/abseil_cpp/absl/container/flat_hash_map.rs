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

use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::__utility::pair::pair_const_string_string;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::tuple::{__Cr_tuple_string_ref_7c4f5, tuple};
use crate::src::copies::lib::__utility::pair::{pair_const_i32_i32, pair_const_usize_i32};
use crate::src::copies::lib::tuple::{__Cr_tuple_i32_ref_42602, tuple_string_view_ref};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_i32_equal_to_i32, EqualElement_string_StringEq, EqualElement_string_view_StringEq,
    EqualElement_usize_equal_to_usize, HashElement_Hash_i32_1_0, HashElement_Hash_usize_1_0,
    HashElement_StringHash_1_0,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_9595;
use crate::test_::unittests::copies::lib::__memory::allocator::{
    allocator_2d65, allocator_8405, allocator_84fc, allocator_pair_const_FastTypeIdType_fn,
    allocator_pair_const_Regexp_ptr_i32, allocator_pair_const_State_ptr_i32, allocator_pair_const_i32_i32,
    allocator_pair_const_string_pair_fn_fn, allocator_pair_const_usize_i32,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::unique_ptr_MoveOnlyAny;
use crate::test_::unittests::copies::lib::__utility::pair::{
    __Cr_pair_iterator_bool_e8c7d, pair_7fba, pair_const_FastTypeIdType_fn, pair_const_Regexp_ptr_i32,
    pair_const_State_ptr_i32, pair_const_i32_vector_ASTNode_ptr, pair_const_string_f1fd, pair_const_string_pair_fn_fn,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_ASTNode_ptr;
use crate::test_::unittests::copies::lib::tuple::tuple_fn_ref_fn_ref;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    DecomposePair_071f, DecomposePair_08b3, DecomposePair_1345, DecomposePair_1669, DecomposePair_1c37,
    DecomposePair_39ba, DecomposePair_3c50, DecomposePair_5448, DecomposePair_72d6, DecomposePair_773f,
    DecomposePair_9332, DecomposePair_aeb7, DecomposePair_af1b, DecomposePair_bafa, DecomposePair_cc34,
    DecomposePair_e793, DecomposePair_ec70, DecomposePair_f1c6, DecomposePair_fb6a, DecomposePair_fff8,
    EqualElement_FastTypeIdType_9acc, EqualElement_Regexp_ptr_Eq, EqualElement_SnapshotScopeId_b327,
    EqualElement_State_ptr_Eq, HashElement_Hash_FastTypeIdType_1_0, HashElement_Hash_SnapshotScopeId_1_0,
    container_internal_HashElement_Hash_1_0_46bd6, container_internal_HashElement_Hash_1_0_8d4a9,
    map_slot_policy_FastTypeIdType_fn, map_slot_policy_Regexp_ptr_i32, map_slot_policy_SnapshotScopeId_3021,
    map_slot_policy_State_ptr_i32, map_slot_policy_i32_i32, map_slot_policy_i32_vector_ASTNode_ptr,
    map_slot_policy_string_pair_fn_fn, map_slot_policy_string_unique_ptr_MoveOnlyAny, map_slot_policy_usize_i32,
    map_slot_type_FastTypeIdType_fn, map_slot_type_Regexp_ptr_i32, map_slot_type_SnapshotScopeId_9cc0,
    map_slot_type_State_ptr_i32, map_slot_type_i32_i32, map_slot_type_i32_vector_ASTNode_ptr,
    map_slot_type_string_pair_fn_fn, map_slot_type_string_string, map_slot_type_string_unique_ptr_MoveOnlyAny,
    map_slot_type_usize_i32,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    raw_hash_map_2074, raw_hash_map_5172, raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32,
    raw_hash_map_FlatHashMapPolicy_State_ptr_i32, raw_hash_map_FlatHashMapPolicy_i32_i32,
    raw_hash_map_FlatHashMapPolicy_string_string, raw_hash_map_FlatHashMapPolicy_usize_i32, raw_hash_map_a222,
    raw_hash_map_bef9, raw_hash_map_d0d6,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicyBase, flat_hash_map_dae9};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::regexp::Regexp;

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
pub struct flat_hash_map_FastTypeIdType_a1b0 {
    pub base: raw_hash_map_d0d6,
}

impl rt::Destroy for flat_hash_map_FastTypeIdType_a1b0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_FastTypeIdType_a1b0) { flat_hash_map_FastTypeIdType_a1b0::dtor(this) }
}

impl flat_hash_map_FastTypeIdType_a1b0 {
    #[inline]
    pub unsafe fn new_flat_hash_map_FastTypeIdType_a1b0_ref(p1: *mut Self) -> Self {
        Self { base: raw_hash_map_d0d6::new_raw_hash_map_d0d6_ref(p1 as *mut raw_hash_map_d0d6) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_d0d6::dtor(this as *mut raw_hash_map_d0d6); }
}

impl flat_hash_map_dae9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_9595::dtor(this as *mut raw_hash_map_9595); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_i32_i32_Hash_i32_bb20 {
    pub base: raw_hash_map_FlatHashMapPolicy_i32_i32,
}

impl rt::Destroy for flat_hash_map_i32_i32_Hash_i32_bb20 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_i32_i32_Hash_i32_bb20) {
        flat_hash_map_i32_i32_Hash_i32_bb20::dtor(this)
    }
}

impl flat_hash_map_i32_i32_Hash_i32_bb20 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        raw_hash_map_FlatHashMapPolicy_i32_i32::dtor(this as *mut raw_hash_map_FlatHashMapPolicy_i32_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_i32_84a7 {
    pub base: raw_hash_map_a222,
}

impl rt::Destroy for flat_hash_map_i32_84a7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_i32_84a7) { flat_hash_map_i32_84a7::dtor(this) }
}

impl flat_hash_map_i32_84a7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_a222::dtor(this as *mut raw_hash_map_a222); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_State_ptr_i32_d9a3 {
    pub base: raw_hash_map_FlatHashMapPolicy_State_ptr_i32,
}

impl rt::Destroy for flat_hash_map_State_ptr_i32_d9a3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_State_ptr_i32_d9a3) { flat_hash_map_State_ptr_i32_d9a3::dtor(this) }
}

impl flat_hash_map_State_ptr_i32_d9a3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        raw_hash_map_FlatHashMapPolicy_State_ptr_i32::dtor(this as *mut raw_hash_map_FlatHashMapPolicy_State_ptr_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_Regexp_ptr_i32_2156 {
    pub base: raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_string_9344 {
    pub base: raw_hash_map_2074,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_string_string_e516 {
    pub base: raw_hash_map_FlatHashMapPolicy_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_string_f9bb {
    pub base: raw_hash_map_bef9,
}

impl flat_hash_map_string_f9bb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_bef9::dtor(this as *mut raw_hash_map_bef9); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_usize_i32_dfb1 {
    pub base: raw_hash_map_FlatHashMapPolicy_usize_i32,
}

impl flat_hash_map_usize_i32_dfb1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        raw_hash_map_FlatHashMapPolicy_usize_i32::dtor(this as *mut raw_hash_map_FlatHashMapPolicy_usize_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_SnapshotScopeId_3cfc {
    pub base: raw_hash_map_5172,
}

impl rt::Destroy for flat_hash_map_SnapshotScopeId_3cfc {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_SnapshotScopeId_3cfc) { flat_hash_map_SnapshotScopeId_3cfc::dtor(this) }
}

impl flat_hash_map_SnapshotScopeId_3cfc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_5172::dtor(this as *mut raw_hash_map_5172); }
}

impl flat_hash_map_FastTypeIdType_a1b0 {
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
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_d0d6::new() } }
}

impl flat_hash_map_i32_i32_Hash_i32_bb20 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_FlatHashMapPolicy_i32_i32::new() } }
}

impl flat_hash_map_i32_84a7 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_a222::new() } }
}

impl flat_hash_map_State_ptr_i32_d9a3 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_FlatHashMapPolicy_State_ptr_i32::new() } }
}

impl flat_hash_map_Regexp_ptr_i32_2156 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32::new() } }
}

impl flat_hash_map_string_9344 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_2074::new() } }
}

impl flat_hash_map_string_f9bb {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_bef9::new() } }
}

impl flat_hash_map_usize_i32_dfb1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_FlatHashMapPolicy_usize_i32::new() } }
}

impl flat_hash_map_SnapshotScopeId_3cfc {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_5172::new() } }
}

impl FlatHashMapPolicyBase {
    #[inline]
    pub unsafe fn apply_4df4(
        f: *mut EqualElement_FastTypeIdType_9acc,
        args: *mut pair_const_FastTypeIdType_fn,
    ) -> bool {
        DecomposePair_af1b(f, args)
    }

    #[inline]
    pub unsafe fn apply_a29a(f: *mut EqualElement_i32_equal_to_i32, args: *mut pair_const_i32_i32) -> bool {
        DecomposePair_ec70(f, args)
    }

    #[inline]
    pub unsafe fn apply_1439(
        f: *mut EqualElement_i32_equal_to_i32,
        args: *mut pair_const_i32_vector_ASTNode_ptr,
    ) -> bool {
        DecomposePair_cc34(f, args)
    }

    #[inline]
    pub unsafe fn apply_2f2b(f: *mut EqualElement_State_ptr_Eq, args: *mut pair_const_State_ptr_i32) -> bool {
        DecomposePair_1669(f, args)
    }

    #[inline]
    pub unsafe fn apply_a634(f: *mut EqualElement_Regexp_ptr_Eq, args: *mut pair_const_Regexp_ptr_i32) -> bool {
        DecomposePair_08b3(f, args)
    }

    #[inline]
    pub unsafe fn apply_71cf(f: *mut EqualElement_string_StringEq, args: *mut pair_const_string_pair_fn_fn) -> bool {
        DecomposePair_1345(f, args)
    }

    #[inline]
    pub unsafe fn apply_18e3(
        f: *mut EqualElement_string_view_StringEq,
        args: *mut pair_const_string_pair_fn_fn,
    ) -> bool {
        DecomposePair_39ba(f, args)
    }

    #[inline]
    pub unsafe fn apply_4f63(f: *mut EqualElement_string_view_StringEq, args: *mut pair_const_string_f1fd) -> bool {
        DecomposePair_e793(f, args)
    }

    #[inline]
    pub unsafe fn apply_256a(f: *mut EqualElement_usize_equal_to_usize, args: *mut pair_const_usize_i32) -> bool {
        DecomposePair_f1c6(f, args)
    }

    #[inline]
    pub unsafe fn apply_3cf0(f: *mut EqualElement_SnapshotScopeId_b327, args: *mut pair_7fba) -> bool {
        DecomposePair_aeb7(f, args)
    }

    #[inline]
    pub unsafe fn apply_d1c0(
        f: *mut container_internal_HashElement_Hash_1_0_46bd6,
        args: *mut pair_const_State_ptr_i32,
    ) -> usize {
        DecomposePair_9332(f, args)
    }

    #[inline]
    pub unsafe fn apply_953e(
        f: *mut container_internal_HashElement_Hash_1_0_8d4a9,
        args: *mut pair_const_Regexp_ptr_i32,
    ) -> usize {
        DecomposePair_5448(f, args)
    }

    #[inline]
    pub unsafe fn apply_3d44(f: *mut HashElement_StringHash_1_0, args: *mut pair_const_string_pair_fn_fn) -> usize {
        DecomposePair_773f(f, args)
    }

    #[inline]
    pub unsafe fn apply_94c9(f: *mut HashElement_StringHash_1_0, args: *mut pair_const_string_f1fd) -> usize {
        DecomposePair_1c37(f, args)
    }

    #[inline]
    pub unsafe fn apply_9afc(
        f: *mut HashElement_Hash_FastTypeIdType_1_0,
        args: *mut pair_const_FastTypeIdType_fn,
    ) -> usize {
        DecomposePair_fff8(f, args)
    }

    #[inline]
    pub unsafe fn apply_41c9(f: *mut HashElement_Hash_i32_1_0, args: *mut pair_const_i32_i32) -> usize {
        DecomposePair_fb6a(f, args)
    }

    #[inline]
    pub unsafe fn apply_1397(f: *mut HashElement_Hash_i32_1_0, args: *mut pair_const_i32_vector_ASTNode_ptr) -> usize {
        DecomposePair_3c50(f, args)
    }

    #[inline]
    pub unsafe fn apply_982b(f: *mut HashElement_Hash_usize_1_0, args: *mut pair_const_usize_i32) -> usize {
        DecomposePair_071f(f, args)
    }

    #[inline]
    pub unsafe fn apply_9b39(f: *mut HashElement_Hash_SnapshotScopeId_1_0, args: *mut pair_7fba) -> usize {
        DecomposePair_72d6(f, args)
    }

    #[inline]
    pub unsafe fn apply_78a7(
        f: *mut raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable,
        args: *mut *mut DFA_State,
        args_3: *mut i32,
    ) -> __Cr_pair_iterator_bool_e8c7d {
        DecomposePair_bafa(f, args, args_3)
    }

    #[inline]
    pub unsafe fn value_FastTypeIdType_fn(
        kv: *mut pair_const_FastTypeIdType_fn,
    ) -> *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)> {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_i32_i32(kv: *mut pair_const_i32_i32) -> *mut i32 { &raw mut (*kv).second }

    #[inline]
    pub unsafe fn value_i32_vector_ASTNode_ptr(kv: *mut pair_const_i32_vector_ASTNode_ptr) -> *mut vector_ASTNode_ptr {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_State_ptr_i32(kv: *mut pair_const_State_ptr_i32) -> *mut i32 { &raw mut (*kv).second }

    #[inline]
    pub unsafe fn value_Regexp_ptr_i32(kv: *mut pair_const_Regexp_ptr_i32) -> *mut i32 { &raw mut (*kv).second }

    #[inline]
    pub unsafe fn value_string_unique_ptr_MoveOnlyAny(kv: *mut pair_const_string_f1fd) -> *mut unique_ptr_MoveOnlyAny {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_usize_i32(kv: *mut pair_const_usize_i32) -> *mut i32 { &raw mut (*kv).second }

    #[inline]
    pub unsafe fn value_SnapshotScopeId_1760(kv: *mut pair_7fba) -> *mut *mut SnapshotSourceScopeData {
        &raw mut (*kv).second
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_FastTypeIdType_fn {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_i32_vector_ASTNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_State_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_Regexp_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_string_pair_fn_fn {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_string_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_usize_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_SnapshotScopeId_1ee8 {
    pub _empty: u8,
}

impl FlatHashMapPolicy_FastTypeIdType_fn {
    #[inline]
    pub unsafe fn construct_6f63(
        alloc_: *mut allocator_pair_const_FastTypeIdType_fn,
        slot: *mut map_slot_type_FastTypeIdType_fn,
        args: *const FastTypeIdType,
        args_4: *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    ) {
        map_slot_policy_FastTypeIdType_fn::construct_5911(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn construct_b41c(
        alloc_: *mut allocator_pair_const_i32_i32,
        slot: *mut map_slot_type_i32_i32,
        args: *const i32,
        args_4: *mut i32,
    ) {
        map_slot_policy_i32_i32::construct_9de7(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_i32_vector_ASTNode_ptr {
    #[inline]
    pub unsafe fn construct_28bd(
        alloc_: *mut allocator_84fc,
        slot: *mut map_slot_type_i32_vector_ASTNode_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_i32_ref_42602,
        args_5: *mut tuple,
    ) {
        map_slot_policy_i32_vector_ASTNode_ptr::construct_a1ff(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn construct_3acf(
        alloc_: *mut allocator_pair_const_State_ptr_i32,
        slot: *mut map_slot_type_State_ptr_i32,
        args: *mut *mut DFA_State,
        args_4: *mut i32,
    ) {
        map_slot_policy_State_ptr_i32::construct_a0ee(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a7ca(
        alloc_: *mut allocator_pair_const_State_ptr_i32,
        slot: *mut map_slot_type_State_ptr_i32,
        args: *const *mut DFA_State,
        args_4: *mut i32,
    ) {
        map_slot_policy_State_ptr_i32::construct_d282(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn construct_d175(
        alloc_: *mut allocator_pair_const_Regexp_ptr_i32,
        slot: *mut map_slot_type_Regexp_ptr_i32,
        args: *mut *mut Regexp,
        args_4: *mut i32,
    ) {
        map_slot_policy_Regexp_ptr_i32::construct_193a(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_string_pair_fn_fn {
    #[inline]
    pub unsafe fn construct_dd9b(
        alloc_: *mut allocator_pair_const_string_pair_fn_fn,
        slot: *mut map_slot_type_string_pair_fn_fn,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_string_ref_7c4f5,
        args_5: *mut tuple_fn_ref_fn_ref,
    ) {
        map_slot_policy_string_pair_fn_fn::construct_c3f3(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny {
    #[inline]
    pub unsafe fn construct_8c13(
        alloc_: *mut allocator_8405,
        slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        args: *const piecewise_construct_t,
        args_4: *mut tuple_string_view_ref,
        args_5: *mut tuple,
    ) {
        map_slot_policy_string_unique_ptr_MoveOnlyAny::construct_298b(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn construct_da41(
        alloc_: *mut allocator_pair_const_usize_i32,
        slot: *mut map_slot_type_usize_i32,
        args: *const usize,
        args_4: *mut i32,
    ) {
        map_slot_policy_usize_i32::construct_cc98(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_SnapshotScopeId_1ee8 {
    #[inline]
    pub unsafe fn construct_9df1(
        alloc_: *mut allocator_2d65,
        slot: *mut map_slot_type_SnapshotScopeId_9cc0,
        args: *const SnapshotScopeId,
        args_4: *mut *mut SnapshotSourceScopeData,
    ) {
        map_slot_policy_SnapshotScopeId_3021::construct_75de(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_i32_vector_ASTNode_ptr {
    // Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_17b5(
        alloc_: *mut allocator_84fc,
        slot: *mut map_slot_type_i32_vector_ASTNode_ptr,
    ) -> false_type {
        map_slot_policy_i32_vector_ASTNode_ptr::destroy_9269(alloc_, slot)
    }
}

impl FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny {
    #[inline]
    pub unsafe fn destroy_b0fe(
        alloc_: *mut allocator_8405,
        slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
    ) -> false_type {
        map_slot_policy_string_unique_ptr_MoveOnlyAny::destroy_6ee0(alloc_, slot)
    }
}

impl FlatHashMapPolicy_FastTypeIdType_fn {
    #[inline]
    pub unsafe fn transfer_bca4(
        alloc_: *mut allocator_pair_const_FastTypeIdType_fn,
        new_slot: *mut map_slot_type_FastTypeIdType_fn,
        old_slot: *mut map_slot_type_FastTypeIdType_fn,
    ) -> true_type {
        map_slot_policy_FastTypeIdType_fn::transfer_b7c3(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn transfer_allocator_pair_const_i32_i32(
        alloc_: *mut allocator_pair_const_i32_i32,
        new_slot: *mut map_slot_type_i32_i32,
        old_slot: *mut map_slot_type_i32_i32,
    ) -> true_type {
        map_slot_policy_i32_i32::transfer_allocator_pair_const_i32_i32(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_i32_vector_ASTNode_ptr {
    #[inline]
    pub unsafe fn transfer_9bd2(
        alloc_: *mut allocator_84fc,
        new_slot: *mut map_slot_type_i32_vector_ASTNode_ptr,
        old_slot: *mut map_slot_type_i32_vector_ASTNode_ptr,
    ) -> false_type {
        map_slot_policy_i32_vector_ASTNode_ptr::transfer_be9f(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn transfer_c12a(
        alloc_: *mut allocator_pair_const_State_ptr_i32,
        new_slot: *mut map_slot_type_State_ptr_i32,
        old_slot: *mut map_slot_type_State_ptr_i32,
    ) -> true_type {
        map_slot_policy_State_ptr_i32::transfer_a7ad(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn transfer_9375(
        alloc_: *mut allocator_pair_const_Regexp_ptr_i32,
        new_slot: *mut map_slot_type_Regexp_ptr_i32,
        old_slot: *mut map_slot_type_Regexp_ptr_i32,
    ) -> true_type {
        map_slot_policy_Regexp_ptr_i32::transfer_e9ac(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_string_pair_fn_fn {
    #[inline]
    pub unsafe fn transfer_aa18(
        alloc_: *mut allocator_pair_const_string_pair_fn_fn,
        new_slot: *mut map_slot_type_string_pair_fn_fn,
        old_slot: *mut map_slot_type_string_pair_fn_fn,
    ) -> false_type {
        map_slot_policy_string_pair_fn_fn::transfer_5b34(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny {
    #[inline]
    pub unsafe fn transfer_db1c(
        alloc_: *mut allocator_8405,
        new_slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        old_slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
    ) -> false_type {
        map_slot_policy_string_unique_ptr_MoveOnlyAny::transfer_68c9(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn transfer_allocator_pair_const_usize_i32(
        alloc_: *mut allocator_pair_const_usize_i32,
        new_slot: *mut map_slot_type_usize_i32,
        old_slot: *mut map_slot_type_usize_i32,
    ) -> true_type {
        map_slot_policy_usize_i32::transfer_allocator_pair_const_usize_i32(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_SnapshotScopeId_1ee8 {
    #[inline]
    pub unsafe fn transfer_860a(
        alloc_: *mut allocator_2d65,
        new_slot: *mut map_slot_type_SnapshotScopeId_9cc0,
        old_slot: *mut map_slot_type_SnapshotScopeId_9cc0,
    ) -> true_type {
        map_slot_policy_SnapshotScopeId_3021::transfer_0073(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_FastTypeIdType_fn {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_FastTypeIdType_fn) -> *mut pair_const_FastTypeIdType_fn {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_i32_i32) -> *mut pair_const_i32_i32 { &raw mut (*slot).value }
}

impl FlatHashMapPolicy_i32_vector_ASTNode_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_i32_vector_ASTNode_ptr) -> *mut pair_const_i32_vector_ASTNode_ptr {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_State_ptr_i32) -> *mut pair_const_State_ptr_i32 {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_Regexp_ptr_i32) -> *mut pair_const_Regexp_ptr_i32 {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_string_pair_fn_fn {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_string_pair_fn_fn) -> *mut pair_const_string_pair_fn_fn {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_string_string {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_string_string) -> *mut pair_const_string_string {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny) -> *mut pair_const_string_f1fd {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_usize_i32) -> *mut pair_const_usize_i32 { &raw mut (*slot).value }
}

impl FlatHashMapPolicy_SnapshotScopeId_1ee8 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_SnapshotScopeId_9cc0) -> *mut pair_7fba { &raw mut (*slot).value }
}
