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

use crate::lib::__memory::allocator::{allocator, allocator_84fc};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::{pair, pair_FastTypeIdType_fn, pair_const_string_f1fd, pair_const_string_pair_fn_fn};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::vector_ASTNode_ptr;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173, __Cr_tuple_string_view_ref_c4d50, tuple_fn_ref_fn_ref};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    DecomposePair_1345, DecomposePair_72d6, DecomposePair_aeb7, DecomposePair_af1b, DecomposePair_bafa,
    DecomposePair_fff8,
};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapPolicyBase, FlatHashMapPolicy_string_pair_fn_fn,
    FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny, flat_hash_map_FastTypeIdType_a1b0,
    flat_hash_map_SnapshotScopeId_3cfc, flat_hash_map_State_ptr_i32_d9a3, flat_hash_map_dae9, flat_hash_map_i32_84a7,
    flat_hash_map_i32_i32_Hash_i32_bb20, flat_hash_map_string_f9bb,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_FastTypeIdType_9acc, EqualElement_SnapshotScopeId_b327, EqualElement_string_StringEq,
    HashElement_Hash_FastTypeIdType_1_0, HashElement_Hash_SnapshotScopeId_1_0, map_slot_policy,
    map_slot_policy_string_pair_fn_fn, map_slot_policy_string_unique_ptr_MoveOnlyAny, map_slot_type,
    map_slot_type_string_pair_fn_fn, map_slot_type_string_unique_ptr_MoveOnlyAny,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    container_internal_raw_hash_map_b3e01, raw_hash_map_9595, raw_hash_map_a222,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable,
    raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator,
};
use crate::third_party::re2::src::re2::dfa::DFA_State;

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
/// node_hash_* files.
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
impl rt::Destroy for flat_hash_map_FastTypeIdType_a1b0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_FastTypeIdType_a1b0) {
        flat_hash_map_FastTypeIdType_a1b0::absl_dtor_7a24f(this)
    }
}

impl flat_hash_map_dae9 {
    #[inline]
    pub unsafe fn absl_dtor_d6172(this: *mut Self) {
        raw_hash_map_9595::container_internal_dtor_33f32(this as *mut raw_hash_map_9595);
    }
}

impl rt::Destroy for flat_hash_map_i32_i32_Hash_i32_bb20 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_i32_i32_Hash_i32_bb20) {
        flat_hash_map_i32_i32_Hash_i32_bb20::absl_dtor_5e6f5(this)
    }
}

impl rt::Destroy for flat_hash_map_i32_84a7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_i32_84a7) { flat_hash_map_i32_84a7::absl_dtor_d633e(this) }
}

impl flat_hash_map_i32_84a7 {
    #[inline]
    pub unsafe fn absl_dtor_d633e(this: *mut Self) {
        raw_hash_map_a222::container_internal_dtor_69612(this as *mut raw_hash_map_a222);
    }
}

impl rt::Destroy for flat_hash_map_State_ptr_i32_d9a3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_State_ptr_i32_d9a3) {
        flat_hash_map_State_ptr_i32_d9a3::absl_dtor_7a24f(this)
    }
}

impl flat_hash_map_string_f9bb {
    #[inline]
    pub unsafe fn absl_dtor_42bc0(this: *mut Self) {
        container_internal_raw_hash_map_b3e01::<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny>::container_internal_dtor_a79fe(this as *mut container_internal_raw_hash_map_b3e01<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny>);
    }
}

impl rt::Destroy for flat_hash_map_SnapshotScopeId_3cfc {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_SnapshotScopeId_3cfc) {
        flat_hash_map_SnapshotScopeId_3cfc::absl_dtor_7a24f(this)
    }
}

impl FlatHashMapPolicyBase {
    #[inline]
    pub unsafe fn apply_4df4(f: *mut EqualElement_FastTypeIdType_9acc, args: *mut pair_FastTypeIdType_fn) -> bool {
        DecomposePair_af1b(f, args)
    }

    #[inline]
    pub unsafe fn apply_71cf(f: *mut EqualElement_string_StringEq, args: *mut pair_const_string_pair_fn_fn) -> bool {
        DecomposePair_1345(f, args)
    }

    #[inline]
    pub unsafe fn apply_3cf0(
        f: *mut EqualElement_SnapshotScopeId_b327,
        args: *mut pair<SnapshotScopeId, *mut SnapshotSourceScopeData>,
    ) -> bool {
        DecomposePair_aeb7(f, args)
    }

    #[inline]
    pub unsafe fn apply_9afc(f: *mut HashElement_Hash_FastTypeIdType_1_0, args: *mut pair_FastTypeIdType_fn) -> usize {
        DecomposePair_fff8(f, args)
    }

    #[inline]
    pub unsafe fn apply_9b39(
        f: *mut HashElement_Hash_SnapshotScopeId_1_0,
        args: *mut pair<SnapshotScopeId, *mut SnapshotSourceScopeData>,
    ) -> usize {
        DecomposePair_72d6(f, args)
    }

    #[inline]
    pub unsafe fn apply_78a7(
        f: *mut raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable,
        args: *mut *mut DFA_State,
        args_3: *mut i32,
    ) -> pair<raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator, bool> {
        DecomposePair_bafa(f, args, args_3)
    }
}

impl FlatHashMapPolicy_string_pair_fn_fn {
    #[inline]
    pub unsafe fn construct_dd9b(
        alloc_: *mut allocator<pair_const_string_pair_fn_fn>,
        slot: *mut map_slot_type_string_pair_fn_fn,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        args_5: *mut tuple_fn_ref_fn_ref,
    ) {
        map_slot_policy_string_pair_fn_fn::construct_c3f3(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny {
    #[inline]
    pub unsafe fn construct_8c13(
        alloc_: *mut allocator<pair_const_string_f1fd>,
        slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_string_view_ref_c4d50,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        map_slot_policy_string_unique_ptr_MoveOnlyAny::construct_298b(alloc_, slot, args, args_4, args_5);
    }

    /// Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_b0fe(
        alloc_: *mut allocator<pair_const_string_f1fd>,
        slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
    ) -> integral_constant<bool> {
        map_slot_policy_string_unique_ptr_MoveOnlyAny::destroy_6ee0(alloc_, slot)
    }

    #[inline]
    pub unsafe fn transfer_db1c(
        alloc_: *mut allocator<pair_const_string_f1fd>,
        new_slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        old_slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
    ) -> integral_constant<bool> {
        map_slot_policy_string_unique_ptr_MoveOnlyAny::transfer_68c9(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy<i32, vector_ASTNode_ptr> {
    #[inline]
    pub unsafe fn destroy_17b5(
        alloc_: *mut allocator_84fc,
        slot: *mut map_slot_type<i32, vector_ASTNode_ptr>,
    ) -> integral_constant<bool> {
        map_slot_policy::<i32, vector_ASTNode_ptr>::destroy_9269(alloc_, slot)
    }

    #[inline]
    pub unsafe fn transfer_9bd2(
        alloc_: *mut allocator_84fc,
        new_slot: *mut map_slot_type<i32, vector_ASTNode_ptr>,
        old_slot: *mut map_slot_type<i32, vector_ASTNode_ptr>,
    ) -> integral_constant<bool> {
        map_slot_policy::<i32, vector_ASTNode_ptr>::transfer_be9f(alloc_, new_slot, old_slot)
    }
}
