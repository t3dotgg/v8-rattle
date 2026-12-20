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
// From third_party/abseil-cpp/absl/container/internal/hash_policy_traits.h

use crate::lib::string::string;
use crate::src::copies::lib::__utility::pair::{pair_const_i32_i32, pair_const_usize_i32};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_i32_equal_to_i32, EqualElement_string_StringEq, EqualElement_string_view_StringEq,
    EqualElement_usize_equal_to_usize, HashElement_Hash_i32_1_0, HashElement_Hash_usize_1_0,
    HashElement_StringHash_1_0,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::hash_policy_traits_FlatHashSetPolicy_u32;
use crate::test_::unittests::copies::lib::__utility::pair::{
    __Cr_pair_iterator_bool_065a6, __Cr_pair_iterator_bool_1aaec, __Cr_pair_iterator_bool_2fbb2,
    __Cr_pair_iterator_bool_37e7a, __Cr_pair_iterator_bool_3db24, __Cr_pair_iterator_bool_573c0,
    __Cr_pair_iterator_bool_6c0d3, __Cr_pair_iterator_bool_8a149, __Cr_pair_iterator_bool_9a77d,
    __Cr_pair_iterator_bool_e8c7d, __Cr_pair_iterator_bool_ea733, pair_7fba, pair_const_FastTypeIdType_fn,
    pair_const_Regexp_ptr_i32, pair_const_State_ptr_i32, pair_const_i32_vector_ASTNode_ptr, pair_const_string_f1fd,
    pair_const_string_pair_fn_fn,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy_DictionaryEntry_string, FlatHashSetPolicy_DictionaryEntry_vector_i32,
    FlatHashSetPolicy_DictionaryEntry_vector_u16, FlatHashSetPolicy_DictionaryEntry_vector_u8,
    FlatHashSetPolicy_Prefilter_ptr, FlatHashSetPolicy_State_ptr, FlatHashSetPolicy_string, FlatHashSetPolicy_u16,
    FlatHashSetPolicy_u8,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_0d02, EqualElement_106c, EqualElement_5e64, EqualElement_FastTypeIdType_9acc,
    EqualElement_Prefilter_ptr_PrefilterEqual, EqualElement_Regexp_ptr_Eq, EqualElement_SnapshotScopeId_b327,
    EqualElement_State_ptr_Eq, EqualElement_State_ptr_StateEqual, EqualElement_c743, EqualElement_i32_equal_to_u32,
    EqualElement_i8_equal_to_u8, EqualElement_u16_equal_to_u16, EqualElement_u8_equal_to_u8, HashElement_583b,
    HashElement_586e, HashElement_9783, HashElement_Hash_DictionaryEntry_string_1_0,
    HashElement_Hash_FastTypeIdType_1_0, HashElement_Hash_SnapshotScopeId_1_0, HashElement_Hash_u16_1_0,
    HashElement_Hash_u8_1_0, HashElement_PrefilterHash_0_8, HashElement_StateHash_0_8,
    container_internal_HashElement_Hash_1_0_46bd6, container_internal_HashElement_Hash_1_0_8d4a9,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_2a54_EmplaceDecomposable, raw_hash_set_3b56_EmplaceDecomposable,
    raw_hash_set_939e_EmplaceDecomposable, raw_hash_set_9456_EmplaceDecomposable,
    raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_string_EmplaceDecomposable, raw_hash_set_FlatHashSetPolicy_u16_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_u32_EmplaceDecomposable, raw_hash_set_FlatHashSetPolicy_u8_EmplaceDecomposable,
    raw_hash_set_dc7d_EmplaceDecomposable, raw_hash_set_ea0c_EmplaceDecomposable,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyBase;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy_u32;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
};
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::prefilter::Prefilter;

