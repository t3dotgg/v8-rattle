// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/snapshot-table-opindex.h

use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_SnapshotTableKey_bool_NoKeyData;
use crate::lib::__utility::pair::{pair_const_OpIndex_0ba2, pair_const_OpIndex_22af, pair_const_OpIndex_54da};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MapMaskAndOr;
use crate::src::compiler::turboshaft::snapshot_table::{NoKeyData, SnapshotTable, SnapshotTableKey};
use crate::src::wasm::value_type::{ValueType, ValueTypeBase};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMap, ZoneAbslFlatHashMap_OpIndex_5749, ZoneAbslFlatHashMap_OpIndex_7e54,
    ZoneAbslFlatHashMap_OpIndex_d640,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy_OpIndex_2593, FlatHashMapPolicy_OpIndex_259d, FlatHashMapPolicy_OpIndex_6535,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    map_slot_type_OpIndex_10c9, map_slot_type_OpIndex_167a, map_slot_type_OpIndex_ca8e,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_const_iterator_ref_const_iterator_ref_67755,
    container_internal_op_eq_iterator_ref_iterator_ref_929b3,
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_646c5,
    container_internal_op_ne_iterator_ref_iterator_ref_258f9, raw_hash_set_6103, raw_hash_set_6103_const_iterator,
    raw_hash_set_6103_iterator, raw_hash_set_66dd, raw_hash_set_66dd_const_iterator, raw_hash_set_66dd_iterator,
    raw_hash_set_f65d, raw_hash_set_f65d_const_iterator, raw_hash_set_f65d_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

/// A Wrapper around a SnapshotTable, which takes care of mapping OpIndex to Key.
/// It uses a ZoneAbslFlatHashMap to store this mapping, and is thus more
/// appropriate for cases where not many OpIndex have a corresponding key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseOpIndexSnapshotTable<Value> {
    pub base: SnapshotTable<Value>,
    pub indices_to_keys_:
        ZoneAbslFlatHashMap<OpIndex, SnapshotTableKey<Value, NoKeyData>, Hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>,
}

impl SparseOpIndexSnapshotTable<bool> {
    #[inline]
    pub unsafe fn turboshaft_dtor_bebe3(this: *mut Self) {
        ZoneAbslFlatHashMap_OpIndex_5749::internal_dtor_061ec(&raw mut (*this).indices_to_keys_);
        <SnapshotTable<bool>>::dtor::<42, 42>(this as *mut SnapshotTable<bool>);
    }

