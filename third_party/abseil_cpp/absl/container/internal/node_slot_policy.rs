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

use crate::lib::memory::{AllocatorUsizePairItem, allocator};
use crate::lib::set::SetItem;
use crate::lib::tuple::{tuple_0, tuple_1_2};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{pair, piecewise_construct_t};
use crate::src::torque::earley_parser::{Item, Symbol};
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    Construct, ConstructAllocateOp, Element, Transfer,
};
use crate::third_party::abseil_cpp::absl::container::node_hash_map::NodeHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::node_hash_set::NodeHashSetPolicy;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_slot_policy<Reference, Policy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Reference, Policy)>,
}

pub type NodeSlotPolicyUsize = node_slot_policy<*mut pair<pair<usize, *mut Symbol>, SetItem>, NodeHashMapPolicy>;

impl NodeSlotPolicyUsize {
    #[inline]
    pub unsafe fn construct(
        alloc_: *mut AllocatorUsizePairItem,
        slot: *mut *mut pair<pair<usize, *mut Symbol>, SetItem>,
        args: piecewise_construct_t,
        args_2: tuple_1_2<*mut pair<usize, *mut Symbol>>,
        args_3: tuple_0,
    ) {
        *slot = NodeHashMapPolicy::new_element(alloc_, args, args_2, args_3);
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
    pub unsafe fn transfer(p1: *mut allocator<T>, new_slot: *mut *mut T, old_slot: *mut *mut T) -> false_type {
        *new_slot = *old_slot;
        false_type { _empty: 0, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn element(slot: *mut *mut T) -> *mut T { *slot }
}

rt::forward!(NodeSlotPolicyUsize as ConstructAllocateOp<AllocatorUsizePairItem, *mut pair<pair<usize, *mut Symbol>, SetItem>, piecewise_construct_t, tuple_1_2<*mut pair<usize, *mut Symbol>>, tuple_0, tuple_1_2<*mut pair<usize, *mut Symbol>>, tuple_0, ()>: construct(alloc_: *mut AllocatorUsizePairItem, slot: *mut *mut pair<pair<usize, *mut Symbol>, SetItem>, args: piecewise_construct_t, args_2: tuple_1_2<*mut pair<usize, *mut Symbol>>, args_3: tuple_0) = Self::construct);
rt::forward!(node_slot_policy<*mut Item, NodeHashSetPolicy> as Construct<allocator<Item>, *mut Item, *const Item, Item>: construct(alloc_: *mut allocator<Item>, slot: *mut *mut Item, args: *const Item) = node_slot_policy::<*mut Item, NodeHashSetPolicy>::construct);

pub trait DeleteElement<T, Allocator>: Sized {
    unsafe fn delete_element(alloc_: *mut Allocator, pair: *mut T);
}

impl<T: Copy, Policy: Copy> Transfer<allocator<T>, *mut T, false> for node_slot_policy<*mut T, Policy> {
    #[inline(always)]
    unsafe fn transfer(p1: *mut allocator<T>, new_slot: *mut *mut T, old_slot: *mut *mut T) -> false_type {
        node_slot_policy::<*mut T, Policy>::transfer(p1, new_slot, old_slot)
    }
}

impl<T: Copy, Policy: Copy> Element<*mut T, T> for node_slot_policy<*mut T, Policy> {
    #[inline(always)]
    unsafe fn element(slot: *mut *mut T) -> *mut T { node_slot_policy::<*mut T, Policy>::element(slot) }
}
