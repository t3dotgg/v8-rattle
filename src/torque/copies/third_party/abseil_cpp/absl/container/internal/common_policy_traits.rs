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

use crate::lib::__memory::allocator::allocator;
use crate::lib::__utility::pair::pair_61bd;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::tuple::{__Cr_tuple_ae173, tuple_pair_usize_Symbol_ptr_ref};
use crate::src::torque::earley_parser::Item;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::common_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::node_slot_policy::node_slot_policy;
use crate::third_party::abseil_cpp::absl::container::node_hash_map::NodeHashMapPolicy_5927;
use crate::third_party::abseil_cpp::absl::container::node_hash_set::NodeHashSetPolicy_Item;

impl common_policy_traits<NodeHashMapPolicy_5927> {
    /// PRECONDITION: `slot` is UNINITIALIZED
    /// POSTCONDITION: `slot` is INITIALIZED
    #[inline]
    pub unsafe fn construct_436f(
        alloc_: *mut allocator<pair_61bd>,
        slot: *mut *mut pair_61bd,
        args: piecewise_construct_t,
        args_4: tuple_pair_usize_Symbol_ptr_ref,
        args_5: __Cr_tuple_ae173,
    ) {
        node_slot_policy::<*mut pair_61bd, NodeHashMapPolicy_5927>::construct_8c98(alloc_, slot, args, args_4, args_5);
    }

    /// PRECONDITION: `slot` is INITIALIZED
    /// POSTCONDITION: `slot` is UNINITIALIZED
    /// Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_46b2(alloc_: *mut allocator<pair_61bd>, slot: *mut *mut pair_61bd) {
        node_slot_policy::<*mut pair_61bd, NodeHashMapPolicy_5927>::destroy_8e81(alloc_, slot);
    }
}

impl common_policy_traits<NodeHashSetPolicy_Item> {
    #[inline]
    pub unsafe fn construct_allocator_Item_const_Item(
        alloc_: *mut allocator<Item>,
        slot: *mut *mut Item,
        args: *const Item,
    ) {
        node_slot_policy::<*mut Item, NodeHashSetPolicy_Item>::construct_allocator_Item_const_Item(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn destroy_allocator_Item(alloc_: *mut allocator<Item>, slot: *mut *mut Item) {
        node_slot_policy::<*mut Item, NodeHashSetPolicy_Item>::destroy_allocator_Item(alloc_, slot);
    }
}
