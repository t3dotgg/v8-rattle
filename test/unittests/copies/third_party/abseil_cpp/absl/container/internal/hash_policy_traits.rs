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

use crate::lib::__utility::pair::{pair, pair_FastTypeIdType_fn, pair_const_string_pair_fn_fn};
use crate::lib::__vector::vector::{vector_JsType, vector_i32, vector_u16};
use crate::lib::string::basic_string;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicyBase, FlatHashMapPolicy_FastTypeIdType_fn, FlatHashMapPolicy_string_pair_fn_fn,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetPolicy_DictionaryEntry_string,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement, EqualElement_0d02, EqualElement_5e64, EqualElement_FastTypeIdType_9acc,
    EqualElement_SnapshotScopeId_b327, EqualElement_i32_equal_to_u32, EqualElement_i8_equal_to_u8,
    EqualElement_string_StringEq, EqualElement_string_view_StringEq, EqualElement_u16_equal_to_u16,
    EqualElement_u8_equal_to_u8, HashElement_583b, HashElement_Hash_DictionaryEntry_string_1_0,
    HashElement_Hash_FastTypeIdType_1_0, HashElement_Hash_SnapshotScopeId_1_0, HashElement_Hash_u16_1_0,
    HashElement_Hash_u8_1_0, HashElement_PrefilterHash_0_8, HashElement_StateHash_0_8, HashElement_StringHash_1_0,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::{
    hash_policy_traits, hash_policy_traits_0297, hash_policy_traits_0bb6, hash_policy_traits_357f,
    hash_policy_traits_9e87, hash_policy_traits_FlatHashMapPolicy_State_ptr_i32,
    hash_policy_traits_FlatHashSetPolicy_string,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_raw_hash_set_EmplaceDecomposable_fa565, raw_hash_set_2a54_iterator,
    raw_hash_set_3b56_EmplaceDecomposable, raw_hash_set_3b56_iterator, raw_hash_set_939e_EmplaceDecomposable,
    raw_hash_set_939e_iterator, raw_hash_set_9456_EmplaceDecomposable, raw_hash_set_9456_iterator,
    raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable,
    raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator, raw_hash_set_FlatHashSetPolicy_string_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_string_iterator, raw_hash_set_FlatHashSetPolicy_u16_iterator,
    raw_hash_set_FlatHashSetPolicy_u32_iterator, raw_hash_set_FlatHashSetPolicy_u8_iterator,
    raw_hash_set_dc7d_EmplaceDecomposable, raw_hash_set_dc7d_iterator, raw_hash_set_ea0c_EmplaceDecomposable,
    raw_hash_set_ea0c_iterator,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::re2::src::re2::dfa::{DFA_State, DFA_StateEqual};
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree_PrefilterEqual;

impl hash_policy_traits<FlatHashMapPolicy_FastTypeIdType_fn> {
    /// Provides generalized access to the key for elements, both for elements in
    /// the table and for elements that have not yet been inserted (or even
    /// constructed).  We would like an API that allows us to say: `key(args...)`
    /// but we cannot do that for all cases, so we use this more general API that
    /// can be used for many things, including the following:
    ///
    ///   - Given an element in a table, get its key.
    ///   - Given an element initializer, get its key.
    ///   - Given `emplace()` arguments, get the element key.
    ///
    /// Implementations of this must adhere to a very strict technical
    /// specification around aliasing and consuming arguments:
    ///
    /// Let `value_type` be the result type of `element()` without ref- and
    /// cv-qualifiers. The first argument is a functor, the rest are constructor
    /// arguments for `value_type`. Returns `std::forward<F>(f)(k, xs...)`, where
    /// `k` is the element key, and `xs...` are the new constructor arguments for
    /// `value_type`. It's allowed for `k` to alias `xs...`, and for both to alias
    /// `ts...`. The key won't be touched once `xs...` are used to construct an
    /// element; `ts...` won't be touched at all, which allows `apply()` to consume
    /// any rvalues among them.
    ///
    /// If `value_type` is constructible from `Ts&&...`, `Policy::apply()` must not
    /// trigger a hard compile error unless it originates from `f`. In other words,
    /// `Policy::apply()` must be SFINAE-friendly. If `value_type` is not
    /// constructible from `Ts&&...`, either SFINAE or a hard compile error is OK.
    ///
    /// If `Ts...` is `[cv] value_type[&]` or `[cv] init_type[&]`,
    /// `Policy::apply()` must work. A compile error is not allowed, SFINAE or not.
    #[inline]
    pub unsafe fn apply_0510(f: *mut EqualElement_FastTypeIdType_9acc, ts: *mut pair_FastTypeIdType_fn) -> bool {
        FlatHashMapPolicyBase::apply_4df4(f, ts)
    }

    #[inline]
    pub unsafe fn apply_73de(f: *mut HashElement_Hash_FastTypeIdType_1_0, ts: *mut pair_FastTypeIdType_fn) -> usize {
        FlatHashMapPolicyBase::apply_9afc(f, ts)
    }
}

impl hash_policy_traits_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn apply_b0b9(
        f: *mut raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable,
        ts: *mut *mut DFA_State,
        ts_3: *mut i32,
    ) -> pair<raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator, bool> {
        FlatHashMapPolicyBase::apply_78a7(f, ts, ts_3)
    }
}

