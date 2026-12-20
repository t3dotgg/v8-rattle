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
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_string};
use crate::src::copies::lib::tuple::{__Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e, forward_as_tuple_string_view};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_9595;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_026a;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::unique_ptr_MoveOnlyAny;
use crate::test_::unittests::copies::lib::__utility::pair::{
    __Cr_pair_iterator_bool_073cb, __Cr_pair_iterator_bool_13ac6, __Cr_pair_iterator_bool_47649,
    __Cr_pair_iterator_bool_4a2cc, __Cr_pair_iterator_bool_68a6c, __Cr_pair_iterator_bool_6d2a4,
    __Cr_pair_iterator_bool_c46ac, __Cr_pair_iterator_bool_d3967, __Cr_pair_iterator_bool_e8c7d,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_ASTNode_ptr;
use crate::test_::unittests::copies::lib::tuple::forward_as_tuple_fn_ref_fn_ref;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_2414, raw_hash_set_4579, raw_hash_set_5a1e, raw_hash_set_79d1,
    raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32, raw_hash_set_FlatHashMapPolicy_State_ptr_i32,
    raw_hash_set_FlatHashMapPolicy_i32_i32, raw_hash_set_FlatHashMapPolicy_string_string,
    raw_hash_set_FlatHashMapPolicy_usize_i32, raw_hash_set_e872,
};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyBase;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::regexp::Regexp;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_map_d0d6 {
    pub base: raw_hash_set_2414,
}

impl raw_hash_map_d0d6 {
    #[inline]
    pub unsafe fn new_raw_hash_map_d0d6_ref(p1: *mut Self) -> Self {
        Self { base: raw_hash_set_2414::new_raw_hash_set_2414_ref(p1 as *mut raw_hash_set_2414) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_2414::dtor(this as *mut raw_hash_set_2414); }
}

impl raw_hash_map_9595 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_026a::dtor(this as *mut raw_hash_set_026a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_map_FlatHashMapPolicy_i32_i32 {
    pub base: raw_hash_set_FlatHashMapPolicy_i32_i32,
}

impl raw_hash_map_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        raw_hash_set_FlatHashMapPolicy_i32_i32::dtor(this as *mut raw_hash_set_FlatHashMapPolicy_i32_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_map_a222 {
    pub base: raw_hash_set_4579,
}

impl raw_hash_map_a222 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_4579::dtor(this as *mut raw_hash_set_4579); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_map_FlatHashMapPolicy_State_ptr_i32 {
    pub base: raw_hash_set_FlatHashMapPolicy_State_ptr_i32,
}

impl raw_hash_map_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        raw_hash_set_FlatHashMapPolicy_State_ptr_i32::dtor(this as *mut raw_hash_set_FlatHashMapPolicy_State_ptr_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32 {
    pub base: raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_map_2074 {
    pub base: raw_hash_set_e872,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_map_FlatHashMapPolicy_string_string {
    pub base: raw_hash_set_FlatHashMapPolicy_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_map_bef9 {
    pub base: raw_hash_set_79d1,
}

impl raw_hash_map_bef9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_79d1::dtor(this as *mut raw_hash_set_79d1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_map_FlatHashMapPolicy_usize_i32 {
    pub base: raw_hash_set_FlatHashMapPolicy_usize_i32,
}

impl raw_hash_map_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        raw_hash_set_FlatHashMapPolicy_usize_i32::dtor(this as *mut raw_hash_set_FlatHashMapPolicy_usize_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_map_5172 {
    pub base: raw_hash_set_5a1e,
}

impl raw_hash_map_5172 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_5a1e::dtor(this as *mut raw_hash_set_5a1e); }
}

impl raw_hash_map_d0d6 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_2414::new() } }
}

impl raw_hash_map_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_FlatHashMapPolicy_i32_i32::new() } }
}

impl raw_hash_map_a222 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_4579::new() } }
}

