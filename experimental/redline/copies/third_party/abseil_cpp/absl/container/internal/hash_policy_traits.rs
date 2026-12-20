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
// From third_party/abseil-cpp/absl/container/internal/hash_policy_traits.h

use crate::experimental::redline::fast::ast::Node;
use crate::experimental::redline::fast::scope::Binding;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{pair, pair_const_string_view_Binding_ptr};
use crate::lib::string_view::basic_string_view;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicyBase, FlatHashMapPolicy_string_view_Binding_ptr,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, FlatHashSetPolicy_string_view};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_Identifier_ptr_Eq, EqualElement_string_StringEq, EqualElement_string_view_StringEq,
    HashElement_StringHash_1_0,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::{
    hash_policy_traits, hash_policy_traits_6670,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_raw_hash_set_EmplaceDecomposable_fa565, raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator,
    raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator, raw_hash_set_FlatHashSetPolicy_string_view_iterator,
    raw_hash_set_f1e5_iterator,
};

impl hash_policy_traits_6670 {
    /// Provides generalized access to the key for elements, both for elements in
    /// the table and for elements that have not yet been inserted (or even
    /// constructed).  We would like an API that allows us to say: `key(args...)`
    /// but we cannot do that for all cases, so we use this more general API that
    /// can be used for many things, including the following:
    ///
    ///   - Given an element in a table, get its key.
    ///   - Given an element initializer, get its key.
    ///   - Given `emplace()` arguments, get the element key.
    ///
    /// Implementations of this must adhere to a very strict technical
    /// specification around aliasing and consuming arguments:
    ///
    /// Let `value_type` be the result type of `element()` without ref- and
    /// cv-qualifiers. The first argument is a functor, the rest are constructor
    /// arguments for `value_type`. Returns `std::forward<F>(f)(k, xs...)`, where
    /// `k` is the element key, and `xs...` are the new constructor arguments for
    /// `value_type`. It's allowed for `k` to alias `xs...`, and for both to alias
    /// `ts...`. The key won't be touched once `xs...` are used to construct an
    /// element; `ts...` won't be touched at all, which allows `apply()` to consume
    /// any rvalues among them.
    ///
    /// If `value_type` is constructible from `Ts&&...`, `Policy::apply()` must not
    /// trigger a hard compile error unless it originates from `f`. In other words,
    /// `Policy::apply()` must be SFINAE-friendly. If `value_type` is not
    /// constructible from `Ts&&...`, either SFINAE or a hard compile error is OK.
    ///
    /// If `Ts...` is `[cv] value_type[&]` or `[cv] init_type[&]`,
    /// `Policy::apply()` must work. A compile error is not allowed, SFINAE or not.
    #[inline]
    pub unsafe fn apply_9d06(f: *mut EqualElement_Identifier_ptr_Eq, ts: *mut pair<*const Node, *mut Node>) -> bool {
        FlatHashMapPolicyBase::apply_e5db(f, ts)
    }
}

impl hash_policy_traits<FlatHashMapPolicy_string_view_Binding_ptr> {
    #[inline]
    pub unsafe fn apply_f772(
        f: EqualElement_string_view_StringEq,
        ts: *mut pair_const_string_view_Binding_ptr,
    ) -> bool {
        FlatHashMapPolicyBase::apply_4cad(f, ts)
    }

    #[inline]
    pub unsafe fn apply_06ae(f: *mut HashElement_StringHash_1_0, ts: *mut pair_const_string_view_Binding_ptr) -> usize {
        FlatHashMapPolicyBase::apply_9763(f, ts)
    }
}

impl hash_policy_traits<FlatHashSetPolicy<*const Binding>> {
    #[inline]
    pub unsafe fn apply_95b7(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<*const Binding>>,
        ts: *const *mut Binding,
    ) -> pair<raw_hash_set_f1e5_iterator, bool> {
        FlatHashSetPolicy::<*const Binding>::apply_b999(f, ts)
    }
}

impl hash_policy_traits<FlatHashSetPolicy<*const Node>> {
    #[inline]
    pub unsafe fn apply_98d8(f: *mut EqualElement_Identifier_ptr_Eq, ts: *mut *const Node) -> bool {
        FlatHashSetPolicy::<*const Node>::apply_0fb3(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2b9e(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<*const Node>>,
        ts: *const *mut Node,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator, bool> {
        FlatHashSetPolicy::<*const Node>::apply_EmplaceDecomposable_Node_ptr_ref(f, ts)
    }
}

impl hash_policy_traits<FlatHashSetPolicy<*mut Binding>> {
    #[inline]
    pub unsafe fn apply_b959(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<*mut Binding>>,
        ts: *mut *mut Binding,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator, bool> {
        FlatHashSetPolicy::<*mut Binding>::apply_EmplaceDecomposable_Binding_ptr(f, ts)
    }
}

impl hash_policy_traits<FlatHashSetPolicy_string_view> {
    #[inline]
    pub unsafe fn apply_f9b2(
        f: *mut EqualElement_string_StringEq,
        ts: *mut basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        FlatHashSetPolicy_string_view::apply_f6cc(f, ts)
    }

    #[inline]
    pub unsafe fn apply_42c7(
        f: EqualElement_string_view_StringEq,
        ts: *mut basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        FlatHashSetPolicy_string_view::apply_c3e5(f, ts)
    }

    #[inline]
    pub unsafe fn apply_eeb6(
        f: *mut HashElement_StringHash_1_0,
        ts: *mut basic_string_view<i8, char_traits_i8>,
    ) -> usize {
        FlatHashSetPolicy_string_view::apply_1203(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b657(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy_string_view>,
        ts: *const basic_string_view<i8, char_traits_i8>,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_string_view_iterator, bool> {
        FlatHashSetPolicy_string_view::apply_28f2(f, ts)
    }

    #[inline]
    pub unsafe fn apply_733c(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy_string_view>,
        ts: *mut basic_string_view<i8, char_traits_i8>,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_string_view_iterator, bool> {
        FlatHashSetPolicy_string_view::apply_EmplaceDecomposable_string_view(f, ts)
    }
}
