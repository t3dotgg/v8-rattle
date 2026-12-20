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
// -----------------------------------------------------------------------------
// File: hash.h
// -----------------------------------------------------------------------------
//
// From third_party/abseil-cpp/absl/hash/internal/hash.h

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::{AbslHashValue_MixingHashState, FastTypeIdType};
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{
    CombineRawImpl, Hash, HashImpl, HashImpl_DictionaryEntry_string, HashImpl_string_view, HashSelect_HashValueProbe,
    HashSelect_HashValueProbe_DictionaryEntry_string, HashSelect_UniquelyRepresentedProbe,
    HashStateBase_MixingHashState, HashWithSeed, Hash_DictionaryEntry_string, MixingHashState,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    AbslHashValue_MixingHashState_string, AbslHashValue_MixingHashState_vector_u8, DictionaryEntry,
};
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::prefilter::Prefilter;

impl HashWithSeed {
    #[inline]
    pub unsafe fn hash_f283(self, hasher: Hash<FastTypeIdType>, value: FastTypeIdType, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<FastTypeIdType> { _empty: 0, _of: std::marker::PhantomData }
            .hash_with_seed_FastTypeIdType_ref(value, seed)
    }

    #[inline]
    pub unsafe fn hash_843b(
        self,
        hasher: Hash_DictionaryEntry_string,
        value: *const DictionaryEntry<basic_string<i8>>,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl_DictionaryEntry_string { _empty: 0, _of: std::marker::PhantomData }
            .hash_with_seed_DictionaryEntry_string_ref(value, seed)
    }

