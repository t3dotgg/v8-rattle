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

use crate::lib::__memory::unique_ptr::unique_ptr_MoveOnlyAny;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{
    __Cr_pair_iterator_bool_073cb, __Cr_pair_iterator_bool_68a6c, __Cr_pair_iterator_bool_d3967, pair,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::__vector::vector::vector_ASTNode_ptr;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_3845f, __Cr_forward_as_tuple_T_1154_70407, forward_as_tuple};
use crate::test_::unittests::copies::lib::tuple::forward_as_tuple_fn_ref_fn_ref;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicyBase, FlatHashMapPolicy_FastTypeIdType_fn, FlatHashMapPolicy_string_pair_fn_fn,
    FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    map_slot_type, map_slot_type_FastTypeIdType_fn, map_slot_type_string_pair_fn_fn,
    map_slot_type_string_unique_ptr_MoveOnlyAny,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    container_internal_raw_hash_map_b3e01, raw_hash_map_5172, raw_hash_map_9595,
    raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32, raw_hash_map_FlatHashMapPolicy_State_ptr_i32,
    raw_hash_map_FlatHashMapPolicy_i32_i32, raw_hash_map_FlatHashMapPolicy_usize_i32, raw_hash_map_a222,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_raw_hash_set_60269, raw_hash_set_026a, raw_hash_set_4579, raw_hash_set_4579_iterator,
    raw_hash_set_5a1e, raw_hash_set_5a1e_iterator, raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32,
    raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator, raw_hash_set_FlatHashMapPolicy_State_ptr_i32,
    raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator, raw_hash_set_FlatHashMapPolicy_i32_i32,
    raw_hash_set_FlatHashMapPolicy_i32_i32_iterator, raw_hash_set_FlatHashMapPolicy_usize_i32,
    raw_hash_set_FlatHashMapPolicy_usize_i32_iterator,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::regexp::Regexp;

impl raw_hash_map_9595 {
    #[inline]
    pub unsafe fn container_internal_dtor_33f32(this: *mut Self) {
        raw_hash_set_026a::container_internal_dtor_f1348(this as *mut raw_hash_set_026a);
    }
}