impl raw_hash_map_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_FlatHashMapPolicy_State_ptr_i32::new() } }
}

impl raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32::new() } }
}

impl raw_hash_map_2074 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_e872::new() } }
}

impl raw_hash_map_bef9 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_79d1::new() } }
}

impl raw_hash_map_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_FlatHashMapPolicy_usize_i32::new() } }
}

impl raw_hash_map_5172 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_5a1e::new() } }
}

impl raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32 {
    // All `try_emplace()` overloads make the same guarantees regarding rvalue
    // arguments as `std::unordered_map::try_emplace()`, namely that these
    // functions will not move from rvalue arguments if insertions do not happen.
    #[inline]
    pub unsafe fn try_emplace_Regexp_ptr_0_0(this: *mut Self, k: *mut *mut Regexp) -> __Cr_pair_iterator_bool_c46ac {
        Self::try_emplace_impl_Regexp_ptr(this, k)
    }
}

impl raw_hash_map_2074 {
    #[inline]
    pub unsafe fn try_emplace_string_0_fn_ref_fn_ref_0(
        this: *mut Self,
        k: *mut string,
        args: *mut Option<unsafe fn()>,
        args_3: *mut Option<unsafe fn()>,
    ) -> __Cr_pair_iterator_bool_073cb {
        Self::try_emplace_impl_string_fn_ref_fn_ref(this, k, args, args_3)
    }
}

impl raw_hash_map_bef9 {
    #[inline]
    pub unsafe fn try_emplace_string_view_0_0(this: *mut Self, k: *mut string_view) -> __Cr_pair_iterator_bool_d3967 {
        Self::try_emplace_impl_string_view(this, k)
    }
}

impl raw_hash_map_d0d6 {
    #[inline]
    pub unsafe fn try_emplace_FastTypeIdType_0_0(
        this: *mut Self,
        k: *const FastTypeIdType,
    ) -> __Cr_pair_iterator_bool_68a6c {
        Self::try_emplace_impl_FastTypeIdType_ref(this, k)
    }
}

impl raw_hash_map_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn try_emplace_i32_0_0(this: *mut Self, k: *const i32) -> __Cr_pair_iterator_bool_6d2a4 {
        Self::try_emplace_impl_i32_ref(this, k)
    }
}

impl raw_hash_map_a222 {
    #[inline]
    pub unsafe fn try_emplace_i32_0_0(this: *mut Self, k: *const i32) -> __Cr_pair_iterator_bool_13ac6 {
        Self::try_emplace_impl_i32_ref(this, k)
    }
}

impl raw_hash_map_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn try_emplace_State_ptr_0_0(
        this: *mut Self,
        k: *const *mut DFA_State,
    ) -> __Cr_pair_iterator_bool_e8c7d {
        Self::try_emplace_impl_State_ptr_ref(this, k)
    }
}

impl raw_hash_map_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn try_emplace_usize_0_0(this: *mut Self, k: *const usize) -> __Cr_pair_iterator_bool_47649 {
        Self::try_emplace_impl_usize_ref(this, k)
    }
}

impl raw_hash_map_5172 {
    #[inline]
    pub unsafe fn try_emplace_SnapshotScopeId_0_0(
        this: *mut Self,
        k: *const SnapshotScopeId,
    ) -> __Cr_pair_iterator_bool_4a2cc {
        Self::try_emplace_impl_SnapshotScopeId_ref(this, k)
    }
}

impl raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn op_index_Regexp_ptr_b357(this: *mut Self, key: *mut *mut Regexp) -> *mut i32 {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value_Regexp_ptr_i32(raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32::unchecked_deref(
            Self::try_emplace_Regexp_ptr_0_0(this, key).first,
        ))
    }
}