// Defines how slots are initialized/destroyed/moved.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_5e09 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashMapPolicy_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_0f75 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashMapPolicy_State_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_b286 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_9e95 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashMapPolicy_usize_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_357f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_5e0d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_0297 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_9e87 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_0bb6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashSetPolicy_State_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashSetPolicy_Prefilter_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashSetPolicy_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashSetPolicy_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashSetPolicy_u16 {
    pub _empty: u8,
}

impl hash_policy_traits_5e09 {
    // Provides generalized access to the key for elements, both for elements in
    // the table and for elements that have not yet been inserted (or even
    // constructed).  We would like an API that allows us to say: `key(args...)`
    // but we cannot do that for all cases, so we use this more general API that
    // can be used for many things, including the following:
    //
    //   - Given an element in a table, get its key.
    //   - Given an element initializer, get its key.
    //   - Given `emplace()` arguments, get the element key.
    //
    // Implementations of this must adhere to a very strict technical
    // specification around aliasing and consuming arguments:
    //
    // Let `value_type` be the result type of `element()` without ref- and
    // cv-qualifiers. The first argument is a functor, the rest are constructor
    // arguments for `value_type`. Returns `std::forward<F>(f)(k, xs...)`, where
    // `k` is the element key, and `xs...` are the new constructor arguments for
    // `value_type`. It's allowed for `k` to alias `xs...`, and for both to alias
    // `ts...`. The key won't be touched once `xs...` are used to construct an
    // element; `ts...` won't be touched at all, which allows `apply()` to consume
    // any rvalues among them.
    //
    // If `value_type` is constructible from `Ts&&...`, `Policy::apply()` must not
    // trigger a hard compile error unless it originates from `f`. In other words,
    // `Policy::apply()` must be SFINAE-friendly. If `value_type` is not
    // constructible from `Ts&&...`, either SFINAE or a hard compile error is OK.
    //
    // If `Ts...` is `[cv] value_type[&]` or `[cv] init_type[&]`,
    // `Policy::apply()` must work. A compile error is not allowed, SFINAE or not.
    #[inline]
    pub unsafe fn apply_0510(f: *mut EqualElement_FastTypeIdType_9acc, ts: *mut pair_const_FastTypeIdType_fn) -> bool {
        FlatHashMapPolicyBase::apply_4df4(f, ts)
    }

    #[inline]
    pub unsafe fn apply_73de(
        f: *mut HashElement_Hash_FastTypeIdType_1_0,
        ts: *mut pair_const_FastTypeIdType_fn,
    ) -> usize {
        FlatHashMapPolicyBase::apply_9afc(f, ts)
    }
}

impl hash_policy_traits_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn apply_25b2(f: *mut EqualElement_i32_equal_to_i32, ts: *mut pair_const_i32_i32) -> bool {
        FlatHashMapPolicyBase::apply_a29a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_3efb(f: *mut HashElement_Hash_i32_1_0, ts: *mut pair_const_i32_i32) -> usize {
        FlatHashMapPolicyBase::apply_41c9(f, ts)
    }
}

impl hash_policy_traits_0f75 {
    #[inline]
    pub unsafe fn apply_551d(
        f: *mut EqualElement_i32_equal_to_i32,
        ts: *mut pair_const_i32_vector_ASTNode_ptr,
    ) -> bool {
        FlatHashMapPolicyBase::apply_1439(f, ts)
    }

    #[inline]
    pub unsafe fn apply_495a(f: *mut HashElement_Hash_i32_1_0, ts: *mut pair_const_i32_vector_ASTNode_ptr) -> usize {
        FlatHashMapPolicyBase::apply_1397(f, ts)
    }
}

