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
// From third_party/abseil-cpp/absl/container/internal/raw_hash_map.h

use crate::lib::__utility::pair::{pair, pair_61bd};
use crate::lib::__utility::piecewise_construct::piecewise_construct;
use crate::lib::set::set_const_Item_ptr;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_70407, forward_as_tuple};
use crate::src::base::hashing::hash_pair_usize_Symbol_ptr;
use crate::src::torque::earley_parser::Symbol;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::container_internal_raw_hash_map_e1163;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_raw_hash_set_5da91, raw_hash_set_e039_iterator,
};
use crate::third_party::abseil_cpp::absl::container::node_hash_map::NodeHashMapPolicy_5927;

impl rt::Destroy for container_internal_raw_hash_map_e1163<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut container_internal_raw_hash_map_e1163<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr>,
    ) {
        container_internal_raw_hash_map_e1163::<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr>::container_internal_dtor_31a7a(this)
    }
}

impl container_internal_raw_hash_map_e1163<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr> {
    #[inline]
    pub unsafe fn container_internal_dtor_31a7a(this: *mut Self) {
        container_internal_raw_hash_set_5da91::<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr>::container_internal_dtor_bb5a1(this as *mut container_internal_raw_hash_set_5da91<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr>);
    }

    #[inline]
    pub unsafe fn container_internal_new_2edac() -> Self {
        Self { base: container_internal_raw_hash_set_5da91::<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr>::container_internal_new_53b1d(), _of: std::marker::PhantomData }
    }

    /// All `try_emplace()` overloads make the same guarantees regarding rvalue
    /// arguments as `std::unordered_map::try_emplace()`, namely that these
    /// functions will not move from rvalue arguments if insertions do not happen.
    #[inline]
    pub unsafe fn try_emplace_pair_usize_Symbol_ptr_0_0(
        this: *mut Self,
        k: *mut pair<usize, *mut Symbol>,
    ) -> pair<raw_hash_set_e039_iterator, bool> {
        Self::try_emplace_impl_pair_usize_Symbol_ptr(this, k)
    }

    #[inline]
    pub unsafe fn op_index_29d6(this: *mut Self, key: *mut pair<usize, *mut Symbol>) -> *mut set_const_Item_ptr {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        NodeHashMapPolicy_5927::value(container_internal_raw_hash_set_5da91::<
            NodeHashMapPolicy_5927,
            hash_pair_usize_Symbol_ptr,
        >::unchecked_deref(
            Self::try_emplace_pair_usize_Symbol_ptr_0_0(this, key).first
        ))
    }

    #[inline]
    pub unsafe fn try_emplace_impl_pair_usize_Symbol_ptr(
        this: *mut Self,
        k: *mut pair<usize, *mut Symbol>,
    ) -> pair<raw_hash_set_e039_iterator, bool> {
        let res: pair<*mut *mut pair_61bd, bool> = container_internal_raw_hash_set_5da91::<
            NodeHashMapPolicy_5927,
            hash_pair_usize_Symbol_ptr,
        >::find_or_prepare_insert_pair_usize_Symbol_ptr(
            this as *mut container_internal_raw_hash_set_5da91<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr>,
            k,
        );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            container_internal_raw_hash_set_5da91::<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr>::emplace_at_a228(this as *mut container_internal_raw_hash_set_5da91<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr>, res.first, piecewise_construct, __Cr_forward_as_tuple_T_1154_70407::<*mut pair<usize, *mut Symbol>>(k), forward_as_tuple());
        }
        pair::<raw_hash_set_e039_iterator, bool>::__Cr_new_T_T_155_a811d(container_internal_raw_hash_set_5da91::<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr>::non_iterable_iterator_at_slot::<*mut pair_61bd>(this as *mut container_internal_raw_hash_set_5da91<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr>, res.first), res.second)
    }
}
