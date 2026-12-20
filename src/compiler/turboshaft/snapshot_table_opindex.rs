// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/snapshot-table-opindex.h

use crate::lib::functional::equal_to;
use crate::lib::memory::{__allocator_destructor, unique_ptr_2};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, SplitBufferRecyclingZoneAllocator};
use crate::lib::utility::pair;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MapMaskAndOr;
use crate::src::compiler::turboshaft::snapshot_table::{
    NoKeyData, SnapshotTable, SnapshotTableKey, SnapshotTableSnapshotData,
};
use crate::src::wasm::value_type::{ValueType, ValueTypeBase};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator};
use crate::src::zone::zone_containers::ZoneAbslFlatHashMap;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    POf, RawHashSetBool, RawHashSetIteratorOpIndexFlatHashMapPolicyBool,
    RawHashSetIteratorOpIndexFlatHashMapPolicyMapMaskAndOr, RawHashSetIteratorOpIndexFlatHashMapPolicyValueType,
    RawHashSetMapMaskAndOr, RawHashSetValueType, Value_2, eq, eq_const_iterator, ne_2, ne_const_iterator, raw_hash_set,
    raw_hash_set_const_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

/// A Wrapper around a SnapshotTable, which takes care of mapping OpIndex to Key.
/// It uses a ZoneAbslFlatHashMap to store this mapping, and is thus more
/// appropriate for cases where not many OpIndex have a corresponding key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseOpIndexSnapshotTable<Value> {
    pub base: SnapshotTable<Value>,
    pub indices_to_keys:
        ZoneAbslFlatHashMap<OpIndex, SnapshotTableKey<Value, NoKeyData>, Hash<OpIndex>, equal_to<OpIndex>>,
}

impl<Value: Copy> SparseOpIndexSnapshotTable<Value> {
    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(this: *mut Self)
    where
        raw_hash_set<
            FlatHashMapPolicy<OpIndex, SnapshotTableKey<Value, NoKeyData>>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            ZoneAllocator<pair<OpIndex, SnapshotTableKey<Value, NoKeyData>>>,
        >: POf,
    {
        ZoneAbslFlatHashMap::<OpIndex, SnapshotTableKey<Value, NoKeyData>, Hash<OpIndex>, equal_to<OpIndex>>::destroy(
            &raw mut (*this).indices_to_keys,
        );
        <SnapshotTable<Value>>::destroy::<N, M>(this as *mut SnapshotTable<Value>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone)
    where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value>>,
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value>>>,
            SnapshotTableSnapshotData<Value>,
        >: rt::Destroy,
        FlatHashMapPolicy<OpIndex, SnapshotTableKey<Value, NoKeyData>>:
            Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, SnapshotTableKey<Value, NoKeyData>>>>,
    {
        <SnapshotTable<Value>>::construct(this as *mut SnapshotTable<Value>, zone);
        ZoneAbslFlatHashMap::<OpIndex, SnapshotTableKey<Value, NoKeyData>, Hash<OpIndex>, equal_to<OpIndex>>::construct(
            &raw mut (*this).indices_to_keys,
            zone,
            0,
        );
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, idx: OpIndex, new_value: Value) -> bool
    where
        Self: GetOrCreateKey<Value>,
        SnapshotTable<Value>: Set<Value>,
    {
        let key = <Self as GetOrCreateKey<Value>>::get_or_create_key(this, idx);
        <SnapshotTable<Value> as Set<Value>>::set(this as *mut SnapshotTable<Value>, key, new_value)
    }
}

impl SparseOpIndexSnapshotTable<bool> {
    #[inline]
    pub unsafe fn get(this: *const Self, idx: OpIndex) -> bool {
        let it = RawHashSetBool::find::<
            OpIndex,
            map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>,
            FlatHashMapPolicyBase,
        >(&raw const (*this).indices_to_keys.base.base.base, &raw const idx);
        if eq_const_iterator::<
            FlatHashMapPolicy<OpIndex, SnapshotTableKey<bool, NoKeyData>>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            pair<OpIndex, SnapshotTableKey<bool, NoKeyData>>,
            map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>,
        >(
            &raw const it,
            &RawHashSetBool::end::<map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>>(
                &raw const (*this).indices_to_keys.base.base.base,
            ),
        ) {
            return false;
        }
        *<SnapshotTable<bool>>::get(
            this as *const SnapshotTable<bool>,
            (*raw_hash_set_const_iterator::<RawHashSetIteratorOpIndexFlatHashMapPolicyBool>::arrow::<
                OpIndex,
                SnapshotTableKey<bool, NoKeyData>,
            >(&raw const it))
            .second,
        )
    }

