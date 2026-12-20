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

use std::marker::PhantomData;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::src::compiler::turboshaft::index::{OpIndex, OptionalOpIndex};
use crate::src::compiler::turboshaft::representations::MemoryRepresentationEnum;
use crate::src::maglev::maglev_ir::InlinedAllocation;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::StringHash;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{
    CombineRaw, Hash, HashImpl, HashSelectHashValueProbe, HashStateBase, HashWithSeed, MixingHashState,
    UniquelyRepresentedProbe, combine_raw_impl,
};

impl HashWithSeed {
    #[inline]
    pub unsafe fn hash_str(self, hasher: StringHash, value: *const i8, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed(string_view::from_value(value), seed)
    }

    #[inline]
    pub unsafe fn hash_string(self, hasher: StringHash, value: *const string, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed(string::to_basic_string_view(value), seed)
    }

    #[inline]
    pub unsafe fn hash_string_view(self, hasher: StringHash, value: string_view, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed(value, seed)
    }

    #[inline]
    pub unsafe fn hash_i32_i32(self, hasher: Hash<i32>, value: i32, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<i32> { _empty: 0, _of: PhantomData }.hash_with_seed_i32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_u32(self, hasher: Hash<u32>, value: u32, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<u32> { _empty: 0, _of: PhantomData }.hash_with_seed_u32(value, seed)
    }

    #[inline]
    pub unsafe fn hash_usize(self, hasher: Hash<usize>, value: usize, seed: usize) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashImpl::<usize> { _empty: 0, _of: PhantomData }.hash_with_seed_usize(value, seed)
    }
}

/// Convenience function that combines `hash_state` with the byte representation
/// of `value`.
pub unsafe fn hash_bytes_u8(hash_state: MixingHashState, value: *const u8) -> MixingHashState {
    let start = value;
    let v = *start as usize;
    rt::zeroed!(CombineRaw).call(hash_state, v)
}

pub unsafe fn hash_bytes_memory_representation_enum(
    hash_state: MixingHashState,
    value: *const MemoryRepresentationEnum,
) -> MixingHashState {
    let start = value as *const u8;
    let v = *start as usize;
    rt::zeroed!(CombineRaw).call(hash_state, v)
}

/// AbslHashValue() for hashing pointers
pub unsafe fn absl_hash_value(hash_state: MixingHashState, ptr: *mut InlinedAllocation) -> MixingHashState {
    let v = ptr as usize;
    // Due to alignment, pointers tend to have low bits as zero, and the next few
    // bits follow a pattern since they are also multiples of some base value.
    // The PointerAlignment test verifies that our mixing is good enough to handle
    // these cases.
    HashStateBase::combine_with_value_usize(hash_state, &raw const v)
}

// -----------------------------------------------------------------------------
// AbslHashValue for Composite Types
// -----------------------------------------------------------------------------

/// AbslHashValue() for hashing pairs
pub unsafe fn absl_hash_value_op_index(hash_state: MixingHashState, p: *const pair<OpIndex, i32>) -> MixingHashState {
    HashStateBase::combine_with_value_op_index_i32(hash_state, (*p).first, &raw const (*p).second)
}

// -----------------------------------------------------------------------------
// AbslHashValue for String-Like Types
// -----------------------------------------------------------------------------

/// AbslHashValue for hashing strings
///
/// All the string-like types supported here provide the same hash expansion for
/// the same character sequence. These types are:
///
///  - `absl::Cord`
///  - `std::string` (and std::basic_string<T, std::char_traits<T>, A> for
///      any allocator A and any T in {char, wchar_t, char8_t, char16_t,
///      char32_t})
///  - `absl::string_view`, `std::string_view`, `std::wstring_view`,
///    `std::u8string_view`, `std::u16string_view`, and `std::u32_string_view`.
///
/// For simplicity, we currently support only strings built on `char`, `wchar_t`,
/// `char8_t`, `char16_t`, or `char32_t`. This support may be broadened, if
/// necessary, but with some caution - this overload would misbehave in cases
/// where the traits' `eq()` member isn't equivalent to `==` on the underlying
/// character type.
pub unsafe fn absl_hash_value_string_view(hash_state: MixingHashState, str_: string_view) -> MixingHashState {
    HashStateBase::combine_contiguous(hash_state, str_.data(), str_.size())
}

impl UniquelyRepresentedProbe {
    #[inline]
    pub unsafe fn invoke_u8(state: MixingHashState, value: *const u8) -> MixingHashState { hash_bytes_u8(state, value) }

    #[inline]
    pub unsafe fn invoke_memory_representation_enum(
        state: MixingHashState,
        value: *const MemoryRepresentationEnum,
    ) -> MixingHashState {
        hash_bytes_memory_representation_enum(state, value)
    }
}

