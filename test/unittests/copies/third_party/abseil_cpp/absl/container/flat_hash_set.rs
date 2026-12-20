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

use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::{allocator, allocator_DictionaryEntry_string};
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_a3f5, allocator_traits_allocator_string};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{vector_JsType, vector_i32, vector_u16};
use crate::lib::string::basic_string;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    DecomposeValue_162b, DecomposeValue_2927, DecomposeValue_3c43, DecomposeValue_56b7, DecomposeValue_5da0,
    DecomposeValue_60a0, DecomposeValue_8e6c, DecomposeValue_99c1, DecomposeValue_EmplaceDecomposable_State_ptr,
    DecomposeValue_EmplaceDecomposable_i32_ref, DecomposeValue_EmplaceDecomposable_i8_ref,
    DecomposeValue_EmplaceDecomposable_string_ref, DecomposeValue_EmplaceDecomposable_u16,
    DecomposeValue_EmplaceDecomposable_u32, DecomposeValue_EmplaceDecomposable_u8,
    DecomposeValue_HashElement_Hash_u16_1_0_u16_ref, DecomposeValue_HashElement_Hash_u8_1_0_u8_ref,
    DecomposeValue_bf72, DecomposeValue_c1e0, DecomposeValue_d083, DecomposeValue_e4c6, DecomposeValue_e555,
    DecomposeValue_e6be, DecomposeValue_e88e, DecomposeValue_ea22, DecomposeValue_f249, DecomposeValue_f5f0,
    DecomposeValue_fa1f, DecomposeValue_fc36,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetPolicy_DictionaryEntry_string, flat_hash_set_1d07, flat_hash_set_Prefilter_ptr_6b8e,
    flat_hash_set_a819, flat_hash_set_c918, flat_hash_set_d0ad, flat_hash_set_string_46e1,
    flat_hash_set_u16_Hash_u16_5a9f, flat_hash_set_u32_Hash_u32_99f8, flat_hash_set_u32_Hash_u32_bae3,
    flat_hash_set_u8_Hash_u8_e5c9,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement, EqualElement_0d02, EqualElement_5e64, EqualElement_i32_equal_to_u32, EqualElement_i8_equal_to_u8,
    EqualElement_string_StringEq, EqualElement_string_view_StringEq, EqualElement_u16_equal_to_u16,
    EqualElement_u8_equal_to_u8, HashElement_583b, HashElement_Hash_DictionaryEntry_string_1_0,
    HashElement_Hash_u16_1_0, HashElement_Hash_u8_1_0, HashElement_PrefilterHash_0_8, HashElement_StateHash_0_8,
    HashElement_StringHash_1_0, IsDestructionTrivial,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{StringEq, StringHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_raw_hash_set_60269, container_internal_raw_hash_set_EmplaceDecomposable_fa565,
    raw_hash_set_1128, raw_hash_set_2a54_iterator, raw_hash_set_3b56_EmplaceDecomposable, raw_hash_set_3b56_iterator,
    raw_hash_set_939e, raw_hash_set_939e_EmplaceDecomposable, raw_hash_set_939e_iterator, raw_hash_set_9456,
    raw_hash_set_9456_EmplaceDecomposable, raw_hash_set_9456_iterator, raw_hash_set_FlatHashSetPolicy_string,
    raw_hash_set_FlatHashSetPolicy_string_EmplaceDecomposable, raw_hash_set_FlatHashSetPolicy_string_iterator,
    raw_hash_set_FlatHashSetPolicy_u16_iterator, raw_hash_set_FlatHashSetPolicy_u32_iterator,
    raw_hash_set_FlatHashSetPolicy_u8_iterator, raw_hash_set_dc7d_EmplaceDecomposable, raw_hash_set_dc7d_iterator,
    raw_hash_set_ea0c, raw_hash_set_ea0c_EmplaceDecomposable, raw_hash_set_ea0c_iterator,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::re2::src::re2::dfa::{DFA_State, DFA_StateEqual};
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree_PrefilterEqual;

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
impl rt::Destroy for flat_hash_set_1d07 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_1d07) { flat_hash_set_1d07::absl_dtor_e96a7(this) }
}

impl flat_hash_set_1d07 {
    #[inline]
    pub unsafe fn absl_dtor_e96a7(this: *mut Self) {
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy_DictionaryEntry_string>::container_internal_dtor_a40c3(this as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy_DictionaryEntry_string>);
    }
}

impl rt::Destroy for flat_hash_set_a819 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_a819) { flat_hash_set_a819::absl_dtor_b5d21(this) }
}

impl flat_hash_set_a819 {
    #[inline]
    pub unsafe fn absl_dtor_b5d21(this: *mut Self) {
        raw_hash_set_9456::container_internal_dtor_c7ee2(this as *mut raw_hash_set_9456);
    }
}

