// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/ephemeron-remembered-set.cc, src/heap/ephemeron-remembered-set.h

use crate::lib::functional::equal_to;
use crate::lib::hash_table::{HashNodeI32FlatHashSet, __hash_iterator};
use crate::lib::unordered_map::{UnorderedMapI32FlatHashSet, __hash_map_iterator, eq};
use crate::lib::utility::pair;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::objects::hash_table::{
    ELEMENTS_START_INDEX, ENTRY_SIZE, EphemeronHashTable, EphemeronHashTableShape, HashTable,
};
use crate::src::objects::tagged::Tagged;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetI32Allocator, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_2;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use rt::{Place as _, Ptr, Text as _};

/// Stores ephemeron entries where the EphemeronHashTable is in old-space,
/// and the key of the entry is in new-space. Such keys do not appear in the
/// usual OLD_TO_NEW remembered set. The remembered set is used to avoid
/// strongifying keys in such hash tables in young generation garbage
/// collections.
/// This remembered set is exclusively used for Minor GCs. Once we start
/// incremental marking for a Full GC this remembered set is cleared. The markers
/// and write barriers for the Full GC will record these slots in the regular
/// OLD_TO_NEW remembered set then. In addition after a Full GC new space is
/// empty because all live objects were promoted, so we have the guaranteee that
/// there are no old-to-new refs anymore.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronRememberedSet {
    pub insertion_mutex: Mutex,
    pub tables: UnorderedMapI32FlatHashSet,
}

impl EphemeronRememberedSet {
    #[inline]
    pub unsafe fn construct(&self) {
        self.insertion_mutex.construct();
        self.m().tables = UnorderedMapI32FlatHashSet::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.tables.destroy();
        self.insertion_mutex.destroy();
    }

    #[inline]
    pub unsafe fn tables(&self) -> Ptr<UnorderedMapI32FlatHashSet> { self.tables.p() }

    pub unsafe fn record_ephemeron_key_write(&self, table: Tagged<EphemeronHashTable>, slot: usize) {
        // DCHECK(HeapLayout::in_young_generation(HeapObjectSlot(slot).to_heap_object()));
        let slot_index =
            HashTable::<EphemeronHashTable, EphemeronHashTableShape>::slot_to_index(table.base.address(), slot);
        let entry = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::index_to_entry::<
            { ELEMENTS_START_INDEX },
            { ENTRY_SIZE },
        >(slot_index);
        let _guard = rt::scoped(MutexGuard::new(self.insertion_mutex.p()));
        let it: pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeI32FlatHashSet>>>, bool> = {
            rt::scoped!(FlatHashSetI32Allocator, t = FlatHashSetI32Allocator::new());
            rt::scoped!(
                pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
                t_2 = pair::<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>::with_u1_4::<
                    _,
                    true,
                    i32,
                    Hash<i32>,
                    equal_to<i32>,
                >(table, t.p())
            );
            self.tables.insert_move_pair_move::<true>(t_2.p())
        };
        raw_hash_set_2::<FlatHashSetPolicy<i32>>::insert::<i32, i32, Hash<i32>>(&it.first.second, entry.as_int());
    }

    pub unsafe fn record_ephemeron_key_writes(
        &self,
        table: Tagged<EphemeronHashTable>,
        indices: Ptr<FlatHashSetI32Allocator>,
    ) {
        let _guard = rt::scoped(MutexGuard::new(self.insertion_mutex.p()));
        let it = self.tables.find_mut_3(table.p());
        if !eq(it, self.tables.end_mut()) {
            raw_hash_set_2::<FlatHashSetPolicy<i32>>::merge(&it.second, indices.cast());
        } else {
            self.tables.insert_move_pair_move::<true>(Ptr::to(
                &mut rt::scoped(pair::<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>::with_u1_4::<
                    _,
                    true,
                    i32,
                    Hash<i32>,
                    equal_to<i32>,
                >(table, indices))
                .0,
            ));
        }
    }
}
