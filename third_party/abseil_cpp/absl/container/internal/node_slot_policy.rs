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
// Adapts a policy for nodes.
//
// The node policy should model:
//
// struct Policy {
//   // Returns a new node allocated and constructed using the allocator, using
//   // the specified arguments.
//   template <class Alloc, class... Args>
//   value_type* new_element(Alloc* alloc, Args&&... args) const;
//
//   // Destroys and deallocates node using the allocator.
//   template <class Alloc>
//   void delete_element(Alloc* alloc, value_type* node) const;
// };
//
// It may also optionally define `value()` and `apply()`. For documentation on
// these, see hash_policy_traits.h.
//
// From third_party/abseil-cpp/absl/container/internal/node_slot_policy.h

use crate::lib::__type_traits::integral_constant::true_type;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::tuple::tuple;
use crate::src::torque::copies::lib::__memory::allocator::{allocator_Item, allocator_e390};
use crate::src::torque::copies::lib::__utility::pair::pair_61bd;
use crate::src::torque::copies::lib::tuple::tuple_pair_usize_Symbol_ptr_ref;
use crate::src::torque::earley_parser::Item;
use crate::third_party::abseil_cpp::absl::container::node_hash_map::NodeHashMapPolicy_5927;
use crate::third_party::abseil_cpp::absl::container::node_hash_set::NodeHashSetPolicy_Item;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_slot_policy_9605 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_slot_policy_Item_ref_NodeHashSetPolicy_Item {
    pub _empty: u8,
}

impl node_slot_policy_9605 {
    #[inline]
    pub unsafe fn construct_8c98(
        alloc_: *mut allocator_e390,
        slot: *mut *mut pair_61bd,
        args: *const piecewise_construct_t,
        args_4: *mut tuple_pair_usize_Symbol_ptr_ref,
        args_5: *mut tuple,
    ) {
        *slot = NodeHashMapPolicy_5927::new_element_32a3(alloc_, args, args_4, args_5);
    }
}

impl node_slot_policy_Item_ref_NodeHashSetPolicy_Item {
    #[inline]
    pub unsafe fn construct_allocator_Item_const_Item(
        alloc_: *mut allocator_Item,
        slot: *mut *mut Item,
        args: *const Item,
    ) {
        *slot = NodeHashSetPolicy_Item::new_element_allocator_Item_const_Item(alloc_, args);
    }
}

impl node_slot_policy_9605 {
    #[inline]
    pub unsafe fn destroy_8e81(alloc_: *mut allocator_e390, slot: *mut *mut pair_61bd) {
        NodeHashMapPolicy_5927::delete_element_e3e2(alloc_, *slot);
    }
}

impl node_slot_policy_Item_ref_NodeHashSetPolicy_Item {
    #[inline]
    pub unsafe fn destroy_allocator_Item(alloc_: *mut allocator_Item, slot: *mut *mut Item) {
        NodeHashSetPolicy_Item::delete_element_allocator_Item(alloc_, *slot);
    }
}

impl node_slot_policy_9605 {
    // Returns true_type to indicate that transfer can use memcpy.
    #[inline]
    pub unsafe fn transfer_a6ac(
        p1: *mut allocator_e390,
        new_slot: *mut *mut pair_61bd,
        old_slot: *mut *mut pair_61bd,
    ) -> true_type {
        *new_slot = *old_slot;
        true_type { _empty: 0 }
    }
}

impl node_slot_policy_Item_ref_NodeHashSetPolicy_Item {
    #[inline]
    pub unsafe fn transfer_allocator_Item(
        p1: *mut allocator_Item,
        new_slot: *mut *mut Item,
        old_slot: *mut *mut Item,
    ) -> true_type {
        *new_slot = *old_slot;
        true_type { _empty: 0 }
    }
}

impl node_slot_policy_9605 {
    #[inline]
    pub unsafe fn element(slot: *mut *mut pair_61bd) -> *mut pair_61bd { *slot }
}

impl node_slot_policy_Item_ref_NodeHashSetPolicy_Item {
    #[inline]
    pub unsafe fn element(slot: *mut *mut Item) -> *mut Item { *slot }
}
