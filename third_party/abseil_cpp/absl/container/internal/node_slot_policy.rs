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

use crate::lib::__memory::allocator::allocator;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::pair_61bd;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::tuple::{__Cr_tuple_ae173, tuple_pair_usize_Symbol_ptr_ref};
use crate::src::torque::earley_parser::Item;
use crate::third_party::abseil_cpp::absl::container::node_hash_map::NodeHashMapPolicy_5927;
use crate::third_party::abseil_cpp::absl::container::node_hash_set::NodeHashSetPolicy_Item;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_slot_policy<Reference, Policy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Reference, Policy)>,
}

impl node_slot_policy<*mut pair_61bd, NodeHashMapPolicy_5927> {
    #[inline]
    pub unsafe fn construct_8c98(
        alloc_: *mut allocator<pair_61bd>,
        slot: *mut *mut pair_61bd,
        args: piecewise_construct_t,
        args_4: tuple_pair_usize_Symbol_ptr_ref,
        args_5: __Cr_tuple_ae173,
    ) {
        *slot = NodeHashMapPolicy_5927::new_element_32a3(alloc_, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn destroy_8e81(alloc_: *mut allocator<pair_61bd>, slot: *mut *mut pair_61bd) {
        NodeHashMapPolicy_5927::delete_element_e3e2(alloc_, *slot);
    }
}

impl node_slot_policy<*mut Item, NodeHashSetPolicy_Item> {
    #[inline]
    pub unsafe fn construct_allocator_Item_const_Item(
        alloc_: *mut allocator<Item>,
        slot: *mut *mut Item,
        args: *const Item,
    ) {
        *slot = NodeHashSetPolicy_Item::new_element_allocator_Item_const_Item(alloc_, args);
    }

    #[inline]
    pub unsafe fn destroy_allocator_Item(alloc_: *mut allocator<Item>, slot: *mut *mut Item) {
        NodeHashSetPolicy_Item::delete_element_allocator_Item(alloc_, *slot);
    }
}

impl<T: Copy, Policy: Copy> node_slot_policy<*mut T, Policy> {
    /// Returns true_type to indicate that transfer can use memcpy.
    #[inline]
    pub unsafe fn transfer(
        p1: *mut allocator<T>,
        new_slot: *mut *mut T,
        old_slot: *mut *mut T,
    ) -> integral_constant<bool> {
        *new_slot = *old_slot;
        integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn element(slot: *mut *mut T) -> *mut T { *slot }
}
