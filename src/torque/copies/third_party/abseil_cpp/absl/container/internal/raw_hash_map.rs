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
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_2};
use crate::lib::utility::{PIECEWISE_CONSTRUCT, PairUsizePairPtr, pair};
use crate::src::torque::earley_parser::Symbol;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorUsizePair, RawHashSetUsize,
};
use crate::third_party::abseil_cpp::absl::container::node_hash_map::NodeHashMapPolicy;
use rt::{Place as _, Ptr, Text as _};

impl raw_hash_map<RawHashSetUsize> {
    #[inline]
    pub unsafe fn index_usize(&self, key: Ptr<pair<usize, Ptr<Symbol>>>) -> Ptr<SetItem> {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        NodeHashMapPolicy::value(RawHashSetUsize::unchecked_deref(
            self.try_emplace::<_, RawHashSetIteratorUsizePair, pair<usize, Ptr<Symbol>>>(key).first,
        ))
    }

    #[inline]
    pub unsafe fn try_emplace_impl(&self, k: Ptr<pair<usize, Ptr<Symbol>>>) -> pair<RawHashSetIteratorUsizePair, bool> {
        let res: PairUsizePairPtr =
            self.find_or_prepare_insert::<pair<usize, Ptr<Symbol>>, Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>>>(k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            self.emplace_at(res.first, PIECEWISE_CONSTRUCT, forward_as_tuple(k), forward_as_tuple_2());
        }
        pair::with_u1(
            self.non_iterable_iterator_at_slot::<Ptr<pair<pair<usize, Ptr<Symbol>>, SetItem>>>(res.first),
            res.second,
        )
    }
}

impl rt::Destroy for raw_hash_map<RawHashSetUsize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut raw_hash_map<RawHashSetUsize>) { raw_hash_map::<RawHashSetUsize>::destroy(&*this) }
}