impl rt::Destroy for flat_hash_set_d0ad {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_d0ad) { flat_hash_set_d0ad::absl_dtor_5ca54(this) }
}

impl flat_hash_set_d0ad {
    #[inline]
    pub unsafe fn absl_dtor_5ca54(this: *mut Self) {
        raw_hash_set_939e::container_internal_dtor_de52a(this as *mut raw_hash_set_939e);
    }
}

impl rt::Destroy for flat_hash_set_c918 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_c918) { flat_hash_set_c918::absl_dtor_676a0(this) }
}

impl flat_hash_set_c918 {
    #[inline]
    pub unsafe fn absl_dtor_676a0(this: *mut Self) {
        raw_hash_set_ea0c::container_internal_dtor_8cec4(this as *mut raw_hash_set_ea0c);
    }
}

impl rt::Destroy for flat_hash_set_Prefilter_ptr_6b8e {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_Prefilter_ptr_6b8e) {
        flat_hash_set_Prefilter_ptr_6b8e::absl_dtor_ee225(this)
    }
}

impl rt::Destroy for flat_hash_set_string_46e1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_string_46e1) { flat_hash_set_string_46e1::absl_dtor_97f28(this) }
}

impl flat_hash_set_string_46e1 {
    #[inline]
    pub unsafe fn ctor___wrap_iter_string_ptr(
        this: *mut Self,
        p1: __wrap_iter<*mut basic_string<i8>>,
        p2: __wrap_iter<*mut basic_string<i8>>,
        p3: usize,
        p4: StringHash,
        p5: StringEq,
        p6: allocator<basic_string<i8>>,
    ) {
        raw_hash_set_FlatHashSetPolicy_string::ctor___wrap_iter_string_ptr(
            this as *mut raw_hash_set_FlatHashSetPolicy_string,
            p1,
            p2,
            p3,
            p4,
            p5,
            p6,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_97f28(this: *mut Self) {
        raw_hash_set_FlatHashSetPolicy_string::container_internal_dtor_dc8b3(
            this as *mut raw_hash_set_FlatHashSetPolicy_string,
        );
    }
}

impl rt::Destroy for flat_hash_set_u8_Hash_u8_e5c9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_u8_Hash_u8_e5c9) { flat_hash_set_u8_Hash_u8_e5c9::absl_dtor_f6e0a(this) }
}

impl flat_hash_set_u8_Hash_u8_e5c9 {
    #[inline]
    pub unsafe fn absl_dtor_f6e0a(this: *mut Self) {
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u8>>::container_internal_dtor_b8e9a(
            this as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<u8>>,
        );
    }
}

impl rt::Destroy for flat_hash_set_u32_Hash_u32_99f8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_u32_Hash_u32_99f8) {
        flat_hash_set_u32_Hash_u32_99f8::absl_dtor_e4b5b(this)
    }
}

impl flat_hash_set_u32_Hash_u32_bae3 {
    #[inline]
    pub unsafe fn ctor_flat_hash_set_u32_Hash_u32_bae3_ref(this: *mut Self, p1: *const Self) {
        raw_hash_set_1128::ctor(this as *mut raw_hash_set_1128, p1 as *const raw_hash_set_1128);
    }

    #[inline]
    pub unsafe fn absl_dtor_0a5da(this: *mut Self) {
        raw_hash_set_1128::container_internal_dtor_e78a0(this as *mut raw_hash_set_1128);
    }
}

impl rt::Destroy for flat_hash_set_u16_Hash_u16_5a9f {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_u16_Hash_u16_5a9f) {
        flat_hash_set_u16_Hash_u16_5a9f::absl_dtor_50bca(this)
    }
}

impl flat_hash_set_u16_Hash_u16_5a9f {
    #[inline]
    pub unsafe fn absl_dtor_50bca(this: *mut Self) {
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy<u16>>::container_internal_dtor_ac89c(
            this as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<u16>>,
        );
    }
}

