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

use crate::experimental::redline::copies::lib::__iterator::wrap_iter::__wrap_iter_const_Binding_ptr_ptr;
use crate::experimental::redline::copies::lib::__memory::allocator::{
    allocator_Binding_ptr, allocator_const_Binding_ptr, allocator_const_Node_ptr,
};
use crate::experimental::redline::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_Binding_ptr, allocator_traits_allocator_const_Binding_ptr,
    allocator_traits_allocator_const_Node_ptr,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    __Cr_pair_iterator_bool_417eb, __Cr_pair_iterator_bool_4edbe, __Cr_pair_iterator_bool_941b1,
    __Cr_pair_iterator_bool_c777e,
};
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    DecomposeValue_0fd1, DecomposeValue_416f, DecomposeValue_46fb, DecomposeValue_5ade, DecomposeValue_5be1,
    DecomposeValue_95b1, DecomposeValue_EmplaceDecomposable_Binding_ptr,
    DecomposeValue_EmplaceDecomposable_Node_ptr_ref, DecomposeValue_EmplaceDecomposable_string_view,
    DecomposeValue_b5bf, DecomposeValue_b818, DecomposeValue_b853, DecomposeValue_b8bb, DecomposeValue_e8ce,
    DecomposeValue_f05f, EqualElement_Identifier_ptr_Eq, EqualElement_Node_ptr_Eq,
    container_internal_EqualElement_Binding_ptr_Eq_12aac, container_internal_EqualElement_Binding_ptr_Eq_ead08,
    container_internal_HashElement_Hash_1_0_543a9, container_internal_HashElement_Hash_1_0_87fa2,
    container_internal_HashElement_Hash_1_0_fd2cf,
};
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEq_const_Binding_ptr_Eq, HashEq_const_Binding_ptr_Hash,
};
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_FlatHashSetPolicy_Binding_ptr, raw_hash_set_FlatHashSetPolicy_Binding_ptr_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_const_Node_ptr, raw_hash_set_FlatHashSetPolicy_const_Node_ptr_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_string_view, raw_hash_set_FlatHashSetPolicy_string_view_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_string_view_const_iterator, raw_hash_set_f1e5,
    raw_hash_set_f1e5_EmplaceDecomposable,
};
use crate::experimental::redline::fast::ast::Node;
use crate::experimental::redline::fast::scope::Binding;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__memory::allocator::allocator_string_view;
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_allocator_string_view;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_string_StringEq, EqualElement_string_view_StringEq, HashElement_StringHash_1_0,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{StringEq, StringHash};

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
pub struct flat_hash_set_cc20 {
    pub base: raw_hash_set_f1e5,
}

impl rt::Destroy for flat_hash_set_cc20 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_cc20) { flat_hash_set_cc20::dtor(this) }
}

impl flat_hash_set_cc20 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: __wrap_iter_const_Binding_ptr_ptr,
        p2: __wrap_iter_const_Binding_ptr_ptr,
        p3: usize,
        p4: HashEq_const_Binding_ptr_Hash,
        p5: HashEq_const_Binding_ptr_Eq,
        p6: allocator_const_Binding_ptr,
    ) {
        raw_hash_set_f1e5::ctor_f317(this as *mut raw_hash_set_f1e5, p1, p2, p3, p4, p5, p6);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_f1e5::dtor(this as *mut raw_hash_set_f1e5); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_const_Node_ptr_d57b {
    pub base: raw_hash_set_FlatHashSetPolicy_const_Node_ptr,
}

impl rt::Destroy for flat_hash_set_const_Node_ptr_d57b {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_const_Node_ptr_d57b) { flat_hash_set_const_Node_ptr_d57b::dtor(this) }
}

impl flat_hash_set_const_Node_ptr_d57b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        raw_hash_set_FlatHashSetPolicy_const_Node_ptr::dtor(this as *mut raw_hash_set_FlatHashSetPolicy_const_Node_ptr);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_Binding_ptr_Hash_6e52 {
    pub base: raw_hash_set_FlatHashSetPolicy_Binding_ptr,
}

impl rt::Destroy for flat_hash_set_Binding_ptr_Hash_6e52 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_Binding_ptr_Hash_6e52) {
        flat_hash_set_Binding_ptr_Hash_6e52::dtor(this)
    }
}

impl flat_hash_set_Binding_ptr_Hash_6e52 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        raw_hash_set_FlatHashSetPolicy_Binding_ptr::dtor(this as *mut raw_hash_set_FlatHashSetPolicy_Binding_ptr);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_string_view_8258 {
    pub base: raw_hash_set_FlatHashSetPolicy_string_view,
}

impl rt::Destroy for flat_hash_set_string_view_8258 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_string_view_8258) { flat_hash_set_string_view_8258::dtor(this) }
}

impl flat_hash_set_string_view_8258 {
    #[inline]
    pub unsafe fn new_flat_hash_set_string_view_8258_ref(p1: *mut Self) -> Self {
        Self {
            base: raw_hash_set_FlatHashSetPolicy_string_view::new_raw_hash_set_FlatHashSetPolicy_string_view_ref(
                p1 as *mut raw_hash_set_FlatHashSetPolicy_string_view,
            ),
        }
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
        p2: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
        p3: usize,
        p4: *const StringHash,
        p5: *const StringEq,
        p6: *const allocator_string_view,
    ) {
        raw_hash_set_FlatHashSetPolicy_string_view::ctor_const_iterator(
            this as *mut raw_hash_set_FlatHashSetPolicy_string_view,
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
        raw_hash_set_FlatHashSetPolicy_string_view::dtor(this as *mut raw_hash_set_FlatHashSetPolicy_string_view);
    }
}

impl flat_hash_set_const_Node_ptr_d57b {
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
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_FlatHashSetPolicy_const_Node_ptr::new() } }
}

