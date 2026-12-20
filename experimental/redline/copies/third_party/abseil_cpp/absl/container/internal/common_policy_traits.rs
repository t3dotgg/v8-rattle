// Copyright 2022 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/container/internal/common_policy_traits.h

use crate::experimental::redline::fast::ast::Node;
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::lib::memory::allocator;
use crate::lib::string_view::string_view;
use crate::lib::type_traits::false_type;
use crate::lib::utility::pair;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetStringView;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    CommonPolicyTraitsRank2, common_policy_traits,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;

impl common_policy_traits<FlatHashMapPolicy<*const Node, *mut Node>> {
    /// Transfers the `old_slot` to `new_slot`. Any memory allocated by the
    /// allocator inside `old_slot` to `new_slot` can be transferred.
    ///
    /// OPTIONAL: defaults to:
    ///
    ///     clone(new_slot, std::move(*old_slot));
    ///     destroy(old_slot);
    ///
    /// PRECONDITION: `new_slot` is UNINITIALIZED and `old_slot` is INITIALIZED
    /// POSTCONDITION: `new_slot` is INITIALIZED and `old_slot` is
    ///                UNINITIALIZED
    #[inline]
    pub unsafe fn transfer_node(
        alloc_: *mut allocator<pair<*const Node, *mut Node>>,
        new_slot: *mut map_slot_type<*const Node, *mut Node>,
        old_slot: *mut map_slot_type<*const Node, *mut Node>,
    ) {
        Self::transfer_impl_node(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<*const Node, *mut Node>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        );
    }

    /// Use auto -> decltype as an enabler.
    /// P::transfer returns std::true_type if transfer uses memcpy (e.g. in
    /// node_slot_policy).
    #[inline]
    pub unsafe fn transfer_impl_node(
        alloc_: *mut allocator<pair<*const Node, *mut Node>>,
        new_slot: *mut map_slot_type<*const Node, *mut Node>,
        old_slot: *mut map_slot_type<*const Node, *mut Node>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<*const Node, *mut Node>>,
    ) -> false_type {
        FlatHashMapPolicy::<*const Node, *mut Node>::transfer_node(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits<FlatHashMapPolicy<*mut Scope, FlatHashSetStringView>> {
    #[inline]
    pub unsafe fn transfer_scope(
        alloc_: *mut allocator<pair<*mut Scope, FlatHashSetStringView>>,
        new_slot: *mut map_slot_type<*mut Scope, FlatHashSetStringView>,
        old_slot: *mut map_slot_type<*mut Scope, FlatHashSetStringView>,
    ) {
        Self::transfer_impl_scope(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<*mut Scope, FlatHashSetStringView>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_scope(
        alloc_: *mut allocator<pair<*mut Scope, FlatHashSetStringView>>,
        new_slot: *mut map_slot_type<*mut Scope, FlatHashSetStringView>,
        old_slot: *mut map_slot_type<*mut Scope, FlatHashSetStringView>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut Scope, FlatHashSetStringView>>,
    ) -> false_type {
        FlatHashMapPolicy::<*mut Scope, FlatHashSetStringView>::transfer_scope(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits<FlatHashMapPolicy<string_view, *mut Binding>> {
    #[inline]
    pub unsafe fn transfer_string_view(
        alloc_: *mut allocator<pair<string_view, *mut Binding>>,
        new_slot: *mut map_slot_type<string_view, *mut Binding>,
        old_slot: *mut map_slot_type<string_view, *mut Binding>,
    ) {
        Self::transfer_impl_string_view(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<string_view, *mut Binding>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_string_view(
        alloc_: *mut allocator<pair<string_view, *mut Binding>>,
        new_slot: *mut map_slot_type<string_view, *mut Binding>,
        old_slot: *mut map_slot_type<string_view, *mut Binding>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<string_view, *mut Binding>>,
    ) -> false_type {
        FlatHashMapPolicy::<string_view, *mut Binding>::transfer_string_view(alloc_, new_slot, old_slot)
    }
}
