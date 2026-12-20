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

use crate::lib::__iterator::wrap_iter::__wrap_iter_string_ptr;
use crate::lib::__memory::allocator::allocator_string;
use crate::lib::__memory::allocator_traits::allocator_traits_allocator_string;
use crate::lib::__type_traits::integral_constant::false_type;
use crate::lib::string::string;
use crate::src::copies::lib::__memory::allocator::{__Cr_allocator_u16_52d2b, allocator_u32, allocator_u8};
use crate::src::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_u16_78224, allocator_traits_ZoneAllocator_u32, allocator_traits_allocator_u32,
    allocator_traits_allocator_u8,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_string_StringEq, EqualElement_string_view_StringEq, HashElement_StringHash_1_0,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_1128;
use crate::src::zone::zone_allocator::ZoneAllocator_u32;
use crate::test_::unittests::copies::lib::__memory::allocator::{
    allocator_DictionaryEntry_string, allocator_DictionaryEntry_vector_i32, allocator_DictionaryEntry_vector_u16,
    allocator_DictionaryEntry_vector_u8, allocator_Prefilter_ptr, allocator_State_ptr,
};
use crate::test_::unittests::copies::lib::__memory::allocator_traits::{
    allocator_traits_08d8, allocator_traits_a3f5, allocator_traits_allocator_DictionaryEntry_string,
    allocator_traits_allocator_Prefilter_ptr, allocator_traits_allocator_State_ptr, allocator_traits_f0ef,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    __Cr_pair_iterator_bool_065a6, __Cr_pair_iterator_bool_1aaec, __Cr_pair_iterator_bool_2fbb2,
    __Cr_pair_iterator_bool_37e7a, __Cr_pair_iterator_bool_3db24, __Cr_pair_iterator_bool_573c0,
    __Cr_pair_iterator_bool_6c0d3, __Cr_pair_iterator_bool_8a149, __Cr_pair_iterator_bool_9a77d,
    __Cr_pair_iterator_bool_ea733,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    DecomposeValue_162b, DecomposeValue_2927, DecomposeValue_3c43, DecomposeValue_3fc5, DecomposeValue_56b7,
    DecomposeValue_5da0, DecomposeValue_60a0, DecomposeValue_8c7b, DecomposeValue_8e6c, DecomposeValue_99c1,
    DecomposeValue_EmplaceDecomposable_State_ptr, DecomposeValue_EmplaceDecomposable_i32_ref,
    DecomposeValue_EmplaceDecomposable_i8_ref, DecomposeValue_EmplaceDecomposable_string_ref,
    DecomposeValue_EmplaceDecomposable_u16, DecomposeValue_EmplaceDecomposable_u32,
    DecomposeValue_EmplaceDecomposable_u8, DecomposeValue_HashElement_Hash_u16_1_0_u16_ref,
    DecomposeValue_HashElement_Hash_u8_1_0_u8_ref, DecomposeValue_b7dd, DecomposeValue_bf72, DecomposeValue_c1e0,
    DecomposeValue_d083, DecomposeValue_d12d, DecomposeValue_e4c6, DecomposeValue_e555, DecomposeValue_e6be,
    DecomposeValue_e88e, DecomposeValue_ea22, DecomposeValue_f249, DecomposeValue_f5f0, DecomposeValue_fa1f,
    DecomposeValue_fc36, EqualElement_0d02, EqualElement_106c, EqualElement_5e64,
    EqualElement_Prefilter_ptr_PrefilterEqual, EqualElement_State_ptr_StateEqual, EqualElement_c743,
    EqualElement_i32_equal_to_u32, EqualElement_i8_equal_to_u8, EqualElement_u16_equal_to_u16,
    EqualElement_u8_equal_to_u8, HashElement_583b, HashElement_586e, HashElement_9783,
    HashElement_Hash_DictionaryEntry_string_1_0, HashElement_Hash_u16_1_0, HashElement_Hash_u8_1_0,
    HashElement_PrefilterHash_0_8, HashElement_StateHash_0_8, IsDestructionTrivial_1553, IsDestructionTrivial_15f8,
    IsDestructionTrivial_94b2, IsDestructionTrivial_allocator_string_string, IsDestructionTrivial_d80f,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_2a54, raw_hash_set_2a54_EmplaceDecomposable, raw_hash_set_3b56, raw_hash_set_3b56_EmplaceDecomposable,
    raw_hash_set_939e, raw_hash_set_939e_EmplaceDecomposable, raw_hash_set_9456, raw_hash_set_9456_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_string, raw_hash_set_FlatHashSetPolicy_string_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_u16, raw_hash_set_FlatHashSetPolicy_u16_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_u32, raw_hash_set_FlatHashSetPolicy_u32_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_u8, raw_hash_set_FlatHashSetPolicy_u8_EmplaceDecomposable, raw_hash_set_dc7d,
    raw_hash_set_dc7d_EmplaceDecomposable, raw_hash_set_ea0c, raw_hash_set_ea0c_EmplaceDecomposable,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy_u32, flat_hash_set_u32_Hash_u32_bae3,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{StringEq, StringHash};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
};
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::prefilter::Prefilter;

