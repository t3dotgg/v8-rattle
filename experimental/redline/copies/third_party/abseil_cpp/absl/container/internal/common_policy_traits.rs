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

use std::marker::PhantomData;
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
use rt::{Place as _, Ptr, Text as _};

impl common_policy_traits<FlatHashMapPolicy<Ptr<Node>, Ptr<Node>>> {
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
        alloc_: Ptr<allocator<pair<Ptr<Node>, Ptr<Node>>>>,
        new_slot: Ptr<map_slot_type<Ptr<Node>, Ptr<Node>>>,
        old_slot: Ptr<map_slot_type<Ptr<Node>, Ptr<Node>>>,
    ) {
        Self::transfer_impl_node(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<Ptr<Node>, Ptr<Node>>> { _empty: 0, _of: PhantomData },
        );
    }

    /// Use auto -> decltype as an enabler.
    /// P::transfer returns std::true_type if transfer uses memcpy (e.g. in
    /// node_slot_policy).
    #[inline]
    pub unsafe fn transfer_impl_node(
        alloc_: Ptr<allocator<pair<Ptr<Node>, Ptr<Node>>>>,
        new_slot: Ptr<map_slot_type<Ptr<Node>, Ptr<Node>>>,
        old_slot: Ptr<map_slot_type<Ptr<Node>, Ptr<Node>>>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<Ptr<Node>, Ptr<Node>>>,
    ) -> false_type {
        FlatHashMapPolicy::<Ptr<Node>, Ptr<Node>>::transfer_node(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits<FlatHashMapPolicy<Ptr<Scope>, FlatHashSetStringView>> {
    #[inline]
    pub unsafe fn transfer_scope(
        alloc_: Ptr<allocator<pair<Ptr<Scope>, FlatHashSetStringView>>>,
        new_slot: Ptr<map_slot_type<Ptr<Scope>, FlatHashSetStringView>>,
        old_slot: Ptr<map_slot_type<Ptr<Scope>, FlatHashSetStringView>>,
    ) {
        Self::transfer_impl_scope(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<Ptr<Scope>, FlatHashSetStringView>> {
                _empty: 0,
                _of: PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_scope(
        alloc_: Ptr<allocator<pair<Ptr<Scope>, FlatHashSetStringView>>>,
        new_slot: Ptr<map_slot_type<Ptr<Scope>, FlatHashSetStringView>>,
        old_slot: Ptr<map_slot_type<Ptr<Scope>, FlatHashSetStringView>>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<Ptr<Scope>, FlatHashSetStringView>>,
    ) -> false_type {
        FlatHashMapPolicy::<Ptr<Scope>, FlatHashSetStringView>::transfer_scope(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits<FlatHashMapPolicy<string_view, Ptr<Binding>>> {
    #[inline]
    pub unsafe fn transfer_string_view(
        alloc_: Ptr<allocator<pair<string_view, Ptr<Binding>>>>,
        new_slot: Ptr<map_slot_type<string_view, Ptr<Binding>>>,
        old_slot: Ptr<map_slot_type<string_view, Ptr<Binding>>>,
    ) {
        Self::transfer_impl_string_view(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<string_view, Ptr<Binding>>> { _empty: 0, _of: PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_string_view(
        alloc_: Ptr<allocator<pair<string_view, Ptr<Binding>>>>,
        new_slot: Ptr<map_slot_type<string_view, Ptr<Binding>>>,
        old_slot: Ptr<map_slot_type<string_view, Ptr<Binding>>>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<string_view, Ptr<Binding>>>,
    ) -> false_type {
        FlatHashMapPolicy::<string_view, Ptr<Binding>>::transfer_string_view(alloc_, new_slot, old_slot)
    }
}
