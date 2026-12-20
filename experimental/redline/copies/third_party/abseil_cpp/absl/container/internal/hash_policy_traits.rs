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

use crate::experimental::redline::copies::lib::__utility::pair::{
    __Cr_pair_const_Node_ptr_Node_ptr_7c215, __Cr_pair_iterator_bool_417eb, __Cr_pair_iterator_bool_4edbe,
    __Cr_pair_iterator_bool_941b1, __Cr_pair_iterator_bool_c777e, pair_const_Scope_ptr_e19f,
    pair_const_string_view_Binding_ptr,
};
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy_Binding_ptr, FlatHashSetPolicy_const_Binding_ptr, FlatHashSetPolicy_const_Node_ptr,
    FlatHashSetPolicy_string_view,
};
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_Identifier_ptr_Eq, EqualElement_Node_ptr_Eq, EqualElement_Scope_ptr_Eq,
    container_internal_EqualElement_Binding_ptr_Eq_12aac, container_internal_EqualElement_Binding_ptr_Eq_ead08,
    container_internal_HashElement_Hash_1_0_543a9, container_internal_HashElement_Hash_1_0_638e7,
    container_internal_HashElement_Hash_1_0_87fa2, container_internal_HashElement_Hash_1_0_fd2cf,
};
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_FlatHashSetPolicy_Binding_ptr_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_const_Node_ptr_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_string_view_EmplaceDecomposable, raw_hash_set_f1e5_EmplaceDecomposable,
};
use crate::experimental::redline::fast::ast::Node;
use crate::experimental::redline::fast::scope::Binding;
use crate::lib::string_view::string_view;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_string_StringEq, EqualElement_string_view_StringEq, HashElement_StringHash_1_0,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyBase;

// Defines how slots are initialized/destroyed/moved.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_6670 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_28f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_92f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_6820 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashSetPolicy_const_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashSetPolicy_Binding_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashSetPolicy_string_view {
    pub _empty: u8,
}

impl hash_policy_traits_6670 {
    // Provides generalized access to the key for elements, both for elements in
    // the table and for elements that have not yet been inserted (or even
    // constructed).  We would like an API that allows us to say: `key(args...)`
    // but we cannot do that for all cases, so we use this more general API that
    // can be used for many things, including the following:
    //
    //   - Given an element in a table, get its key.
    //   - Given an element initializer, get its key.
    //   - Given `emplace()` arguments, get the element key.
    //
    // Implementations of this must adhere to a very strict technical
    // specification around aliasing and consuming arguments:
    //
    // Let `value_type` be the result type of `element()` without ref- and
    // cv-qualifiers. The first argument is a functor, the rest are constructor
    // arguments for `value_type`. Returns `std::forward<F>(f)(k, xs...)`, where
    // `k` is the element key, and `xs...` are the new constructor arguments for
    // `value_type`. It's allowed for `k` to alias `xs...`, and for both to alias
    // `ts...`. The key won't be touched once `xs...` are used to construct an
    // element; `ts...` won't be touched at all, which allows `apply()` to consume
    // any rvalues among them.
    //
    // If `value_type` is constructible from `Ts&&...`, `Policy::apply()` must not
    // trigger a hard compile error unless it originates from `f`. In other words,
    // `Policy::apply()` must be SFINAE-friendly. If `value_type` is not
    // constructible from `Ts&&...`, either SFINAE or a hard compile error is OK.
    //
    // If `Ts...` is `[cv] value_type[&]` or `[cv] init_type[&]`,
    // `Policy::apply()` must work. A compile error is not allowed, SFINAE or not.
    #[inline]
    pub unsafe fn apply_9d06(
        f: *mut EqualElement_Identifier_ptr_Eq,
        ts: *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215,
    ) -> bool {
        FlatHashMapPolicyBase::apply_e5db(f, ts)
    }

    #[inline]
    pub unsafe fn apply_db70(
        f: *mut EqualElement_Node_ptr_Eq,
        ts: *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215,
    ) -> bool {
        FlatHashMapPolicyBase::apply_fbba(f, ts)
    }

    #[inline]
    pub unsafe fn apply_10ad(
        f: *mut container_internal_HashElement_Hash_1_0_fd2cf,
        ts: *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215,
    ) -> usize {
        FlatHashMapPolicyBase::apply_f425(f, ts)
    }
}