impl HashSelectHashValueProbe<pair<OpIndex, i32>> {
    /// The std::conditional_t<false, H, T> test is to enable SFINAE by making T
    /// be a dependent type.
    #[inline]
    pub unsafe fn invoke_op_index(state: MixingHashState, value: pair<OpIndex, i32>) -> MixingHashState {
        absl_hash_value_op_index(state, &raw const value)
    }
}

impl MixingHashState {
    /// For performance reasons in non-opt mode, we specialize this for
    /// integral types.
    /// Otherwise we would be instantiating and calling dozens of functions for
    /// something that is just one multiplication and a couple xor's.
    /// The result should be the same as running the whole algorithm, but faster.
    #[inline]
    pub unsafe fn hash_with_seed_u32(value: u32, seed: usize) -> usize {
        // Special case for `bool`, which `make_unsigned` does not support.
        combine_raw_impl(seed, value as usize)
    }

    #[inline]
    pub unsafe fn hash_with_seed_usize(value: usize, seed: usize) -> usize {
        // Special case for `bool`, which `make_unsigned` does not support.
        combine_raw_impl(seed, value)
    }

    #[inline]
    pub unsafe fn hash_with_seed_op_index(value: pair<OpIndex, i32>, seed: usize) -> usize {
        HashStateBase::combine_with_value_op_index_pair(Self::new(seed), value).state
    }
}

impl HashImpl<i32> {
    #[inline]
    pub unsafe fn hash_with_seed_i32(self, value: i32, seed: usize) -> usize {
        MixingHashState::hash_with_seed_i32(value, seed)
    }
}

impl HashImpl<u32> {
    #[inline]
    pub unsafe fn hash_with_seed_u32(self, value: u32, seed: usize) -> usize {
        MixingHashState::hash_with_seed_u32(value, seed)
    }
}

impl HashImpl<usize> {
    #[inline]
    pub unsafe fn hash_with_seed_usize(self, value: usize, seed: usize) -> usize {
        MixingHashState::hash_with_seed_usize(value, seed)
    }
}

impl Hash<OpIndex> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: Self) -> *mut Self { this }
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
    pub unsafe fn combine_with_value_i32_u8(
        state: MixingHashState,
        value: *const i32,
        values: *const u8,
        values_2: *const MemoryRepresentationEnum,
    ) -> MixingHashState {
        Self::combine_with_value_u8(UniquelyRepresentedProbe::invoke(state, value), values, values_2)
    }

    pub unsafe fn combine_with_value_op_index_pair(
        state: MixingHashState,
        value: pair<OpIndex, i32>,
    ) -> MixingHashState {
        Self::combine(HashSelectHashValueProbe::<pair<OpIndex, i32>>::invoke_op_index(state, value))
    }

    pub unsafe fn combine_with_value_u8(
        state: MixingHashState,
        value: *const u8,
        values: *const MemoryRepresentationEnum,
    ) -> MixingHashState {
        Self::combine_with_value_memory_representation_enum(UniquelyRepresentedProbe::invoke_u8(state, value), values)
    }

    pub unsafe fn combine_with_value_memory_representation_enum(
        state: MixingHashState,
        value: *const MemoryRepresentationEnum,
    ) -> MixingHashState {
        Self::combine(UniquelyRepresentedProbe::invoke_memory_representation_enum(state, value))
    }

    pub unsafe fn combine_with_value_op_index_i32(
        state: MixingHashState,
        value: OpIndex,
        values: *const i32,
    ) -> MixingHashState {
        Self::combine_with_value(HashSelectHashValueProbe::invoke(state, value), values)
    }

    pub unsafe fn combine_with_value_op_index_optional_op_index(
        state: MixingHashState,
        value: OpIndex,
        values: OptionalOpIndex,
        values_2: *const i32,
        values_3: *const u8,
        values_4: *const MemoryRepresentationEnum,
    ) -> MixingHashState {
        Self::combine_with_value_optional_op_index(
            HashSelectHashValueProbe::invoke(state, value),
            values,
            values_2,
            values_3,
            values_4,
        )
    }

    pub unsafe fn combine_with_value_optional_op_index(
        state: MixingHashState,
        value: OptionalOpIndex,
        values: *const i32,
        values_2: *const u8,
        values_3: *const MemoryRepresentationEnum,
    ) -> MixingHashState {
        Self::combine_with_value_i32_u8(HashSelectHashValueProbe::invoke(state, value), values, values_2, values_3)
    }

    pub unsafe fn combine_with_value_inlined_allocation(
        state: MixingHashState,
        value: *mut InlinedAllocation,
        values: *const i32,
    ) -> MixingHashState {
        Self::combine_with_value(
            HashSelectHashValueProbe::invoke_3::<MixingHashState, *mut InlinedAllocation>(state, value),
            values,
        )
    }
}