impl FlatHashSetPolicy_DictionaryEntry_string {
    #[inline]
    pub unsafe fn construct_5240(
        alloc_: *mut allocator_DictionaryEntry_string,
        slot: *mut DictionaryEntry<basic_string<i8>>,
        args: *const DictionaryEntry<basic_string<i8>>,
    ) {
        allocator_traits::<allocator_DictionaryEntry_string>::construct_b5e4(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_db71(
        alloc_: *mut allocator_DictionaryEntry_string,
        slot: *mut DictionaryEntry<basic_string<i8>>,
        args: *mut DictionaryEntry<basic_string<i8>>,
    ) {
        allocator_traits::<allocator_DictionaryEntry_string>::construct_f609(*alloc_, slot, args);
    }

    /// Return std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_allocator_DictionaryEntry_string(
        alloc_: *mut allocator_DictionaryEntry_string,
        slot: *mut DictionaryEntry<basic_string<i8>>,
    ) -> integral_constant<bool> {
        allocator_traits::<allocator_DictionaryEntry_string>::destroy_DictionaryEntry_string_0(*alloc_, slot);
        IsDestructionTrivial()
    }

    #[inline]
    pub unsafe fn apply_454b(f: *mut EqualElement_5e64, args: *mut DictionaryEntry<basic_string<i8>>) -> bool {
        DecomposeValue_fc36(f, args)
    }

    #[inline]
    pub unsafe fn apply_2a9c(
        f: *mut HashElement_Hash_DictionaryEntry_string_1_0,
        args: *mut DictionaryEntry<basic_string<i8>>,
    ) -> usize {
        DecomposeValue_e4c6(f, args)
    }

    #[inline]
    pub unsafe fn apply_7ca8(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<Self>,
        args: *const DictionaryEntry<basic_string<i8>>,
    ) -> pair<raw_hash_set_2a54_iterator, bool> {
        DecomposeValue_3c43(f, args)
    }
}

impl FlatHashSetPolicy<DictionaryEntry<vector_JsType>> {
    #[inline]
    pub unsafe fn construct_5cd9(
        alloc_: *mut allocator<DictionaryEntry<vector_JsType>>,
        slot: *mut DictionaryEntry<vector_JsType>,
        args: *const DictionaryEntry<vector_JsType>,
    ) {
        allocator_traits_a3f5::construct_371e(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn apply_7db9(f: *mut EqualElement_0d02, args: *mut DictionaryEntry<vector_JsType>) -> bool {
        DecomposeValue_e555(f, args)
    }

    #[inline]
    pub unsafe fn apply_bc7f(f: *mut HashElement_583b, args: *mut DictionaryEntry<vector_JsType>) -> usize {
        DecomposeValue_e88e(f, args)
    }

    #[inline]
    pub unsafe fn apply_e392(
        f: *mut raw_hash_set_939e_EmplaceDecomposable,
        args: *const DictionaryEntry<vector_JsType>,
    ) -> pair<raw_hash_set_939e_iterator, bool> {
        DecomposeValue_162b(f, args)
    }
}

impl FlatHashSetPolicy<basic_string<i8>> {
    #[inline]
    pub unsafe fn construct_allocator_string_string_ref(
        alloc_: *mut allocator<basic_string<i8>>,
        slot: *mut basic_string<i8>,
        args: *mut basic_string<i8>,
    ) {
        allocator_traits_allocator_string::__Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_19ab0(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_allocator_string_string(
        alloc_: *mut allocator<basic_string<i8>>,
        slot: *mut basic_string<i8>,
        args: *mut basic_string<i8>,
    ) {
        allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_1effb(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn destroy_allocator_string(
        alloc_: *mut allocator<basic_string<i8>>,
        slot: *mut basic_string<i8>,
    ) -> integral_constant<bool> {
        allocator_traits_allocator_string::destroy_string_ptr(*alloc_, slot);
        IsDestructionTrivial()
    }

    #[inline]
    pub unsafe fn apply_d1e1(f: *mut EqualElement_string_StringEq, args: *mut basic_string<i8>) -> bool {
        DecomposeValue_d083(f, args)
    }

    #[inline]
    pub unsafe fn apply_28b7(f: EqualElement_string_view_StringEq, args: *mut basic_string<i8>) -> bool {
        DecomposeValue_ea22(f, args)
    }

    #[inline]
    pub unsafe fn apply_656f(f: *mut HashElement_StringHash_1_0, args: *mut basic_string<i8>) -> usize {
        DecomposeValue_5da0(f, args)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_string_ref(
        f: *mut raw_hash_set_FlatHashSetPolicy_string_EmplaceDecomposable,
        args: *mut basic_string<i8>,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_string_iterator, bool> {
        DecomposeValue_EmplaceDecomposable_string_ref(f, args)
    }
}

impl FlatHashSetPolicy<u8> {
    #[inline]
    pub unsafe fn construct_allocator_u8_i8_ref(alloc_: *mut allocator<u8>, slot: *mut u8, args: i8) {
        allocator_traits::<allocator<u8>>::construct_allocator_u8_ref(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn apply_7be6(f: EqualElement_i8_equal_to_u8, args: *mut u8) -> bool { DecomposeValue_f5f0(f, args) }

    #[inline]
    pub unsafe fn apply_be80(f: *mut EqualElement_u8_equal_to_u8, args: *mut u8) -> bool {
        DecomposeValue_bf72(f, args)
    }

    #[inline]
    pub unsafe fn apply_HashElement_Hash_u8_1_0_u8_ref(f: *mut HashElement_Hash_u8_1_0, args: *mut u8) -> usize {
        DecomposeValue_HashElement_Hash_u8_1_0_u8_ref(f, args)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_i8_ref(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<u8>>,
        args: *const i8,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u8_iterator, bool> {
        DecomposeValue_EmplaceDecomposable_i8_ref(f, args)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_u8(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<u8>>,
        args: *mut u8,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u8_iterator, bool> {
        DecomposeValue_EmplaceDecomposable_u8(f, args)
    }
}

impl FlatHashSetPolicy<u32> {
    #[inline]
    pub unsafe fn construct_allocator_u32_i32_ref(alloc_: *mut allocator<u32>, slot: *mut u32, args: i32) {
        allocator_traits::<allocator<u32>>::construct_u32_ptr(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn apply_8a98(f: EqualElement_i32_equal_to_u32, args: *mut u32) -> bool { DecomposeValue_f249(f, args) }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_i32_ref(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<u32>>,
        args: *const i32,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u32_iterator, bool> {
        DecomposeValue_EmplaceDecomposable_i32_ref(f, args)
    }

    #[inline]
    pub unsafe fn container_internal_apply_EmplaceDecomposable_u32_EmplaceDecomposable_ref_u32_ref_585_9c68b(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<u32>>,
        args: *mut u32,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u32_iterator, bool> {
        DecomposeValue_EmplaceDecomposable_u32(f, args)
    }
}

impl FlatHashSetPolicy<DictionaryEntry<vector_i32>> {
    #[inline]
    pub unsafe fn apply_9d12(
        f: *mut raw_hash_set_9456_EmplaceDecomposable,
        args: *const DictionaryEntry<vector_i32>,
    ) -> pair<raw_hash_set_9456_iterator, bool> {
        DecomposeValue_60a0(f, args)
    }
}

impl FlatHashSetPolicy<DictionaryEntry<vector_u16>> {
    #[inline]
    pub unsafe fn apply_d1a6(
        f: *mut raw_hash_set_ea0c_EmplaceDecomposable,
        args: *const DictionaryEntry<vector_u16>,
    ) -> pair<raw_hash_set_ea0c_iterator, bool> {
        DecomposeValue_e6be(f, args)
    }
}

impl FlatHashSetPolicy<*mut DFA_State> {
    #[inline]
    pub unsafe fn apply_dada(f: EqualElement<*mut DFA_State, DFA_StateEqual>, args: *mut *mut DFA_State) -> bool {
        DecomposeValue_99c1(f, args)
    }

    #[inline]
    pub unsafe fn apply_384d(f: *mut HashElement_StateHash_0_8, args: *mut *mut DFA_State) -> usize {
        DecomposeValue_56b7(f, args)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_State_ptr(
        f: *mut raw_hash_set_3b56_EmplaceDecomposable,
        args: *mut *mut DFA_State,
    ) -> pair<raw_hash_set_3b56_iterator, bool> {
        DecomposeValue_EmplaceDecomposable_State_ptr(f, args)
    }
}

impl FlatHashSetPolicy<*mut Prefilter> {
    #[inline]
    pub unsafe fn apply_7166(
        f: EqualElement<*mut Prefilter, PrefilterTree_PrefilterEqual>,
        args: *mut *mut Prefilter,
    ) -> bool {
        DecomposeValue_8e6c(f, args)
    }

    #[inline]
    pub unsafe fn apply_437d(f: *mut HashElement_PrefilterHash_0_8, args: *mut *mut Prefilter) -> usize {
        DecomposeValue_c1e0(f, args)
    }

    #[inline]
    pub unsafe fn apply_22a1(
        f: *mut raw_hash_set_dc7d_EmplaceDecomposable,
        args: *mut *mut Prefilter,
    ) -> pair<raw_hash_set_dc7d_iterator, bool> {
        DecomposeValue_fa1f(f, args)
    }
}

impl FlatHashSetPolicy<u16> {
    #[inline]
    pub unsafe fn apply_433d(f: *mut EqualElement_u16_equal_to_u16, args: *mut u16) -> bool {
        DecomposeValue_2927(f, args)
    }

    #[inline]
    pub unsafe fn apply_HashElement_Hash_u16_1_0_u16_ref(f: *mut HashElement_Hash_u16_1_0, args: *mut u16) -> usize {
        DecomposeValue_HashElement_Hash_u16_1_0_u16_ref(f, args)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_u16(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<u16>>,
        args: *mut u16,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u16_iterator, bool> {
        DecomposeValue_EmplaceDecomposable_u16(f, args)
    }
}