// -----------------------------------------------------------------------------
// absl::flat_hash_set
// -----------------------------------------------------------------------------
//
// An `absl::flat_hash_set<T>` is an unordered associative container which has
// been optimized for both speed and memory footprint in most common use cases.
// Its interface is similar to that of `std::unordered_set<T>` with the
// following notable differences:
//
// * Requires keys that are MoveConstructible
// * Supports heterogeneous lookup, through `find()` and `insert()`, provided
//   that the set is provided a compatible heterogeneous hashing function and
//   equality operator. See below for details.
// * Invalidates any references and pointers to elements within the table after
//   `rehash()` and when the table is moved.
// * Contains a `capacity()` member function indicating the number of element
//   slots (open, deleted, and empty) within the hash set.
// * Returns `void` from the `erase(iterator)` overload.
// * Constructors accept reservation size as an optional argument instead of
//   bucket count. Reservation size is the number of elements that fits in the
//   set before rehash.
// * insert/emplace and other modification functions return special iterator
//   that doesn't support iteration. std::next(it) for such iterators would
//   always point to the end().
//
// By default, `flat_hash_set` uses the `absl::Hash` hashing framework. All
// fundamental and Abseil types that support the `absl::Hash` framework have a
// compatible equality operator for comparing insertions into `flat_hash_set`.
// If your type is not yet supported by the `absl::Hash` framework, see
// absl/hash/hash.h for information on extending Abseil hashing to user-defined
// types.
//
// Using `absl::flat_hash_set` at interface boundaries in dynamically loaded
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
// NOTE: A `flat_hash_set` stores its keys directly inside its implementation
// array to avoid memory indirection. Because a `flat_hash_set` is designed to
// move data when rehashed, set keys will not retain pointer stability. If you
// require pointer stability, consider using
// `absl::flat_hash_set<std::unique_ptr<T>>`. If your type is not moveable and
// you require pointer stability, consider `absl::node_hash_set` instead.
//
// PERFORMANCE WARNING: Erasure & sparsity can negatively affect performance:
//  * Iteration takes O(capacity) time, not O(size).
//  * erase() slows down begin() and ++iterator.
//  * Capacity only shrinks on rehash() or clear() -- not on erase().
//
// Example:
//
//   // Create a flat hash set of three strings
//   absl::flat_hash_set<std::string> ducks =
//     {"huey", "dewey", "louie"};
//
//   // Insert a new element into the flat hash set
//   ducks.insert("donald");
//
//   // Force a rehash of the flat hash set
//   ducks.rehash(0);
//
//   // See if "dewey" is present
//   if (ducks.contains("dewey")) {
//     std::cout << "We found dewey!" << std::endl;
//   }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_1d07 {
    pub base: raw_hash_set_2a54,
}

impl rt::Destroy for flat_hash_set_1d07 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_1d07) { flat_hash_set_1d07::dtor(this) }
}

impl flat_hash_set_1d07 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_2a54::dtor(this as *mut raw_hash_set_2a54); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_a819 {
    pub base: raw_hash_set_9456,
}

impl rt::Destroy for flat_hash_set_a819 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_a819) { flat_hash_set_a819::dtor(this) }
}

impl flat_hash_set_a819 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_9456::dtor(this as *mut raw_hash_set_9456); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_d0ad {
    pub base: raw_hash_set_939e,
}

impl rt::Destroy for flat_hash_set_d0ad {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_d0ad) { flat_hash_set_d0ad::dtor(this) }
}

