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
use crate::lib::__memory::allocator::{allocator, allocator_8b30, allocator_pair_const_Node_ptr_Node_ptr};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::pair_const_string_view_Binding_ptr;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapPolicy_string_view_Binding_ptr,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_string_view_8258;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    common_policy_traits, common_policy_traits_517e, common_policy_traits_517e_Rank2, common_policy_traits_53d9,
    common_policy_traits_53d9_Rank2, common_policy_traits_Rank2,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    map_slot_type, map_slot_type_string_view_Binding_ptr,
};

impl common_policy_traits_517e {
    /// PRECONDITION: `slot` is UNINITIALIZED
    /// POSTCONDITION: `slot` is INITIALIZED
    #[inline]
    pub unsafe fn construct_57df(
        alloc_: *mut allocator_pair_const_Node_ptr_Node_ptr,
        slot: *mut map_slot_type<*const Node, *mut Node>,
        args: *const *mut Node,
        args_4: *mut *mut Node,
    ) {
        FlatHashMapPolicy::<*const Node, *mut Node>::construct_53dc(alloc_, slot, args, args_4);
    }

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
    pub unsafe fn transfer_216d(
        alloc_: *mut allocator_pair_const_Node_ptr_Node_ptr,
        new_slot: *mut map_slot_type<*const Node, *mut Node>,
        old_slot: *mut map_slot_type<*const Node, *mut Node>,
    ) {
        Self::transfer_impl_86a9(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_517e_Rank2 { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    /// Use auto -> decltype as an enabler.
    /// P::transfer returns std::true_type if transfer uses memcpy (e.g. in
    /// node_slot_policy).
    #[inline]
    pub unsafe fn transfer_impl_86a9(
        alloc_: *mut allocator_pair_const_Node_ptr_Node_ptr,
        new_slot: *mut map_slot_type<*const Node, *mut Node>,
        old_slot: *mut map_slot_type<*const Node, *mut Node>,
        p4: common_policy_traits_517e_Rank2,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<*const Node, *mut Node>::transfer_fa57(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_53d9 {
    #[inline]
    pub unsafe fn construct_c963(
        alloc_: *mut allocator_8b30,
        slot: *mut map_slot_type<*mut Scope, flat_hash_set_string_view_8258>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const *mut Scope>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        FlatHashMapPolicy::<*mut Scope, flat_hash_set_string_view_8258>::construct_88a5(
            alloc_, slot, args, args_4, args_5,
        );
    }

    /// PRECONDITION: `slot` is INITIALIZED
    /// POSTCONDITION: `slot` is UNINITIALIZED
    /// Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_3cd0(
        alloc_: *mut allocator_8b30,
        slot: *mut map_slot_type<*mut Scope, flat_hash_set_string_view_8258>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<*mut Scope, flat_hash_set_string_view_8258>::destroy_7434(alloc_, slot)
    }

    #[inline]
    pub unsafe fn transfer_960b(
        alloc_: *mut allocator_8b30,
        new_slot: *mut map_slot_type<*mut Scope, flat_hash_set_string_view_8258>,
        old_slot: *mut map_slot_type<*mut Scope, flat_hash_set_string_view_8258>,
    ) {
        Self::transfer_impl_e428(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_53d9_Rank2 { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_e428(
        alloc_: *mut allocator_8b30,
        new_slot: *mut map_slot_type<*mut Scope, flat_hash_set_string_view_8258>,
        old_slot: *mut map_slot_type<*mut Scope, flat_hash_set_string_view_8258>,
        p4: common_policy_traits_53d9_Rank2,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<*mut Scope, flat_hash_set_string_view_8258>::transfer_62b8(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits<FlatHashMapPolicy_string_view_Binding_ptr> {
    #[inline]
    pub unsafe fn transfer_6e6a(
        alloc_: *mut allocator<pair_const_string_view_Binding_ptr>,
        new_slot: *mut map_slot_type_string_view_Binding_ptr,
        old_slot: *mut map_slot_type_string_view_Binding_ptr,
    ) {
        Self::transfer_impl_1ae7(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_Rank2::<FlatHashMapPolicy_string_view_Binding_ptr> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_1ae7(
        alloc_: *mut allocator<pair_const_string_view_Binding_ptr>,
        new_slot: *mut map_slot_type_string_view_Binding_ptr,
        old_slot: *mut map_slot_type_string_view_Binding_ptr,
        p4: common_policy_traits_Rank2<FlatHashMapPolicy_string_view_Binding_ptr>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy_string_view_Binding_ptr::transfer_8e34(alloc_, new_slot, old_slot)
    }
}