impl raw_hash_map_bef9 {
    #[inline]
    pub unsafe fn op_index_string_view_f086(this: *mut Self, key: *mut string_view) -> *mut unique_ptr_MoveOnlyAny {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value_string_unique_ptr_MoveOnlyAny(raw_hash_set_79d1::unchecked_deref(
            Self::try_emplace_string_view_0_0(this, key).first,
        ))
    }
}

impl raw_hash_map_d0d6 {
    #[inline]
    pub unsafe fn op_index_FastTypeIdType_0cb4(
        this: *mut Self,
        key: *const FastTypeIdType,
    ) -> *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)> {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value_FastTypeIdType_fn(raw_hash_set_2414::unchecked_deref(
            Self::try_emplace_FastTypeIdType_0_0(this, key).first,
        ))
    }
}

impl raw_hash_map_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn op_index_i32_FlatHashMapPolicy_i32_i32_0(this: *mut Self, key: *const i32) -> *mut i32 {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value_i32_i32(raw_hash_set_FlatHashMapPolicy_i32_i32::unchecked_deref(
            Self::try_emplace_i32_0_0(this, key).first,
        ))
    }
}

impl raw_hash_map_a222 {
    #[inline]
    pub unsafe fn op_index_i32_3464(this: *mut Self, key: *const i32) -> *mut vector_ASTNode_ptr {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value_i32_vector_ASTNode_ptr(raw_hash_set_4579::unchecked_deref(
            Self::try_emplace_i32_0_0(this, key).first,
        ))
    }
}

impl raw_hash_map_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn op_index_State_ptr_41f1(this: *mut Self, key: *const *mut DFA_State) -> *mut i32 {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value_State_ptr_i32(raw_hash_set_FlatHashMapPolicy_State_ptr_i32::unchecked_deref(
            Self::try_emplace_State_ptr_0_0(this, key).first,
        ))
    }
}

impl raw_hash_map_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn op_index_usize_4f4c(this: *mut Self, key: *const usize) -> *mut i32 {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value_usize_i32(raw_hash_set_FlatHashMapPolicy_usize_i32::unchecked_deref(
            Self::try_emplace_usize_0_0(this, key).first,
        ))
    }
}

impl raw_hash_map_5172 {
    #[inline]
    pub unsafe fn op_index_SnapshotScopeId_48db(
        this: *mut Self,
        key: *const SnapshotScopeId,
    ) -> *mut *mut SnapshotSourceScopeData {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value_SnapshotScopeId_1760(raw_hash_set_5a1e::unchecked_deref(
            Self::try_emplace_SnapshotScopeId_0_0(this, key).first,
        ))
    }
}

impl raw_hash_map_d0d6 {
    #[inline]
    pub unsafe fn try_emplace_impl_FastTypeIdType_ref(
        this: *mut Self,
        k: *const FastTypeIdType,
    ) -> __Cr_pair_iterator_bool_68a6c {
        let res = raw_hash_set_2414::find_or_prepare_insert_FastTypeIdType(this as *mut raw_hash_set_2414, k);
        if res.second {
            // Common case: operator[]
            // Note: This has a different run-time performance characteristic than
            // the other branches, due to the usage of a temporary object. In the
            // event that this causes problems (such as a performance regression or
            // a stack overflow), this branch should be modified or removed.
            raw_hash_set_2414::emplace_at_FastTypeIdType_ref_fn(
                this as *mut raw_hash_set_2414,
                res.first,
                k,
                &mut None,
            );
        }
        __Cr_pair_iterator_bool_68a6c::new_iterator_bool_ref_0(
            raw_hash_set_2414::non_iterable_iterator_at_slot(this as *mut raw_hash_set_2414, res.first),
            res.second,
        )
    }
}

