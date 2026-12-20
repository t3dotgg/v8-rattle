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

use crate::lib::memory::allocator;
use crate::lib::tuple::{TupleUsizePairMove_2, tuple_5};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{PairUsizePairConstItem, piecewise_construct_t};
use crate::src::torque::earley_parser::Item;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{Construct, Element, Transfer};
use crate::third_party::abseil_cpp::absl::container::node_hash_map::{DeleteElement, NodeHashMapPolicy};
use crate::third_party::abseil_cpp::absl::container::node_hash_set::NodeHashSetPolicy;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_slot_policy<Reference, Policy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Reference, Policy)>,
}

impl node_slot_policy<*mut PairUsizePairConstItem, NodeHashMapPolicy> {
    #[inline]
    pub unsafe fn construct(
        alloc_: *mut allocator<PairUsizePairConstItem>,
        slot: *mut *mut PairUsizePairConstItem,
        args: piecewise_construct_t,
        args_4: TupleUsizePairMove_2,
        args_5: tuple_5,
    ) {
        *slot = NodeHashMapPolicy::new_element(alloc_, args, args_4, args_5);
    }
}

impl node_slot_policy<*mut Item, NodeHashSetPolicy> {
    #[inline]
    pub unsafe fn construct(alloc_: *mut allocator<Item>, slot: *mut *mut Item, args: *const Item) {
        *slot = NodeHashSetPolicy::new_element(alloc_, args);
    }
}

impl<T: Copy, Policy: Copy> node_slot_policy<*mut T, Policy> {
    #[inline]
    pub unsafe fn destroy(alloc_: *mut allocator<T>, slot: *mut *mut T)
    where
        Policy: DeleteElement<T, allocator<T>>,
    {
        <Policy as DeleteElement<T, allocator<T>>>::delete_element(alloc_, *slot);
    }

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

impl
    Construct<
        allocator<PairUsizePairConstItem>,
        *mut PairUsizePairConstItem,
        piecewise_construct_t,
        TupleUsizePairMove_2,
        tuple_5,
        TupleUsizePairMove_2,
        tuple_5,
    > for node_slot_policy<*mut PairUsizePairConstItem, NodeHashMapPolicy>
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut allocator<PairUsizePairConstItem>,
        slot: *mut *mut PairUsizePairConstItem,
        args: piecewise_construct_t,
        args_4: TupleUsizePairMove_2,
        args_5: tuple_5,
    ) {
        node_slot_policy::<*mut PairUsizePairConstItem, NodeHashMapPolicy>::construct(
            alloc_, slot, args, args_4, args_5,
        )
    }
}

impl flat_hash_set::Construct<allocator<Item>, *mut Item, *const Item, Item>
    for node_slot_policy<*mut Item, NodeHashSetPolicy>
{
    #[inline(always)]
    unsafe fn construct(alloc_: *mut allocator<Item>, slot: *mut *mut Item, args: *const Item) {
        node_slot_policy::<*mut Item, NodeHashSetPolicy>::construct(alloc_, slot, args)
    }
}

impl<T: Copy, Policy: Copy> Transfer<allocator<T>, *mut T, false> for node_slot_policy<*mut T, Policy> {
    #[inline(always)]
    unsafe fn transfer(p1: *mut allocator<T>, new_slot: *mut *mut T, old_slot: *mut *mut T) -> integral_constant<bool> {
        node_slot_policy::<*mut T, Policy>::transfer(p1, new_slot, old_slot)
    }
}

impl<T: Copy, Policy: Copy> Element<*mut T, T> for node_slot_policy<*mut T, Policy> {
    #[inline(always)]
    unsafe fn element(slot: *mut *mut T) -> *mut T { node_slot_policy::<*mut T, Policy>::element(slot) }
}
