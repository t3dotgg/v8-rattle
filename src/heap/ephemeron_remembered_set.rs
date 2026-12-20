// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/ephemeron-remembered-set.cc, src/heap/ephemeron-remembered-set.h

use crate::include::v8_maybe::Destroy;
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
    pub unsafe fn construct(this: *mut Self) {
        Mutex::construct(&raw mut (*this).insertion_mutex);
        (*this).tables = UnorderedMapI32FlatHashSet::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapI32FlatHashSet::destroy_i32_flat_hash_set(&raw mut (*this).tables);
        Mutex::destroy(&raw mut (*this).insertion_mutex);
    }
}

rt::forward!(EphemeronRememberedSet as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl EphemeronRememberedSet {
    #[inline]
    pub unsafe fn tables(this: *mut Self) -> *mut UnorderedMapI32FlatHashSet { &raw mut (*this).tables }

    pub unsafe fn record_ephemeron_key_write(this: *mut Self, table: Tagged<EphemeronHashTable>, slot: usize) {
        let slot_index =
            HashTable::<EphemeronHashTable, EphemeronHashTableShape>::slot_to_index(table.base.address(), slot);
        let entry = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::index_to_entry::<
            { ELEMENTS_START_INDEX },
            { ENTRY_SIZE },
        >(slot_index);
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).insertion_mutex));
        let it: pair<__hash_map_iterator<__hash_iterator<*mut HashNodeI32FlatHashSet>>, bool> = {
            rt::temp!(t, FlatHashSetI32Allocator);
            rt::temp!(t_2, pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>);
            *t.p() = FlatHashSetI32Allocator::new();
            let a = t.live();
            *t_2.p() = pair::<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>::with_u1_4::<
                *mut FlatHashSetI32Allocator,
                i32,
                true,
                Hash<i32>,
                equal_to<i32>,
            >(table, a);
            UnorderedMapI32FlatHashSet::insert_move::<*mut pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>>(
                &raw mut (*this).tables,
                t_2.live(),
            )
        };
        raw_hash_set_2::<FlatHashSetPolicy<i32>>::insert(
            &raw mut (*it.first.arrow()).second as *mut raw_hash_set_2<FlatHashSetPolicy<i32>>,
            entry.as_int(),
        );
    }

    pub unsafe fn record_ephemeron_key_writes(
        this: *mut Self,
        table: Tagged<EphemeronHashTable>,
        indices: *mut FlatHashSetI32Allocator,
    ) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).insertion_mutex));
        let it = UnorderedMapI32FlatHashSet::find_mut(&raw mut (*this).tables, &raw const table);
        if !eq::<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>(
            it,
            UnorderedMapI32FlatHashSet::end_mut(&raw mut (*this).tables),
        ) {
            raw_hash_set_2::<FlatHashSetPolicy<i32>>::merge(
                &raw mut (*it.arrow()).second as *mut raw_hash_set_2<FlatHashSetPolicy<i32>>,
                indices as *mut raw_hash_set_2<FlatHashSetPolicy<i32>>,
            );
        } else {
            UnorderedMapI32FlatHashSet::insert_move::<*mut pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>>(
                &raw mut (*this).tables,
                &mut rt::scoped(pair::<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>::with_u1_4::<
                    *mut FlatHashSetI32Allocator,
                    i32,
                    true,
                    Hash<i32>,
                    equal_to<i32>,
                >(table, indices))
                .0,
            );
        }
    }
}