impl hash_policy_traits_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn apply_c39c(f: *mut EqualElement_State_ptr_Eq, ts: *mut pair_const_State_ptr_i32) -> bool {
        FlatHashMapPolicyBase::apply_2f2b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1f19(
        f: *mut container_internal_HashElement_Hash_1_0_46bd6,
        ts: *mut pair_const_State_ptr_i32,
    ) -> usize {
        FlatHashMapPolicyBase::apply_d1c0(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b0b9(
        f: *mut raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable,
        ts: *mut *mut DFA_State,
        ts_3: *mut i32,
    ) -> __Cr_pair_iterator_bool_e8c7d {
        FlatHashMapPolicyBase::apply_78a7(f, ts, ts_3)
    }
}

impl hash_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn apply_45c0(f: *mut EqualElement_Regexp_ptr_Eq, ts: *mut pair_const_Regexp_ptr_i32) -> bool {
        FlatHashMapPolicyBase::apply_a634(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a8f5(
        f: *mut container_internal_HashElement_Hash_1_0_8d4a9,
        ts: *mut pair_const_Regexp_ptr_i32,
    ) -> usize {
        FlatHashMapPolicyBase::apply_953e(f, ts)
    }
}

impl hash_policy_traits_b286 {
    #[inline]
    pub unsafe fn apply_abb3(f: *mut EqualElement_string_StringEq, ts: *mut pair_const_string_pair_fn_fn) -> bool {
        FlatHashMapPolicyBase::apply_71cf(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b940(f: *mut EqualElement_string_view_StringEq, ts: *mut pair_const_string_pair_fn_fn) -> bool {
        FlatHashMapPolicyBase::apply_18e3(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0468(f: *mut HashElement_StringHash_1_0, ts: *mut pair_const_string_pair_fn_fn) -> usize {
        FlatHashMapPolicyBase::apply_3d44(f, ts)
    }
}

impl hash_policy_traits_9e95 {
    #[inline]
    pub unsafe fn apply_1d33(f: *mut EqualElement_string_view_StringEq, ts: *mut pair_const_string_f1fd) -> bool {
        FlatHashMapPolicyBase::apply_4f63(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b048(f: *mut HashElement_StringHash_1_0, ts: *mut pair_const_string_f1fd) -> usize {
        FlatHashMapPolicyBase::apply_94c9(f, ts)
    }
}

impl hash_policy_traits_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn apply_ee7d(f: *mut EqualElement_usize_equal_to_usize, ts: *mut pair_const_usize_i32) -> bool {
        FlatHashMapPolicyBase::apply_256a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f953(f: *mut HashElement_Hash_usize_1_0, ts: *mut pair_const_usize_i32) -> usize {
        FlatHashMapPolicyBase::apply_982b(f, ts)
    }
}

impl hash_policy_traits_357f {
    #[inline]
    pub unsafe fn apply_bdd3(f: *mut EqualElement_SnapshotScopeId_b327, ts: *mut pair_7fba) -> bool {
        FlatHashMapPolicyBase::apply_3cf0(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2f2a(f: *mut HashElement_Hash_SnapshotScopeId_1_0, ts: *mut pair_7fba) -> usize {
        FlatHashMapPolicyBase::apply_9b39(f, ts)
    }
}

impl hash_policy_traits_5e0d {
    #[inline]
    pub unsafe fn apply_aa01(f: *mut EqualElement_5e64, ts: *mut DictionaryEntry_string) -> bool {
        FlatHashSetPolicy_DictionaryEntry_string::apply_454b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_979e(
        f: *mut HashElement_Hash_DictionaryEntry_string_1_0,
        ts: *mut DictionaryEntry_string,
    ) -> usize {
        FlatHashSetPolicy_DictionaryEntry_string::apply_2a9c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a19b(
        f: *mut raw_hash_set_2a54_EmplaceDecomposable,
        ts: *const DictionaryEntry_string,
    ) -> __Cr_pair_iterator_bool_ea733 {
        FlatHashSetPolicy_DictionaryEntry_string::apply_7ca8(f, ts)
    }
}

impl hash_policy_traits_0297 {
    #[inline]
    pub unsafe fn apply_987e(f: *mut EqualElement_c743, ts: *mut DictionaryEntry_vector_i32) -> bool {
        FlatHashSetPolicy_DictionaryEntry_vector_i32::apply_88dd(f, ts)
    }

    #[inline]
    pub unsafe fn apply_87c6(f: *mut HashElement_9783, ts: *mut DictionaryEntry_vector_i32) -> usize {
        FlatHashSetPolicy_DictionaryEntry_vector_i32::apply_26b3(f, ts)
    }

    #[inline]
    pub unsafe fn apply_67d6(
        f: *mut raw_hash_set_9456_EmplaceDecomposable,
        ts: *const DictionaryEntry_vector_i32,
    ) -> __Cr_pair_iterator_bool_8a149 {
        FlatHashSetPolicy_DictionaryEntry_vector_i32::apply_9d12(f, ts)
    }
}

impl hash_policy_traits_9e87 {
    #[inline]
    pub unsafe fn apply_d9f4(f: *mut EqualElement_0d02, ts: *mut DictionaryEntry_vector_u8) -> bool {
        FlatHashSetPolicy_DictionaryEntry_vector_u8::apply_7db9(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4c89(f: *mut HashElement_583b, ts: *mut DictionaryEntry_vector_u8) -> usize {
        FlatHashSetPolicy_DictionaryEntry_vector_u8::apply_bc7f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_705f(
        f: *mut raw_hash_set_939e_EmplaceDecomposable,
        ts: *const DictionaryEntry_vector_u8,
    ) -> __Cr_pair_iterator_bool_37e7a {
        FlatHashSetPolicy_DictionaryEntry_vector_u8::apply_e392(f, ts)
    }
}

impl hash_policy_traits_0bb6 {
    #[inline]
    pub unsafe fn apply_cf1e(f: *mut EqualElement_106c, ts: *mut DictionaryEntry_vector_u16) -> bool {
        FlatHashSetPolicy_DictionaryEntry_vector_u16::apply_5535(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a618(f: *mut HashElement_586e, ts: *mut DictionaryEntry_vector_u16) -> usize {
        FlatHashSetPolicy_DictionaryEntry_vector_u16::apply_53bd(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b635(
        f: *mut raw_hash_set_ea0c_EmplaceDecomposable,
        ts: *const DictionaryEntry_vector_u16,
    ) -> __Cr_pair_iterator_bool_2fbb2 {
        FlatHashSetPolicy_DictionaryEntry_vector_u16::apply_d1a6(f, ts)
    }
}

impl hash_policy_traits_FlatHashSetPolicy_State_ptr {
    #[inline]
    pub unsafe fn apply_251c(f: EqualElement_State_ptr_StateEqual, ts: *mut *mut DFA_State) -> bool {
        FlatHashSetPolicy_State_ptr::apply_dada(f, ts)
    }

    #[inline]
    pub unsafe fn apply_36f7(f: *mut HashElement_StateHash_0_8, ts: *mut *mut DFA_State) -> usize {
        FlatHashSetPolicy_State_ptr::apply_384d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9c8b(
        f: *mut raw_hash_set_3b56_EmplaceDecomposable,
        ts: *mut *mut DFA_State,
    ) -> __Cr_pair_iterator_bool_3db24 {
        FlatHashSetPolicy_State_ptr::apply_EmplaceDecomposable_State_ptr(f, ts)
    }
}

impl hash_policy_traits_FlatHashSetPolicy_Prefilter_ptr {
    #[inline]
    pub unsafe fn apply_e9f2(f: EqualElement_Prefilter_ptr_PrefilterEqual, ts: *mut *mut Prefilter) -> bool {
        FlatHashSetPolicy_Prefilter_ptr::apply_7166(f, ts)
    }

    #[inline]
    pub unsafe fn apply_422c(f: *mut HashElement_PrefilterHash_0_8, ts: *mut *mut Prefilter) -> usize {
        FlatHashSetPolicy_Prefilter_ptr::apply_437d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d284(
        f: *mut raw_hash_set_dc7d_EmplaceDecomposable,
        ts: *mut *mut Prefilter,
    ) -> __Cr_pair_iterator_bool_1aaec {
        FlatHashSetPolicy_Prefilter_ptr::apply_22a1(f, ts)
    }
}

impl hash_policy_traits_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn apply_bbaf(f: *mut EqualElement_string_StringEq, ts: *mut string) -> bool {
        FlatHashSetPolicy_string::apply_d1e1(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f64c(f: *mut EqualElement_string_view_StringEq, ts: *mut string) -> bool {
        FlatHashSetPolicy_string::apply_28b7(f, ts)
    }

    #[inline]
    pub unsafe fn apply_bcd7(f: *mut HashElement_StringHash_1_0, ts: *mut string) -> usize {
        FlatHashSetPolicy_string::apply_656f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f361(
        f: *mut raw_hash_set_FlatHashSetPolicy_string_EmplaceDecomposable,
        ts: *mut string,
    ) -> __Cr_pair_iterator_bool_9a77d {
        FlatHashSetPolicy_string::apply_EmplaceDecomposable_string_ref(f, ts)
    }
}

impl hash_policy_traits_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn apply_008f(f: EqualElement_i8_equal_to_u8, ts: *mut u8) -> bool {
        FlatHashSetPolicy_u8::apply_7be6(f, ts)
    }

    #[inline]
    pub unsafe fn apply_753d(f: *mut EqualElement_u8_equal_to_u8, ts: *mut u8) -> bool {
        FlatHashSetPolicy_u8::apply_be80(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2885(f: *mut HashElement_Hash_u8_1_0, ts: *mut u8) -> usize {
        FlatHashSetPolicy_u8::apply_HashElement_Hash_u8_1_0_u8_ref(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7214(
        f: *mut raw_hash_set_FlatHashSetPolicy_u8_EmplaceDecomposable,
        ts: *const i8,
    ) -> __Cr_pair_iterator_bool_6c0d3 {
        FlatHashSetPolicy_u8::apply_EmplaceDecomposable_i8_ref(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ba1a(
        f: *mut raw_hash_set_FlatHashSetPolicy_u8_EmplaceDecomposable,
        ts: *mut u8,
    ) -> __Cr_pair_iterator_bool_6c0d3 {
        FlatHashSetPolicy_u8::apply_EmplaceDecomposable_u8(f, ts)
    }
}

impl hash_policy_traits_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn apply_ef6a(f: EqualElement_i32_equal_to_u32, ts: *mut u32) -> bool {
        FlatHashSetPolicy_u32::apply_8a98(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5f1b(
        f: *mut raw_hash_set_FlatHashSetPolicy_u32_EmplaceDecomposable,
        ts: *const i32,
    ) -> __Cr_pair_iterator_bool_065a6 {
        FlatHashSetPolicy_u32::apply_EmplaceDecomposable_i32_ref(f, ts)
    }

    #[inline]
    pub unsafe fn apply_fa0f(
        f: *mut raw_hash_set_FlatHashSetPolicy_u32_EmplaceDecomposable,
        ts: *mut u32,
    ) -> __Cr_pair_iterator_bool_065a6 {
        FlatHashSetPolicy_u32::container_internal_apply_EmplaceDecomposable_u32_EmplaceDecomposable_ref_u32_ref_585_9c68b(f, ts)
    }
}

impl hash_policy_traits_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn apply_657f(f: *mut EqualElement_u16_equal_to_u16, ts: *mut u16) -> bool {
        FlatHashSetPolicy_u16::apply_433d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d74f(f: *mut HashElement_Hash_u16_1_0, ts: *mut u16) -> usize {
        FlatHashSetPolicy_u16::apply_HashElement_Hash_u16_1_0_u16_ref(f, ts)
    }

    #[inline]
    pub unsafe fn apply_99a1(
        f: *mut raw_hash_set_FlatHashSetPolicy_u16_EmplaceDecomposable,
        ts: *mut u16,
    ) -> __Cr_pair_iterator_bool_573c0 {
        FlatHashSetPolicy_u16::apply_EmplaceDecomposable_u16(f, ts)
    }
}
