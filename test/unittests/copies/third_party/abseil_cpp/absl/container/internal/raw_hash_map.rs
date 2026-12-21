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
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_with_2_args, tuple_2};
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, pair};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetFastTypeIdType, RawHashSetI8, RawHashSetIteratorFastTypeIdType,
    RawHashSetIteratorStringFlatHashMapPolicyFn,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use rt::{Place as _, Ptr, Text as _};

impl raw_hash_map<RawHashSetI8> {
    /// All `try_emplace()` overloads make the same guarantees regarding rvalue
    /// arguments as `std::unordered_map::try_emplace()`, namely that these
    /// functions will not move from rvalue arguments if insertions do not happen.
    #[inline]
    pub unsafe fn try_emplace_fn(
        &self,
        k: Ptr<string>,
        args: Ptr<Option<unsafe fn()>>,
        args_2: Ptr<Option<unsafe fn()>>,
    ) -> pair<RawHashSetIteratorStringFlatHashMapPolicyFn, bool> {
        self.try_emplace_impl_fn(k, args, args_2)
    }

    #[inline]
    pub unsafe fn try_emplace_impl_fn(
        &self,
        k: Ptr<string>,
        args: Ptr<Option<unsafe fn()>>,
        args_2: Ptr<Option<unsafe fn()>>,
    ) -> pair<RawHashSetIteratorStringFlatHashMapPolicyFn, bool> {
        let res = self.find_or_prepare_insert_string::<map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>, pair<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>>(k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            self.emplace_at_tuple::<tuple_2<Ptr<Option<unsafe fn()>>, Ptr<Option<unsafe fn()>>>, string>(
                res.first,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple(k)),
                Ptr::to(&mut forward_as_tuple_with_2_args(args, args_2)),
            );
        }
        pair::with_u1(self.non_iterable_iterator_at_slot::<map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>>(res.first), res.second)
    }
}

impl raw_hash_map<RawHashSetFastTypeIdType> {
    #[inline]
    pub unsafe fn try_emplace_impl_fast_type_id_type(
        &self,
        k: Ptr<FastTypeIdType>,
    ) -> pair<RawHashSetIteratorFastTypeIdType, bool> {
        let res = self.find_or_prepare_insert::<FastTypeIdType, map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>, Hash<FastTypeIdType>>(k);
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
            self.emplace_at::<Ptr<FastTypeIdType>, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>(res.first, k, Ptr::to(&mut None));
        }
        pair::with_u1(self.non_iterable_iterator_at_slot::<map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>>(res.first), res.second)
    }
}
