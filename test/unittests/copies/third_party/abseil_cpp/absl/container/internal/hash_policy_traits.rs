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

use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::utility::PairRawHashSetIteratorBool_10;
use crate::lib::vector::vector;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, FlatHashSetPolicyU8};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{EqualElementU8, HashElement};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::hash_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{EmplaceDecomposable, raw_hash_set_2};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashU8};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;

impl hash_policy_traits<FlatHashSetPolicyU8> {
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
    pub unsafe fn apply_u8_vector_equal_element(
        f: *mut EqualElementU8,
        ts: *mut DictionaryEntry<vector<u8, allocator<u8>>>,
    ) -> bool {
        FlatHashSetPolicyU8::apply_u8_vector_equal_element(f, ts)
    }

    #[inline]
    pub unsafe fn apply_u8_vector_hash(
        f: *mut HashElement<HashU8, true, 0>,
        ts: *mut DictionaryEntry<vector<u8, allocator<u8>>>,
    ) -> usize {
        FlatHashSetPolicyU8::apply_u8_vector_hash(f, ts)
    }
}

impl hash_policy_traits<FlatHashSetPolicy<string>> {
    #[inline]
    pub unsafe fn apply_string(
        f: *mut EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<string>>>,
        ts: *mut string,
    ) -> PairRawHashSetIteratorBool_10 {
        FlatHashSetPolicy::<string>::apply_i8(f, ts)
    }
}

impl hash_policy_traits<FlatHashSetPolicy<u8>> {
    #[inline]
    pub unsafe fn apply_u8_flat_hash_set_policy(f: *mut HashElement<Hash<u8>, true, 0>, ts: *mut u8) -> usize {
        FlatHashSetPolicy::<u8>::apply_u8_hash(f, ts)
    }
}

impl hash_policy_traits<FlatHashSetPolicy<u16>> {
    #[inline]
    pub unsafe fn apply_u16(f: *mut HashElement<Hash<u16>, true, 0>, ts: *mut u16) -> usize {
        FlatHashSetPolicy::<u16>::apply_u16(f, ts)
    }
}
