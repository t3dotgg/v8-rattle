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
use crate::lib::string::string;
use crate::lib::tuple::{forward_as_tuple_3, forward_as_tuple_move, tuple_1_2, tuple_2};
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, pair};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetFastTypeIdType, RawHashSetI8, RawHashSetIteratorFastTypeIdType, RawHashSetIteratorRegexp,
    RawHashSetIteratorStringFlatHashMapPolicyFn, raw_hash_set_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::re2::src::re2::regexp::Regexp;

impl raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<*mut Regexp, i32>>> {
    /// All `try_emplace()` overloads make the same guarantees regarding rvalue
    /// arguments as `std::unordered_map::try_emplace()`, namely that these
    /// functions will not move from rvalue arguments if insertions do not happen.
    #[inline]
    pub unsafe fn try_emplace_regexp(this: *mut Self, k: *mut *mut Regexp) -> pair<RawHashSetIteratorRegexp, bool> {
        Self::try_emplace_impl_regexp(this, k)
    }

    #[inline]
    pub unsafe fn try_emplace_impl_regexp(
        this: *mut Self,
        k: *mut *mut Regexp,
    ) -> pair<RawHashSetIteratorRegexp, bool> {
        let res = raw_hash_set_2::<FlatHashMapPolicy<*mut Regexp, i32>>::find_or_prepare_insert_regexp(
            this as *mut raw_hash_set_2<FlatHashMapPolicy<*mut Regexp, i32>>,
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
            raw_hash_set_2::<FlatHashMapPolicy<*mut Regexp, i32>>::emplace_at::<*mut *mut Regexp, i32, *mut Regexp, i32>(
                this as *mut raw_hash_set_2<FlatHashMapPolicy<*mut Regexp, i32>>,
                res.first,
                k,
                &mut 0,
            );
        }
        pair::with_u1(
            raw_hash_set_2::<FlatHashMapPolicy<*mut Regexp, i32>>::non_iterable_iterator_at_slot::<
                map_slot_type<*mut Regexp, i32>,
            >(this as *mut raw_hash_set_2<FlatHashMapPolicy<*mut Regexp, i32>>, res.first),
            res.second,
        )
    }
}

impl raw_hash_map<RawHashSetI8> {
    #[inline]
    pub unsafe fn try_emplace_string(
        this: *mut Self,
        k: *mut string,
        args: *mut Option<unsafe fn()>,
        args_2: *mut Option<unsafe fn()>,
    ) -> pair<RawHashSetIteratorStringFlatHashMapPolicyFn, bool> {
        Self::try_emplace_impl_string(this, k, args, args_2)
    }

    #[inline]
    pub unsafe fn try_emplace_impl_string(
        this: *mut Self,
        k: *mut string,
        args: *mut Option<unsafe fn()>,
        args_2: *mut Option<unsafe fn()>,
    ) -> pair<RawHashSetIteratorStringFlatHashMapPolicyFn, bool> {
        let res = RawHashSetI8::find_or_prepare_insert_string::<
            map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>,
            pair<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>,
            FlatHashMapPolicyBase,
        >(this as *mut RawHashSetI8, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            RawHashSetI8::emplace_at_2::<
                tuple_1_2<*mut string>,
                tuple_2<*mut Option<unsafe fn()>, *mut Option<unsafe fn()>>,
            >(
                this as *mut RawHashSetI8,
                res.first,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_move::<*mut string, tuple_1_2<*mut string>, string>(k),
                &mut forward_as_tuple_3::<
                    *mut Option<unsafe fn()>,
                    *mut Option<unsafe fn()>,
                    tuple_2<*mut Option<unsafe fn()>, *mut Option<unsafe fn()>>,
                >(args, args_2),
            );
        }
        pair::with_u1(
            RawHashSetI8::non_iterable_iterator_at_slot::<
                map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>,
            >(this as *mut RawHashSetI8, res.first),
            res.second,
        )
    }
}

impl raw_hash_map<RawHashSetFastTypeIdType> {
    #[inline]
    pub unsafe fn try_emplace_fast_type_id_type(
        this: *mut Self,
        k: *const FastTypeIdType,
    ) -> pair<RawHashSetIteratorFastTypeIdType, bool> {
        Self::try_emplace_impl_fast_type_id_type(this, k)
    }

    #[inline]
    pub unsafe fn index_flat_hash_map_policy_fast_type_id_type(
        this: *mut Self,
        key: *const FastTypeIdType,
    ) -> *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)> {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value_mut::<
            FastTypeIdType,
            Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
        >(RawHashSetFastTypeIdType::unchecked_deref(Self::try_emplace_fast_type_id_type(this, key).first))
    }

    #[inline]
    pub unsafe fn try_emplace_impl_fast_type_id_type(
        this: *mut Self,
        k: *const FastTypeIdType,
    ) -> pair<RawHashSetIteratorFastTypeIdType, bool> {
        let res = RawHashSetFastTypeIdType::find_or_prepare_insert_fast_type_id_type(
            this as *mut RawHashSetFastTypeIdType,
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
            RawHashSetFastTypeIdType::emplace_at::<
                *const FastTypeIdType,
                Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
                *const FastTypeIdType,
                Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
            >(this as *mut RawHashSetFastTypeIdType, res.first, k, &mut None);
        }
        pair::with_u1(
            RawHashSetFastTypeIdType::non_iterable_iterator_at_slot::<
                map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
            >(this as *mut RawHashSetFastTypeIdType, res.first),
            res.second,
        )
    }
}
