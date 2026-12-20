// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/sidetable.h
// What libv8.so has in another form than src/compiler/turboshaft/sidetable.rs, or alone.

use super::*;

impl<T: Copy> SparseOpIndexSideTable<T> {
    #[inline]
    pub unsafe fn index(this: *mut Self, index: OpIndex) -> *mut T
    where
        raw_hash_set<FlatHashMapPolicy<OpIndex, T>, Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, T>>>:
            FindOrPrepareInsertSmall<OpIndex, map_slot_type<OpIndex, T>, ()>
                + EmplaceAt<OpIndex, T, tuple_1<*const OpIndex>, tuple_0>
                + ToSlot<map_slot_type<OpIndex, T>>,
        FlatHashMapPolicy<OpIndex, T>: Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, T>>>,
    {
        raw_hash_map::<
            raw_hash_set<
                FlatHashMapPolicy<OpIndex, T>,
                Hash<OpIndex>,
                equal_to<OpIndex>,
                ZoneAllocator<pair<OpIndex, T>>,
            >,
        >::index_flat_hash_map_policy::<
            OpIndex,
            T,
            RawHashSetIteratorZoneAllocator<
                FlatHashMapPolicy<OpIndex, T>,
                Hash<OpIndex>,
                equal_to<OpIndex>,
                ZoneAllocator<pair<OpIndex, T>>,
                map_slot_type<OpIndex, T>,
            >,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).data.base.base, &raw const index)
    }
}
