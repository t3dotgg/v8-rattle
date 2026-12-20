// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/snapshot-table-opindex.h

use crate::lib::functional::equal_to;
use crate::lib::memory::{__allocator_destructor, unique_ptr_2};
use crate::lib::optional::{NULLOPT, OptionalBoolSnapshotTableKey};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, SplitBufferPtrRecyclingZoneAllocator};
use crate::lib::utility::{PairOpIndexConstBool, PairOpIndexConstMapMaskAndOr, PairOpIndexConstValueType, pair};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MapMaskAndOr;
use crate::src::compiler::turboshaft::snapshot_table::{
    NoKeyData, Set, SnapshotTable, SnapshotTableKey, SnapshotTableSnapshotData,
};
use crate::src::wasm::value_type::{ValueType, ValueTypeBase};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator};
use crate::src::zone::zone_containers::ZoneAbslFlatHashMap;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapPolicyBase, FlatHashMapPolicyBool, FlatHashMapPolicyMapMaskAndOr,
    FlatHashMapPolicyValueType,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    MapSlotTypeBool, MapSlotTypeMapMaskAndOr, MapSlotTypeValueType,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    P, RawHashSetConstIteratorOpIndexBool, RawHashSetConstIteratorOpIndexMapMaskAndOr,
    RawHashSetConstIteratorOpIndexValueType, RawHashSetIteratorOpIndexFlatHashMapPolicyBool,
    RawHashSetIteratorOpIndexFlatHashMapPolicyMapMaskAndOr, RawHashSetIteratorOpIndexFlatHashMapPolicyValueType,
    RawHashSetOpIndexPairZoneAllocatorBool, RawHashSetOpIndexPairZoneAllocatorMapMaskAndOr,
    RawHashSetOpIndexPairZoneAllocatorValueType, RawHashSetZoneAllocator, Value_2, eq, eq_const_iterator, ne_4,
    ne_const_iterator,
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
        RawHashSetZoneAllocator<
            FlatHashMapPolicy<OpIndex, SnapshotTableKey<Value, NoKeyData>>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            ZoneAllocator<pair<OpIndex, SnapshotTableKey<Value, NoKeyData>>>,
        >: P,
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
            SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value>>,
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
        let it = RawHashSetOpIndexPairZoneAllocatorBool::find_const::<OpIndex, MapSlotTypeBool, FlatHashMapPolicyBase>(
            &raw const (*this).indices_to_keys.base.base.base,
            &raw const idx,
        );
        if eq_const_iterator::<
            FlatHashMapPolicyBool,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            PairOpIndexConstBool,
            MapSlotTypeBool,
        >(
            &raw const it,
            &RawHashSetOpIndexPairZoneAllocatorBool::end_const::<MapSlotTypeBool>(
                &raw const (*this).indices_to_keys.base.base.base,
            ),
        ) {
            return false;
        }
        *<SnapshotTable<bool>>::get(
            this as *const SnapshotTable<bool>,
            (*RawHashSetConstIteratorOpIndexBool::arrow(&raw const it)).second,
        )
    }

    #[inline]
    pub unsafe fn has_key_for(this: *const Self, idx: OpIndex) -> bool {
        ne_const_iterator::<
            FlatHashMapPolicyBool,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            PairOpIndexConstBool,
            MapSlotTypeBool,
        >(
            &RawHashSetOpIndexPairZoneAllocatorBool::find_const::<OpIndex, MapSlotTypeBool, FlatHashMapPolicyBase>(
                &raw const (*this).indices_to_keys.base.base.base,
                &raw const idx,
            ),
            &RawHashSetOpIndexPairZoneAllocatorBool::end_const::<MapSlotTypeBool>(
                &raw const (*this).indices_to_keys.base.base.base,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_get_key_for(this: *const Self, idx: OpIndex) -> OptionalBoolSnapshotTableKey {
        let it = RawHashSetOpIndexPairZoneAllocatorBool::find_const::<OpIndex, MapSlotTypeBool, FlatHashMapPolicyBase>(
            &raw const (*this).indices_to_keys.base.base.base,
            &raw const idx,
        );
        if ne_const_iterator::<
            FlatHashMapPolicyBool,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            PairOpIndexConstBool,
            MapSlotTypeBool,
        >(
            &raw const it,
            &RawHashSetOpIndexPairZoneAllocatorBool::end_const::<MapSlotTypeBool>(
                &raw const (*this).indices_to_keys.base.base.base,
            ),
        ) {
            return OptionalBoolSnapshotTableKey::from_v_2(
                (*RawHashSetConstIteratorOpIndexBool::arrow(&raw const it)).second,
            );
        }
        OptionalBoolSnapshotTableKey::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn get_or_create_key(this: *mut Self, idx: OpIndex) -> SnapshotTableKey<bool, NoKeyData> {
        let it = RawHashSetOpIndexPairZoneAllocatorBool::find::<OpIndex, MapSlotTypeBool, FlatHashMapPolicyBase>(
            &raw mut (*this).indices_to_keys.base.base.base,
            &raw const idx,
        );
        if ne_4::<FlatHashMapPolicyBool, Hash<OpIndex>, equal_to<OpIndex>, PairOpIndexConstBool, MapSlotTypeBool>(
            &raw const it,
            &RawHashSetOpIndexPairZoneAllocatorBool::end::<MapSlotTypeBool>(
                &raw mut (*this).indices_to_keys.base.base.base,
            ),
        ) {
            return (*RawHashSetIteratorOpIndexFlatHashMapPolicyBool::arrow(&raw const it)).second;
        }
        let key = <SnapshotTable<bool>>::new_key::<42>(this as *mut SnapshotTable<bool>, false);
        RawHashSetOpIndexPairZoneAllocatorBool::insert_move(
            &raw mut (*this).indices_to_keys.base.base.base,
            &mut PairOpIndexConstBool::with_u1(idx, key),
        );
        key
    }
}

impl SparseOpIndexSnapshotTable<MapMaskAndOr> {
    #[inline]
    pub unsafe fn get(this: *const Self, idx: OpIndex) -> MapMaskAndOr {
        let it = RawHashSetOpIndexPairZoneAllocatorMapMaskAndOr::find_const::<
            OpIndex,
            MapSlotTypeMapMaskAndOr,
            FlatHashMapPolicyBase,
        >(&raw const (*this).indices_to_keys.base.base.base, &raw const idx);
        if eq_const_iterator::<
            FlatHashMapPolicyMapMaskAndOr,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            PairOpIndexConstMapMaskAndOr,
            MapSlotTypeMapMaskAndOr,
        >(
            &raw const it,
            &RawHashSetOpIndexPairZoneAllocatorMapMaskAndOr::end_const::<MapSlotTypeMapMaskAndOr>(
                &raw const (*this).indices_to_keys.base.base.base,
            ),
        ) {
            return MapMaskAndOr { or: 0, and: u64::MAX as usize };
        }
        *<SnapshotTable<MapMaskAndOr>>::get(
            this as *const SnapshotTable<MapMaskAndOr>,
            (*RawHashSetConstIteratorOpIndexMapMaskAndOr::arrow(&raw const it)).second,
        )
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> RawHashSetIteratorOpIndexFlatHashMapPolicyMapMaskAndOr {
        RawHashSetOpIndexPairZoneAllocatorMapMaskAndOr::begin::<MapSlotTypeMapMaskAndOr>(
            &raw mut (*this).indices_to_keys.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> RawHashSetIteratorOpIndexFlatHashMapPolicyMapMaskAndOr {
        RawHashSetOpIndexPairZoneAllocatorMapMaskAndOr::end::<MapSlotTypeMapMaskAndOr>(
            &raw mut (*this).indices_to_keys.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn get_or_create_key(this: *mut Self, idx: OpIndex) -> SnapshotTableKey<MapMaskAndOr, NoKeyData> {
        let it = RawHashSetOpIndexPairZoneAllocatorMapMaskAndOr::find::<
            OpIndex,
            MapSlotTypeMapMaskAndOr,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).indices_to_keys.base.base.base, &raw const idx);
        if ne_4::<
            FlatHashMapPolicyMapMaskAndOr,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            PairOpIndexConstMapMaskAndOr,
            MapSlotTypeMapMaskAndOr,
        >(
            &raw const it,
            &RawHashSetOpIndexPairZoneAllocatorMapMaskAndOr::end::<MapSlotTypeMapMaskAndOr>(
                &raw mut (*this).indices_to_keys.base.base.base,
            ),
        ) {
            return (*RawHashSetIteratorOpIndexFlatHashMapPolicyMapMaskAndOr::arrow(&raw const it)).second;
        }
        let key = <SnapshotTable<MapMaskAndOr>>::new_key_2::<21>(
            this as *mut SnapshotTable<MapMaskAndOr>,
            MapMaskAndOr { or: 0, and: u64::MAX as usize },
        );
        RawHashSetOpIndexPairZoneAllocatorMapMaskAndOr::insert_move(
            &raw mut (*this).indices_to_keys.base.base.base,
            &mut PairOpIndexConstMapMaskAndOr::with_u1(idx, key),
        );
        key
    }
}

impl SparseOpIndexSnapshotTable<ValueType> {
    #[inline]
    pub unsafe fn get(this: *const Self, idx: OpIndex) -> ValueType {
        let it = RawHashSetOpIndexPairZoneAllocatorValueType::find_const::<
            OpIndex,
            MapSlotTypeValueType,
            FlatHashMapPolicyBase,
        >(&raw const (*this).indices_to_keys.base.base.base, &raw const idx);
        if eq_const_iterator::<
            FlatHashMapPolicyValueType,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            PairOpIndexConstValueType,
            MapSlotTypeValueType,
        >(
            &raw const it,
            &RawHashSetOpIndexPairZoneAllocatorValueType::end_const::<MapSlotTypeValueType>(
                &raw const (*this).indices_to_keys.base.base.base,
            ),
        ) {
            return ValueType { base: ValueTypeBase::new() };
        }
        *<SnapshotTable<ValueType>>::get(
            this as *const SnapshotTable<ValueType>,
            (*RawHashSetConstIteratorOpIndexValueType::arrow(&raw const it)).second,
        )
    }

    #[inline]
    pub unsafe fn get_predecessor_value(this: *mut Self, idx: OpIndex, predecessor_index: i32) -> ValueType {
        let it = RawHashSetOpIndexPairZoneAllocatorValueType::find::<
            OpIndex,
            MapSlotTypeValueType,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).indices_to_keys.base.base.base, &raw const idx);
        if eq::<
            FlatHashMapPolicyValueType,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            PairOpIndexConstValueType,
            MapSlotTypeValueType,
        >(
            &raw const it,
            &RawHashSetOpIndexPairZoneAllocatorValueType::end::<MapSlotTypeValueType>(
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
        let it = RawHashSetOpIndexPairZoneAllocatorValueType::find::<
            OpIndex,
            MapSlotTypeValueType,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).indices_to_keys.base.base.base, &raw const idx);
        if ne_4::<
            FlatHashMapPolicyValueType,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            PairOpIndexConstValueType,
            MapSlotTypeValueType,
        >(
            &raw const it,
            &RawHashSetOpIndexPairZoneAllocatorValueType::end::<MapSlotTypeValueType>(
                &raw mut (*this).indices_to_keys.base.base.base,
            ),
        ) {
            return (*RawHashSetIteratorOpIndexFlatHashMapPolicyValueType::arrow(&raw const it)).second;
        }
        let key = <SnapshotTable<ValueType>>::new_key::<42>(
            this as *mut SnapshotTable<ValueType>,
            ValueType { base: ValueTypeBase::new() },
        );
        RawHashSetOpIndexPairZoneAllocatorValueType::insert_move(
            &raw mut (*this).indices_to_keys.base.base.base,
            &mut PairOpIndexConstValueType::with_u1(idx, key),
        );
        key
    }
}

pub trait GetOrCreateKey<Value>: Sized {
    unsafe fn get_or_create_key(this: *mut Self, idx: OpIndex) -> SnapshotTableKey<Value, NoKeyData>;
}

impl GetOrCreateKey<bool> for SparseOpIndexSnapshotTable<bool> {
    #[inline(always)]
    unsafe fn get_or_create_key(this: *mut Self, idx: OpIndex) -> SnapshotTableKey<bool, NoKeyData> {
        SparseOpIndexSnapshotTable::<bool>::get_or_create_key(this, idx)
    }
}

impl GetOrCreateKey<MapMaskAndOr> for SparseOpIndexSnapshotTable<MapMaskAndOr> {
    #[inline(always)]
    unsafe fn get_or_create_key(this: *mut Self, idx: OpIndex) -> SnapshotTableKey<MapMaskAndOr, NoKeyData> {
        SparseOpIndexSnapshotTable::<MapMaskAndOr>::get_or_create_key(this, idx)
    }
}

impl GetOrCreateKey<ValueType> for SparseOpIndexSnapshotTable<ValueType> {
    #[inline(always)]
    unsafe fn get_or_create_key(this: *mut Self, idx: OpIndex) -> SnapshotTableKey<ValueType, NoKeyData> {
        SparseOpIndexSnapshotTable::<ValueType>::get_or_create_key(this, idx)
    }
}
