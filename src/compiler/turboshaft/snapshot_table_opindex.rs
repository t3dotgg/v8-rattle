// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/snapshot-table-opindex.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MapMaskAndOr;
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableKey_MapMaskAndOr_NoKeyData, SnapshotTableKey_ValueType_NoKeyData, SnapshotTableKey_bool_NoKeyData,
    SnapshotTable_MapMaskAndOr, SnapshotTable_ValueType, SnapshotTable_bool,
};
use crate::src::copies::lib::__optional::optional::optional_SnapshotTableKey_bool_NoKeyData;
use crate::src::copies::lib::__utility::pair::{pair_OpIndex_6a5b, pair_OpIndex_bb46, pair_OpIndex_fc65};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_const_iterator_ref_const_iterator_ref_1f24d,
    container_internal_op_eq_const_iterator_ref_const_iterator_ref_7c8eb,
    container_internal_op_eq_const_iterator_ref_const_iterator_ref_9da6b,
    container_internal_op_eq_iterator_ref_iterator_ref_7b4c5,
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_aee1c,
    container_internal_op_ne_iterator_ref_iterator_ref_1bf7a, container_internal_op_ne_iterator_ref_iterator_ref_45064,
    container_internal_op_ne_iterator_ref_iterator_ref_b4646, raw_hash_set_6103, raw_hash_set_6103_const_iterator,
    raw_hash_set_6103_iterator, raw_hash_set_66dd, raw_hash_set_66dd_const_iterator, raw_hash_set_66dd_iterator,
    raw_hash_set_f65d, raw_hash_set_f65d_const_iterator, raw_hash_set_f65d_iterator,
};
use crate::src::wasm::value_type::{ValueType, ValueTypeBase};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMap_OpIndex_5749, ZoneAbslFlatHashMap_OpIndex_7e54, ZoneAbslFlatHashMap_OpIndex_d640,
};

// A Wrapper around a SnapshotTable, which takes care of mapping OpIndex to Key.
// It uses a ZoneAbslFlatHashMap to store this mapping, and is thus more
// appropriate for cases where not many OpIndex have a corresponding key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseOpIndexSnapshotTable_bool {
    pub base: SnapshotTable_bool,
    pub indices_to_keys_: ZoneAbslFlatHashMap_OpIndex_5749,
}

impl SparseOpIndexSnapshotTable_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashMap_OpIndex_5749::dtor(&raw mut (*this).indices_to_keys_);
        SnapshotTable_bool::dtor(this as *mut SnapshotTable_bool);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseOpIndexSnapshotTable_MapMaskAndOr {
    pub base: SnapshotTable_MapMaskAndOr,
    pub indices_to_keys_: ZoneAbslFlatHashMap_OpIndex_d640,
}

impl SparseOpIndexSnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashMap_OpIndex_d640::dtor(&raw mut (*this).indices_to_keys_);
        SnapshotTable_MapMaskAndOr::dtor(this as *mut SnapshotTable_MapMaskAndOr);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseOpIndexSnapshotTable_ValueType {
    pub base: SnapshotTable_ValueType,
    pub indices_to_keys_: ZoneAbslFlatHashMap_OpIndex_7e54,
}

impl SparseOpIndexSnapshotTable_ValueType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashMap_OpIndex_7e54::dtor(&raw mut (*this).indices_to_keys_);
        SnapshotTable_ValueType::dtor(this as *mut SnapshotTable_ValueType);
    }
}

impl SparseOpIndexSnapshotTable_bool {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        SnapshotTable_bool::ctor(this as *mut SnapshotTable_bool, zone);
        ZoneAbslFlatHashMap_OpIndex_5749::ctor(&raw mut (*this).indices_to_keys_, zone, 0);
    }
}

impl SparseOpIndexSnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        SnapshotTable_MapMaskAndOr::ctor(this as *mut SnapshotTable_MapMaskAndOr, zone);
        ZoneAbslFlatHashMap_OpIndex_d640::ctor(&raw mut (*this).indices_to_keys_, zone, 0);
    }
}

impl SparseOpIndexSnapshotTable_ValueType {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        SnapshotTable_ValueType::ctor(this as *mut SnapshotTable_ValueType, zone);
        ZoneAbslFlatHashMap_OpIndex_7e54::ctor(&raw mut (*this).indices_to_keys_, zone, 0);
    }
}

