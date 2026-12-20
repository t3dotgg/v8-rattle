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

use crate::lib::__type_traits::integral_constant::true_type;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::tuple::tuple;
use crate::src::torque::copies::lib::__memory::allocator::{allocator_Item, allocator_e390};
use crate::src::torque::copies::lib::__utility::pair::pair_61bd;
use crate::src::torque::copies::lib::tuple::tuple_pair_usize_Symbol_ptr_ref;
use crate::src::torque::earley_parser::Item;
use crate::third_party::abseil_cpp::absl::container::internal::node_slot_policy::{
    node_slot_policy_9605, node_slot_policy_Item_ref_NodeHashSetPolicy_Item,
};

// Defines how slots are initialized/destroyed/moved.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_e998 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_NodeHashSetPolicy_Item {
    pub _empty: u8,
}

impl common_policy_traits_e998 {
    // PRECONDITION: `slot` is UNINITIALIZED
    // POSTCONDITION: `slot` is INITIALIZED
    #[inline]
    pub unsafe fn construct_436f(
        alloc_: *mut allocator_e390,
        slot: *mut *mut pair_61bd,
        args: *const piecewise_construct_t,
        args_4: *mut tuple_pair_usize_Symbol_ptr_ref,
        args_5: *mut tuple,
    ) {
        node_slot_policy_9605::construct_8c98(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits_NodeHashSetPolicy_Item {
    #[inline]
    pub unsafe fn construct_allocator_Item_const_Item(
        alloc_: *mut allocator_Item,
        slot: *mut *mut Item,
        args: *const Item,
    ) {
        node_slot_policy_Item_ref_NodeHashSetPolicy_Item::construct_allocator_Item_const_Item(alloc_, slot, args);
    }
}

impl common_policy_traits_e998 {
    // PRECONDITION: `slot` is INITIALIZED
    // POSTCONDITION: `slot` is UNINITIALIZED
    // Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_46b2(alloc_: *mut allocator_e390, slot: *mut *mut pair_61bd) {
        node_slot_policy_9605::destroy_8e81(alloc_, slot);
    }
}

impl common_policy_traits_NodeHashSetPolicy_Item {
    #[inline]
    pub unsafe fn destroy_allocator_Item(alloc_: *mut allocator_Item, slot: *mut *mut Item) {
        node_slot_policy_Item_ref_NodeHashSetPolicy_Item::destroy_allocator_Item(alloc_, slot);
    }
}

impl common_policy_traits_e998 {
    // Transfers the `old_slot` to `new_slot`. Any memory allocated by the
    // allocator inside `old_slot` to `new_slot` can be transferred.
    //
    // OPTIONAL: defaults to:
    //
    //     clone(new_slot, std::move(*old_slot));
    //     destroy(old_slot);
    //
    // PRECONDITION: `new_slot` is UNINITIALIZED and `old_slot` is INITIALIZED
    // POSTCONDITION: `new_slot` is INITIALIZED and `old_slot` is
    //                UNINITIALIZED
    #[inline]
    pub unsafe fn transfer_4188(
        alloc_: *mut allocator_e390,
        new_slot: *mut *mut pair_61bd,
        old_slot: *mut *mut pair_61bd,
    ) {
        Self::transfer_impl_e95e(alloc_, new_slot, old_slot, common_policy_traits_e998_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_NodeHashSetPolicy_Item {
    #[inline]
    pub unsafe fn transfer_allocator_Item(
        alloc_: *mut allocator_Item,
        new_slot: *mut *mut Item,
        old_slot: *mut *mut Item,
    ) {
        Self::transfer_impl_allocator_Item_41cd(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_NodeHashSetPolicy_Item_Rank2 { _empty: 0 },
        );
    }
}

impl common_policy_traits_e998 {
    // PRECONDITION: `slot` is INITIALIZED
    // POSTCONDITION: `slot` is INITIALIZED
    // Note: we use remove_const_t so that the two overloads have different args
    // in the case of sets with explicitly const value_types.
    #[inline]
    pub unsafe fn element_7daa(slot: *mut *mut pair_61bd) -> *mut pair_61bd { node_slot_policy_9605::element(slot) }
}

impl common_policy_traits_NodeHashSetPolicy_Item {
    #[inline]
    pub unsafe fn element_NodeHashSetPolicy_Item(slot: *mut *mut Item) -> *mut Item {
        node_slot_policy_Item_ref_NodeHashSetPolicy_Item::element(slot)
    }
}

impl common_policy_traits_e998 {
    // Returns true if destroy is trivial and can be omitted.
    #[inline]
    pub unsafe fn destroy_is_trivial_cf04() -> bool { false }
}

impl common_policy_traits_NodeHashSetPolicy_Item {
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator_Item() -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_e998_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_NodeHashSetPolicy_Item_Rank2 {
    pub _empty: u8,
}

impl common_policy_traits_e998 {
    // Use auto -> decltype as an enabler.
    // P::transfer returns std::true_type if transfer uses memcpy (e.g. in
    // node_slot_policy).
    #[inline]
    pub unsafe fn transfer_impl_e95e(
        alloc_: *mut allocator_e390,
        new_slot: *mut *mut pair_61bd,
        old_slot: *mut *mut pair_61bd,
        p4: common_policy_traits_e998_Rank2,
    ) -> true_type {
        node_slot_policy_9605::transfer_a6ac(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_NodeHashSetPolicy_Item {
    #[inline]
    pub unsafe fn transfer_impl_allocator_Item_41cd(
        alloc_: *mut allocator_Item,
        new_slot: *mut *mut Item,
        old_slot: *mut *mut Item,
        p4: common_policy_traits_NodeHashSetPolicy_Item_Rank2,
    ) -> true_type {
        node_slot_policy_Item_ref_NodeHashSetPolicy_Item::transfer_allocator_Item(alloc_, new_slot, old_slot)
    }
}
