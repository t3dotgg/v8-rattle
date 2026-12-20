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

use crate::experimental::redline::fast::ast::Node;
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_pair_iterator_bool_0bab1, pair};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_3845f, forward_as_tuple};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicyBase, FlatHashMapPolicy_string_view_Binding_ptr,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_string_view_8258;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    map_slot_type, map_slot_type_string_view_Binding_ptr,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    container_internal_raw_hash_map_b3e01, raw_hash_map_1f97, raw_hash_map_62c9,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_raw_hash_set_60269, raw_hash_set_3ce2, raw_hash_set_3ce2_iterator, raw_hash_set_ae75,
    raw_hash_set_ae75_iterator,
};

impl raw_hash_map_1f97 {
    #[inline]
    pub unsafe fn container_internal_dtor_9f17a(this: *mut Self) {
        raw_hash_set_ae75::container_internal_dtor_20251(this as *mut raw_hash_set_ae75);
    }

    #[inline]
    pub unsafe fn try_emplace_Scope_ptr_0_0(
        this: *mut Self,
        k: *const *mut Scope,
    ) -> pair<raw_hash_set_ae75_iterator, bool> {
        Self::try_emplace_impl_Scope_ptr_ref(this, k)
    }

    #[inline]
    pub unsafe fn op_index_Scope_ptr_7377(
        this: *mut Self,
        key: *const *mut Scope,
    ) -> *mut flat_hash_set_string_view_8258 {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*mut Scope, flat_hash_set_string_view_8258>(raw_hash_set_ae75::unchecked_deref(
            Self::try_emplace_Scope_ptr_0_0(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn try_emplace_impl_Scope_ptr_ref(
        this: *mut Self,
        k: *const *mut Scope,
    ) -> pair<raw_hash_set_ae75_iterator, bool> {
        let res = raw_hash_set_ae75::find_or_prepare_insert_Scope_ptr(this as *mut raw_hash_set_ae75, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_ae75::emplace_at_0368(
                this as *mut raw_hash_set_ae75,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut Scope>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_ae75_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_ae75::non_iterable_iterator_at_slot::<map_slot_type<*mut Scope, flat_hash_set_string_view_8258>>(
                this as *mut raw_hash_set_ae75,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_62c9 {
    #[inline]
    pub unsafe fn try_emplace_Node_ptr_0_0(
        this: *mut Self,
        k: *const *mut Node,
    ) -> pair<raw_hash_set_3ce2_iterator, bool> {
        Self::try_emplace_impl_Node_ptr_ref(this, k)
    }

    #[inline]
    pub unsafe fn op_index_Node_ptr_fc96(this: *mut Self, key: *const *mut Node) -> *mut *mut Node {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*const Node, *mut Node>(raw_hash_set_3ce2::unchecked_deref(
            Self::try_emplace_Node_ptr_0_0(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn try_emplace_impl_Node_ptr_ref(
        this: *mut Self,
        k: *const *mut Node,
    ) -> pair<raw_hash_set_3ce2_iterator, bool> {
        let res = raw_hash_set_3ce2::container_internal_find_or_prepare_insert_Node_ptr_Node_ptr_ref_4048_4b6e6(
            this as *mut raw_hash_set_3ce2,
            k,
        );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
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
        pair::<raw_hash_set_3ce2_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_3ce2::non_iterable_iterator_at_slot::<map_slot_type<*const Node, *mut Node>>(
                this as *mut raw_hash_set_3ce2,
                res.first,
            ),
            res.second,
        )
    }
}

impl container_internal_raw_hash_map_b3e01<FlatHashMapPolicy_string_view_Binding_ptr> {
    #[inline]
    pub unsafe fn try_emplace_string_view_0_0_257(
        this: *mut Self,
        k: *const basic_string_view<i8, char_traits_i8>,
    ) -> __Cr_pair_iterator_bool_0bab1 {
        Self::try_emplace_impl_string_view_ref(this, k)
    }

    #[inline]
    pub unsafe fn op_index_string_view_75cc(
        this: *mut Self,
        key: *const basic_string_view<i8, char_traits_i8>,
    ) -> *mut *mut Binding {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<basic_string_view<i8, char_traits_i8>, *mut Binding>(
            container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::unchecked_deref(
                Self::try_emplace_string_view_0_0_257(this, key).first,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_emplace_impl_string_view_ref(
        this: *mut Self,
        k: *const basic_string_view<i8, char_traits_i8>,
    ) -> __Cr_pair_iterator_bool_0bab1 {
        let res = container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::container_internal_find_or_prepare_insert_string_view_string_view_ref_4048_7d0fb(this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy_string_view_Binding_ptr>, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // Common case: operator[]
            // Note: This has a different run-time performance characteristic than
            // the other branches, due to the usage of a temporary object. In the
            // event that this causes problems (such as a performance regression or
            // a stack overflow), this branch should be modified or removed.
            container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::container_internal_emplace_at_T_T_T_4063_619b5(this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy_string_view_Binding_ptr>, res.first, k, &mut std::ptr::null_mut::<Binding>());
        }
        __Cr_pair_iterator_bool_0bab1::__Cr_new_T_T_155_a811d(container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_view_Binding_ptr>::non_iterable_iterator_at_slot::<map_slot_type_string_view_Binding_ptr>(this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy_string_view_Binding_ptr>, res.first), res.second)
    }
}
