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

use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::src::torque::copies::lib::__utility::pair::{__Cr_pair_iterator_bool_3ea02, pair_usize_Symbol_ptr};
use crate::src::torque::copies::lib::set::set_const_Item_ptr;
use crate::src::torque::copies::lib::tuple::{forward_as_tuple, forward_as_tuple_pair_usize_Symbol_ptr};
use crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_e039;
use crate::third_party::abseil_cpp::absl::container::node_hash_map::NodeHashMapPolicy_5927;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_map_b601 {
    pub base: raw_hash_set_e039,
}

impl rt::Destroy for raw_hash_map_b601 {
    #[inline(always)]
    unsafe fn destroy(this: *mut raw_hash_map_b601) { raw_hash_map_b601::dtor(this) }
}

impl raw_hash_map_b601 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_e039::dtor(this as *mut raw_hash_set_e039); }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_e039::new() } }

    // All `try_emplace()` overloads make the same guarantees regarding rvalue
    // arguments as `std::unordered_map::try_emplace()`, namely that these
    // functions will not move from rvalue arguments if insertions do not happen.
    #[inline]
    pub unsafe fn try_emplace_pair_usize_Symbol_ptr_0_0(
        this: *mut Self,
        k: *mut pair_usize_Symbol_ptr,
    ) -> __Cr_pair_iterator_bool_3ea02 {
        Self::try_emplace_impl_pair_usize_Symbol_ptr(this, k)
    }

    #[inline]
    pub unsafe fn op_index_29d6(this: *mut Self, key: *mut pair_usize_Symbol_ptr) -> *mut set_const_Item_ptr {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        NodeHashMapPolicy_5927::value(raw_hash_set_e039::unchecked_deref(
            Self::try_emplace_pair_usize_Symbol_ptr_0_0(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn try_emplace_impl_pair_usize_Symbol_ptr(
        this: *mut Self,
        k: *mut pair_usize_Symbol_ptr,
    ) -> __Cr_pair_iterator_bool_3ea02 {
        let res = raw_hash_set_e039::find_or_prepare_insert_pair_usize_Symbol_ptr(this as *mut raw_hash_set_e039, k);
        if res.second {
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_e039::emplace_at_a228(
                this as *mut raw_hash_set_e039,
                res.first,
                piecewise_construct_.p(),
                &mut forward_as_tuple_pair_usize_Symbol_ptr(k),
                &mut forward_as_tuple(),
            );
        }
        __Cr_pair_iterator_bool_3ea02::new_iterator_bool_ref_0(
            raw_hash_set_e039::non_iterable_iterator_at_slot(this as *mut raw_hash_set_e039, res.first),
            res.second,
        )
    }
}
