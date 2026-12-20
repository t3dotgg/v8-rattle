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

use crate::lib::set::SetItem;
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_move, tuple_1_2};
use crate::lib::utility::{PIECEWISE_CONSTRUCT, PairUsizePairPtr, pair};
use crate::src::torque::earley_parser::Symbol;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorUsizePair, RawHashSetUsize,
};
use crate::third_party::abseil_cpp::absl::container::node_hash_map::NodeHashMapPolicy;

impl raw_hash_map<RawHashSetUsize> {
    #[inline]
    pub unsafe fn destroy_usize(this: *mut Self) { RawHashSetUsize::destroy(this as *mut RawHashSetUsize); }

    /// All `try_emplace()` overloads make the same guarantees regarding rvalue
    /// arguments as `std::unordered_map::try_emplace()`, namely that these
    /// functions will not move from rvalue arguments if insertions do not happen.
    #[inline]
    pub unsafe fn try_emplace_usize(
        this: *mut Self,
        k: *mut pair<usize, *mut Symbol>,
    ) -> pair<RawHashSetIteratorUsizePair, bool> {
        Self::try_emplace_impl_usize(this, k)
    }

    #[inline]
    pub unsafe fn index_usize(this: *mut Self, key: *mut pair<usize, *mut Symbol>) -> *mut SetItem {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        NodeHashMapPolicy::value(RawHashSetUsize::unchecked_deref(Self::try_emplace_usize(this, key).first))
    }

    #[inline]
    pub unsafe fn try_emplace_impl_usize(
        this: *mut Self,
        k: *mut pair<usize, *mut Symbol>,
    ) -> pair<RawHashSetIteratorUsizePair, bool> {
        let res: PairUsizePairPtr = RawHashSetUsize::find_or_prepare_insert::<
            pair<usize, *mut Symbol>,
            *mut pair<pair<usize, *mut Symbol>, SetItem>,
        >(this as *mut RawHashSetUsize, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            RawHashSetUsize::emplace_at(
                this as *mut RawHashSetUsize,
                res.first,
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_move::<
                    *mut pair<usize, *mut Symbol>,
                    tuple_1_2<*mut pair<usize, *mut Symbol>>,
                    pair<usize, *mut Symbol>,
                >(k),
                forward_as_tuple(),
            );
        }
        pair::with_u1(
            RawHashSetUsize::non_iterable_iterator_at_slot::<*mut pair<pair<usize, *mut Symbol>, SetItem>>(
                this as *mut RawHashSetUsize,
                res.first,
            ),
            res.second,
        )
    }
}

impl rt::Destroy for raw_hash_map<RawHashSetUsize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut raw_hash_map<RawHashSetUsize>) { raw_hash_map::<RawHashSetUsize>::destroy_usize(this) }
}