impl raw_hash_map_a222 {
    #[inline]
    pub unsafe fn container_internal_dtor_69612(this: *mut Self) {
        raw_hash_set_4579::container_internal_dtor_17daa(this as *mut raw_hash_set_4579);
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_i32_0_0_i32_ref_257_e1fd2(
        this: *mut Self,
        k: *const i32,
    ) -> pair<raw_hash_set_4579_iterator, bool> {
        Self::container_internal_try_emplace_impl_i32_ref_i32_ref_378_df2bc(this, k)
    }

    #[inline]
    pub unsafe fn op_index_i32_3464(this: *mut Self, key: *const i32) -> *mut vector_ASTNode_ptr {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<i32, vector_ASTNode_ptr>(raw_hash_set_4579::unchecked_deref(
            Self::container_internal_try_emplace_i32_0_0_i32_ref_257_e1fd2(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_impl_i32_ref_i32_ref_378_df2bc(
        this: *mut Self,
        k: *const i32,
    ) -> pair<raw_hash_set_4579_iterator, bool> {
        let res = raw_hash_set_4579::container_internal_find_or_prepare_insert_i32_i32_ref_4048_32350(
            this as *mut raw_hash_set_4579,
            k,
        );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_4579::emplace_at_piecewise_construct_t_ref(
                this as *mut raw_hash_set_4579,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_4579_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_4579::non_iterable_iterator_at_slot::<map_slot_type<i32, vector_ASTNode_ptr>>(
                this as *mut raw_hash_set_4579,
                res.first,
            ),
            res.second,
        )
    }
}

impl container_internal_raw_hash_map_b3e01<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny> {
    #[inline]
    pub unsafe fn container_internal_dtor_a79fe(this: *mut Self) {
        container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny>::container_internal_dtor_62138(this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny>);
    }

    /// All `try_emplace()` overloads make the same guarantees regarding rvalue
    /// arguments as `std::unordered_map::try_emplace()`, namely that these
    /// functions will not move from rvalue arguments if insertions do not happen.
    #[inline]
    pub unsafe fn try_emplace_string_view_0_0(
        this: *mut Self,
        k: *mut basic_string_view<i8, char_traits_i8>,
    ) -> __Cr_pair_iterator_bool_d3967 {
        Self::try_emplace_impl_string_view(this, k)
    }

    #[inline]
    pub unsafe fn op_index_string_view_f086(
        this: *mut Self,
        key: *mut basic_string_view<i8, char_traits_i8>,
    ) -> *mut unique_ptr_MoveOnlyAny {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<basic_string<i8>, unique_ptr_MoveOnlyAny>(
            container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny>::unchecked_deref(
                Self::try_emplace_string_view_0_0(this, key).first,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_emplace_impl_string_view(
        this: *mut Self,
        k: *mut basic_string_view<i8, char_traits_i8>,
    ) -> __Cr_pair_iterator_bool_d3967 {
        let res = container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny>::container_internal_find_or_prepare_insert_string_view_string_view_ref_4048_f85bd(this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny>, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny>::emplace_at_2132(
                this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny>,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut basic_string_view<i8, char_traits_i8>>(k),
                &mut forward_as_tuple(),
            );
        }
        __Cr_pair_iterator_bool_d3967::__Cr_new_T_T_155_a811d(container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny>::non_iterable_iterator_at_slot::<map_slot_type_string_unique_ptr_MoveOnlyAny>(this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny>, res.first), res.second)
    }
}

impl raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn try_emplace_Regexp_ptr_0_0(
        this: *mut Self,
        k: *mut *mut Regexp,
    ) -> pair<raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator, bool> {
        Self::try_emplace_impl_Regexp_ptr(this, k)
    }

    #[inline]
    pub unsafe fn op_index_Regexp_ptr_b357(this: *mut Self, key: *mut *mut Regexp) -> *mut i32 {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*mut Regexp, i32>(
            raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32::unchecked_deref(
                Self::try_emplace_Regexp_ptr_0_0(this, key).first,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_emplace_impl_Regexp_ptr(
        this: *mut Self,
        k: *mut *mut Regexp,
    ) -> pair<raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator, bool> {
        let res = raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32::find_or_prepare_insert_Regexp_ptr(
            this as *mut raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32,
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
            raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32::container_internal_emplace_at_T_T_T_4063_5a73b(
                this as *mut raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32,
                res.first,
                k,
                &mut 0,
            );
        }
        pair::<raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32::non_iterable_iterator_at_slot::<
                map_slot_type<*mut Regexp, i32>,
            >(this as *mut raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32, res.first),
            res.second,
        )
    }
}

impl container_internal_raw_hash_map_b3e01<FlatHashMapPolicy_string_pair_fn_fn> {
    #[inline]
    pub unsafe fn try_emplace_string_0_fn_ref_fn_ref_0(
        this: *mut Self,
        k: *mut basic_string<i8>,
        args: *mut Option<unsafe fn()>,
        args_3: *mut Option<unsafe fn()>,
    ) -> __Cr_pair_iterator_bool_073cb {
        Self::try_emplace_impl_string_fn_ref_fn_ref(this, k, args, args_3)
    }

    #[inline]
    pub unsafe fn try_emplace_impl_string_fn_ref_fn_ref(
        this: *mut Self,
        k: *mut basic_string<i8>,
        args: *mut Option<unsafe fn()>,
        args_3: *mut Option<unsafe fn()>,
    ) -> __Cr_pair_iterator_bool_073cb {
        let res = container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_pair_fn_fn>::container_internal_find_or_prepare_insert_string_string_ref_4048_053ba(this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy_string_pair_fn_fn>, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_pair_fn_fn>::emplace_at_5045(
                this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy_string_pair_fn_fn>,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut basic_string<i8>>(k),
                &mut forward_as_tuple_fn_ref_fn_ref(args, args_3),
            );
        }
        __Cr_pair_iterator_bool_073cb::__Cr_new_T_T_155_a811d(
            container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_pair_fn_fn>::non_iterable_iterator_at_slot::<
                map_slot_type_string_pair_fn_fn,
            >(
                this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy_string_pair_fn_fn>, res.first
            ),
            res.second,
        )
    }
}

impl container_internal_raw_hash_map_b3e01<FlatHashMapPolicy_FastTypeIdType_fn> {
    #[inline]
    pub unsafe fn try_emplace_FastTypeIdType_0_0(
        this: *mut Self,
        k: *const FastTypeIdType,
    ) -> __Cr_pair_iterator_bool_68a6c {
        Self::try_emplace_impl_FastTypeIdType_ref(this, k)
    }

    #[inline]
    pub unsafe fn op_index_FastTypeIdType_0cb4(
        this: *mut Self,
        key: *const FastTypeIdType,
    ) -> *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)> {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<
            FastTypeIdType,
            Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
        >(container_internal_raw_hash_set_60269::<FlatHashMapPolicy_FastTypeIdType_fn>::unchecked_deref(
            Self::try_emplace_FastTypeIdType_0_0(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn try_emplace_impl_FastTypeIdType_ref(
        this: *mut Self,
        k: *const FastTypeIdType,
    ) -> __Cr_pair_iterator_bool_68a6c {
        let res = container_internal_raw_hash_set_60269::<FlatHashMapPolicy_FastTypeIdType_fn>::find_or_prepare_insert_FastTypeIdType(this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy_FastTypeIdType_fn>, k);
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
            container_internal_raw_hash_set_60269::<FlatHashMapPolicy_FastTypeIdType_fn>::container_internal_emplace_at_T_T_T_4063_619b5(this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy_FastTypeIdType_fn>, res.first, k, &mut None);
        }
        __Cr_pair_iterator_bool_68a6c::__Cr_new_T_T_155_a811d(
            container_internal_raw_hash_set_60269::<FlatHashMapPolicy_FastTypeIdType_fn>::non_iterable_iterator_at_slot::<
                map_slot_type_FastTypeIdType_fn,
            >(
                this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy_FastTypeIdType_fn>, res.first
            ),
            res.second,
        )
    }
}

impl raw_hash_map_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn container_internal_try_emplace_i32_0_0_i32_ref_257_13a4a(
        this: *mut Self,
        k: *const i32,
    ) -> pair<raw_hash_set_FlatHashMapPolicy_i32_i32_iterator, bool> {
        Self::container_internal_try_emplace_impl_i32_ref_i32_ref_378_a0de6(this, k)
    }

    #[inline]
    pub unsafe fn op_index_i32_FlatHashMapPolicy_i32_i32_0(this: *mut Self, key: *const i32) -> *mut i32 {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<i32, i32>(raw_hash_set_FlatHashMapPolicy_i32_i32::unchecked_deref(
            Self::container_internal_try_emplace_i32_0_0_i32_ref_257_13a4a(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_impl_i32_ref_i32_ref_378_a0de6(
        this: *mut Self,
        k: *const i32,
    ) -> pair<raw_hash_set_FlatHashMapPolicy_i32_i32_iterator, bool> {
        let res =
            raw_hash_set_FlatHashMapPolicy_i32_i32::container_internal_find_or_prepare_insert_i32_i32_ref_4048_e78a3(
                this as *mut raw_hash_set_FlatHashMapPolicy_i32_i32,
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
            raw_hash_set_FlatHashMapPolicy_i32_i32::container_internal_emplace_at_T_T_T_4063_619b5(
                this as *mut raw_hash_set_FlatHashMapPolicy_i32_i32,
                res.first,
                k,
                &mut 0,
            );
        }
        pair::<raw_hash_set_FlatHashMapPolicy_i32_i32_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_FlatHashMapPolicy_i32_i32::non_iterable_iterator_at_slot::<map_slot_type<i32, i32>>(
                this as *mut raw_hash_set_FlatHashMapPolicy_i32_i32,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn try_emplace_State_ptr_0_0(
        this: *mut Self,
        k: *const *mut DFA_State,
    ) -> pair<raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator, bool> {
        Self::try_emplace_impl_State_ptr_ref(this, k)
    }

    #[inline]
    pub unsafe fn op_index_State_ptr_41f1(this: *mut Self, key: *const *mut DFA_State) -> *mut i32 {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*mut DFA_State, i32>(
            raw_hash_set_FlatHashMapPolicy_State_ptr_i32::unchecked_deref(
                Self::try_emplace_State_ptr_0_0(this, key).first,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_emplace_impl_State_ptr_ref(
        this: *mut Self,
        k: *const *mut DFA_State,
    ) -> pair<raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator, bool> {
        let res = raw_hash_set_FlatHashMapPolicy_State_ptr_i32::find_or_prepare_insert_State_ptr(
            this as *mut raw_hash_set_FlatHashMapPolicy_State_ptr_i32,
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
            raw_hash_set_FlatHashMapPolicy_State_ptr_i32::container_internal_emplace_at_T_T_T_4063_619b5(
                this as *mut raw_hash_set_FlatHashMapPolicy_State_ptr_i32,
                res.first,
                k,
                &mut 0,
            );
        }
        pair::<raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_FlatHashMapPolicy_State_ptr_i32::non_iterable_iterator_at_slot::<
                map_slot_type<*mut DFA_State, i32>,
            >(this as *mut raw_hash_set_FlatHashMapPolicy_State_ptr_i32, res.first),
            res.second,
        )
    }
}

impl raw_hash_map_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn try_emplace_usize_0_0(
        this: *mut Self,
        k: *const usize,
    ) -> pair<raw_hash_set_FlatHashMapPolicy_usize_i32_iterator, bool> {
        Self::try_emplace_impl_usize_ref(this, k)
    }

    #[inline]
    pub unsafe fn op_index_usize_4f4c(this: *mut Self, key: *const usize) -> *mut i32 {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<usize, i32>(raw_hash_set_FlatHashMapPolicy_usize_i32::unchecked_deref(
            Self::try_emplace_usize_0_0(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn try_emplace_impl_usize_ref(
        this: *mut Self,
        k: *const usize,
    ) -> pair<raw_hash_set_FlatHashMapPolicy_usize_i32_iterator, bool> {
        let res = raw_hash_set_FlatHashMapPolicy_usize_i32::container_internal_find_or_prepare_insert_usize_usize_ref_4048_32f95(this as *mut raw_hash_set_FlatHashMapPolicy_usize_i32, k);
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
            raw_hash_set_FlatHashMapPolicy_usize_i32::container_internal_emplace_at_T_T_T_4063_619b5(
                this as *mut raw_hash_set_FlatHashMapPolicy_usize_i32,
                res.first,
                k,
                &mut 0,
            );
        }
        pair::<raw_hash_set_FlatHashMapPolicy_usize_i32_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_FlatHashMapPolicy_usize_i32::non_iterable_iterator_at_slot::<map_slot_type<usize, i32>>(
                this as *mut raw_hash_set_FlatHashMapPolicy_usize_i32,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_5172 {
    #[inline]
    pub unsafe fn try_emplace_SnapshotScopeId_0_0(
        this: *mut Self,
        k: *const SnapshotScopeId,
    ) -> pair<raw_hash_set_5a1e_iterator, bool> {
        Self::try_emplace_impl_SnapshotScopeId_ref(this, k)
    }

    #[inline]
    pub unsafe fn op_index_SnapshotScopeId_48db(
        this: *mut Self,
        key: *const SnapshotScopeId,
    ) -> *mut *mut SnapshotSourceScopeData {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<SnapshotScopeId, *mut SnapshotSourceScopeData>(
            raw_hash_set_5a1e::unchecked_deref(Self::try_emplace_SnapshotScopeId_0_0(this, key).first),
        )
    }

    #[inline]
    pub unsafe fn try_emplace_impl_SnapshotScopeId_ref(
        this: *mut Self,
        k: *const SnapshotScopeId,
    ) -> pair<raw_hash_set_5a1e_iterator, bool> {
        let res = raw_hash_set_5a1e::find_or_prepare_insert_SnapshotScopeId(this as *mut raw_hash_set_5a1e, k);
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
            raw_hash_set_5a1e::container_internal_emplace_at_T_T_T_4063_619b5(
                this as *mut raw_hash_set_5a1e,
                res.first,
                k,
                &mut std::ptr::null_mut::<SnapshotSourceScopeData>(),
            );
        }
        pair::<raw_hash_set_5a1e_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_5a1e::non_iterable_iterator_at_slot::<
                map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>,
            >(this as *mut raw_hash_set_5a1e, res.first),
            res.second,
        )
    }
}
