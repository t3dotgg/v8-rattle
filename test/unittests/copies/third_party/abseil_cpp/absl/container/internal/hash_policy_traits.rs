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

use crate::lib::string::basic_string;
use crate::lib::utility::pair;
use crate::lib::vector::VectorWasmType;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElementU8VectorDictionaryEntry, HashElementU16Hash, HashElementU8Hash, HashElementU8VectorDictionaryEntryHash,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::{
    HashPolicyTraitsI8, HashPolicyTraitsU8, hash_policy_traits,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetEmplaceDecomposableString, RawHashSetIteratorStringFlatHashSetPolicy,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;

impl HashPolicyTraitsU8 {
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
    pub unsafe fn apply_u8_vector_dictionary_entry_flat_hash_set_policy_u8_vector_dictionary_entry_equal_element(
        f: *mut EqualElementU8VectorDictionaryEntry,
        ts: *mut DictionaryEntry<VectorWasmType>,
    ) -> bool {
        FlatHashSetPolicy::<DictionaryEntry<VectorWasmType>>::apply_u8_vector_dictionary_entry_equal_element(f, ts)
    }

    #[inline]
    pub unsafe fn apply_u8_vector_dictionary_entry_flat_hash_set_policy_u8_vector_dictionary_entry_hash_hash_element(
        f: *mut HashElementU8VectorDictionaryEntryHash,
        ts: *mut DictionaryEntry<VectorWasmType>,
    ) -> usize {
        FlatHashSetPolicy::<DictionaryEntry<VectorWasmType>>::apply_u8_vector_dictionary_entry_hash_hash_element(f, ts)
    }
}

impl HashPolicyTraitsI8 {
    #[inline]
    pub unsafe fn apply_string(
        f: *mut RawHashSetEmplaceDecomposableString,
        ts: *mut basic_string<i8>,
    ) -> pair<RawHashSetIteratorStringFlatHashSetPolicy, bool> {
        FlatHashSetPolicy::<basic_string<i8>>::apply_emplace_decomposable_string(f, ts)
    }
}

impl hash_policy_traits<FlatHashSetPolicy<u8>> {
    #[inline]
    pub unsafe fn apply_u8_flat_hash_set_policy(f: *mut HashElementU8Hash, ts: *mut u8) -> usize {
        FlatHashSetPolicy::<u8>::apply_u8_hash_hash_element(f, ts)
    }
}

impl hash_policy_traits<FlatHashSetPolicy<u16>> {
    #[inline]
    pub unsafe fn apply_u16(f: *mut HashElementU16Hash, ts: *mut u16) -> usize {
        FlatHashSetPolicy::<u16>::apply_u16(f, ts)
    }
}