impl hash_policy_traits_28f1 {
    #[inline]
    pub unsafe fn apply_30b0(f: *mut EqualElement_Scope_ptr_Eq, ts: *mut pair_const_Scope_ptr_e19f) -> bool {
        FlatHashMapPolicyBase::apply_baa7(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7ea5(
        f: *mut container_internal_HashElement_Hash_1_0_638e7,
        ts: *mut pair_const_Scope_ptr_e19f,
    ) -> usize {
        FlatHashMapPolicyBase::apply_9711(f, ts)
    }
}

impl hash_policy_traits_92f3 {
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

impl hash_policy_traits_6820 {
    #[inline]
    pub unsafe fn apply_e1bf(
        f: *mut container_internal_EqualElement_Binding_ptr_Eq_12aac,
        ts: *mut *const Binding,
    ) -> bool {
        FlatHashSetPolicy_const_Binding_ptr::apply_f334(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e176(f: *mut container_internal_HashElement_Hash_1_0_87fa2, ts: *mut *const Binding) -> usize {
        FlatHashSetPolicy_const_Binding_ptr::apply_9f12(f, ts)
    }

    #[inline]
    pub unsafe fn apply_95b7(
        f: *mut raw_hash_set_f1e5_EmplaceDecomposable,
        ts: *const *mut Binding,
    ) -> __Cr_pair_iterator_bool_417eb {
        FlatHashSetPolicy_const_Binding_ptr::apply_b999(f, ts)
    }
}

impl hash_policy_traits_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn apply_98d8(f: *mut EqualElement_Identifier_ptr_Eq, ts: *mut *const Node) -> bool {
        FlatHashSetPolicy_const_Node_ptr::apply_0fb3(f, ts)
    }

    #[inline]
    pub unsafe fn apply_c4b4(f: *mut EqualElement_Node_ptr_Eq, ts: *mut *const Node) -> bool {
        FlatHashSetPolicy_const_Node_ptr::apply_b9cf(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2137(f: *mut container_internal_HashElement_Hash_1_0_fd2cf, ts: *mut *const Node) -> usize {
        FlatHashSetPolicy_const_Node_ptr::apply_a17f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2b9e(
        f: *mut raw_hash_set_FlatHashSetPolicy_const_Node_ptr_EmplaceDecomposable,
        ts: *const *mut Node,
    ) -> __Cr_pair_iterator_bool_4edbe {
        FlatHashSetPolicy_const_Node_ptr::apply_EmplaceDecomposable_Node_ptr_ref(f, ts)
    }
}

impl hash_policy_traits_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn apply_342f(
        f: *mut container_internal_EqualElement_Binding_ptr_Eq_ead08,
        ts: *mut *mut Binding,
    ) -> bool {
        FlatHashSetPolicy_Binding_ptr::apply_5929(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9d33(f: *mut container_internal_HashElement_Hash_1_0_543a9, ts: *mut *mut Binding) -> usize {
        FlatHashSetPolicy_Binding_ptr::apply_6713(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b959(
        f: *mut raw_hash_set_FlatHashSetPolicy_Binding_ptr_EmplaceDecomposable,
        ts: *mut *mut Binding,
    ) -> __Cr_pair_iterator_bool_c777e {
        FlatHashSetPolicy_Binding_ptr::apply_EmplaceDecomposable_Binding_ptr(f, ts)
    }
}

impl hash_policy_traits_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn apply_f9b2(f: *mut EqualElement_string_StringEq, ts: *mut string_view) -> bool {
        FlatHashSetPolicy_string_view::apply_f6cc(f, ts)
    }

    #[inline]
    pub unsafe fn apply_42c7(f: EqualElement_string_view_StringEq, ts: *mut string_view) -> bool {
        FlatHashSetPolicy_string_view::apply_c3e5(f, ts)
    }

    #[inline]
    pub unsafe fn apply_eeb6(f: *mut HashElement_StringHash_1_0, ts: *mut string_view) -> usize {
        FlatHashSetPolicy_string_view::apply_1203(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b657(
        f: *mut raw_hash_set_FlatHashSetPolicy_string_view_EmplaceDecomposable,
        ts: *const string_view,
    ) -> __Cr_pair_iterator_bool_941b1 {
        FlatHashSetPolicy_string_view::apply_28f2(f, ts)
    }

    #[inline]
    pub unsafe fn apply_733c(
        f: *mut raw_hash_set_FlatHashSetPolicy_string_view_EmplaceDecomposable,
        ts: *mut string_view,
    ) -> __Cr_pair_iterator_bool_941b1 {
        FlatHashSetPolicy_string_view::apply_EmplaceDecomposable_string_view(f, ts)
    }
}