impl flat_hash_set_d0ad {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_939e::dtor(this as *mut raw_hash_set_939e); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_c918 {
    pub base: raw_hash_set_ea0c,
}

impl rt::Destroy for flat_hash_set_c918 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_c918) { flat_hash_set_c918::dtor(this) }
}

impl flat_hash_set_c918 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_ea0c::dtor(this as *mut raw_hash_set_ea0c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_State_ptr_5084 {
    pub base: raw_hash_set_3b56,
}

impl flat_hash_set_State_ptr_5084 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_3b56::dtor(this as *mut raw_hash_set_3b56); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_Prefilter_ptr_6b8e {
    pub base: raw_hash_set_dc7d,
}

impl rt::Destroy for flat_hash_set_Prefilter_ptr_6b8e {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_Prefilter_ptr_6b8e) { flat_hash_set_Prefilter_ptr_6b8e::dtor(this) }
}

impl flat_hash_set_Prefilter_ptr_6b8e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_dc7d::dtor(this as *mut raw_hash_set_dc7d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_string_46e1 {
    pub base: raw_hash_set_FlatHashSetPolicy_string,
}

impl rt::Destroy for flat_hash_set_string_46e1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_string_46e1) { flat_hash_set_string_46e1::dtor(this) }
}

impl flat_hash_set_string_46e1 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: __wrap_iter_string_ptr,
        p2: __wrap_iter_string_ptr,
        p3: usize,
        p4: StringHash,
        p5: StringEq,
        p6: allocator_string,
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
    pub unsafe fn dtor(this: *mut Self) {
        raw_hash_set_FlatHashSetPolicy_string::dtor(this as *mut raw_hash_set_FlatHashSetPolicy_string);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_u8_Hash_u8_e5c9 {
    pub base: raw_hash_set_FlatHashSetPolicy_u8,
}

impl rt::Destroy for flat_hash_set_u8_Hash_u8_e5c9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_u8_Hash_u8_e5c9) { flat_hash_set_u8_Hash_u8_e5c9::dtor(this) }
}

impl flat_hash_set_u8_Hash_u8_e5c9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        raw_hash_set_FlatHashSetPolicy_u8::dtor(this as *mut raw_hash_set_FlatHashSetPolicy_u8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_u32_Hash_u32_99f8 {
    pub base: raw_hash_set_FlatHashSetPolicy_u32,
}

impl rt::Destroy for flat_hash_set_u32_Hash_u32_99f8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_u32_Hash_u32_99f8) { flat_hash_set_u32_Hash_u32_99f8::dtor(this) }
}

impl flat_hash_set_u32_Hash_u32_99f8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        raw_hash_set_FlatHashSetPolicy_u32::dtor(this as *mut raw_hash_set_FlatHashSetPolicy_u32);
    }
}

impl flat_hash_set_u32_Hash_u32_bae3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        raw_hash_set_1128::ctor(this as *mut raw_hash_set_1128, p1 as *const raw_hash_set_1128);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_1128::dtor(this as *mut raw_hash_set_1128); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_u16_Hash_u16_5a9f {
    pub base: raw_hash_set_FlatHashSetPolicy_u16,
}

impl rt::Destroy for flat_hash_set_u16_Hash_u16_5a9f {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_u16_Hash_u16_5a9f) { flat_hash_set_u16_Hash_u16_5a9f::dtor(this) }
}

impl flat_hash_set_u16_Hash_u16_5a9f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        raw_hash_set_FlatHashSetPolicy_u16::dtor(this as *mut raw_hash_set_FlatHashSetPolicy_u16);
    }
}