impl raw_hash_map_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn try_emplace_impl_i32_ref(this: *mut Self, k: *const i32) -> __Cr_pair_iterator_bool_6d2a4 {
        let res = raw_hash_set_FlatHashMapPolicy_i32_i32::find_or_prepare_insert_i32(
            this as *mut raw_hash_set_FlatHashMapPolicy_i32_i32,
            k,
        );
        if res.second {
            // Common case: operator[]
            // Note: This has a different run-time performance characteristic than
            // the other branches, due to the usage of a temporary object. In the
            // event that this causes problems (such as a performance regression or
            // a stack overflow), this branch should be modified or removed.
            raw_hash_set_FlatHashMapPolicy_i32_i32::emplace_at_i32_ref_i32(
                this as *mut raw_hash_set_FlatHashMapPolicy_i32_i32,
                res.first,
                k,
                &mut 0,
            );
        }
        __Cr_pair_iterator_bool_6d2a4::new_iterator_bool_ref_0(
            raw_hash_set_FlatHashMapPolicy_i32_i32::non_iterable_iterator_at_slot(
                this as *mut raw_hash_set_FlatHashMapPolicy_i32_i32,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_a222 {
    #[inline]
    pub unsafe fn try_emplace_impl_i32_ref(this: *mut Self, k: *const i32) -> __Cr_pair_iterator_bool_13ac6 {
        let res = raw_hash_set_4579::find_or_prepare_insert_i32(this as *mut raw_hash_set_4579, k);
        if res.second {
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_4579::emplace_at_ff6c(
                this as *mut raw_hash_set_4579,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(k),
                &mut forward_as_tuple(),
            );
        }
        __Cr_pair_iterator_bool_13ac6::new_iterator_bool_ref_0(
            raw_hash_set_4579::non_iterable_iterator_at_slot(this as *mut raw_hash_set_4579, res.first),
            res.second,
        )
    }
}

impl raw_hash_map_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn try_emplace_impl_State_ptr_ref(
        this: *mut Self,
        k: *const *mut DFA_State,
    ) -> __Cr_pair_iterator_bool_e8c7d {
        let res = raw_hash_set_FlatHashMapPolicy_State_ptr_i32::find_or_prepare_insert_State_ptr(
            this as *mut raw_hash_set_FlatHashMapPolicy_State_ptr_i32,
            k,
        );
        if res.second {
            // Common case: operator[]
            // Note: This has a different run-time performance characteristic than
            // the other branches, due to the usage of a temporary object. In the
            // event that this causes problems (such as a performance regression or
            // a stack overflow), this branch should be modified or removed.
            raw_hash_set_FlatHashMapPolicy_State_ptr_i32::container_internal_emplace_at_State_ptr_ref_i32_map_slot_type_State_ptr_i32_ptr_State_ptr_ref_i_a0eda(this as *mut raw_hash_set_FlatHashMapPolicy_State_ptr_i32, res.first, k, &mut 0);
        }
        __Cr_pair_iterator_bool_e8c7d::new_iterator_bool_ref_0(
            raw_hash_set_FlatHashMapPolicy_State_ptr_i32::non_iterable_iterator_at_slot(
                this as *mut raw_hash_set_FlatHashMapPolicy_State_ptr_i32,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn try_emplace_impl_Regexp_ptr(this: *mut Self, k: *mut *mut Regexp) -> __Cr_pair_iterator_bool_c46ac {
        let res = raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32::find_or_prepare_insert_Regexp_ptr(
            this as *mut raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32,
            k,
        );
        if res.second {
            // Common case: operator[]
            // Note: This has a different run-time performance characteristic than
            // the other branches, due to the usage of a temporary object. In the
            // event that this causes problems (such as a performance regression or
            // a stack overflow), this branch should be modified or removed.
            raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32::emplace_at_Regexp_ptr_i32(
                this as *mut raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32,
                res.first,
                k,
                &mut 0,
            );
        }
        __Cr_pair_iterator_bool_c46ac::new_iterator_bool_ref_0(
            raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32::non_iterable_iterator_at_slot(
                this as *mut raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_2074 {
    #[inline]
    pub unsafe fn try_emplace_impl_string_fn_ref_fn_ref(
        this: *mut Self,
        k: *mut string,
        args: *mut Option<unsafe fn()>,
        args_3: *mut Option<unsafe fn()>,
    ) -> __Cr_pair_iterator_bool_073cb {
        let res = raw_hash_set_e872::find_or_prepare_insert_string(this as *mut raw_hash_set_e872, k);
        if res.second {
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_e872::emplace_at_5045(
                this as *mut raw_hash_set_e872,
                res.first,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string(k),
                &mut forward_as_tuple_fn_ref_fn_ref(args, args_3),
            );
        }
        __Cr_pair_iterator_bool_073cb::new_iterator_bool_ref_0(
            raw_hash_set_e872::non_iterable_iterator_at_slot(this as *mut raw_hash_set_e872, res.first),
            res.second,
        )
    }
}

impl raw_hash_map_bef9 {
    #[inline]
    pub unsafe fn try_emplace_impl_string_view(this: *mut Self, k: *mut string_view) -> __Cr_pair_iterator_bool_d3967 {
        let res = raw_hash_set_79d1::find_or_prepare_insert_string_view(this as *mut raw_hash_set_79d1, k);
        if res.second {
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_79d1::emplace_at_2132(
                this as *mut raw_hash_set_79d1,
                res.first,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string_view(k),
                &mut forward_as_tuple(),
            );
        }
        __Cr_pair_iterator_bool_d3967::new_iterator_bool_ref_0(
            raw_hash_set_79d1::non_iterable_iterator_at_slot(this as *mut raw_hash_set_79d1, res.first),
            res.second,
        )
    }
}

impl raw_hash_map_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn try_emplace_impl_usize_ref(this: *mut Self, k: *const usize) -> __Cr_pair_iterator_bool_47649 {
        let res = raw_hash_set_FlatHashMapPolicy_usize_i32::find_or_prepare_insert_usize(
            this as *mut raw_hash_set_FlatHashMapPolicy_usize_i32,
            k,
        );
        if res.second {
            // Common case: operator[]
            // Note: This has a different run-time performance characteristic than
            // the other branches, due to the usage of a temporary object. In the
            // event that this causes problems (such as a performance regression or
            // a stack overflow), this branch should be modified or removed.
            raw_hash_set_FlatHashMapPolicy_usize_i32::emplace_at_usize_ref_i32(
                this as *mut raw_hash_set_FlatHashMapPolicy_usize_i32,
                res.first,
                k,
                &mut 0,
            );
        }
        __Cr_pair_iterator_bool_47649::new_iterator_bool_ref_0(
            raw_hash_set_FlatHashMapPolicy_usize_i32::non_iterable_iterator_at_slot(
                this as *mut raw_hash_set_FlatHashMapPolicy_usize_i32,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_5172 {
    #[inline]
    pub unsafe fn try_emplace_impl_SnapshotScopeId_ref(
        this: *mut Self,
        k: *const SnapshotScopeId,
    ) -> __Cr_pair_iterator_bool_4a2cc {
        let res = raw_hash_set_5a1e::find_or_prepare_insert_SnapshotScopeId(this as *mut raw_hash_set_5a1e, k);
        if res.second {
            // Common case: operator[]
            // Note: This has a different run-time performance characteristic than
            // the other branches, due to the usage of a temporary object. In the
            // event that this causes problems (such as a performance regression or
            // a stack overflow), this branch should be modified or removed.
            raw_hash_set_5a1e::emplace_at_ef88(
                this as *mut raw_hash_set_5a1e,
                res.first,
                k,
                &mut std::ptr::null_mut::<SnapshotSourceScopeData>(),
            );
        }
        __Cr_pair_iterator_bool_4a2cc::new_iterator_bool_ref_0(
            raw_hash_set_5a1e::non_iterable_iterator_at_slot(this as *mut raw_hash_set_5a1e, res.first),
            res.second,
        )
    }
}