    #[inline]
    pub unsafe fn turboshaft_ctor_Zone_ptr_671d6(this: *mut Self, zone: *mut Zone) {
        <SnapshotTable<bool>>::ctor(this as *mut SnapshotTable<bool>, zone);
        ZoneAbslFlatHashMap_OpIndex_5749::internal_ctor_Zone_ptr_usize_12e59(
            &raw mut (*this).indices_to_keys_,
            zone,
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Get_OpIndex_const_c69bd(this: *const Self, idx: OpIndex) -> bool {
        let it = raw_hash_set_f65d::find_OpIndex_ref_const_3522(
            &raw const (*this).indices_to_keys_.base.base.base,
            &raw const idx,
        );
        if container_internal_op_eq_const_iterator_ref_const_iterator_ref_67755::<
            FlatHashMapPolicy_OpIndex_259d,
            Hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
            pair_const_OpIndex_22af,
            map_slot_type_OpIndex_ca8e,
        >(
            &raw const it,
            &raw_hash_set_f65d::end_const::<map_slot_type_OpIndex_ca8e>(
                &raw const (*this).indices_to_keys_.base.base.base,
            ),
        ) {
            return false;
        }
        *<SnapshotTable<bool>>::turboshaft_Get_T_const_c099d(
            this as *const SnapshotTable<bool>,
            (*raw_hash_set_f65d_const_iterator::op_arrow(&raw const it)).second,
        )
    }

    #[inline]
    pub unsafe fn Set(this: *mut Self, idx: OpIndex, new_value: bool) -> bool {
        let key = Self::turboshaft_GetOrCreateKey_OpIndex_a286f(this, idx);
        <SnapshotTable<bool>>::Set_SnapshotTableKey_bool_NoKeyData(this as *mut SnapshotTable<bool>, key, new_value)
    }

    #[inline]
    pub unsafe fn HasKeyFor(this: *const Self, idx: OpIndex) -> bool {
        container_internal_op_ne_const_iterator_ref_const_iterator_ref_646c5::<
            FlatHashMapPolicy_OpIndex_259d,
            Hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
            pair_const_OpIndex_22af,
            map_slot_type_OpIndex_ca8e,
        >(
            &raw_hash_set_f65d::find_OpIndex_ref_const_3522(
                &raw const (*this).indices_to_keys_.base.base.base,
                &raw const idx,
            ),
            &raw_hash_set_f65d::end_const::<map_slot_type_OpIndex_ca8e>(
                &raw const (*this).indices_to_keys_.base.base.base,
            ),
        )
    }

    #[inline]
    pub unsafe fn TryGetKeyFor(this: *const Self, idx: OpIndex) -> optional_SnapshotTableKey_bool_NoKeyData {
        let it = raw_hash_set_f65d::find_OpIndex_ref_const_3522(
            &raw const (*this).indices_to_keys_.base.base.base,
            &raw const idx,
        );
        if container_internal_op_ne_const_iterator_ref_const_iterator_ref_646c5::<
            FlatHashMapPolicy_OpIndex_259d,
            Hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
            pair_const_OpIndex_22af,
            map_slot_type_OpIndex_ca8e,
        >(
            &raw const it,
            &raw_hash_set_f65d::end_const::<map_slot_type_OpIndex_ca8e>(
                &raw const (*this).indices_to_keys_.base.base.base,
            ),
        ) {
            return optional_SnapshotTableKey_bool_NoKeyData::__Cr_new_T_389_124fd(
                (*raw_hash_set_f65d_const_iterator::op_arrow(&raw const it)).second,
            );
        }
        optional_SnapshotTableKey_bool_NoKeyData::__Cr_new_nullopt_t_7c9c5(nullopt)
    }

    #[inline]
    pub unsafe fn turboshaft_GetOrCreateKey_OpIndex_a286f(
        this: *mut Self,
        idx: OpIndex,
    ) -> SnapshotTableKey<bool, NoKeyData> {
        let it =
            raw_hash_set_f65d::find_OpIndex_ref_3509(&raw mut (*this).indices_to_keys_.base.base.base, &raw const idx);
        if container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
            FlatHashMapPolicy_OpIndex_259d,
            Hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
            pair_const_OpIndex_22af,
            map_slot_type_OpIndex_ca8e,
        >(
            &raw const it,
            &raw_hash_set_f65d::end::<map_slot_type_OpIndex_ca8e>(&raw mut (*this).indices_to_keys_.base.base.base),
        ) {
            return (*raw_hash_set_f65d_iterator::op_arrow(&raw const it)).second;
        }
        let key = <SnapshotTable<bool>>::turboshaft_NewKey_T_ba651::<42>(this as *mut SnapshotTable<bool>, false);
        raw_hash_set_f65d::insert_pair_OpIndex_bb46_ref(
            &raw mut (*this).indices_to_keys_.base.base.base,
            &mut pair_const_OpIndex_22af::__Cr_new_T_T_155_a811d(idx, key),
        );
        key
    }
}

impl SparseOpIndexSnapshotTable<MapMaskAndOr> {
    #[inline]
    pub unsafe fn turboshaft_dtor_8f763(this: *mut Self) {
        ZoneAbslFlatHashMap_OpIndex_d640::internal_dtor_279de(&raw mut (*this).indices_to_keys_);
        <SnapshotTable<MapMaskAndOr>>::dtor::<21, 21>(this as *mut SnapshotTable<MapMaskAndOr>);
    }

    #[inline]
    pub unsafe fn turboshaft_ctor_Zone_ptr_07952(this: *mut Self, zone: *mut Zone) {
        <SnapshotTable<MapMaskAndOr>>::ctor(this as *mut SnapshotTable<MapMaskAndOr>, zone);
        ZoneAbslFlatHashMap_OpIndex_d640::internal_ctor_Zone_ptr_usize_9b566(
            &raw mut (*this).indices_to_keys_,
            zone,
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Get_OpIndex_const_fe996(this: *const Self, idx: OpIndex) -> MapMaskAndOr {
        let it = raw_hash_set_6103::find_OpIndex_ref_const_3522(
            &raw const (*this).indices_to_keys_.base.base.base,
            &raw const idx,
        );
        if container_internal_op_eq_const_iterator_ref_const_iterator_ref_67755::<
            FlatHashMapPolicy_OpIndex_2593,
            Hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
            pair_const_OpIndex_0ba2,
            map_slot_type_OpIndex_10c9,
        >(
            &raw const it,
            &raw_hash_set_6103::end_const::<map_slot_type_OpIndex_10c9>(
                &raw const (*this).indices_to_keys_.base.base.base,
            ),
        ) {
            return MapMaskAndOr { or_: 0, and_: u64::MAX as usize };
        }
        *<SnapshotTable<MapMaskAndOr>>::turboshaft_Get_T_const_c099d(
            this as *const SnapshotTable<MapMaskAndOr>,
            (*raw_hash_set_6103_const_iterator::op_arrow(&raw const it)).second,
        )
    }

    #[inline]
    pub unsafe fn Set_MapMaskAndOr(this: *mut Self, idx: OpIndex, new_value: MapMaskAndOr) -> bool {
        let key = Self::turboshaft_GetOrCreateKey_OpIndex_d4e1d(this, idx);
        <SnapshotTable<MapMaskAndOr>>::Set_SnapshotTableKey_MapMaskAndOr_NoKeyData(
            this as *mut SnapshotTable<MapMaskAndOr>,
            key,
            new_value,
        )
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> raw_hash_set_6103_iterator {
        raw_hash_set_6103::begin::<map_slot_type_OpIndex_10c9>(&raw mut (*this).indices_to_keys_.base.base.base)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_6103_iterator {
        raw_hash_set_6103::end::<map_slot_type_OpIndex_10c9>(&raw mut (*this).indices_to_keys_.base.base.base)
    }

    #[inline]
    pub unsafe fn turboshaft_GetOrCreateKey_OpIndex_d4e1d(
        this: *mut Self,
        idx: OpIndex,
    ) -> SnapshotTableKey<MapMaskAndOr, NoKeyData> {
        let it =
            raw_hash_set_6103::find_OpIndex_ref_3509(&raw mut (*this).indices_to_keys_.base.base.base, &raw const idx);
        if container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
            FlatHashMapPolicy_OpIndex_2593,
            Hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
            pair_const_OpIndex_0ba2,
            map_slot_type_OpIndex_10c9,
        >(
            &raw const it,
            &raw_hash_set_6103::end::<map_slot_type_OpIndex_10c9>(&raw mut (*this).indices_to_keys_.base.base.base),
        ) {
            return (*raw_hash_set_6103_iterator::op_arrow(&raw const it)).second;
        }
        let key = <SnapshotTable<MapMaskAndOr>>::turboshaft_NewKey_T_88b99::<21>(
            this as *mut SnapshotTable<MapMaskAndOr>,
            MapMaskAndOr { or_: 0, and_: u64::MAX as usize },
        );
        raw_hash_set_6103::insert_pair_OpIndex_6a5b_ref(
            &raw mut (*this).indices_to_keys_.base.base.base,
            &mut pair_const_OpIndex_0ba2::__Cr_new_T_T_155_a811d(idx, key),
        );
        key
    }
}

impl SparseOpIndexSnapshotTable<ValueType> {
    #[inline]
    pub unsafe fn turboshaft_dtor_c5fca(this: *mut Self) {
        ZoneAbslFlatHashMap_OpIndex_7e54::internal_dtor_236f4(&raw mut (*this).indices_to_keys_);
        <SnapshotTable<ValueType>>::dtor::<42, 42>(this as *mut SnapshotTable<ValueType>);
    }

    #[inline]
    pub unsafe fn turboshaft_ctor_Zone_ptr_7ec7a(this: *mut Self, zone: *mut Zone) {
        <SnapshotTable<ValueType>>::ctor(this as *mut SnapshotTable<ValueType>, zone);
        ZoneAbslFlatHashMap_OpIndex_7e54::internal_ctor_Zone_ptr_usize_c159d(
            &raw mut (*this).indices_to_keys_,
            zone,
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Get_OpIndex_const_e5072(this: *const Self, idx: OpIndex) -> ValueType {
        let it = raw_hash_set_66dd::find_OpIndex_ref_const_3522(
            &raw const (*this).indices_to_keys_.base.base.base,
            &raw const idx,
        );
        if container_internal_op_eq_const_iterator_ref_const_iterator_ref_67755::<
            FlatHashMapPolicy_OpIndex_6535,
            Hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
            pair_const_OpIndex_54da,
            map_slot_type_OpIndex_167a,
        >(
            &raw const it,
            &raw_hash_set_66dd::end_const::<map_slot_type_OpIndex_167a>(
                &raw const (*this).indices_to_keys_.base.base.base,
            ),
        ) {
            return ValueType { base: ValueTypeBase::new() };
        }
        *<SnapshotTable<ValueType>>::turboshaft_Get_T_const_c099d(
            this as *const SnapshotTable<ValueType>,
            (*raw_hash_set_66dd_const_iterator::op_arrow(&raw const it)).second,
        )
    }

    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, idx: OpIndex, predecessor_index: i32) -> ValueType {
        let it =
            raw_hash_set_66dd::find_OpIndex_ref_3509(&raw mut (*this).indices_to_keys_.base.base.base, &raw const idx);
        if container_internal_op_eq_iterator_ref_iterator_ref_929b3::<
            FlatHashMapPolicy_OpIndex_6535,
            Hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
            pair_const_OpIndex_54da,
            map_slot_type_OpIndex_167a,
        >(
            &raw const it,
            &raw_hash_set_66dd::end::<map_slot_type_OpIndex_167a>(&raw mut (*this).indices_to_keys_.base.base.base),
        ) {
            return ValueType { base: ValueTypeBase::new() };
        }
        *<SnapshotTable<ValueType>>::turboshaft_GetPredecessorValue_T_i32_3cf25(
            this as *mut SnapshotTable<ValueType>,
            (*raw_hash_set_66dd_iterator::op_arrow(&raw const it)).second,
            predecessor_index,
        )
    }

    #[inline]
    pub unsafe fn Set_ValueType(this: *mut Self, idx: OpIndex, new_value: ValueType) -> bool {
        let key = Self::turboshaft_GetOrCreateKey_OpIndex_14909(this, idx);
        <SnapshotTable<ValueType>>::Set_SnapshotTableKey_ValueType_NoKeyData(
            this as *mut SnapshotTable<ValueType>,
            key,
            new_value,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_GetOrCreateKey_OpIndex_14909(
        this: *mut Self,
        idx: OpIndex,
    ) -> SnapshotTableKey<ValueType, NoKeyData> {
        let it =
            raw_hash_set_66dd::find_OpIndex_ref_3509(&raw mut (*this).indices_to_keys_.base.base.base, &raw const idx);
        if container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
            FlatHashMapPolicy_OpIndex_6535,
            Hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
            pair_const_OpIndex_54da,
            map_slot_type_OpIndex_167a,
        >(
            &raw const it,
            &raw_hash_set_66dd::end::<map_slot_type_OpIndex_167a>(&raw mut (*this).indices_to_keys_.base.base.base),
        ) {
            return (*raw_hash_set_66dd_iterator::op_arrow(&raw const it)).second;
        }
        let key = <SnapshotTable<ValueType>>::turboshaft_NewKey_T_ba651::<42>(
            this as *mut SnapshotTable<ValueType>,
            ValueType { base: ValueTypeBase::new() },
        );
        raw_hash_set_66dd::insert_pair_OpIndex_fc65_ref(
            &raw mut (*this).indices_to_keys_.base.base.base,
            &mut pair_const_OpIndex_54da::__Cr_new_T_T_155_a811d(idx, key),
        );
        key
    }
}
