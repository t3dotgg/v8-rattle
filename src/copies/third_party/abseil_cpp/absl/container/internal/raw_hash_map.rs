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

use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{MapSlotTypePhi, map_slot_type};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetElidedStringPart, RawHashSetIteratorBasicBlockFlatHashMapPolicyPhi,
    RawHashSetIteratorHeapObjectHeaderHeapEntry, RawHashSetIteratorOpIndexFlatHashMapPolicyOpIndex,
    RawHashSetIteratorStringFlatHashMapPolicyHeapEntry, RawHashSetOpIndexZoneVector, RawHashSetPhiPair, raw_hash_set_2,
};

impl raw_hash_map<RawHashSetElidedStringPart> {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        RawHashSetElidedStringPart::destroy_string(this as *mut RawHashSetElidedStringPart);
    }
}

impl raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>> {
    /// All `try_emplace()` overloads make the same guarantees regarding rvalue
    /// arguments as `std::unordered_map::try_emplace()`, namely that these
    /// functions will not move from rvalue arguments if insertions do not happen.
    #[inline]
    pub unsafe fn try_emplace_heap_object_header(
        this: *mut Self,
        k: *mut *const HeapObjectHeader,
    ) -> pair<RawHashSetIteratorHeapObjectHeaderHeapEntry, bool> {
        Self::try_emplace_impl_heap_object_header(this, k)
    }

    #[inline]
    pub unsafe fn try_emplace_impl_heap_object_header(
        this: *mut Self,
        k: *mut *const HeapObjectHeader,
    ) -> pair<RawHashSetIteratorHeapObjectHeaderHeapEntry, bool> {
        let res = raw_hash_set_2::<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>::find_or_prepare_insert_heap_object_header(this as *mut raw_hash_set_2<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>, k);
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
            raw_hash_set_2::<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>::emplace_at::<
                *mut *const HeapObjectHeader,
                *mut HeapEntry,
                *const HeapObjectHeader,
                *mut HeapEntry,
            >(
                this as *mut raw_hash_set_2<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>,
                res.first,
                k,
                &mut std::ptr::null_mut::<HeapEntry>(),
            );
        }
        pair::with_u1(
            raw_hash_set_2::<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>::non_iterable_iterator_at_slot::<
                map_slot_type<*const HeapObjectHeader, *mut HeapEntry>,
            >(
                this as *mut raw_hash_set_2<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>, res.first
            ),
            res.second,
        )
    }
}

impl raw_hash_map<RawHashSetPhiPair> {
    #[inline]
    pub unsafe fn try_emplace_basic_block(
        this: *mut Self,
        k: *mut *mut BasicBlock,
        args: *mut *mut rt::c_void,
    ) -> pair<RawHashSetIteratorBasicBlockFlatHashMapPolicyPhi, bool> {
        Self::try_emplace_impl_basic_block(this, k, args)
    }

    #[inline]
    pub unsafe fn try_emplace_impl_basic_block(
        this: *mut Self,
        k: *mut *mut BasicBlock,
        args: *mut *mut rt::c_void,
    ) -> pair<RawHashSetIteratorBasicBlockFlatHashMapPolicyPhi, bool> {
        let res = RawHashSetPhiPair::find_or_prepare_insert::<*mut BasicBlock, MapSlotTypePhi, (), FlatHashMapPolicyBase>(
            this as *mut RawHashSetPhiPair,
            k,
        );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            RawHashSetPhiPair::emplace_at_move::<*mut rt::c_void, *mut *mut BasicBlock>(
                this as *mut RawHashSetPhiPair,
                res.first,
                k,
                args,
            );
        }
        pair::with_u1(
            RawHashSetPhiPair::non_iterable_iterator_at_slot::<MapSlotTypePhi>(
                this as *mut RawHashSetPhiPair,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<string, *mut HeapEntry>>> {
    #[inline]
    pub unsafe fn try_emplace_str(
        this: *mut Self,
        k: *const *const i8,
    ) -> pair<RawHashSetIteratorStringFlatHashMapPolicyHeapEntry, bool> {
        Self::try_emplace_impl_str(this, k)
    }

    #[inline]
    pub unsafe fn index_flat_hash_map_policy_str(this: *mut Self, key: *const *const i8) -> *mut *mut HeapEntry {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value_mut::<string, *mut HeapEntry>(raw_hash_set_2::<
            FlatHashMapPolicy<string, *mut HeapEntry>,
        >::unchecked_deref(
            Self::try_emplace_str(this, key).first
        ))
    }

    #[inline]
    pub unsafe fn try_emplace_impl_str(
        this: *mut Self,
        k: *const *const i8,
    ) -> pair<RawHashSetIteratorStringFlatHashMapPolicyHeapEntry, bool> {
        let res = raw_hash_set_2::<FlatHashMapPolicy<string, *mut HeapEntry>>::find_or_prepare_insert_string_flat_hash_map_policy(this as *mut raw_hash_set_2<FlatHashMapPolicy<string, *mut HeapEntry>>, k);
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
            raw_hash_set_2::<FlatHashMapPolicy<string, *mut HeapEntry>>::emplace_at_map_slot_type::<*const i8>(
                this as *mut raw_hash_set_2<FlatHashMapPolicy<string, *mut HeapEntry>>,
                res.first,
                k,
                &mut std::ptr::null_mut::<HeapEntry>(),
            );
        }
        pair::with_u1(
            raw_hash_set_2::<FlatHashMapPolicy<string, *mut HeapEntry>>::non_iterable_iterator_at_slot::<
                map_slot_type<string, *mut HeapEntry>,
            >(this as *mut raw_hash_set_2<FlatHashMapPolicy<string, *mut HeapEntry>>, res.first),
            res.second,
        )
    }
}

impl raw_hash_map<RawHashSetOpIndexZoneVector> {
    #[inline]
    pub unsafe fn try_emplace_op_index(
        this: *mut Self,
        k: *const OpIndex,
        args: *mut *mut Zone,
    ) -> pair<RawHashSetIteratorOpIndexFlatHashMapPolicyOpIndex, bool> {
        Self::try_emplace_impl_op_index(this, k, args)
    }

    #[inline]
    pub unsafe fn try_emplace_impl_op_index(
        this: *mut Self,
        k: *const OpIndex,
        args: *mut *mut Zone,
    ) -> pair<RawHashSetIteratorOpIndexFlatHashMapPolicyOpIndex, bool> {
        let res = RawHashSetOpIndexZoneVector::find_or_prepare_insert::<
            OpIndex,
            map_slot_type<OpIndex, ZoneVector<OpIndex>>,
            (),
            FlatHashMapPolicyBase,
        >(this as *mut RawHashSetOpIndexZoneVector, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            RawHashSetOpIndexZoneVector::emplace_at::<*const OpIndex, *mut Zone, *const OpIndex, *mut *mut Zone>(
                this as *mut RawHashSetOpIndexZoneVector,
                res.first,
                k,
                args,
            );
        }
        pair::with_u1(
            RawHashSetOpIndexZoneVector::non_iterable_iterator_at_slot::<map_slot_type<OpIndex, ZoneVector<OpIndex>>>(
                this as *mut RawHashSetOpIndexZoneVector,
                res.first,
            ),
            res.second,
        )
    }
}
