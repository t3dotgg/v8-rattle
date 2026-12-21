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

use crate::lib::functional::equal_to;
use crate::lib::utility::{PairRawHashSetIteratorBool_2, pair};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MemoryAddress;
use crate::src::compiler::turboshaft::snapshot_table::SnapshotTableKeyOpIndex;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::wasm::turboshaft_graph_interface::BlockPhis;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::EqualElement;
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::hash_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    EmplaceDecomposable, RawHashSetBlockPhis, RawHashSetIteratorBlock, RawHashSetIteratorMemoryAddress,
    RawHashSetOpIndexSnapshotTableKey, raw_hash_set_2,
};
use rt::{Place as _, Ptr, Text as _};

impl hash_policy_traits<FlatHashMapPolicy<Ptr<Block>, BlockPhis>> {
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
    pub unsafe fn apply_block(
        f: Ptr<EmplaceDecomposable<RawHashSetBlockPhis>>,
        ts: Ptr<Ptr<Block>>,
        ts_2: Ptr<BlockPhis>,
    ) -> pair<RawHashSetIteratorBlock, bool> {
        FlatHashMapPolicyBase::apply_block_phis(f, ts, ts_2)
    }
}

impl hash_policy_traits<FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyOpIndex>> {
    #[inline]
    pub unsafe fn apply_memory_address_memory_address(
        f: Ptr<EqualElement<MemoryAddress, equal_to<MemoryAddress>, Ptr<MemoryAddress>>>,
        ts: Ptr<pair<MemoryAddress, SnapshotTableKeyOpIndex>>,
    ) -> bool {
        FlatHashMapPolicyBase::apply_memory_address(f, ts)
    }

    #[inline]
    pub unsafe fn apply_memory_address_emplace_decomposable(
        f: Ptr<EmplaceDecomposable<RawHashSetOpIndexSnapshotTableKey>>,
        ts: Ptr<pair<MemoryAddress, SnapshotTableKeyOpIndex>>,
    ) -> pair<RawHashSetIteratorMemoryAddress, bool> {
        FlatHashMapPolicyBase::apply_emplace_decomposable_memory_address(f, ts)
    }
}

impl hash_policy_traits<FlatHashSetPolicy<Ptr<HeapObjectHeader>>> {
    #[inline]
    pub unsafe fn apply_heap_object_header(
        f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>>>,
        ts: Ptr<Ptr<HeapObjectHeader>>,
    ) -> PairRawHashSetIteratorBool_2 {
        FlatHashSetPolicy::<Ptr<HeapObjectHeader>>::apply_heap_object_header(f, ts)
    }

    #[inline]
    pub unsafe fn apply_heap_object_header_move(
        f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>>>,
        ts: Ptr<Ptr<HeapObjectHeader>>,
    ) -> PairRawHashSetIteratorBool_2 {
        FlatHashSetPolicy::<Ptr<HeapObjectHeader>>::apply_heap_object_header_move(f, ts)
    }
}
