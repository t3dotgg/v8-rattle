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
use crate::experimental::redline::fast::scope::Scope;
use crate::lib::memory::{AllocatorNodePtrPair, AllocatorScopeStringView, allocator};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::PairStringViewBasicStringViewConstBinding;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBinding};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetStringView;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    CommonPolicyTraitsNode, CommonPolicyTraitsRank2, CommonPolicyTraitsRank2Node, CommonPolicyTraitsRank2StringView,
    CommonPolicyTraitsStringView, common_policy_traits,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{MapSlotTypeBinding, map_slot_type};

impl CommonPolicyTraitsNode {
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
        alloc_: *mut AllocatorNodePtrPair,
        new_slot: *mut map_slot_type<*const Node, *mut Node>,
        old_slot: *mut map_slot_type<*const Node, *mut Node>,
    ) {
        Self::transfer_impl_node(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2Node { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    /// Use auto -> decltype as an enabler.
    /// P::transfer returns std::true_type if transfer uses memcpy (e.g. in
    /// node_slot_policy).
    #[inline]
    pub unsafe fn transfer_impl_node(
        alloc_: *mut AllocatorNodePtrPair,
        new_slot: *mut map_slot_type<*const Node, *mut Node>,
        old_slot: *mut map_slot_type<*const Node, *mut Node>,
        p4: CommonPolicyTraitsRank2Node,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<*const Node, *mut Node>::transfer_node(alloc_, new_slot, old_slot)
    }
}

impl CommonPolicyTraitsStringView {
    #[inline]
    pub unsafe fn transfer_scope(
        alloc_: *mut AllocatorScopeStringView,
        new_slot: *mut map_slot_type<*mut Scope, FlatHashSetStringView>,
        old_slot: *mut map_slot_type<*mut Scope, FlatHashSetStringView>,
    ) {
        Self::transfer_impl_scope(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2StringView { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_scope(
        alloc_: *mut AllocatorScopeStringView,
        new_slot: *mut map_slot_type<*mut Scope, FlatHashSetStringView>,
        old_slot: *mut map_slot_type<*mut Scope, FlatHashSetStringView>,
        p4: CommonPolicyTraitsRank2StringView,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<*mut Scope, FlatHashSetStringView>::transfer_scope(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits<FlatHashMapPolicyBinding> {
    #[inline]
    pub unsafe fn transfer_string_view(
        alloc_: *mut allocator<PairStringViewBasicStringViewConstBinding>,
        new_slot: *mut MapSlotTypeBinding,
        old_slot: *mut MapSlotTypeBinding,
    ) {
        Self::transfer_impl_string_view(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicyBinding> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_string_view(
        alloc_: *mut allocator<PairStringViewBasicStringViewConstBinding>,
        new_slot: *mut MapSlotTypeBinding,
        old_slot: *mut MapSlotTypeBinding,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicyBinding>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicyBinding::transfer_string_view(alloc_, new_slot, old_slot)
    }
}