impl flat_hash_set_1d07 {
    // Constructors and Assignment Operators
    //
    // A flat_hash_set supports the same overload set as `std::unordered_set`
    // for construction and assignment:
    //
    // *  Default constructor
    //
    //    // No allocation for the table's elements is made.
    //    absl::flat_hash_set<std::string> set1;
    //
    // * Initializer List constructor
    //
    //   absl::flat_hash_set<std::string> set2 =
    //       {{"huey"}, {"dewey"}, {"louie"},};
    //
    // * Copy constructor
    //
    //   absl::flat_hash_set<std::string> set3(set2);
    //
    // * Copy assignment operator
    //
    //   // Hash functor and Comparator are copied as well
    //   absl::flat_hash_set<std::string> set4;
    //   set4 = set3;
    //
    // * Move constructor
    //
    //   // Move is guaranteed efficient
    //   absl::flat_hash_set<std::string> set5(std::move(set4));
    //
    //   // After the move, set4 is in a valid but unspecified state. The only
    //   // operations guaranteed to be safe on a moved-from set are destruction,
    //   // assignment, and clear(). Any other operation (e.g. size(), empty(),
    //   // iteration) results in undefined behavior.
    //
    // * Move assignment operator
    //
    //   // May be efficient if allocators are compatible
    //   absl::flat_hash_set<std::string> set6;
    //   set6 = std::move(set5);
    //
    //   // Same moved-from guarantees apply to set5 after this operation.
    //
    // * Range constructor
    //
    //   std::vector<std::string> v = {"a", "b"};
    //   absl::flat_hash_set<std::string> set7(v.begin(), v.end());
    //
    // * from_range constructor (C++23)
    //
    //   std::vector<std::string> v = {"a", "b"};
    //   absl::flat_hash_set<std::string> set8(std::from_range, v);
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_2a54::new() } }
}

impl flat_hash_set_a819 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_9456::new() } }
}

impl flat_hash_set_d0ad {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_939e::new() } }
}

impl flat_hash_set_c918 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_ea0c::new() } }
}

impl flat_hash_set_State_ptr_5084 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_3b56::new() } }
}

impl flat_hash_set_Prefilter_ptr_6b8e {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_dc7d::new() } }
}

impl flat_hash_set_u8_Hash_u8_e5c9 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_FlatHashSetPolicy_u8::new() } }
}

impl flat_hash_set_u32_Hash_u32_99f8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_FlatHashSetPolicy_u32::new() } }
}