impl SparseOpIndexSnapshotTable_bool {
    #[inline]
    pub unsafe fn Get(this: *const Self, idx: OpIndex) -> bool {
        let it =
            raw_hash_set_f65d::find_OpIndex_const(&raw const (*this).indices_to_keys_.base.base.base, &raw const idx);
        if container_internal_op_eq_const_iterator_ref_const_iterator_ref_9da6b(
            &raw const it,
            &raw_hash_set_f65d::end_const(&raw const (*this).indices_to_keys_.base.base.base),
        ) {
            return false;
        }
        *SnapshotTable_bool::Get(
            this as *const SnapshotTable_bool,
            (*raw_hash_set_f65d_const_iterator::op_arrow(&raw const it)).second,
        )
    }
}

impl SparseOpIndexSnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn Get(this: *const Self, idx: OpIndex) -> MapMaskAndOr {
        let it =
            raw_hash_set_6103::find_OpIndex_const(&raw const (*this).indices_to_keys_.base.base.base, &raw const idx);
        if container_internal_op_eq_const_iterator_ref_const_iterator_ref_1f24d(
            &raw const it,
            &raw_hash_set_6103::end_const(&raw const (*this).indices_to_keys_.base.base.base),
        ) {
            return MapMaskAndOr { or_: 0, and_: u64::MAX as usize };
        }
        *SnapshotTable_MapMaskAndOr::Get(
            this as *const SnapshotTable_MapMaskAndOr,
            (*raw_hash_set_6103_const_iterator::op_arrow(&raw const it)).second,
        )
    }
}

impl SparseOpIndexSnapshotTable_ValueType {
    #[inline]
    pub unsafe fn Get(this: *const Self, idx: OpIndex) -> ValueType {
        let it =
            raw_hash_set_66dd::find_OpIndex_const(&raw const (*this).indices_to_keys_.base.base.base, &raw const idx);
        if container_internal_op_eq_const_iterator_ref_const_iterator_ref_7c8eb(
            &raw const it,
            &raw_hash_set_66dd::end_const(&raw const (*this).indices_to_keys_.base.base.base),
        ) {
            return ValueType { base: ValueTypeBase::new() };
        }
        *SnapshotTable_ValueType::Get(
            this as *const SnapshotTable_ValueType,
            (*raw_hash_set_66dd_const_iterator::op_arrow(&raw const it)).second,
        )
    }

    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, idx: OpIndex, predecessor_index: i32) -> ValueType {
        let it = raw_hash_set_66dd::find_OpIndex(&raw mut (*this).indices_to_keys_.base.base.base, &raw const idx);
        if container_internal_op_eq_iterator_ref_iterator_ref_7b4c5(
            &raw const it,
            &raw_hash_set_66dd::end(&raw mut (*this).indices_to_keys_.base.base.base),
        ) {
            return ValueType { base: ValueTypeBase::new() };
        }
        *SnapshotTable_ValueType::GetPredecessorValue(
            this as *mut SnapshotTable_ValueType,
            (*raw_hash_set_66dd_iterator::op_arrow(&raw const it)).second,
            predecessor_index,
        )
    }
}

impl SparseOpIndexSnapshotTable_bool {
    #[inline]
    pub unsafe fn Set(this: *mut Self, idx: OpIndex, new_value: bool) -> bool {
        let key = Self::GetOrCreateKey(this, idx);
        SnapshotTable_bool::Set(this as *mut SnapshotTable_bool, key, new_value)
    }
}

impl SparseOpIndexSnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn Set(this: *mut Self, idx: OpIndex, new_value: MapMaskAndOr) -> bool {
        let key = Self::GetOrCreateKey(this, idx);
        SnapshotTable_MapMaskAndOr::Set(this as *mut SnapshotTable_MapMaskAndOr, key, new_value)
    }
}

impl SparseOpIndexSnapshotTable_ValueType {
    #[inline]
    pub unsafe fn Set(this: *mut Self, idx: OpIndex, new_value: ValueType) -> bool {
        let key = Self::GetOrCreateKey(this, idx);
        SnapshotTable_ValueType::Set(this as *mut SnapshotTable_ValueType, key, new_value)
    }
}

impl SparseOpIndexSnapshotTable_bool {
    #[inline]
    pub unsafe fn HasKeyFor(this: *const Self, idx: OpIndex) -> bool {
        container_internal_op_ne_const_iterator_ref_const_iterator_ref_aee1c(
            &raw_hash_set_f65d::find_OpIndex_const(&raw const (*this).indices_to_keys_.base.base.base, &raw const idx),
            &raw_hash_set_f65d::end_const(&raw const (*this).indices_to_keys_.base.base.base),
        )
    }

