// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/snapshot-table-opindex.h

use crate::lib::functional::equal_to;
use crate::lib::memory::{__allocator_destructor, unique_ptr_2};
use crate::lib::optional::{NULLOPT, optional_3};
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
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    POf, RawHashSetBool, RawHashSetIteratorOpIndexFlatHashMapPolicyMapMaskAndOr, RawHashSetMapMaskAndOr,
    RawHashSetValueType, Value_2, eq, eq_const_iterator, ne, ne_const_iterator, raw_hash_set,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!([Value: Copy] SparseOpIndexSnapshotTable<Value>, base: SnapshotTable<Value>);

impl<Value: Copy> SparseOpIndexSnapshotTable<Value> {
    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(&self)
    where
        raw_hash_set<
            FlatHashMapPolicy<OpIndex, SnapshotTableKey<Value, NoKeyData>>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            ZoneAllocator<pair<OpIndex, SnapshotTableKey<Value, NoKeyData>>>,
        >: POf,
    {
        self.indices_to_keys.destroy();
        <SnapshotTable<Value>>::destroy::<N, M>(self);
    }

    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>)
    where
        SplitBufferConstructTransaction<
            Ptr<SnapshotTableSnapshotData<Value>>,
            RecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value>>>,
            SplitBufferRecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value>>>,
        >: rt::Destroy,
        unique_ptr_2<
            Ptr<SnapshotTableSnapshotData<Value>>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value>>>,
            SnapshotTableSnapshotData<Value>,
        >: rt::Destroy,
        FlatHashMapPolicy<OpIndex, SnapshotTableKey<Value, NoKeyData>>:
            Value_2<Hash<OpIndex>, equal_to<OpIndex>, ZoneAllocator<pair<OpIndex, SnapshotTableKey<Value, NoKeyData>>>>,
    {
        <SnapshotTable<Value>>::construct(self, zone);
        self.indices_to_keys.construct(zone, 0);
    }

    #[inline]
    pub unsafe fn set(&self, idx: OpIndex, new_value: Value) -> bool
    where
        Self: GetOrCreateKey<Value>,
        SnapshotTable<Value>: Set<Value>,
    {
        let key = <Self as GetOrCreateKey<Value>>::get_or_create_key(self, idx);
        <SnapshotTable<Value> as Set<Value>>::set(self, key, new_value)
    }
}

impl SparseOpIndexSnapshotTable<bool> {
    #[inline]
    pub unsafe fn get(&self, idx: OpIndex) -> bool {
        let it = RawHashSetBool::find::<OpIndex, map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>>(
            &self.indices_to_keys,
            idx.p(),
        );
        if eq_const_iterator(
            it.p(),
            Ptr::to(&mut RawHashSetBool::end::<map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>>(
                &self.indices_to_keys,
            )),
        ) {
            return false;
        }
        *<SnapshotTable<bool>>::get(self, it.arrow().second)
    }

    #[inline]
    pub unsafe fn has_key_for(&self, idx: OpIndex) -> bool {
        ne_const_iterator(
            Ptr::to(&mut RawHashSetBool::find::<OpIndex, map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>>(
                &self.indices_to_keys,
                idx.p(),
            )),
            Ptr::to(&mut RawHashSetBool::end::<map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>>(
                &self.indices_to_keys,
            )),
        )
    }

    #[inline]
    pub unsafe fn try_get_key_for(&self, idx: OpIndex) -> optional_3<SnapshotTableKey<bool, NoKeyData>> {
        let it = RawHashSetBool::find::<OpIndex, map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>>(
            &self.indices_to_keys,
            idx.p(),
        );
        if ne_const_iterator(
            it.p(),
            Ptr::to(&mut RawHashSetBool::end::<map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>>(
                &self.indices_to_keys,
            )),
        ) {
            return optional_3::from_value_2(it.arrow().second);
        }
        optional_3::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn get_or_create_key(&self, idx: OpIndex) -> SnapshotTableKey<bool, NoKeyData> {
        let it = RawHashSetBool::find_mut::<OpIndex, map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>, ()>(
            &self.indices_to_keys,
            idx.p(),
        );
        if ne(
            it.p(),
            Ptr::to(&mut RawHashSetBool::end_mut::<map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>>(
                &self.indices_to_keys,
            )),
        ) {
            return it.arrow().second;
        }
        let key = self.new_key::<42>(false);
        RawHashSetBool::insert_move::<map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>>(
            &self.indices_to_keys,
            Ptr::to(&mut pair::with_u1(idx, key)),
        );
        key
    }
}

impl SparseOpIndexSnapshotTable<MapMaskAndOr> {
    #[inline]
    pub unsafe fn get(&self, idx: OpIndex) -> MapMaskAndOr {
        let it = RawHashSetMapMaskAndOr::find::<
            OpIndex,
            map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
        >(&self.indices_to_keys, idx.p());
        if eq_const_iterator(
            it.p(),
            Ptr::to(&mut RawHashSetMapMaskAndOr::end::<
                map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
            >(&self.indices_to_keys)),
        ) {
            return MapMaskAndOr { or: 0, and: u64::MAX as usize };
        }
        *<SnapshotTable<MapMaskAndOr>>::get(self, it.arrow().second)
    }