impl flat_hash_set_u16_Hash_u16_5a9f {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_FlatHashSetPolicy_u16::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_DictionaryEntry_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_DictionaryEntry_vector_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_DictionaryEntry_vector_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_DictionaryEntry_vector_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_State_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_Prefilter_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_u16 {
    pub _empty: u8,
}

impl FlatHashSetPolicy_DictionaryEntry_string {
    #[inline]
    pub unsafe fn construct_5240(
        alloc_: *mut allocator_DictionaryEntry_string,
        slot: *mut DictionaryEntry_string,
        args: *const DictionaryEntry_string,
    ) {
        allocator_traits_allocator_DictionaryEntry_string::construct_b5e4(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_db71(
        alloc_: *mut allocator_DictionaryEntry_string,
        slot: *mut DictionaryEntry_string,
        args: *mut DictionaryEntry_string,
    ) {
        allocator_traits_allocator_DictionaryEntry_string::construct_f609(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_DictionaryEntry_vector_i32 {
    #[inline]
    pub unsafe fn construct_5465(
        alloc_: *mut allocator_DictionaryEntry_vector_i32,
        slot: *mut DictionaryEntry_vector_i32,
        args: *const DictionaryEntry_vector_i32,
    ) {
        allocator_traits_08d8::construct_3603(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_8adc(
        alloc_: *mut allocator_DictionaryEntry_vector_i32,
        slot: *mut DictionaryEntry_vector_i32,
        args: *mut DictionaryEntry_vector_i32,
    ) {
        allocator_traits_08d8::construct_9287(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_DictionaryEntry_vector_u8 {
    #[inline]
    pub unsafe fn construct_5cd9(
        alloc_: *mut allocator_DictionaryEntry_vector_u8,
        slot: *mut DictionaryEntry_vector_u8,
        args: *const DictionaryEntry_vector_u8,
    ) {
        allocator_traits_a3f5::construct_371e(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_1590(
        alloc_: *mut allocator_DictionaryEntry_vector_u8,
        slot: *mut DictionaryEntry_vector_u8,
        args: *mut DictionaryEntry_vector_u8,
    ) {
        allocator_traits_a3f5::construct_bd93(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_DictionaryEntry_vector_u16 {
    #[inline]
    pub unsafe fn construct_66f8(
        alloc_: *mut allocator_DictionaryEntry_vector_u16,
        slot: *mut DictionaryEntry_vector_u16,
        args: *const DictionaryEntry_vector_u16,
    ) {
        allocator_traits_f0ef::construct_6f91(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_214c(
        alloc_: *mut allocator_DictionaryEntry_vector_u16,
        slot: *mut DictionaryEntry_vector_u16,
        args: *mut DictionaryEntry_vector_u16,
    ) {
        allocator_traits_f0ef::construct_2d7e(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_State_ptr {
    #[inline]
    pub unsafe fn construct_allocator_State_ptr_State_ptr(
        alloc_: *mut allocator_State_ptr,
        slot: *mut *mut DFA_State,
        args: *mut DFA_State,
    ) {
        allocator_traits_allocator_State_ptr::construct_State_ptr_State_ptr_0(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_Prefilter_ptr {
    #[inline]
    pub unsafe fn construct_e5e7(
        alloc_: *mut allocator_Prefilter_ptr,
        slot: *mut *mut Prefilter,
        args: *mut Prefilter,
    ) {
        allocator_traits_allocator_Prefilter_ptr::construct_Prefilter_ptr_d39a(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn construct_allocator_string_string_ref(
        alloc_: *mut allocator_string,
        slot: *mut string,
        args: *mut string,
    ) {
        allocator_traits_allocator_string::__Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_19ab0(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_allocator_string_string(
        alloc_: *mut allocator_string,
        slot: *mut string,
        args: *mut string,
    ) {
        allocator_traits_allocator_string::__Cr_construct_string_string_0_allocator_string_ref_string_ptr_string_ref_361_ca027(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn construct_allocator_u8_i8_ref(alloc_: *mut allocator_u8, slot: *mut u8, args: i8) {
        allocator_traits_allocator_u8::__Cr_construct_u8_i8_ref_0_allocator_u8_ref_u8_ptr_i8_ref_361_d7af2(
            *alloc_, slot, args,
        );
    }

    #[inline]
    pub unsafe fn construct_allocator_u8_u8(alloc_: *mut allocator_u8, slot: *mut u8, args: u8) {
        allocator_traits_allocator_u8::construct_u8_u8_0(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn construct_allocator_u32_i32_ref(alloc_: *mut allocator_u32, slot: *mut u32, args: i32) {
        allocator_traits_allocator_u32::construct_u32_i32_ref_0(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_allocator_u32_u32(alloc_: *mut allocator_u32, slot: *mut u32, args: u32) {
        allocator_traits_allocator_u32::construct_u32_u32_0(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_ZoneAllocator_u32_u32_ref(alloc_: *mut ZoneAllocator_u32, slot: *mut u32, args: u32) {
        allocator_traits_ZoneAllocator_u32::construct_u32_u32_ref_0(alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn construct_allocator_u16_u16(alloc_: *mut __Cr_allocator_u16_52d2b, slot: *mut u16, args: u16) {
        __Cr_allocator_traits_allocator_u16_78224::construct_u16_u16_0(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_DictionaryEntry_string {
    // Return std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_allocator_DictionaryEntry_string(
        alloc_: *mut allocator_DictionaryEntry_string,
        slot: *mut DictionaryEntry_string,
    ) -> false_type {
        allocator_traits_allocator_DictionaryEntry_string::destroy_DictionaryEntry_string_0(*alloc_, slot);
        IsDestructionTrivial_15f8()
    }
}

impl FlatHashSetPolicy_DictionaryEntry_vector_i32 {
    #[inline]
    pub unsafe fn destroy_56cd(
        alloc_: *mut allocator_DictionaryEntry_vector_i32,
        slot: *mut DictionaryEntry_vector_i32,
    ) -> false_type {
        allocator_traits_08d8::destroy_DictionaryEntry_vector_i32_0(*alloc_, slot);
        IsDestructionTrivial_d80f()
    }
}

impl FlatHashSetPolicy_DictionaryEntry_vector_u8 {
    #[inline]
    pub unsafe fn destroy_2944(
        alloc_: *mut allocator_DictionaryEntry_vector_u8,
        slot: *mut DictionaryEntry_vector_u8,
    ) -> false_type {
        allocator_traits_a3f5::destroy_DictionaryEntry_vector_u8_0(*alloc_, slot);
        IsDestructionTrivial_1553()
    }
}

impl FlatHashSetPolicy_DictionaryEntry_vector_u16 {
    #[inline]
    pub unsafe fn destroy_821b(
        alloc_: *mut allocator_DictionaryEntry_vector_u16,
        slot: *mut DictionaryEntry_vector_u16,
    ) -> false_type {
        allocator_traits_f0ef::destroy_DictionaryEntry_vector_u16_0(*alloc_, slot);
        IsDestructionTrivial_94b2()
    }
}

impl FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn destroy_allocator_string(alloc_: *mut allocator_string, slot: *mut string) -> false_type {
        allocator_traits_allocator_string::__Cr_destroy_string_0_allocator_string_ref_string_ptr_372_51522(
            *alloc_, slot,
        );
        IsDestructionTrivial_allocator_string_string()
    }
}

impl FlatHashSetPolicy_DictionaryEntry_string {
    #[inline]
    pub unsafe fn element(slot: *mut DictionaryEntry_string) -> *mut DictionaryEntry_string { slot }
}

impl FlatHashSetPolicy_DictionaryEntry_vector_i32 {
    #[inline]
    pub unsafe fn element(slot: *mut DictionaryEntry_vector_i32) -> *mut DictionaryEntry_vector_i32 { slot }
}

impl FlatHashSetPolicy_DictionaryEntry_vector_u8 {
    #[inline]
    pub unsafe fn element(slot: *mut DictionaryEntry_vector_u8) -> *mut DictionaryEntry_vector_u8 { slot }
}

impl FlatHashSetPolicy_DictionaryEntry_vector_u16 {
    #[inline]
    pub unsafe fn element(slot: *mut DictionaryEntry_vector_u16) -> *mut DictionaryEntry_vector_u16 { slot }
}

impl FlatHashSetPolicy_State_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut *mut DFA_State) -> *mut *mut DFA_State { slot }
}

impl FlatHashSetPolicy_Prefilter_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut *mut Prefilter) -> *mut *mut Prefilter { slot }
}

impl FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn element(slot: *mut string) -> *mut string { slot }
}

impl FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn element(slot: *mut u8) -> *mut u8 { slot }
}

impl FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn element(slot: *mut u16) -> *mut u16 { slot }
}

impl FlatHashSetPolicy_DictionaryEntry_string {
    #[inline]
    pub unsafe fn apply_454b(f: *mut EqualElement_5e64, args: *mut DictionaryEntry_string) -> bool {
        DecomposeValue_fc36(f, args)
    }

    #[inline]
    pub unsafe fn apply_2a9c(
        f: *mut HashElement_Hash_DictionaryEntry_string_1_0,
        args: *mut DictionaryEntry_string,
    ) -> usize {
        DecomposeValue_e4c6(f, args)
    }

    #[inline]
    pub unsafe fn apply_7ca8(
        f: *mut raw_hash_set_2a54_EmplaceDecomposable,
        args: *const DictionaryEntry_string,
    ) -> __Cr_pair_iterator_bool_ea733 {
        DecomposeValue_3c43(f, args)
    }
}

impl FlatHashSetPolicy_DictionaryEntry_vector_i32 {
    #[inline]
    pub unsafe fn apply_88dd(f: *mut EqualElement_c743, args: *mut DictionaryEntry_vector_i32) -> bool {
        DecomposeValue_3fc5(f, args)
    }

    #[inline]
    pub unsafe fn apply_26b3(f: *mut HashElement_9783, args: *mut DictionaryEntry_vector_i32) -> usize {
        DecomposeValue_d12d(f, args)
    }

    #[inline]
    pub unsafe fn apply_9d12(
        f: *mut raw_hash_set_9456_EmplaceDecomposable,
        args: *const DictionaryEntry_vector_i32,
    ) -> __Cr_pair_iterator_bool_8a149 {
        DecomposeValue_60a0(f, args)
    }
}

impl FlatHashSetPolicy_DictionaryEntry_vector_u8 {
    #[inline]
    pub unsafe fn apply_7db9(f: *mut EqualElement_0d02, args: *mut DictionaryEntry_vector_u8) -> bool {
        DecomposeValue_e555(f, args)
    }

    #[inline]
    pub unsafe fn apply_bc7f(f: *mut HashElement_583b, args: *mut DictionaryEntry_vector_u8) -> usize {
        DecomposeValue_e88e(f, args)
    }

    #[inline]
    pub unsafe fn apply_e392(
        f: *mut raw_hash_set_939e_EmplaceDecomposable,
        args: *const DictionaryEntry_vector_u8,
    ) -> __Cr_pair_iterator_bool_37e7a {
        DecomposeValue_162b(f, args)
    }
}

impl FlatHashSetPolicy_DictionaryEntry_vector_u16 {
    #[inline]
    pub unsafe fn apply_5535(f: *mut EqualElement_106c, args: *mut DictionaryEntry_vector_u16) -> bool {
        DecomposeValue_b7dd(f, args)
    }

    #[inline]
    pub unsafe fn apply_53bd(f: *mut HashElement_586e, args: *mut DictionaryEntry_vector_u16) -> usize {
        DecomposeValue_8c7b(f, args)
    }

    #[inline]
    pub unsafe fn apply_d1a6(
        f: *mut raw_hash_set_ea0c_EmplaceDecomposable,
        args: *const DictionaryEntry_vector_u16,
    ) -> __Cr_pair_iterator_bool_2fbb2 {
        DecomposeValue_e6be(f, args)
    }
}

impl FlatHashSetPolicy_State_ptr {
    #[inline]
    pub unsafe fn apply_dada(f: EqualElement_State_ptr_StateEqual, args: *mut *mut DFA_State) -> bool {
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
    ) -> __Cr_pair_iterator_bool_3db24 {
        DecomposeValue_EmplaceDecomposable_State_ptr(f, args)
    }
}

impl FlatHashSetPolicy_Prefilter_ptr {
    #[inline]
    pub unsafe fn apply_7166(f: EqualElement_Prefilter_ptr_PrefilterEqual, args: *mut *mut Prefilter) -> bool {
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
    ) -> __Cr_pair_iterator_bool_1aaec {
        DecomposeValue_fa1f(f, args)
    }
}

impl FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn apply_d1e1(f: *mut EqualElement_string_StringEq, args: *mut string) -> bool {
        DecomposeValue_d083(f, args)
    }

    #[inline]
    pub unsafe fn apply_28b7(f: *mut EqualElement_string_view_StringEq, args: *mut string) -> bool {
        DecomposeValue_ea22(f, args)
    }

    #[inline]
    pub unsafe fn apply_656f(f: *mut HashElement_StringHash_1_0, args: *mut string) -> usize {
        DecomposeValue_5da0(f, args)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_string_ref(
        f: *mut raw_hash_set_FlatHashSetPolicy_string_EmplaceDecomposable,
        args: *mut string,
    ) -> __Cr_pair_iterator_bool_9a77d {
        DecomposeValue_EmplaceDecomposable_string_ref(f, args)
    }
}

impl FlatHashSetPolicy_u8 {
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
        f: *mut raw_hash_set_FlatHashSetPolicy_u8_EmplaceDecomposable,
        args: *const i8,
    ) -> __Cr_pair_iterator_bool_6c0d3 {
        DecomposeValue_EmplaceDecomposable_i8_ref(f, args)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_u8(
        f: *mut raw_hash_set_FlatHashSetPolicy_u8_EmplaceDecomposable,
        args: *mut u8,
    ) -> __Cr_pair_iterator_bool_6c0d3 {
        DecomposeValue_EmplaceDecomposable_u8(f, args)
    }
}

impl FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn apply_8a98(f: EqualElement_i32_equal_to_u32, args: *mut u32) -> bool { DecomposeValue_f249(f, args) }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_i32_ref(
        f: *mut raw_hash_set_FlatHashSetPolicy_u32_EmplaceDecomposable,
        args: *const i32,
    ) -> __Cr_pair_iterator_bool_065a6 {
        DecomposeValue_EmplaceDecomposable_i32_ref(f, args)
    }

    #[inline]
    pub unsafe fn container_internal_apply_EmplaceDecomposable_u32_EmplaceDecomposable_ref_u32_ref_585_9c68b(
        f: *mut raw_hash_set_FlatHashSetPolicy_u32_EmplaceDecomposable,
        args: *mut u32,
    ) -> __Cr_pair_iterator_bool_065a6 {
        DecomposeValue_EmplaceDecomposable_u32(f, args)
    }
}

impl FlatHashSetPolicy_u16 {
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
        f: *mut raw_hash_set_FlatHashSetPolicy_u16_EmplaceDecomposable,
        args: *mut u16,
    ) -> __Cr_pair_iterator_bool_573c0 {
        DecomposeValue_EmplaceDecomposable_u16(f, args)
    }
}
