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

use crate::lib::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_2, forward_as_tuple_4, tuple_2, tuple_5};
use crate::lib::utility::{
    PIECEWISE_CONSTRUCT_STATIC, PairRawHashSetIterator, PairRawHashSetIterator_4, PairRawHashSetIterator_5,
    PairStringBasicStringConstFn, PairStringBasicStringConstMoveOnlyAny, pair,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicyBase, FlatHashMapPolicyFn, FlatHashMapPolicyFnPair, FlatHashMapPolicyMoveOnlyAny,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    MapSlotTypeFn, MapSlotTypeFnPair, MapSlotTypeMoveOnlyAny, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    RawHashMapFlatHashMapPolicy, RawHashMapI32Regexp,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetI32Regexp, RawHashSetIteratorRegexp, raw_hash_set,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::re2::src::re2::regexp::Regexp;

impl RawHashMapFlatHashMapPolicy<FlatHashMapPolicyFnPair> {
    /// All `try_emplace()` overloads make the same guarantees regarding rvalue
    /// arguments as `std::unordered_map::try_emplace()`, namely that these
    /// functions will not move from rvalue arguments if insertions do not happen.
    #[inline]
    pub unsafe fn try_emplace_string(
        this: *mut Self,
        k: *mut basic_string<i8>,
        args: *mut Option<unsafe fn()>,
        args_3: *mut Option<unsafe fn()>,
    ) -> PairRawHashSetIterator_4 {
        Self::try_emplace_impl_string(this, k, args, args_3)
    }

    #[inline]
    pub unsafe fn try_emplace_impl_string(
        this: *mut Self,
        k: *mut basic_string<i8>,
        args: *mut Option<unsafe fn()>,
        args_3: *mut Option<unsafe fn()>,
    ) -> PairRawHashSetIterator_4 {
        let res = raw_hash_set::<FlatHashMapPolicyFnPair>::find_or_prepare_insert_string::<
            MapSlotTypeFnPair,
            PairStringBasicStringConstFn,
            FlatHashMapPolicyBase,
        >(this as *mut raw_hash_set<FlatHashMapPolicyFnPair>, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set::<FlatHashMapPolicyFnPair>::emplace_at_2::<
                *mut basic_string<i8>,
                tuple_2<*mut Option<unsafe fn()>, *mut Option<unsafe fn()>>,
            >(
                this as *mut raw_hash_set<FlatHashMapPolicyFnPair>,
                res.first,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple::<*mut basic_string<i8>>(k),
                &mut forward_as_tuple_4::<*mut Option<unsafe fn()>, *mut Option<unsafe fn()>>(args, args_3),
            );
        }
        PairRawHashSetIterator_4::with_u1(
            raw_hash_set::<FlatHashMapPolicyFnPair>::non_iterable_iterator_at_slot::<MapSlotTypeFnPair>(
                this as *mut raw_hash_set<FlatHashMapPolicyFnPair>,
                res.first,
            ),
            res.second,
        )
    }
}

impl RawHashMapFlatHashMapPolicy<FlatHashMapPolicyFn> {
    #[inline]
    pub unsafe fn try_emplace_k_fast_type_id_type(this: *mut Self, k: *const FastTypeIdType) -> PairRawHashSetIterator {
        Self::try_emplace_impl_fast_type_id_type(this, k)
    }

    #[inline]
    pub unsafe fn index_key_fast_type_id_type(
        this: *mut Self,
        key: *const FastTypeIdType,
    ) -> *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)> {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<
            FastTypeIdType,
            Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
        >(raw_hash_set::<FlatHashMapPolicyFn>::unchecked_deref(
            Self::try_emplace_k_fast_type_id_type(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn try_emplace_impl_fast_type_id_type(
        this: *mut Self,
        k: *const FastTypeIdType,
    ) -> PairRawHashSetIterator {
        let res = raw_hash_set::<FlatHashMapPolicyFn>::find_or_prepare_insert_fast_type_id_type(
            this as *mut raw_hash_set<FlatHashMapPolicyFn>,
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
            raw_hash_set::<FlatHashMapPolicyFn>::emplace_at::<
                *const FastTypeIdType,
                Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
                *const FastTypeIdType,
                Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
            >(this as *mut raw_hash_set<FlatHashMapPolicyFn>, res.first, k, &mut None);
        }
        PairRawHashSetIterator::with_u1(
            raw_hash_set::<FlatHashMapPolicyFn>::non_iterable_iterator_at_slot::<MapSlotTypeFn>(
                this as *mut raw_hash_set<FlatHashMapPolicyFn>,
                res.first,
            ),
            res.second,
        )
    }
}

impl RawHashMapI32Regexp {
    #[inline]
    pub unsafe fn try_emplace_impl_regexp(
        this: *mut Self,
        k: *mut *mut Regexp,
    ) -> pair<RawHashSetIteratorRegexp, bool> {
        let res = RawHashSetI32Regexp::find_or_prepare_insert_regexp(this as *mut RawHashSetI32Regexp, k);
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
            RawHashSetI32Regexp::emplace_at::<*mut *mut Regexp, i32, *mut Regexp, i32>(
                this as *mut RawHashSetI32Regexp,
                res.first,
                k,
                &mut 0,
            );
        }
        pair::with_u1(
            RawHashSetI32Regexp::non_iterable_iterator_at_slot::<map_slot_type<*mut Regexp, i32>>(
                this as *mut RawHashSetI32Regexp,
                res.first,
            ),
            res.second,
        )
    }
}

impl RawHashMapFlatHashMapPolicy<FlatHashMapPolicyMoveOnlyAny> {
    #[inline]
    pub unsafe fn try_emplace_impl_string_view(
        this: *mut Self,
        k: *mut basic_string_view<i8, CharTraitsI8>,
    ) -> PairRawHashSetIterator_5 {
        let res = raw_hash_set::<FlatHashMapPolicyMoveOnlyAny>::find_or_prepare_insert_string_view::<
            MapSlotTypeMoveOnlyAny,
            PairStringBasicStringConstMoveOnlyAny,
            FlatHashMapPolicyBase,
        >(this as *mut raw_hash_set<FlatHashMapPolicyMoveOnlyAny>, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set::<FlatHashMapPolicyMoveOnlyAny>::emplace_at_2::<
                *mut basic_string_view<i8, CharTraitsI8>,
                tuple_5,
            >(
                this as *mut raw_hash_set<FlatHashMapPolicyMoveOnlyAny>,
                res.first,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple::<*mut basic_string_view<i8, CharTraitsI8>>(k),
                &mut forward_as_tuple_2(),
            );
        }
        PairRawHashSetIterator_5::with_u1(
            raw_hash_set::<FlatHashMapPolicyMoveOnlyAny>::non_iterable_iterator_at_slot::<MapSlotTypeMoveOnlyAny>(
                this as *mut raw_hash_set<FlatHashMapPolicyMoveOnlyAny>,
                res.first,
            ),
            res.second,
        )
    }
}
