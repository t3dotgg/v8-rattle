// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/layered-hash-map.h

use crate::lib::__bit::bit_ceil::bit_ceil_u32;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::vector::base_Vector_02473;
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducer;
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer_KnownCondition;
use crate::src::compiler::turboshaft::fast_hash::fast_hash_V_Word32;
use crate::src::compiler::turboshaft::index::{V, WordWithBits};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::turboshaft_LateLoadEliminationReducer_5058f;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::value_numbering_reducer::{ValueNumberingReducer_dc90, ValueNumberingReducer_eec5};
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer_4963;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducer_2ea3;

// LayeredHashMap is a hash map whose elements are groupped into layers, such
// that it's efficient to remove all of the items from the last inserted layer.
// In addition to the regular Insert/Get/Contains functions of hash maps, it
// thus provides two additional functions: StartLayer to indicate that future
// insertions are part of a new layer, and DropLastLayer to remove all of the
// items of the last layer.
//
// LayeredHashMap does not support inserting multiple values with the same key,
// and does not support updating already-inserted items in the map. If you need
// to update an existing key, you'll need to remove it (by calling DropLastLayer
// as many times as needed), and then re-insert it.
//
// The implementation uses a regular ZoneVector for the main hash table, while
// keeping a linked list of items per layer. When inserting an item in the
// LayeredHashMap, we insert it into the ZoneVector and link it to the linked
// list of the current (=latest) layer. In order to remove all of the items from
// the last layer, we iterate its linked list, and remove the items one by one
// from the ZoneVector, after which we drop the linked list alltogether.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayeredHashMap<Value> {
    pub mask_: usize,
    pub entry_count_: usize,
    pub table_: base_Vector_02473<LayeredHashMap_Entry<Value>>,
    pub depths_heads_: ZoneVector<*mut LayeredHashMap_Entry<Value>>,
    pub zone_: *mut Zone,
}

pub type turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a =
    LayeredHashMap<BranchEliminationReducer_KnownCondition<EmitProjectionReducer<ValueNumberingReducer_dc90>>>;

pub type turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f =
    LayeredHashMap<BranchEliminationReducer_KnownCondition<EmitProjectionReducer<ValueNumberingReducer_eec5>>>;

pub type turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e = LayeredHashMap<
    BranchEliminationReducer_KnownCondition<turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>>,
>;

#[cfg(feature = "unittests")]
pub type turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616 =
    LayeredHashMap<BranchEliminationReducer_KnownCondition<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayeredHashMap_Entry<Value> {
    pub hash: usize,
    pub key: V<WordWithBits<32>>,
    pub value: Value,
    pub depth_neighboring_entry: *mut LayeredHashMap_Entry<Value>,
}

impl<T: Copy> LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            hash: 0,
            key: V::<WordWithBits<32>>::new(),
            value: BranchEliminationReducer_KnownCondition::<T>::new(),
            depth_neighboring_entry: std::ptr::null_mut::<Self>(),
        }
    }
}

pub type turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7 =
    LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<EmitProjectionReducer<ValueNumberingReducer_dc90>>>;

pub type turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1 =
    LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<EmitProjectionReducer<ValueNumberingReducer_eec5>>>;

pub type turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924 = LayeredHashMap_Entry<
    BranchEliminationReducer_KnownCondition<turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>>,
>;

#[cfg(feature = "unittests")]
pub type turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8 = LayeredHashMap_Entry<
    BranchEliminationReducer_KnownCondition<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>,
>;

impl<T: Copy> LayeredHashMap<BranchEliminationReducer_KnownCondition<T>> {
    #[inline]
    pub unsafe fn NextEntryIndex(this: *mut Self, index: usize) -> usize { index.wrapping_add(1) & (*this).mask_ }