    #[inline]
    pub unsafe fn has_key_for(this: *const Self, idx: OpIndex) -> bool {
        ne_const_iterator::<RawHashSetIteratorOpIndexFlatHashMapPolicyBool>(
            &RawHashSetBool::find::<
                OpIndex,
                map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>,
                FlatHashMapPolicyBase,
            >(&raw const (*this).indices_to_keys.base.base.base, &raw const idx),
            &RawHashSetBool::end::<map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>>(
                &raw const (*this).indices_to_keys.base.base.base,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_get_key_for(this: *const Self, idx: OpIndex) -> optional<SnapshotTableKey<bool, NoKeyData>> {
        let it = RawHashSetBool::find::<
            OpIndex,
            map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>,
            FlatHashMapPolicyBase,
        >(&raw const (*this).indices_to_keys.base.base.base, &raw const idx);
        if ne_const_iterator::<RawHashSetIteratorOpIndexFlatHashMapPolicyBool>(
            &raw const it,
            &RawHashSetBool::end::<map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>>(
                &raw const (*this).indices_to_keys.base.base.base,
            ),
        ) {
            return optional::from_v_2(
                (*raw_hash_set_const_iterator::<RawHashSetIteratorOpIndexFlatHashMapPolicyBool>::arrow::<
                    OpIndex,
                    SnapshotTableKey<bool, NoKeyData>,
                >(&raw const it))
                .second,
            );
        }
        optional::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn get_or_create_key(this: *mut Self, idx: OpIndex) -> SnapshotTableKey<bool, NoKeyData> {
        let it = RawHashSetBool::find_mut::<
            OpIndex,
            map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).indices_to_keys.base.base.base, &raw const idx);
        if ne_2::<
            FlatHashMapPolicy<OpIndex, SnapshotTableKey<bool, NoKeyData>>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            pair<OpIndex, SnapshotTableKey<bool, NoKeyData>>,
            map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>,
        >(
            &raw const it,
            &RawHashSetBool::end_mut::<map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>>(
                &raw mut (*this).indices_to_keys.base.base.base,
            ),
        ) {
            return (*RawHashSetIteratorOpIndexFlatHashMapPolicyBool::arrow(&raw const it)).second;
        }
        let key = <SnapshotTable<bool>>::new_key::<42>(this as *mut SnapshotTable<bool>, false);
        RawHashSetBool::insert_move::<(), ()>(
            &raw mut (*this).indices_to_keys.base.base.base,
            &mut pair::<OpIndex, SnapshotTableKey<bool, NoKeyData>>::with_u1(idx, key),
        );
        key
    }
}

impl SparseOpIndexSnapshotTable<MapMaskAndOr> {
    #[inline]
    pub unsafe fn get(this: *const Self, idx: OpIndex) -> MapMaskAndOr {
        let it = RawHashSetMapMaskAndOr::find::<
            OpIndex,
            map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
            FlatHashMapPolicyBase,
        >(&raw const (*this).indices_to_keys.base.base.base, &raw const idx);
        if eq_const_iterator::<
            FlatHashMapPolicy<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            pair<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
            map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
        >(
            &raw const it,
            &RawHashSetMapMaskAndOr::end::<map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>>(
                &raw const (*this).indices_to_keys.base.base.base,
            ),
        ) {
            return MapMaskAndOr { or: 0, and: u64::MAX as usize };
        }
        *<SnapshotTable<MapMaskAndOr>>::get(
            this as *const SnapshotTable<MapMaskAndOr>,
            (*raw_hash_set_const_iterator::<RawHashSetIteratorOpIndexFlatHashMapPolicyMapMaskAndOr>::arrow::<
                OpIndex,
                SnapshotTableKey<MapMaskAndOr, NoKeyData>,
            >(&raw const it))
            .second,
        )
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> RawHashSetIteratorOpIndexFlatHashMapPolicyMapMaskAndOr {
        RawHashSetMapMaskAndOr::begin_mut::<map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>>(
            &raw mut (*this).indices_to_keys.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> RawHashSetIteratorOpIndexFlatHashMapPolicyMapMaskAndOr {
        RawHashSetMapMaskAndOr::end_mut::<map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>>(
            &raw mut (*this).indices_to_keys.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn get_or_create_key(this: *mut Self, idx: OpIndex) -> SnapshotTableKey<MapMaskAndOr, NoKeyData> {
        let it = RawHashSetMapMaskAndOr::find_mut::<
            OpIndex,
            map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).indices_to_keys.base.base.base, &raw const idx);
        if ne_2::<
            FlatHashMapPolicy<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            pair<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
            map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
        >(
            &raw const it,
            &RawHashSetMapMaskAndOr::end_mut::<map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>>(
                &raw mut (*this).indices_to_keys.base.base.base,
            ),
        ) {
            return (*RawHashSetIteratorOpIndexFlatHashMapPolicyMapMaskAndOr::arrow(&raw const it)).second;
        }
        let key = <SnapshotTable<MapMaskAndOr>>::new_key_2::<21>(
            this as *mut SnapshotTable<MapMaskAndOr>,
            MapMaskAndOr { or: 0, and: u64::MAX as usize },
        );
        RawHashSetMapMaskAndOr::insert_move::<(), ()>(
            &raw mut (*this).indices_to_keys.base.base.base,
            &mut pair::<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>::with_u1(idx, key),
        );
        key
    }
}

impl SparseOpIndexSnapshotTable<ValueType> {
    #[inline]
    pub unsafe fn get(this: *const Self, idx: OpIndex) -> ValueType {
        let it = RawHashSetValueType::find::<
            OpIndex,
            map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
            FlatHashMapPolicyBase,
        >(&raw const (*this).indices_to_keys.base.base.base, &raw const idx);
        if eq_const_iterator::<
            FlatHashMapPolicy<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            pair<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
            map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
        >(
            &raw const it,
            &RawHashSetValueType::end::<map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>>(
                &raw const (*this).indices_to_keys.base.base.base,
            ),
        ) {
            return ValueType { base: ValueTypeBase::new() };
        }
        *<SnapshotTable<ValueType>>::get(
            this as *const SnapshotTable<ValueType>,
            (*raw_hash_set_const_iterator::<RawHashSetIteratorOpIndexFlatHashMapPolicyValueType>::arrow::<
                OpIndex,
                SnapshotTableKey<ValueType, NoKeyData>,
            >(&raw const it))
            .second,
        )
    }

    #[inline]
    pub unsafe fn get_predecessor_value(this: *mut Self, idx: OpIndex, predecessor_index: i32) -> ValueType {
        let it = RawHashSetValueType::find_mut::<
            OpIndex,
            map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).indices_to_keys.base.base.base, &raw const idx);
        if eq::<
            FlatHashMapPolicy<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            pair<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
            map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
        >(
            &raw const it,
            &RawHashSetValueType::end_mut::<map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>>(
                &raw mut (*this).indices_to_keys.base.base.base,
            ),
        ) {
            return ValueType { base: ValueTypeBase::new() };
        }
        *<SnapshotTable<ValueType>>::get_predecessor_value(
            this as *mut SnapshotTable<ValueType>,
            (*RawHashSetIteratorOpIndexFlatHashMapPolicyValueType::arrow(&raw const it)).second,
            predecessor_index,
        )
    }

    #[inline]
    pub unsafe fn get_or_create_key(this: *mut Self, idx: OpIndex) -> SnapshotTableKey<ValueType, NoKeyData> {
        let it = RawHashSetValueType::find_mut::<
            OpIndex,
            map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).indices_to_keys.base.base.base, &raw const idx);
        if ne_2::<
            FlatHashMapPolicy<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            pair<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
            map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
        >(
            &raw const it,
            &RawHashSetValueType::end_mut::<map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>>(
                &raw mut (*this).indices_to_keys.base.base.base,
            ),
        ) {
            return (*RawHashSetIteratorOpIndexFlatHashMapPolicyValueType::arrow(&raw const it)).second;
        }
        let key = <SnapshotTable<ValueType>>::new_key::<42>(
            this as *mut SnapshotTable<ValueType>,
            ValueType { base: ValueTypeBase::new() },
        );
        RawHashSetValueType::insert_move::<(), ()>(
            &raw mut (*this).indices_to_keys.base.base.base,
            &mut pair::<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>::with_u1(idx, key),
        );
        key
    }
}

pub trait GetOrCreateKey<Value>: Sized {
    unsafe fn get_or_create_key(this: *mut Self, idx: OpIndex) -> SnapshotTableKey<Value, NoKeyData>;
}

pub trait Set<Value>: Sized {
    unsafe fn set(this: *mut Self, key: SnapshotTableKey<Value, NoKeyData>, new_value: Value) -> bool;
}

rt::forward!(SparseOpIndexSnapshotTable<bool> as GetOrCreateKey<bool>: get_or_create_key(this: *mut Self, idx: OpIndex) -> SnapshotTableKey<bool, NoKeyData> = SparseOpIndexSnapshotTable::<bool>::get_or_create_key);
rt::forward!(SparseOpIndexSnapshotTable<MapMaskAndOr> as GetOrCreateKey<MapMaskAndOr>: get_or_create_key(this: *mut Self, idx: OpIndex) -> SnapshotTableKey<MapMaskAndOr, NoKeyData> = SparseOpIndexSnapshotTable::<MapMaskAndOr>::get_or_create_key);
rt::forward!(SparseOpIndexSnapshotTable<ValueType> as GetOrCreateKey<ValueType>: get_or_create_key(this: *mut Self, idx: OpIndex) -> SnapshotTableKey<ValueType, NoKeyData> = SparseOpIndexSnapshotTable::<ValueType>::get_or_create_key);