    #[inline]
    pub unsafe fn begin(&self) -> RawHashSetIteratorOpIndexFlatHashMapPolicyMapMaskAndOr {
        RawHashSetMapMaskAndOr::begin_mut::<map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>>(
            &self.indices_to_keys,
        )
    }

    #[inline]
    pub unsafe fn end(&self) -> RawHashSetIteratorOpIndexFlatHashMapPolicyMapMaskAndOr {
        RawHashSetMapMaskAndOr::end_mut::<map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>>(
            &self.indices_to_keys,
        )
    }

    #[inline]
    pub unsafe fn get_or_create_key(&self, idx: OpIndex) -> SnapshotTableKey<MapMaskAndOr, NoKeyData> {
        let it = RawHashSetMapMaskAndOr::find_mut::<
            OpIndex,
            map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
            (),
        >(&self.indices_to_keys, idx.p());
        if ne(
            it.p(),
            Ptr::to(&mut RawHashSetMapMaskAndOr::end_mut::<
                map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>,
            >(&self.indices_to_keys)),
        ) {
            return it.arrow().second;
        }
        let key = self.new_key_2::<21>(MapMaskAndOr { or: 0, and: u64::MAX as usize });
        RawHashSetMapMaskAndOr::insert_move::<map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>>(
            &self.indices_to_keys,
            Ptr::to(&mut pair::with_u1(idx, key)),
        );
        key
    }
}

impl SparseOpIndexSnapshotTable<ValueType> {
    #[inline]
    pub unsafe fn get(&self, idx: OpIndex) -> ValueType {
        let it = RawHashSetValueType::find::<OpIndex, map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>>(
            &self.indices_to_keys,
            idx.p(),
        );
        if eq_const_iterator(
            it.p(),
            Ptr::to(&mut RawHashSetValueType::end::<map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>>(
                &self.indices_to_keys,
            )),
        ) {
            return ValueType { base: ValueTypeBase::new() };
        }
        *<SnapshotTable<ValueType>>::get(self, it.arrow().second)
    }

    #[inline]
    pub unsafe fn get_predecessor_value(&self, idx: OpIndex, predecessor_index: i32) -> ValueType {
        let it = RawHashSetValueType::find_mut::<
            OpIndex,
            map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
            (),
        >(&self.indices_to_keys, idx.p());
        if eq(
            it.p(),
            Ptr::to(
                &mut RawHashSetValueType::end_mut::<map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>>(
                    &self.indices_to_keys,
                ),
            ),
        ) {
            return ValueType { base: ValueTypeBase::new() };
        }
        *<SnapshotTable<ValueType>>::get_predecessor_value(self, it.arrow().second, predecessor_index)
    }

    #[inline]
    pub unsafe fn get_or_create_key(&self, idx: OpIndex) -> SnapshotTableKey<ValueType, NoKeyData> {
        let it = RawHashSetValueType::find_mut::<
            OpIndex,
            map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>,
            (),
        >(&self.indices_to_keys, idx.p());
        if ne(
            it.p(),
            Ptr::to(
                &mut RawHashSetValueType::end_mut::<map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>>(
                    &self.indices_to_keys,
                ),
            ),
        ) {
            return it.arrow().second;
        }
        let key = self.new_key::<42>(ValueType { base: ValueTypeBase::new() });
        RawHashSetValueType::insert_move::<map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>>(
            &self.indices_to_keys,
            Ptr::to(&mut pair::with_u1(idx, key)),
        );
        key
    }
}

pub trait GetOrCreateKey<Value>: Sized {
    unsafe fn get_or_create_key(&self, idx: OpIndex) -> SnapshotTableKey<Value, NoKeyData>;
}

pub trait Set<Value>: Sized {
    unsafe fn set(&self, key: SnapshotTableKey<Value, NoKeyData>, new_value: Value) -> bool;
}

rt::forward!(SparseOpIndexSnapshotTable<bool> as GetOrCreateKey<bool>: get_or_create_key(&self, idx: OpIndex) -> SnapshotTableKey<bool, NoKeyData> = Self::get_or_create_key);
rt::forward!(SparseOpIndexSnapshotTable<MapMaskAndOr> as GetOrCreateKey<MapMaskAndOr>: get_or_create_key(&self, idx: OpIndex) -> SnapshotTableKey<MapMaskAndOr, NoKeyData> = Self::get_or_create_key);
rt::forward!(SparseOpIndexSnapshotTable<ValueType> as GetOrCreateKey<ValueType>: get_or_create_key(&self, idx: OpIndex) -> SnapshotTableKey<ValueType, NoKeyData> = Self::get_or_create_key);