    #[inline]
    pub unsafe fn ComputeHash(this: *mut Self, key: V<WordWithBits<32>>) -> usize {
        let hash = rt::zeroed!(fast_hash_V_Word32).call_V_Word32_ref(key);
        if hash == 0 { 1 } else { hash }
    }

    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, mut initial_capacity: u32) {
        (*this).entry_count_ = 0;
        (*this).table_ = base_Vector_02473::<LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>>::new();
        (*this).depths_heads_ =
            ZoneVector::<*mut LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>>::new(zone);
        (*this).zone_ = zone;
        // Setting the minimal capacity to 16
        initial_capacity = initial_capacity.max(16);
        // {initial_capacity} should be a power of 2, so that we can compute offset
        // in {table_} with a mask rather than a modulo.
        initial_capacity = bit_ceil_u32(initial_capacity);
        (*this).mask_ = initial_capacity.wrapping_sub(1) as usize;
        // Allocating the table_
        (*this).table_ = Zone::internal_NewVector_usize_133_108ab::<T>((*this).zone_, initial_capacity as usize);
    }

    pub unsafe fn StartLayer(this: *mut Self) {
        ZoneVector::<*mut LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>>::internal_push_back_T_ed28d(
            &raw mut (*this).depths_heads_,
            &mut std::ptr::null_mut::<LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>>(),
        );
    }

    pub unsafe fn DropLastLayer(this: *mut Self) {
        let mut entry = *ZoneVector::<*mut LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>>::back(
            &raw mut (*this).depths_heads_,
        );
        while !entry.is_null() {
            (*this).entry_count_ = (*this).entry_count_.wrapping_sub(1);
            let next = (*entry).depth_neighboring_entry;
            *entry = LayeredHashMap_Entry::<BranchEliminationReducer_KnownCondition<T>>::new();
            entry = next;
        }
        ZoneVector::<*mut LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>>::internal_pop_back_25ff7(
            &raw mut (*this).depths_heads_,
        );
    }

    pub unsafe fn FindEntryForKey(
        this: *mut Self,
        key: V<WordWithBits<32>>,
        hash: usize,
    ) -> *mut LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>> {
        let mut i = hash & (*this).mask_;
        loop {
            if (*(*this).table_.op_index(i)).hash == 0 {
                return (*this).table_.op_index(i);
            }
            if (*(*this).table_.op_index(i)).hash == hash && (*(*this).table_.op_index(i)).key.base.op_eq(key.base) {
                return (*this).table_.op_index(i);
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    pub unsafe fn InsertNewKey(
        this: *mut Self,
        key: V<WordWithBits<32>>,
        value: BranchEliminationReducer_KnownCondition<T>,
    ) {
        Self::ResizeIfNeeded(this);
        let hash = Self::ComputeHash(this, key);
        let destination = Self::FindEntryForKey(this, key, hash);
        *destination = LayeredHashMap_Entry::<BranchEliminationReducer_KnownCondition<T>> {
            hash,
            key,
            value,
            depth_neighboring_entry:
                *ZoneVector::<*mut LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>>::back(
                    &raw mut (*this).depths_heads_,
                ),
        };
        *ZoneVector::<*mut LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>>::back(
            &raw mut (*this).depths_heads_,
        ) = destination;
        (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
    }

    pub unsafe fn Get(
        this: *mut Self,
        key: V<WordWithBits<32>>,
    ) -> __Cr_optional_15d95<BranchEliminationReducer_KnownCondition<T>> {
        let destination = Self::FindEntryForKey(this, key, Self::ComputeHash(this, key));
        if (*destination).hash == 0 {
            return __Cr_optional_15d95::<BranchEliminationReducer_KnownCondition<T>>::__Cr_new_nullopt_t_7c9c5(
                nullopt,
            );
        }
        __Cr_optional_15d95::<BranchEliminationReducer_KnownCondition<T>>::__Cr_new_T_389_124fd((*destination).value)
    }

    pub unsafe fn Contains(this: *mut Self, key: V<WordWithBits<32>>) -> bool {
        Self::Get(this, key).base.base.base.base.base.__Cr_has_value_const_bef97()
    }

    pub unsafe fn ResizeIfNeeded(this: *mut Self) {
        if (*this).table_.size() as f64 * kNeedResizePercentage > (*this).entry_count_ as f64 {
            return;
        }
        let _cmp = CmpLEImpl_usize_usize((*this).table_.size(), usize::MAX / kGrowthFactor as usize);
        rt::check!(_cmp, V8_Fatal, c"table_.size() <= std::numeric_limits<size_t>::max() / kGrowthFactor");
        (*this).table_ = Zone::internal_NewVector_usize_133_108ab::<T>(
            (*this).zone_,
            (*this).table_.size().wrapping_mul(kGrowthFactor as usize),
        );
        (*this).mask_ = (*this).table_.size().wrapping_sub(1);
        let mut depth_idx: usize = 0;
        while depth_idx
            < ZoneVector::<*mut LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>>::size(
                &raw const (*this).depths_heads_,
            )
        {
            // It's important to fill the new hash by inserting data in increasing
            // depth order, in order to avoid holes when later calling DropLastLayer.
            // Consider for instance:
            //
            //  ---+------+------+------+----
            //     |  a1  |  a2  |  a3  |
            //  ---+------+------+------+----
            //
            // Where a1, a2 and a3 have the same hash. By construction, we know that
            // depth(a1) <= depth(a2) <= depth(a3). If, when re-hashing, we were to
            // insert them in another order, say:
            //
            //  ---+------+------+------+----
            //     |  a3  |  a1  |  a2  |
            //  ---+------+------+------+----
            //
            // Then, when we'll call DropLastLayer to remove entries from a3's depth,
            // we'll get this:
            //
            //  ---+------+------+------+----
            //     | null |  a1  |  a2  |
            //  ---+------+------+------+----
            //
            // And, when looking if a1 is in the hash, we'd find a "null" where we
            // expect it, and assume that it's not present. If, instead, we always
            // conserve the increasing depth order, then when removing a3, we'd get:
            //
            //  ---+------+------+------+----
            //     |  a1  |  a2  | null |
            //  ---+------+------+------+----
            //
            // Where we can still find a1 and a2.
            let mut entry =
                *ZoneVector::<*mut LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>>::op_index(
                    &raw mut (*this).depths_heads_,
                    depth_idx,
                );
            *ZoneVector::<*mut LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>>::op_index(
                &raw mut (*this).depths_heads_,
                depth_idx,
            ) = std::ptr::null_mut::<LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>>();
            while !entry.is_null() {
                let new_entry_loc = Self::FindEntryForKey(this, (*entry).key, (*entry).hash);
                *new_entry_loc = *entry;
                let next_entry = (*entry).depth_neighboring_entry;
                (*new_entry_loc).depth_neighboring_entry = *ZoneVector::<
                    *mut LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>,
                >::op_index(
                    &raw mut (*this).depths_heads_, depth_idx
                );
                *ZoneVector::<*mut LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>>::op_index(
                    &raw mut (*this).depths_heads_,
                    depth_idx,
                ) = new_entry_loc;
                entry = next_entry;
            }
            depth_idx = depth_idx.wrapping_add(1);
        }
    }
}

pub const kNeedResizePercentage: f64 = 0.75;

pub const kGrowthFactor: i32 = 2;
