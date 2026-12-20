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

use crate::experimental::redline::copies::lib::__utility::pair::{
    __Cr_pair_iterator_bool_0bab1, __Cr_pair_iterator_bool_79566, __Cr_pair_iterator_bool_dc221,
};
use crate::experimental::redline::copies::lib::tuple::forward_as_tuple_Scope_ptr_ref;
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_string_view_8258;
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_3ce2, raw_hash_set_5e23, raw_hash_set_ae75,
};
use crate::experimental::redline::fast::ast::Node;
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::string_view::string_view;
use crate::lib::tuple::forward_as_tuple;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyBase;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_map_62c9 {
    pub base: raw_hash_set_3ce2,
}

impl raw_hash_map_62c9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_3ce2::dtor(this as *mut raw_hash_set_3ce2); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_map_1f97 {
    pub base: raw_hash_set_ae75,
}

impl raw_hash_map_1f97 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_ae75::dtor(this as *mut raw_hash_set_ae75); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_map_fb3f {
    pub base: raw_hash_set_5e23,
}

impl raw_hash_map_fb3f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_5e23::dtor(this as *mut raw_hash_set_5e23); }
}

impl raw_hash_map_62c9 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_3ce2::new() } }
}

impl raw_hash_map_1f97 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_ae75::new() } }
}

impl raw_hash_map_fb3f {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_5e23::new() } }
}

impl raw_hash_map_62c9 {
    #[inline]
    pub unsafe fn try_emplace_Node_ptr_0_0(this: *mut Self, k: *const *mut Node) -> __Cr_pair_iterator_bool_79566 {
        Self::try_emplace_impl_Node_ptr_ref(this, k)
    }
}

impl raw_hash_map_1f97 {
    #[inline]
    pub unsafe fn try_emplace_Scope_ptr_0_0(this: *mut Self, k: *const *mut Scope) -> __Cr_pair_iterator_bool_dc221 {
        Self::try_emplace_impl_Scope_ptr_ref(this, k)
    }
}

impl raw_hash_map_fb3f {
    #[inline]
    pub unsafe fn try_emplace_string_view_0_0(this: *mut Self, k: *const string_view) -> __Cr_pair_iterator_bool_0bab1 {
        Self::try_emplace_impl_string_view_ref(this, k)
    }
}

impl raw_hash_map_62c9 {
    #[inline]
    pub unsafe fn op_index_Node_ptr_fc96(this: *mut Self, key: *const *mut Node) -> *mut *mut Node {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value_const_Node_ptr_Node_ptr(raw_hash_set_3ce2::unchecked_deref(
            Self::try_emplace_Node_ptr_0_0(this, key).first,
        ))
    }
}

impl raw_hash_map_1f97 {
    #[inline]
    pub unsafe fn op_index_Scope_ptr_7377(
        this: *mut Self,
        key: *const *mut Scope,
    ) -> *mut flat_hash_set_string_view_8258 {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value_Scope_ptr_3fa3(raw_hash_set_ae75::unchecked_deref(
            Self::try_emplace_Scope_ptr_0_0(this, key).first,
        ))
    }
}

impl raw_hash_map_fb3f {
    #[inline]
    pub unsafe fn op_index_string_view_75cc(this: *mut Self, key: *const string_view) -> *mut *mut Binding {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value_string_view_Binding_ptr(raw_hash_set_5e23::unchecked_deref(
            Self::try_emplace_string_view_0_0(this, key).first,
        ))
    }
}

impl raw_hash_map_62c9 {
    #[inline]
    pub unsafe fn try_emplace_impl_Node_ptr_ref(this: *mut Self, k: *const *mut Node) -> __Cr_pair_iterator_bool_79566 {
        let res = raw_hash_set_3ce2::find_or_prepare_insert_Node_ptr(this as *mut raw_hash_set_3ce2, k);
        if res.second {
            // Common case: operator[]
            // Note: This has a different run-time performance characteristic than
            // the other branches, due to the usage of a temporary object. In the
            // event that this causes problems (such as a performance regression or
            // a stack overflow), this branch should be modified or removed.
            raw_hash_set_3ce2::emplace_at_Node_ptr_ref_Node_ptr(
                this as *mut raw_hash_set_3ce2,
                res.first,
                k,
                &mut std::ptr::null_mut::<Node>(),
            );
        }
        __Cr_pair_iterator_bool_79566::new_iterator_bool_ref_0(
            raw_hash_set_3ce2::non_iterable_iterator_at_slot(this as *mut raw_hash_set_3ce2, res.first),
            res.second,
        )
    }
}

impl raw_hash_map_1f97 {
    #[inline]
    pub unsafe fn try_emplace_impl_Scope_ptr_ref(
        this: *mut Self,
        k: *const *mut Scope,
    ) -> __Cr_pair_iterator_bool_dc221 {
        let res = raw_hash_set_ae75::find_or_prepare_insert_Scope_ptr(this as *mut raw_hash_set_ae75, k);
        if res.second {
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_ae75::emplace_at_0368(
                this as *mut raw_hash_set_ae75,
                res.first,
                piecewise_construct_.p(),
                &mut forward_as_tuple_Scope_ptr_ref(k),
                &mut forward_as_tuple(),
            );
        }
        __Cr_pair_iterator_bool_dc221::new_iterator_bool_ref_0(
            raw_hash_set_ae75::non_iterable_iterator_at_slot(this as *mut raw_hash_set_ae75, res.first),
            res.second,
        )
    }
}

impl raw_hash_map_fb3f {
    #[inline]
    pub unsafe fn try_emplace_impl_string_view_ref(
        this: *mut Self,
        k: *const string_view,
    ) -> __Cr_pair_iterator_bool_0bab1 {
        let res = raw_hash_set_5e23::find_or_prepare_insert_string_view(this as *mut raw_hash_set_5e23, k);
        if res.second {
            // Common case: operator[]
            // Note: This has a different run-time performance characteristic than
            // the other branches, due to the usage of a temporary object. In the
            // event that this causes problems (such as a performance regression or
            // a stack overflow), this branch should be modified or removed.
            raw_hash_set_5e23::emplace_at_string_view_ref_Binding_ptr(
                this as *mut raw_hash_set_5e23,
                res.first,
                k,
                &mut std::ptr::null_mut::<Binding>(),
            );
        }
        __Cr_pair_iterator_bool_0bab1::new_iterator_bool_ref_0(
            raw_hash_set_5e23::non_iterable_iterator_at_slot(this as *mut raw_hash_set_5e23, res.first),
            res.second,
        )
    }
}