impl hash_policy_traits<FlatHashMapPolicy_string_pair_fn_fn> {
    #[inline]
    pub unsafe fn apply_abb3(f: *mut EqualElement_string_StringEq, ts: *mut pair_const_string_pair_fn_fn) -> bool {
        FlatHashMapPolicyBase::apply_71cf(f, ts)
    }
}

impl hash_policy_traits_357f {
    #[inline]
    pub unsafe fn apply_bdd3(
        f: *mut EqualElement_SnapshotScopeId_b327,
        ts: *mut pair<SnapshotScopeId, *mut SnapshotSourceScopeData>,
    ) -> bool {
        FlatHashMapPolicyBase::apply_3cf0(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2f2a(
        f: *mut HashElement_Hash_SnapshotScopeId_1_0,
        ts: *mut pair<SnapshotScopeId, *mut SnapshotSourceScopeData>,
    ) -> usize {
        FlatHashMapPolicyBase::apply_9b39(f, ts)
    }
}

impl hash_policy_traits<FlatHashSetPolicy_DictionaryEntry_string> {
    #[inline]
    pub unsafe fn apply_aa01(f: *mut EqualElement_5e64, ts: *mut DictionaryEntry<basic_string<i8>>) -> bool {
        FlatHashSetPolicy_DictionaryEntry_string::apply_454b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_979e(
        f: *mut HashElement_Hash_DictionaryEntry_string_1_0,
        ts: *mut DictionaryEntry<basic_string<i8>>,
    ) -> usize {
        FlatHashSetPolicy_DictionaryEntry_string::apply_2a9c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a19b(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy_DictionaryEntry_string>,
        ts: *const DictionaryEntry<basic_string<i8>>,
    ) -> pair<raw_hash_set_2a54_iterator, bool> {
        FlatHashSetPolicy_DictionaryEntry_string::apply_7ca8(f, ts)
    }
}

impl hash_policy_traits_0297 {
    #[inline]
    pub unsafe fn apply_67d6(
        f: *mut raw_hash_set_9456_EmplaceDecomposable,
        ts: *const DictionaryEntry<vector_i32>,
    ) -> pair<raw_hash_set_9456_iterator, bool> {
        FlatHashSetPolicy::<DictionaryEntry<vector_i32>>::apply_9d12(f, ts)
    }
}

impl hash_policy_traits_9e87 {
    #[inline]
    pub unsafe fn apply_d9f4(f: *mut EqualElement_0d02, ts: *mut DictionaryEntry<vector_JsType>) -> bool {
        FlatHashSetPolicy::<DictionaryEntry<vector_JsType>>::apply_7db9(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4c89(f: *mut HashElement_583b, ts: *mut DictionaryEntry<vector_JsType>) -> usize {
        FlatHashSetPolicy::<DictionaryEntry<vector_JsType>>::apply_bc7f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_705f(
        f: *mut raw_hash_set_939e_EmplaceDecomposable,
        ts: *const DictionaryEntry<vector_JsType>,
    ) -> pair<raw_hash_set_939e_iterator, bool> {
        FlatHashSetPolicy::<DictionaryEntry<vector_JsType>>::apply_e392(f, ts)
    }
}

impl hash_policy_traits_0bb6 {
    #[inline]
    pub unsafe fn apply_b635(
        f: *mut raw_hash_set_ea0c_EmplaceDecomposable,
        ts: *const DictionaryEntry<vector_u16>,
    ) -> pair<raw_hash_set_ea0c_iterator, bool> {
        FlatHashSetPolicy::<DictionaryEntry<vector_u16>>::apply_d1a6(f, ts)
    }
}

impl hash_policy_traits<FlatHashSetPolicy<*mut DFA_State>> {
    #[inline]
    pub unsafe fn apply_251c(f: EqualElement<*mut DFA_State, DFA_StateEqual>, ts: *mut *mut DFA_State) -> bool {
        FlatHashSetPolicy::<*mut DFA_State>::apply_dada(f, ts)
    }

    #[inline]
    pub unsafe fn apply_36f7(f: *mut HashElement_StateHash_0_8, ts: *mut *mut DFA_State) -> usize {
        FlatHashSetPolicy::<*mut DFA_State>::apply_384d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9c8b(
        f: *mut raw_hash_set_3b56_EmplaceDecomposable,
        ts: *mut *mut DFA_State,
    ) -> pair<raw_hash_set_3b56_iterator, bool> {
        FlatHashSetPolicy::<*mut DFA_State>::apply_EmplaceDecomposable_State_ptr(f, ts)
    }
}

impl hash_policy_traits<FlatHashSetPolicy<*mut Prefilter>> {
    #[inline]
    pub unsafe fn apply_e9f2(
        f: EqualElement<*mut Prefilter, PrefilterTree_PrefilterEqual>,
        ts: *mut *mut Prefilter,
    ) -> bool {
        FlatHashSetPolicy::<*mut Prefilter>::apply_7166(f, ts)
    }

    #[inline]
    pub unsafe fn apply_422c(f: *mut HashElement_PrefilterHash_0_8, ts: *mut *mut Prefilter) -> usize {
        FlatHashSetPolicy::<*mut Prefilter>::apply_437d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d284(
        f: *mut raw_hash_set_dc7d_EmplaceDecomposable,
        ts: *mut *mut Prefilter,
    ) -> pair<raw_hash_set_dc7d_iterator, bool> {
        FlatHashSetPolicy::<*mut Prefilter>::apply_22a1(f, ts)
    }
}

impl hash_policy_traits_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn apply_bbaf(f: *mut EqualElement_string_StringEq, ts: *mut basic_string<i8>) -> bool {
        FlatHashSetPolicy::<basic_string<i8>>::apply_d1e1(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f64c(f: EqualElement_string_view_StringEq, ts: *mut basic_string<i8>) -> bool {
        FlatHashSetPolicy::<basic_string<i8>>::apply_28b7(f, ts)
    }

    #[inline]
    pub unsafe fn apply_bcd7(f: *mut HashElement_StringHash_1_0, ts: *mut basic_string<i8>) -> usize {
        FlatHashSetPolicy::<basic_string<i8>>::apply_656f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f361(
        f: *mut raw_hash_set_FlatHashSetPolicy_string_EmplaceDecomposable,
        ts: *mut basic_string<i8>,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_string_iterator, bool> {
        FlatHashSetPolicy::<basic_string<i8>>::apply_EmplaceDecomposable_string_ref(f, ts)
    }
}

impl hash_policy_traits<FlatHashSetPolicy<u8>> {
    #[inline]
    pub unsafe fn apply_008f(f: EqualElement_i8_equal_to_u8, ts: *mut u8) -> bool {
        FlatHashSetPolicy::<u8>::apply_7be6(f, ts)
    }

    #[inline]
    pub unsafe fn apply_753d(f: *mut EqualElement_u8_equal_to_u8, ts: *mut u8) -> bool {
        FlatHashSetPolicy::<u8>::apply_be80(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2885(f: *mut HashElement_Hash_u8_1_0, ts: *mut u8) -> usize {
        FlatHashSetPolicy::<u8>::apply_HashElement_Hash_u8_1_0_u8_ref(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7214(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<u8>>,
        ts: *const i8,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u8_iterator, bool> {
        FlatHashSetPolicy::<u8>::apply_EmplaceDecomposable_i8_ref(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ba1a(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<u8>>,
        ts: *mut u8,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u8_iterator, bool> {
        FlatHashSetPolicy::<u8>::apply_EmplaceDecomposable_u8(f, ts)
    }
}

impl hash_policy_traits<FlatHashSetPolicy<u32>> {
    #[inline]
    pub unsafe fn apply_ef6a(f: EqualElement_i32_equal_to_u32, ts: *mut u32) -> bool {
        FlatHashSetPolicy::<u32>::apply_8a98(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5f1b(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<u32>>,
        ts: *const i32,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u32_iterator, bool> {
        FlatHashSetPolicy::<u32>::apply_EmplaceDecomposable_i32_ref(f, ts)
    }

    #[inline]
    pub unsafe fn apply_fa0f(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<u32>>,
        ts: *mut u32,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u32_iterator, bool> {
        FlatHashSetPolicy::<u32>::container_internal_apply_EmplaceDecomposable_u32_EmplaceDecomposable_ref_u32_ref_585_9c68b(f, ts)
    }
}

impl hash_policy_traits<FlatHashSetPolicy<u16>> {
    #[inline]
    pub unsafe fn apply_657f(f: *mut EqualElement_u16_equal_to_u16, ts: *mut u16) -> bool {
        FlatHashSetPolicy::<u16>::apply_433d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d74f(f: *mut HashElement_Hash_u16_1_0, ts: *mut u16) -> usize {
        FlatHashSetPolicy::<u16>::apply_HashElement_Hash_u16_1_0_u16_ref(f, ts)
    }

    #[inline]
    pub unsafe fn apply_99a1(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<u16>>,
        ts: *mut u16,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_u16_iterator, bool> {
        FlatHashSetPolicy::<u16>::apply_EmplaceDecomposable_u16(f, ts)
    }
}
