// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/ephemeron-remembered-set.cc, src/heap/ephemeron-remembered-set.h

use crate::lib::__utility::pair::{pair_0cf4, pair_4701};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_5a3f};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::objects::hash_table::{
    EphemeronHashTable, EphemeronHashTableShape, HashTable, kElementsStartIndex, kEntrySize,
};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, flat_hash_set_i32_Hash_i32_e113};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::container_internal_raw_hash_set_60269;

impl EphemeronRememberedSet {
    pub unsafe fn RecordEphemeronKeyWrite(
        this: *mut Self,
        table: internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
        slot: usize,
    ) {
        let slot_index =
            HashTable::<EphemeronHashTable, EphemeronHashTableShape>::SlotToIndex(table.base.address(), slot);
        let entry = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::internal_IndexToEntry_i32_d6ab1::<
            { kElementsStartIndex },
            { kEntrySize },
        >(slot_index);
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).insertion_mutex_));
        let it: pair_4701 = {
            rt::temp!(t_3, flat_hash_set_i32_Hash_i32_e113);
            rt::temp!(t_4, pair_0cf4);
            *t_3.p() = flat_hash_set_i32_Hash_i32_e113::absl_new_5aaa5();
            let a_2 = t_3.live();
            *t_4.p() = pair_0cf4::new_034b(table, a_2);
            unordered_map_5a3f::insert_pair_0cf4_ref(&raw mut (*this).tables_, t_4.live())
        };
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy<i32>>::insert_i32(
            &raw mut (*it.first.op_arrow()).second
                as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<i32>>,
            entry.as_int(),
        );
    }

    pub unsafe fn RecordEphemeronKeyWrites(
        this: *mut Self,
        table: internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
        indices: *mut flat_hash_set_i32_Hash_i32_e113,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).insertion_mutex_));
        let it = unordered_map_5a3f::find_Tagged_EphemeronHashTable_ref(&raw mut (*this).tables_, &raw const table);
        if !__Cr_op_eq_T_T_95895::<
            internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
            flat_hash_set_i32_Hash_i32_e113,
        >(it, unordered_map_5a3f::end(&raw mut (*this).tables_))
        {
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<i32>>::merge_void_3423(
                &raw mut (*it.op_arrow()).second as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<i32>>,
                indices as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<i32>>,
            );
        } else {
            unordered_map_5a3f::insert_pair_0cf4_ref(
                &raw mut (*this).tables_,
                &mut rt::scoped(pair_0cf4::new_034b(table, indices)).0,
            );
        }
    }
}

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
    pub insertion_mutex_: Mutex,
    pub tables_: unordered_map_5a3f,
}

impl EphemeronRememberedSet {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).insertion_mutex_);
        (*this).tables_ = unordered_map_5a3f::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_5a3f::__Cr_dtor_63646(&raw mut (*this).tables_);
        Mutex::dtor(&raw mut (*this).insertion_mutex_);
    }

    #[inline]
    pub unsafe fn tables(this: *mut Self) -> *mut unordered_map_5a3f { &raw mut (*this).tables_ }
}