    #[inline]
    pub unsafe fn TryGetKeyFor(this: *const Self, idx: OpIndex) -> optional_SnapshotTableKey_bool_NoKeyData {
        let it =
            raw_hash_set_f65d::find_OpIndex_const(&raw const (*this).indices_to_keys_.base.base.base, &raw const idx);
        if container_internal_op_ne_const_iterator_ref_const_iterator_ref_aee1c(
            &raw const it,
            &raw_hash_set_f65d::end_const(&raw const (*this).indices_to_keys_.base.base.base),
        ) {
            return optional_SnapshotTableKey_bool_NoKeyData::new_6c59(
                (*raw_hash_set_f65d_const_iterator::op_arrow(&raw const it)).second,
            );
        }
        optional_SnapshotTableKey_bool_NoKeyData::new(nullopt)
    }
}

impl SparseOpIndexSnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> raw_hash_set_6103_iterator {
        raw_hash_set_6103::begin(&raw mut (*this).indices_to_keys_.base.base.base)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_6103_iterator {
        raw_hash_set_6103::end(&raw mut (*this).indices_to_keys_.base.base.base)
    }
}

impl SparseOpIndexSnapshotTable_bool {
    #[inline]
    pub unsafe fn GetOrCreateKey(this: *mut Self, idx: OpIndex) -> SnapshotTableKey_bool_NoKeyData {
        let it = raw_hash_set_f65d::find_OpIndex(&raw mut (*this).indices_to_keys_.base.base.base, &raw const idx);
        if container_internal_op_ne_iterator_ref_iterator_ref_1bf7a(
            &raw const it,
            &raw_hash_set_f65d::end(&raw mut (*this).indices_to_keys_.base.base.base),
        ) {
            return (*raw_hash_set_f65d_iterator::op_arrow(&raw const it)).second;
        }
        let key = SnapshotTable_bool::NewKey(this as *mut SnapshotTable_bool, false);
        raw_hash_set_f65d::insert(
            &raw mut (*this).indices_to_keys_.base.base.base,
            &mut pair_OpIndex_bb46::new_OpIndex_ref_6484(idx, key),
        );
        key
    }
}

impl SparseOpIndexSnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn GetOrCreateKey(this: *mut Self, idx: OpIndex) -> SnapshotTableKey_MapMaskAndOr_NoKeyData {
        let it = raw_hash_set_6103::find_OpIndex(&raw mut (*this).indices_to_keys_.base.base.base, &raw const idx);
        if container_internal_op_ne_iterator_ref_iterator_ref_b4646(
            &raw const it,
            &raw_hash_set_6103::end(&raw mut (*this).indices_to_keys_.base.base.base),
        ) {
            return (*raw_hash_set_6103_iterator::op_arrow(&raw const it)).second;
        }
        let key = SnapshotTable_MapMaskAndOr::NewKey(
            this as *mut SnapshotTable_MapMaskAndOr,
            MapMaskAndOr { or_: 0, and_: u64::MAX as usize },
        );
        raw_hash_set_6103::insert(
            &raw mut (*this).indices_to_keys_.base.base.base,
            &mut pair_OpIndex_6a5b::new_OpIndex_ref_5d96(idx, key),
        );
        key
    }
}

impl SparseOpIndexSnapshotTable_ValueType {
    #[inline]
    pub unsafe fn GetOrCreateKey(this: *mut Self, idx: OpIndex) -> SnapshotTableKey_ValueType_NoKeyData {
        let it = raw_hash_set_66dd::find_OpIndex(&raw mut (*this).indices_to_keys_.base.base.base, &raw const idx);
        if container_internal_op_ne_iterator_ref_iterator_ref_45064(
            &raw const it,
            &raw_hash_set_66dd::end(&raw mut (*this).indices_to_keys_.base.base.base),
        ) {
            return (*raw_hash_set_66dd_iterator::op_arrow(&raw const it)).second;
        }
        let key = SnapshotTable_ValueType::NewKey(
            this as *mut SnapshotTable_ValueType,
            ValueType { base: ValueTypeBase::new() },
        );
        raw_hash_set_66dd::insert(
            &raw mut (*this).indices_to_keys_.base.base.base,
            &mut pair_OpIndex_fc65::new_OpIndex_ref_3dcd(idx, key),
        );
        key
    }
}
