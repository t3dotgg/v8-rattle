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

use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    DecomposeValue_416f, DecomposeValue_46fb, DecomposeValue_95b1, DecomposeValue_EmplaceDecomposable_Binding_ptr,
    DecomposeValue_EmplaceDecomposable_Node_ptr_ref, DecomposeValue_EmplaceDecomposable_string_view,
    DecomposeValue_b818, DecomposeValue_b853, DecomposeValue_f05f,
};
use crate::experimental::redline::fast::ast::Node;
use crate::experimental::redline::fast::scope::Binding;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::{allocator, allocator_string_view};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::string_view::basic_string_view;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetPolicy_string_view, flat_hash_set_Binding_ptr_Hash_6e52, flat_hash_set_cc20,
    flat_hash_set_const_Node_ptr_d57b, flat_hash_set_string_view_8258,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_Identifier_ptr_Eq, EqualElement_string_StringEq, EqualElement_string_view_StringEq,
    HashElement_StringHash_1_0,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEq_Eq, HashEq_Hash, StringEq, StringHash,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_raw_hash_set_60269, container_internal_raw_hash_set_EmplaceDecomposable_fa565,
    raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator, raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator,
    raw_hash_set_FlatHashSetPolicy_string_view_const_iterator, raw_hash_set_FlatHashSetPolicy_string_view_iterator,
    raw_hash_set_f1e5_iterator,
};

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
impl rt::Destroy for flat_hash_set_cc20 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_cc20) { flat_hash_set_cc20::absl_dtor_9d6e1(this) }
}

impl flat_hash_set_cc20 {
    #[inline]
    pub unsafe fn ctor___wrap_iter_const_Binding_ptr_ptr(
        this: *mut Self,
        p1: __wrap_iter<*const *mut Binding>,
        p2: __wrap_iter<*const *mut Binding>,
        p3: usize,
        p4: HashEq_Hash<*const Binding>,
        p5: HashEq_Eq<*const Binding>,
        p6: allocator<*const Binding>,
    ) {
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*const Binding>>::ctor_f317(
            this as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<*const Binding>>,
            p1,
            p2,
            p3,
            p4,
            p5,
            p6,
        );
    }
}

impl rt::Destroy for flat_hash_set_const_Node_ptr_d57b {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_const_Node_ptr_d57b) {
        flat_hash_set_const_Node_ptr_d57b::absl_dtor_9d6e1(this)
    }
}

impl rt::Destroy for flat_hash_set_Binding_ptr_Hash_6e52 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_Binding_ptr_Hash_6e52) {
        flat_hash_set_Binding_ptr_Hash_6e52::absl_dtor_9d6e1(this)
    }
}

impl rt::Destroy for flat_hash_set_string_view_8258 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_string_view_8258) {
        flat_hash_set_string_view_8258::absl_dtor_06353(this)
    }
}

impl flat_hash_set_string_view_8258 {
    #[inline]
    pub unsafe fn new_flat_hash_set_string_view_8258_ref(p1: *mut Self) -> Self {
        Self {
            base:
                container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::container_internal_new_T_7680f::<
                    true,
                    basic_string_view<i8, char_traits_i8>,
                    StringHash,
                    StringEq,
                >(p1 as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy_string_view>),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_const_iterator(
        this: *mut Self,
        p1: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
        p2: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
        p3: usize,
        p4: *const StringHash,
        p5: *const StringEq,
        p6: *const allocator_string_view,
    ) {
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::ctor_const_iterator(
            this as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy_string_view>,
            p1,
            p2,
            p3,
            p4,
            p5,
            p6,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_06353(this: *mut Self) {
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::container_internal_dtor_70871(
            this as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy_string_view>,
        );
    }
}

impl FlatHashSetPolicy<*const Binding> {
    #[inline]
    pub unsafe fn apply_b999(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<*const Binding>>,
        args: *const *mut Binding,
    ) -> pair<raw_hash_set_f1e5_iterator, bool> {
        DecomposeValue_416f(f, args)
    }
}

impl FlatHashSetPolicy<*const Node> {
    #[inline]
    pub unsafe fn apply_0fb3(f: *mut EqualElement_Identifier_ptr_Eq, args: *mut *const Node) -> bool {
        DecomposeValue_46fb(f, args)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_Node_ptr_ref(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<*const Node>>,
        args: *const *mut Node,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator, bool> {
        DecomposeValue_EmplaceDecomposable_Node_ptr_ref(f, args)
    }
}

impl FlatHashSetPolicy<*mut Binding> {
    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_Binding_ptr(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<*mut Binding>>,
        args: *mut *mut Binding,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator, bool> {
        DecomposeValue_EmplaceDecomposable_Binding_ptr(f, args)
    }
}

impl FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn apply_f6cc(
        f: *mut EqualElement_string_StringEq,
        args: *mut basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        DecomposeValue_95b1(f, args)
    }

    #[inline]
    pub unsafe fn apply_c3e5(
        f: EqualElement_string_view_StringEq,
        args: *mut basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        DecomposeValue_b818(f, args)
    }

    #[inline]
    pub unsafe fn apply_1203(
        f: *mut HashElement_StringHash_1_0,
        args: *mut basic_string_view<i8, char_traits_i8>,
    ) -> usize {
        DecomposeValue_f05f(f, args)
    }

    #[inline]
    pub unsafe fn apply_28f2(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<Self>,
        args: *const basic_string_view<i8, char_traits_i8>,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_string_view_iterator, bool> {
        DecomposeValue_b853(f, args)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_string_view(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<Self>,
        args: *mut basic_string_view<i8, char_traits_i8>,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_string_view_iterator, bool> {
        DecomposeValue_EmplaceDecomposable_string_view(f, args)
    }
}
