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

use crate::imports::throw_std_out_of_range;
use crate::lib::string::string;
use crate::lib::tuple::{forward_as_tuple_2, forward_as_tuple_with_arg};
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, pair};
use crate::src::base::small_vector::SmallVector;
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::turboshaft::snapshot_table::{NoKeyData, SnapshotTableKey};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::{Phi, ValueNode};
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{MapSlotTypePhi, map_slot_type};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetBasicBlockBasicBlockFlatHashMapPolicy, RawHashSetBlockIndex, RawHashSetHeapObject,
    RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock, RawHashSetIteratorBasicBlockFlatHashMapPolicyPhi,
    RawHashSetIteratorHeapObject, RawHashSetIteratorPhiFlatHashMapPolicyI32, RawHashSetIteratorPhiPair,
    RawHashSetIteratorStringFlatHashMapPolicyHeapEntry, RawHashSetPhi, RawHashSetPhiPair,
    RawHashSetValueNodeSnapshotTableKey, raw_hash_set_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use rt::{Place as _, Ptr, Text as _};

impl raw_hash_map<RawHashSetHeapObject> {
    #[inline]
    pub unsafe fn destroy(&self) { RawHashSetHeapObject::destroy(self); }

    #[inline]
    pub unsafe fn try_emplace_impl(&self, k: Ptr<TaggedHeapObject>) -> pair<RawHashSetIteratorHeapObject, bool> {
        let res = self.find_or_prepare_insert::<TaggedHeapObject, map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>, pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            self.emplace_at(
                res.first,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(k)),
                Ptr::to(&mut forward_as_tuple_2()),
            );
        }
        pair::with_u1(
            self.non_iterable_iterator_at_slot::<map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>>(
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map<RawHashSetBlockIndex> {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        RawHashSetBlockIndex::assign_move(self, other.cast());
        self.p()
    }
}

impl raw_hash_map<RawHashSetBasicBlockBasicBlockFlatHashMapPolicy> {
    #[inline]
    pub unsafe fn construct_basic_block(
        &self,
        p1: usize,
        p2: HashEqHash<Ptr<BasicBlock>>,
        p3: HashEqEq<Ptr<BasicBlock>>,
        p4: ZoneAllocator<pair<Ptr<BasicBlock>, Ptr<BasicBlock>>>,
    ) {
        RawHashSetBasicBlockBasicBlockFlatHashMapPolicy::construct_with_reservation_size_basic_block(
            self, p1, p2, p3, p4,
        );
    }

    #[inline]
    pub unsafe fn destroy_basic_block(&self) { RawHashSetBasicBlockBasicBlockFlatHashMapPolicy::destroy(self); }

    #[inline]
    pub unsafe fn insert_or_assign_basic_block(
        &self,
        k: Ptr<Ptr<BasicBlock>>,
        v: Ptr<Ptr<BasicBlock>>,
    ) -> pair<RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock, bool> {
        self.insert_or_assign_impl_basic_block(k, v)
    }

    /// All `try_emplace()` overloads make the same guarantees regarding rvalue
    /// arguments as `std::unordered_map::try_emplace()`, namely that these
    /// functions will not move from rvalue arguments if insertions do not happen.
    #[inline]
    pub unsafe fn try_emplace_basic_block(
        &self,
        k: Ptr<Ptr<BasicBlock>>,
        args: Ptr<Ptr<BasicBlock>>,
    ) -> pair<RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock, bool> {
        self.try_emplace_impl_basic_block(k, args)
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_basic_block(
        &self,
        k: Ptr<Ptr<BasicBlock>>,
        v: Ptr<Ptr<BasicBlock>>,
    ) -> pair<RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock, bool> {
        let res = self.find_or_prepare_insert_basic_block_flat_hash_map_policy(k);
        if res.second {
            self.emplace_at::<Ptr<Ptr<BasicBlock>>, Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>, Ptr<BasicBlock>>(
                res.first, k, v,
            );
        } else {
            *FlatHashMapPolicyBase::value_mut(FlatHashMapPolicy::element(res.first)).m() = *v;
        }
        pair::with_u1(
            self.non_iterable_iterator_at_slot::<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>(res.first),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn try_emplace_impl_basic_block(
        &self,
        k: Ptr<Ptr<BasicBlock>>,
        args: Ptr<Ptr<BasicBlock>>,
    ) -> pair<RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock, bool> {
        let res = self.find_or_prepare_insert_basic_block_flat_hash_map_policy(k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            self.emplace_at::<Ptr<Ptr<BasicBlock>>, Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>, Ptr<BasicBlock>>(
                res.first, k, args,
            );
        }
        pair::with_u1(
            self.non_iterable_iterator_at_slot::<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>(res.first),
            res.second,
        )
    }
}

impl raw_hash_map<RawHashSetPhiPair> {
    #[inline]
    pub unsafe fn try_emplace_ptrrtcvoid(
        &self,
        k: Ptr<Ptr<BasicBlock>>,
        args: Ptr<Ptr<rt::c_void>>,
    ) -> pair<RawHashSetIteratorBasicBlockFlatHashMapPolicyPhi, bool> {
        self.try_emplace_impl_ptrrtcvoid(k, args)
    }

    #[inline]
    pub unsafe fn try_emplace_impl_ptrrtcvoid(
        &self,
        k: Ptr<Ptr<BasicBlock>>,
        args: Ptr<Ptr<rt::c_void>>,
    ) -> pair<RawHashSetIteratorBasicBlockFlatHashMapPolicyPhi, bool> {
        let res = self.find_or_prepare_insert_basic_block::<MapSlotTypePhi>(k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            self.emplace_at_hash_eq_eq(res.first, k, args);
        }
        pair::with_u1(self.non_iterable_iterator_at_slot::<MapSlotTypePhi>(res.first), res.second)
    }
}

impl raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<WasmCodePointer, u32>>> {
    #[inline]
    pub unsafe fn at(&self, key: Ptr<WasmCodePointer>) -> Ptr<u32> {
        let it = self.find::<WasmCodePointer, map_slot_type<WasmCodePointer, u32>, Hash<WasmCodePointer>>(key);
        if raw_hash_set_2::<FlatHashMapPolicy<WasmCodePointer, u32>>::unchecked_equals(
            it,
            self.end::<map_slot_type<WasmCodePointer, u32>>(),
        ) {
            throw_std_out_of_range(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value(
            raw_hash_set_2::<FlatHashMapPolicy<WasmCodePointer, u32>>::unchecked_deref_const_iterator(it),
        )
    }
}

impl raw_hash_map<RawHashSetValueNodeSnapshotTableKey> {
    #[inline]
    pub unsafe fn at(&self, key: Ptr<Ptr<Phi>>) -> Ptr<SnapshotTableKey<Ptr<ValueNode>, NoKeyData>> {
        let it = self.find::<Ptr<Phi>, map_slot_type<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>>(key);
        if RawHashSetValueNodeSnapshotTableKey::unchecked_equals_const_iterator(
            it,
            self.end::<map_slot_type<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>>(),
        ) {
            throw_std_out_of_range(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value(RawHashSetValueNodeSnapshotTableKey::unchecked_deref_const_iterator(it))
    }
}

impl raw_hash_map<RawHashSetPhi> {
    #[inline]
    pub unsafe fn try_emplace_impl_ptrrtcvoid(
        &self,
        k: Ptr<pair<Ptr<Phi>, Ptr<BasicBlock>>>,
        args: Ptr<Ptr<rt::c_void>>,
    ) -> pair<RawHashSetIteratorPhiPair, bool> {
        let res = self.find_or_prepare_insert::<pair<Ptr<Phi>, Ptr<BasicBlock>>, map_slot_type<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>, Hash<pair<Ptr<Phi>, Ptr<BasicBlock>>>>(k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            self.emplace_at_2::<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<rt::c_void>, pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<rt::c_void>>(res.first, k, args);
        }
        pair::with_u1(
            self.non_iterable_iterator_at_slot::<map_slot_type<pair<Ptr<Phi>, Ptr<BasicBlock>>, Ptr<Phi>>>(res.first),
            res.second,
        )
    }
}

impl raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<string, Ptr<HeapEntry>>>> {
    #[inline]
    pub unsafe fn try_emplace_impl_string(
        &self,
        k: Ptr<Ptr<i8>>,
    ) -> pair<RawHashSetIteratorStringFlatHashMapPolicyHeapEntry, bool> {
        let res = self.find_or_prepare_insert_str(k);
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
            self.emplace_at_2::<Ptr<Ptr<i8>>, Ptr<HeapEntry>, Ptr<i8>, Ptr<HeapEntry>>(
                res.first,
                k,
                Ptr::to(&mut Ptr::null()),
            );
        }
        pair::with_u1(
            self.non_iterable_iterator_at_slot::<map_slot_type<string, Ptr<HeapEntry>>>(res.first),
            res.second,
        )
    }
}

impl raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<Ptr<Phi>, i32>>> {
    #[inline]
    pub unsafe fn try_emplace_impl_i32(
        &self,
        k: Ptr<Ptr<Phi>>,
        args: Ptr<i32>,
    ) -> pair<RawHashSetIteratorPhiFlatHashMapPolicyI32, bool> {
        let res = self.find_or_prepare_insert::<Ptr<Phi>, map_slot_type<Ptr<Phi>, i32>, HashEqHash<Ptr<Phi>>>(k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            self.emplace_at::<Ptr<Ptr<Phi>>, i32, i32>(res.first, k, args);
        }
        pair::with_u1(self.non_iterable_iterator_at_slot::<map_slot_type<Ptr<Phi>, i32>>(res.first), res.second)
    }
}
