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

use crate::lib::absl::types::span::Span;
use crate::lib::optional::optional;
use crate::lib::string::basic_string;
use crate::lib::vector::VectorWasmType;
use crate::src::copies::third_party::abseil_cpp::absl::hash::internal::hash::absl_hash_value_string_view;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{
    Hash, HashImpl, HashSelectHashValueProbe, HashStateBase, HashWithSeed, MixingHashState, UniquelyRepresentedProbe,
    combine_raw_impl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;

impl HashWithSeed {
    #[inline]
    pub unsafe fn hash_u8_vector_dictionary_entry(
        self,
        hasher: Hash<DictionaryEntry<VectorWasmType>>,
        value: *const DictionaryEntry<VectorWasmType>,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<DictionaryEntry<VectorWasmType>> { _empty: 0, _of: std::marker::PhantomData }
            .hash_with_seed_u8_vector_dictionary_entry(value, seed)
    }

    #[inline]
    pub unsafe fn hash_i8(self, hasher: Hash<u8>, value: i8, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<u8> { _empty: 0, _of: std::marker::PhantomData }.hash_with_seed_u8(value as u8, seed)
    }

    #[inline]
    pub unsafe fn hash_u8(self, hasher: Hash<u8>, value: u8, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<u8> { _empty: 0, _of: std::marker::PhantomData }.hash_with_seed_u8(value, seed)
    }

    #[inline]
    pub unsafe fn hash_i32_u32(self, hasher: Hash<u32>, value: i32, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<u32> { _empty: 0, _of: std::marker::PhantomData }.hash_with_seed_u32(value as u32, seed)
    }

    #[inline]
    pub unsafe fn hash_u16(self, hasher: Hash<u16>, value: u16, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<u16> { _empty: 0, _of: std::marker::PhantomData }.hash_with_seed_u16(value, seed)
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
pub unsafe fn absl_hash_value(hash_state: MixingHashState, value: bool) -> MixingHashState {
    // We use ~size_t{} instead of 1 so that all bits are different between
    // true/false instead of only 1.
    HashStateBase::combine_with_value_usize(hash_state, &if value { !0 } else { 0 })
}

/// AbslHashValue for hashing std::vector
///
/// Do not use this for vector<bool> on platforms that have a working
/// implementation of std::hash. It does not have a .data(), and a fallback for
/// std::hash<> is most likely faster.
pub unsafe fn absl_hash_value_u8(hash_state: MixingHashState, vector: *const VectorWasmType) -> MixingHashState {
    MixingHashState::combine_contiguous(hash_state, VectorWasmType::data_const(vector), VectorWasmType::size(vector))
}

/// AbslHashValue for hashing std::optional
pub unsafe fn absl_hash_value_usize(mut hash_state: MixingHashState, opt: *const optional<usize>) -> MixingHashState {
    if (*opt).to_bool() {
        hash_state = HashStateBase::combine_with_value_usize(hash_state, optional::<usize>::deref(opt));
    }
    HashStateBase::combine_with_value_3::<bool, MixingHashState, bool>(
        hash_state,
        (*opt).base.base.base.base.base.has_value(),
    )
}

impl HashSelectHashValueProbe<DictionaryEntry<VectorWasmType>> {
    /// The std::conditional_t<false, H, T> test is to enable SFINAE by making T
    /// be a dependent type.
    #[inline]
    pub unsafe fn invoke_u8_vector_dictionary_entry(
        state: MixingHashState,
        value: *const DictionaryEntry<VectorWasmType>,
    ) -> MixingHashState {
        table_of_recent_compares::absl_hash_value_u8(state, value)
    }
}

impl HashSelectHashValueProbe<basic_string<i8>> {
    #[inline]
    pub unsafe fn invoke_string(state: MixingHashState, value: *const basic_string<i8>) -> MixingHashState {
        absl_hash_value_string_view(state, <basic_string<i8>>::to_string_view(value))
    }
}

impl HashSelectHashValueProbe<VectorWasmType> {
    #[inline]
    pub unsafe fn invoke_u8_vector(state: MixingHashState, value: *const VectorWasmType) -> MixingHashState {
        absl_hash_value_u8(state, value)
    }
}

impl MixingHashState {
    /// For performance reasons in non-opt mode, we specialize this for
    /// integral types.
    /// Otherwise we would be instantiating and calling dozens of functions for
    /// something that is just one multiplication and a couple xor's.
    /// The result should be the same as running the whole algorithm, but faster.
    #[inline]
    pub unsafe fn hash_with_seed_u8(value: u8, seed: usize) -> usize {
        // Special case for `bool`, which `make_unsigned` does not support.
        combine_raw_impl(seed, value as usize)
    }

    #[inline]
    pub unsafe fn hash_with_seed_u16(value: u16, seed: usize) -> usize {
        // Special case for `bool`, which `make_unsigned` does not support.
        combine_raw_impl(seed, value as usize)
    }

    #[inline]
    pub unsafe fn hash_with_seed_u8_2(value: *const DictionaryEntry<VectorWasmType>, seed: usize) -> usize {
        HashStateBase::combine_with_value_u8_vector_dictionary_entry(Self::new(seed), value).state
    }
}

impl HashImpl<DictionaryEntry<VectorWasmType>> {
    #[inline]
    pub unsafe fn hash_with_seed_u8_vector_dictionary_entry(
        self,
        value: *const DictionaryEntry<VectorWasmType>,
        seed: usize,
    ) -> usize {
        MixingHashState::hash_with_seed_u8_2(value, seed)
    }
}

impl HashImpl<u8> {
    #[inline]
    pub unsafe fn hash_with_seed_u8(self, value: u8, seed: usize) -> usize {
        MixingHashState::hash_with_seed_u8(value, seed)
    }
}

impl HashImpl<u16> {
    #[inline]
    pub unsafe fn hash_with_seed_u16(self, value: u16, seed: usize) -> usize {
        MixingHashState::hash_with_seed_u16(value, seed)
    }
}

impl HashStateBase {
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
    pub unsafe fn combine_with_value_u8_vector_dictionary_entry(
        state: MixingHashState,
        value: *const DictionaryEntry<VectorWasmType>,
    ) -> MixingHashState {
        Self::combine(HashSelectHashValueProbe::<DictionaryEntry<VectorWasmType>>::invoke_u8_vector_dictionary_entry(
            state, value,
        ))
    }

    pub unsafe fn combine_with_value_i32_i32(
        state: MixingHashState,
        value: *const i32,
        values: *const i32,
    ) -> MixingHashState {
        Self::combine_with_value::<i32>(UniquelyRepresentedProbe::invoke::<i32>(state, value), values)
    }

    pub unsafe fn combine_with_value_usize_optional_u8(
        state: MixingHashState,
        value: optional<usize>,
        values: *const VectorWasmType,
    ) -> MixingHashState {
        Self::combine_with_value_u8_vector(
            HashSelectHashValueProbe::<optional<usize>>::invoke_mixing_hash_state_3::<usize>(state, value),
            values,
        )
    }

    pub unsafe fn combine_with_value_string(state: MixingHashState, value: *const basic_string<i8>) -> MixingHashState {
        Self::combine(HashSelectHashValueProbe::<basic_string<i8>>::invoke_string(state, value))
    }

    pub unsafe fn combine_with_value_u8_vector(
        state: MixingHashState,
        value: *const VectorWasmType,
    ) -> MixingHashState {
        Self::combine(HashSelectHashValueProbe::<VectorWasmType>::invoke_u8_vector(state, value))
    }

    pub unsafe fn combine_with_value_u32(
        state: MixingHashState,
        value: *const u32,
        values: Span<i32>,
    ) -> MixingHashState {
        Self::combine_with_value_3::<Span<i32>, i32, MixingHashState>(
            UniquelyRepresentedProbe::invoke::<u32>(state, value),
            values,
        )
    }
}