impl flat_hash_set_Binding_ptr_Hash_6e52 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_FlatHashSetPolicy_Binding_ptr::new() } }
}

impl flat_hash_set_string_view_8258 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_FlatHashSetPolicy_string_view::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_const_Binding_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_const_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_Binding_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_string_view {
    pub _empty: u8,
}

impl FlatHashSetPolicy_const_Binding_ptr {
    #[inline]
    pub unsafe fn construct_a9ef(
        alloc_: *mut allocator_const_Binding_ptr,
        slot: *mut *const Binding,
        args: *mut Binding,
    ) {
        allocator_traits_allocator_const_Binding_ptr::construct_6304(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn construct_cdfe(alloc_: *mut allocator_const_Node_ptr, slot: *mut *const Node, args: *mut Node) {
        allocator_traits_allocator_const_Node_ptr::construct_const_Node_ptr_Node_ptr_ref_0(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn construct_f364(alloc_: *mut allocator_Binding_ptr, slot: *mut *mut Binding, args: *mut Binding) {
        allocator_traits_allocator_Binding_ptr::construct_Binding_ptr_Binding_ptr_0(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn construct_d739(alloc_: *mut allocator_string_view, slot: *mut string_view, args: string_view) {
        allocator_traits_allocator_string_view::construct_string_view_string_view_ref_0(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_0180(alloc_: *mut allocator_string_view, slot: *mut string_view, args: string_view) {
        allocator_traits_allocator_string_view::construct_string_view_string_view_0(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_const_Binding_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut *const Binding) -> *mut *const Binding { slot }
}

impl FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut *const Node) -> *mut *const Node { slot }
}

impl FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut *mut Binding) -> *mut *mut Binding { slot }
}

impl FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn element(slot: *mut string_view) -> *mut string_view { slot }
}

impl FlatHashSetPolicy_const_Binding_ptr {
    #[inline]
    pub unsafe fn apply_f334(
        f: *mut container_internal_EqualElement_Binding_ptr_Eq_12aac,
        args: *mut *const Binding,
    ) -> bool {
        DecomposeValue_5be1(f, args)
    }

    #[inline]
    pub unsafe fn apply_9f12(
        f: *mut container_internal_HashElement_Hash_1_0_87fa2,
        args: *mut *const Binding,
    ) -> usize {
        DecomposeValue_b8bb(f, args)
    }

    #[inline]
    pub unsafe fn apply_b999(
        f: *mut raw_hash_set_f1e5_EmplaceDecomposable,
        args: *const *mut Binding,
    ) -> __Cr_pair_iterator_bool_417eb {
        DecomposeValue_416f(f, args)
    }
}

impl FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn apply_0fb3(f: *mut EqualElement_Identifier_ptr_Eq, args: *mut *const Node) -> bool {
        DecomposeValue_46fb(f, args)
    }

    #[inline]
    pub unsafe fn apply_b9cf(f: *mut EqualElement_Node_ptr_Eq, args: *mut *const Node) -> bool {
        DecomposeValue_e8ce(f, args)
    }

    #[inline]
    pub unsafe fn apply_a17f(f: *mut container_internal_HashElement_Hash_1_0_fd2cf, args: *mut *const Node) -> usize {
        DecomposeValue_5ade(f, args)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_Node_ptr_ref(
        f: *mut raw_hash_set_FlatHashSetPolicy_const_Node_ptr_EmplaceDecomposable,
        args: *const *mut Node,
    ) -> __Cr_pair_iterator_bool_4edbe {
        DecomposeValue_EmplaceDecomposable_Node_ptr_ref(f, args)
    }
}

impl FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn apply_5929(
        f: *mut container_internal_EqualElement_Binding_ptr_Eq_ead08,
        args: *mut *mut Binding,
    ) -> bool {
        DecomposeValue_0fd1(f, args)
    }

    #[inline]
    pub unsafe fn apply_6713(f: *mut container_internal_HashElement_Hash_1_0_543a9, args: *mut *mut Binding) -> usize {
        DecomposeValue_b5bf(f, args)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_Binding_ptr(
        f: *mut raw_hash_set_FlatHashSetPolicy_Binding_ptr_EmplaceDecomposable,
        args: *mut *mut Binding,
    ) -> __Cr_pair_iterator_bool_c777e {
        DecomposeValue_EmplaceDecomposable_Binding_ptr(f, args)
    }
}

impl FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn apply_f6cc(f: *mut EqualElement_string_StringEq, args: *mut string_view) -> bool {
        DecomposeValue_95b1(f, args)
    }

    #[inline]
    pub unsafe fn apply_c3e5(f: EqualElement_string_view_StringEq, args: *mut string_view) -> bool {
        DecomposeValue_b818(f, args)
    }

    #[inline]
    pub unsafe fn apply_1203(f: *mut HashElement_StringHash_1_0, args: *mut string_view) -> usize {
        DecomposeValue_f05f(f, args)
    }

    #[inline]
    pub unsafe fn apply_28f2(
        f: *mut raw_hash_set_FlatHashSetPolicy_string_view_EmplaceDecomposable,
        args: *const string_view,
    ) -> __Cr_pair_iterator_bool_941b1 {
        DecomposeValue_b853(f, args)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_string_view(
        f: *mut raw_hash_set_FlatHashSetPolicy_string_view_EmplaceDecomposable,
        args: *mut string_view,
    ) -> __Cr_pair_iterator_bool_941b1 {
        DecomposeValue_EmplaceDecomposable_string_view(f, args)
    }
}