    #[inline]
    pub unsafe fn hash_0362(
        self,
        hasher: Hash<DictionaryEntry<vector_JsType>>,
        value: *const DictionaryEntry<vector_JsType>,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<DictionaryEntry<vector_JsType>> { _empty: 0, _of: std::marker::PhantomData }
            .hash_with_seed_DictionaryEntry_vector_u8_ref(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_u8_i8(self, hasher: Hash<u8>, value: i8, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<u8> { _empty: 0, _of: std::marker::PhantomData }.hash_with_seed_u8_ref(value as u8, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_u8_u8(self, hasher: Hash<u8>, value: u8, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<u8> { _empty: 0, _of: std::marker::PhantomData }.hash_with_seed_u8_ref(value, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_u32_i32(self, hasher: Hash<u32>, value: i32, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<u32> { _empty: 0, _of: std::marker::PhantomData }.hash_with_seed_u32_ref(value as u32, seed)
    }

    #[inline]
    pub unsafe fn hash_Hash_u16_u16(self, hasher: Hash<u16>, value: u16, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<u16> { _empty: 0, _of: std::marker::PhantomData }.hash_with_seed_u16_ref(value, seed)
    }

    #[inline]
    pub unsafe fn hash_2735(self, hasher: Hash<SnapshotScopeId>, value: SnapshotScopeId, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<SnapshotScopeId> { _empty: 0, _of: std::marker::PhantomData }
            .hash_with_seed_SnapshotScopeId_ref(value, seed)
    }
}

// -----------------------------------------------------------------------------
// AbslHashValue for Basic Types
// -----------------------------------------------------------------------------

// Note: Default `AbslHashValue` implementations live in `hash_internal`. This
// allows us to block lexical scope lookup when doing an unqualified call to
// `AbslHashValue` below. User-defined implementations of `AbslHashValue` can
// only be found via ADL.

/// AbslHashValue() for hashing bool values
///
/// We use SFINAE to ensure that this overload only accepts bool, not types that
/// are convertible to bool.
pub unsafe fn AbslHashValue_MixingHashState_bool(hash_state: MixingHashState, value: bool) -> MixingHashState {
    // We use ~size_t{} instead of 1 so that all bits are different between
    // true/false instead of only 1.
    HashStateBase_MixingHashState::combine_usize(hash_state, &if value { !0 } else { 0 })
}

/// AbslHashValue for hashing std::vector
///
/// Do not use this for vector<bool> on platforms that have a working
/// implementation of std::hash. It does not have a .data(), and a fallback for
/// std::hash<> is most likely faster.
pub unsafe fn AbslHashValue_MixingHashState_u8_allocator_u8(
    hash_state: MixingHashState,
    vector: *const vector_JsType,
) -> MixingHashState {
    MixingHashState::combine_contiguous(hash_state, vector_JsType::data_const(vector), vector_JsType::size(vector))
}

/// AbslHashValue for hashing std::optional
pub unsafe fn AbslHashValue_MixingHashState_usize(
    mut hash_state: MixingHashState,
    opt: *const __Cr_optional_15d95<usize>,
) -> MixingHashState {
    if (*opt).__Cr_to_bool_const_b2e93() {
        hash_state = HashStateBase_MixingHashState::combine_usize(
            hash_state,
            __Cr_optional_15d95::<usize>::__Cr_op_deref_const_d5249(opt),
        );
    }
    HashStateBase_MixingHashState::combine_bool(
        hash_state,
        (*opt).base.base.base.base.base.__Cr_has_value_const_bef97(),
    )
}

impl HashSelect_HashValueProbe<FastTypeIdType> {
    /// The std::conditional_t<false, H, T> test is to enable SFINAE by making T
    /// be a dependent type.
    #[inline]
    pub unsafe fn Invoke_MixingHashState_FastTypeIdType(
        state: MixingHashState,
        value: FastTypeIdType,
    ) -> MixingHashState {
        AbslHashValue_MixingHashState(state, value)
    }
}

impl HashSelect_HashValueProbe<Span<i32>> {
    #[inline]
    pub unsafe fn Invoke_MixingHashState_Span_const_i32(state: MixingHashState, value: Span<i32>) -> MixingHashState {
        crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::AbslHashValue_MixingHashState(
            state, value,
        )
    }
}

impl HashSelect_HashValueProbe<bool> {
    #[inline]
    pub unsafe fn Invoke_MixingHashState(state: MixingHashState, value: bool) -> MixingHashState {
        AbslHashValue_MixingHashState_bool(state, value)
    }
}

impl HashSelect_HashValueProbe_DictionaryEntry_string {
    #[inline]
    pub unsafe fn Invoke_MixingHashState_DictionaryEntry_string_ref(
        state: MixingHashState,
        value: *const DictionaryEntry<basic_string<i8>>,
    ) -> MixingHashState {
        AbslHashValue_MixingHashState_string(state, value)
    }
}

impl HashSelect_HashValueProbe<DictionaryEntry<vector_JsType>> {
    #[inline]
    pub unsafe fn Invoke_MixingHashState_DictionaryEntry_vector_u8_ref(
        state: MixingHashState,
        value: *const DictionaryEntry<vector_JsType>,
    ) -> MixingHashState {
        AbslHashValue_MixingHashState_vector_u8(state, value)
    }
}

impl HashSelect_HashValueProbe<DFA_State> {
    #[inline]
    pub unsafe fn Invoke_MixingHashState_State_ref(state: MixingHashState, value: *const DFA_State) -> MixingHashState {
        crate::third_party::re2::src::re2::dfa::AbslHashValue_MixingHashState(state, value)
    }
}

impl HashSelect_HashValueProbe<Prefilter> {
    #[inline]
    pub unsafe fn Invoke_MixingHashState_Prefilter_ref(
        state: MixingHashState,
        value: *const Prefilter,
    ) -> MixingHashState {
        crate::third_party::re2::src::re2::prefilter::AbslHashValue_MixingHashState(state, value)
    }
}

impl HashSelect_HashValueProbe<__Cr_optional_15d95<usize>> {
    #[inline]
    pub unsafe fn Invoke_MixingHashState_optional_usize(
        state: MixingHashState,
        value: __Cr_optional_15d95<usize>,
    ) -> MixingHashState {
        AbslHashValue_MixingHashState_usize(state, &raw const value)
    }
}

impl HashSelect_HashValueProbe<basic_string<i8>> {
    #[inline]
    pub unsafe fn Invoke_MixingHashState_string_ref(
        state: MixingHashState,
        value: *const basic_string<i8>,
    ) -> MixingHashState {
        crate::src::copies::third_party::abseil_cpp::absl::hash::internal::hash::AbslHashValue_MixingHashState(
            state,
            <basic_string<i8>>::to_string_view(value),
        )
    }
}

impl HashSelect_HashValueProbe<vector_JsType> {
    #[inline]
    pub unsafe fn Invoke_MixingHashState_vector_u8_ref(
        state: MixingHashState,
        value: *const vector_JsType,
    ) -> MixingHashState {
        AbslHashValue_MixingHashState_u8_allocator_u8(state, value)
    }
}

impl HashSelect_HashValueProbe<SnapshotScopeId> {
    #[inline]
    pub unsafe fn Invoke_MixingHashState_SnapshotScopeId(
        state: MixingHashState,
        value: SnapshotScopeId,
    ) -> MixingHashState {
        crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::AbslHashValue_MixingHashState(
            state,
            &raw const value,
        )
    }
}

impl MixingHashState {
    #[inline]
    pub unsafe fn hash_State(value: *const DFA_State) -> usize { Self::hash_with_seed_State_0(value, Self::Seed()) }

    #[inline]
    pub unsafe fn hash_Prefilter(value: *const Prefilter) -> usize {
        Self::hash_with_seed_Prefilter_0(value, Self::Seed())
    }

    #[inline]
    pub unsafe fn hash_string_view(value: basic_string_view<i8, char_traits_i8>) -> usize {
        Self::hash_with_seed_string_view_0(value, Self::Seed())
    }

    /// For performance reasons in non-opt mode, we specialize this for
    /// integral types.
    /// Otherwise we would be instantiating and calling dozens of functions for
    /// something that is just one multiplication and a couple xor's.
    /// The result should be the same as running the whole algorithm, but faster.
    #[inline]
    pub unsafe fn hash_with_seed_u8_0(value: u8, seed: usize) -> usize {
        // Special case for `bool`, which `make_unsigned` does not support.
        CombineRawImpl(seed, value as usize)
    }

    #[inline]
    pub unsafe fn hash_with_seed_u16_0(value: u16, seed: usize) -> usize {
        // Special case for `bool`, which `make_unsigned` does not support.
        CombineRawImpl(seed, value as usize)
    }

    #[inline]
    pub unsafe fn hash_with_seed_FastTypeIdType_0(value: FastTypeIdType, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_FastTypeIdType(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_DictionaryEntry_string_0(
        value: *const DictionaryEntry<basic_string<i8>>,
        seed: usize,
    ) -> usize {
        HashStateBase_MixingHashState::combine_DictionaryEntry_string(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_DictionaryEntry_vector_u8_0(
        value: *const DictionaryEntry<vector_JsType>,
        seed: usize,
    ) -> usize {
        HashStateBase_MixingHashState::combine_DictionaryEntry_vector_u8(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_State_0(value: *const DFA_State, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_State(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_Prefilter_0(value: *const Prefilter, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_Prefilter(Self::new(seed), value).state_
    }

    #[inline]
    pub unsafe fn hash_with_seed_SnapshotScopeId_0(value: SnapshotScopeId, seed: usize) -> usize {
        HashStateBase_MixingHashState::combine_SnapshotScopeId(Self::new(seed), value).state_
    }
}

impl HashImpl<DFA_State> {
    #[inline]
    pub unsafe fn call_State_ref(self, value: *const DFA_State) -> usize { MixingHashState::hash_State(value) }
}

impl HashImpl<Prefilter> {
    #[inline]
    pub unsafe fn call_Prefilter_ref(self, value: *const Prefilter) -> usize { MixingHashState::hash_Prefilter(value) }
}

impl HashImpl_string_view {
    #[inline]
    pub unsafe fn call_string_view_ref(self, value: basic_string_view<i8, char_traits_i8>) -> usize {
        MixingHashState::hash_string_view(value)
    }
}

impl HashImpl<FastTypeIdType> {
    #[inline]
    pub unsafe fn hash_with_seed_FastTypeIdType_ref(self, value: FastTypeIdType, seed: usize) -> usize {
        MixingHashState::hash_with_seed_FastTypeIdType_0(value, seed)
    }
}

impl HashImpl_DictionaryEntry_string {
    #[inline]
    pub unsafe fn hash_with_seed_DictionaryEntry_string_ref(
        self,
        value: *const DictionaryEntry<basic_string<i8>>,
        seed: usize,
    ) -> usize {
        MixingHashState::hash_with_seed_DictionaryEntry_string_0(value, seed)
    }
}

impl HashImpl<DictionaryEntry<vector_JsType>> {
    #[inline]
    pub unsafe fn hash_with_seed_DictionaryEntry_vector_u8_ref(
        self,
        value: *const DictionaryEntry<vector_JsType>,
        seed: usize,
    ) -> usize {
        MixingHashState::hash_with_seed_DictionaryEntry_vector_u8_0(value, seed)
    }
}

impl HashImpl<u8> {
    #[inline]
    pub unsafe fn hash_with_seed_u8_ref(self, value: u8, seed: usize) -> usize {
        MixingHashState::hash_with_seed_u8_0(value, seed)
    }
}

impl HashImpl<u16> {
    #[inline]
    pub unsafe fn hash_with_seed_u16_ref(self, value: u16, seed: usize) -> usize {
        MixingHashState::hash_with_seed_u16_0(value, seed)
    }
}

impl HashImpl<SnapshotScopeId> {
    #[inline]
    pub unsafe fn hash_with_seed_SnapshotScopeId_ref(self, value: SnapshotScopeId, seed: usize) -> usize {
        MixingHashState::hash_with_seed_SnapshotScopeId_0(value, seed)
    }
}

impl HashStateBase_MixingHashState {
    /// Combines an arbitrary number of values into a hash state, returning the
    /// updated state.
    ///
    /// Each of the value types `T` must be separately hashable by the Abseil
    /// hashing framework.
    ///
    /// NOTE:
    ///
    ///   state = H::combine(std::move(state), value1, value2, value3);
    ///
    /// is guaranteed to produce the same hash expansion as:
    ///
    ///   state = H::combine(std::move(state), value1);
    ///   state = H::combine(std::move(state), value2);
    ///   state = H::combine(std::move(state), value3);
    pub unsafe fn combine_FastTypeIdType(state: MixingHashState, value: FastTypeIdType) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe::<FastTypeIdType>::Invoke_MixingHashState_FastTypeIdType(state, value))
    }

    pub unsafe fn combine_Span_const_i32(state: MixingHashState, value: Span<i32>) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe::<Span<i32>>::Invoke_MixingHashState_Span_const_i32(state, value))
    }

    pub unsafe fn combine_bool(state: MixingHashState, value: bool) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe::<bool>::Invoke_MixingHashState(state, value))
    }

    pub unsafe fn combine_DictionaryEntry_string(
        state: MixingHashState,
        value: *const DictionaryEntry<basic_string<i8>>,
    ) -> MixingHashState {
        Self::combine(
            HashSelect_HashValueProbe_DictionaryEntry_string::Invoke_MixingHashState_DictionaryEntry_string_ref(
                state, value,
            ),
        )
    }

    pub unsafe fn combine_DictionaryEntry_vector_u8(
        state: MixingHashState,
        value: *const DictionaryEntry<vector_JsType>,
    ) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe::<DictionaryEntry<vector_JsType>>::Invoke_MixingHashState_DictionaryEntry_vector_u8_ref(state, value))
    }

    pub unsafe fn combine_i32_i32(state: MixingHashState, value: *const i32, values: *const i32) -> MixingHashState {
        Self::hash_internal_combine_MixingHashState_T_1676_a7deb::<i32>(
            HashSelect_UniquelyRepresentedProbe::Invoke::<i32>(state, value),
            values,
        )
    }

    pub unsafe fn combine_State(state: MixingHashState, value: *const DFA_State) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe::<DFA_State>::Invoke_MixingHashState_State_ref(state, value))
    }

    pub unsafe fn combine_Prefilter(state: MixingHashState, value: *const Prefilter) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe::<Prefilter>::Invoke_MixingHashState_Prefilter_ref(state, value))
    }

    pub unsafe fn combine_optional_usize_string(
        state: MixingHashState,
        value: __Cr_optional_15d95<usize>,
        values: *const basic_string<i8>,
    ) -> MixingHashState {
        Self::combine_string(
            HashSelect_HashValueProbe::<__Cr_optional_15d95<usize>>::Invoke_MixingHashState_optional_usize(
                state, value,
            ),
            values,
        )
    }

    pub unsafe fn combine_optional_usize_vector_u8(
        state: MixingHashState,
        value: __Cr_optional_15d95<usize>,
        values: *const vector_JsType,
    ) -> MixingHashState {
        Self::combine_vector_u8(
            HashSelect_HashValueProbe::<__Cr_optional_15d95<usize>>::Invoke_MixingHashState_optional_usize(
                state, value,
            ),
            values,
        )
    }

    pub unsafe fn combine_string(state: MixingHashState, value: *const basic_string<i8>) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe::<basic_string<i8>>::Invoke_MixingHashState_string_ref(state, value))
    }

    pub unsafe fn combine_vector_u8(state: MixingHashState, value: *const vector_JsType) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe::<vector_JsType>::Invoke_MixingHashState_vector_u8_ref(state, value))
    }

    pub unsafe fn combine_u32_Span_const_i32(
        state: MixingHashState,
        value: *const u32,
        values: Span<i32>,
    ) -> MixingHashState {
        Self::combine_Span_const_i32(HashSelect_UniquelyRepresentedProbe::Invoke::<u32>(state, value), values)
    }

    pub unsafe fn combine_SnapshotScopeId(state: MixingHashState, value: SnapshotScopeId) -> MixingHashState {
        Self::combine(HashSelect_HashValueProbe::<SnapshotScopeId>::Invoke_MixingHashState_SnapshotScopeId(
            state, value,
        ))
    }
}
