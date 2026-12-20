// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/layered-hash-map.h

use crate::lib::bit::bit_ceil;
use crate::lib::optional::{NULLOPT, optional};
use crate::src::base::logging::check_le;
use crate::src::base::vector::Vector;
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducer;
use crate::src::compiler::turboshaft::branch_elimination_reducer::KnownCondition;
use crate::src::compiler::turboshaft::fast_hash::FastHashWord32;
use crate::src::compiler::turboshaft::index::{V, WordWithBits};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer_2;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer,
};
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer;

// LayeredHashMap is a hash map whose elements are groupped into layers, such
// that it's efficient to remove all of the items from the last inserted layer.
// In addition to the regular Insert/Get/Contains functions of hash maps, it
// thus provides two additional functions: start_layer to indicate that future
// insertions are part of a new layer, and drop_last_layer to remove all of the
// items of the last layer.
//
// LayeredHashMap does not support inserting multiple values with the same key,
// and does not support updating already-inserted items in the map. If you need
// to update an existing key, you'll need to remove it (by calling drop_last_layer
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
    pub mask: usize,
    pub entry_count: usize,
    pub table: Vector<LayeredHashMapEntry<Value>>,
    pub depths_heads: ZoneVector<*mut LayeredHashMapEntry<Value>>,
    pub zone: *mut Zone,
}

pub type LayeredHashMap_2 = LayeredHashMap<
    KnownCondition<EmitProjectionReducer<ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer>>,
>;

pub type LayeredHashMap_3 = LayeredHashMap<
    KnownCondition<EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer>>,
>;

pub type LayeredHashMap_4 = LayeredHashMap<KnownCondition<LateLoadEliminationReducer_2<WasmCodeCoverageReducer>>>;

#[cfg(feature = "unittests")]
pub type LayeredHashMap_5 = LayeredHashMap<
    KnownCondition<MachineOptimizationReducer<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayeredHashMapEntry<Value> {
    pub hash: usize,
    pub key: V<WordWithBits<32>>,
    pub value: Value,
    pub depth_neighboring_entry: *mut LayeredHashMapEntry<Value>,
}

impl<T: Copy> LayeredHashMapEntry<KnownCondition<T>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            hash: 0,
            key: V::<WordWithBits<32>>::new(),
            value: KnownCondition::<T>::new(),
            depth_neighboring_entry: std::ptr::null_mut::<Self>(),
        }
    }
}

impl<T: Copy> LayeredHashMap<KnownCondition<T>> {
    #[inline]
    pub unsafe fn next_entry_index(this: *mut Self, index: usize) -> usize { index.wrapping_add(1) & (*this).mask }

    #[inline]
    pub unsafe fn compute_hash(this: *mut Self, key: V<WordWithBits<32>>) -> usize {
        let hash = rt::zeroed!(FastHashWord32).call_word32(key);
        if hash == 0 { 1 } else { hash }
    }

    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, mut initial_capacity: u32) {
        (*this).entry_count = 0;
        (*this).table = Vector::<LayeredHashMapEntry<KnownCondition<T>>>::new();
        (*this).depths_heads = ZoneVector::<*mut LayeredHashMapEntry<KnownCondition<T>>>::new(zone);
        (*this).zone = zone;
        // Setting the minimal capacity to 16
        initial_capacity = initial_capacity.max(16);
        // {initial_capacity} should be a power of 2, so that we can compute offset
        // in {table} with a mask rather than a modulo.
        initial_capacity = bit_ceil::<u32>(initial_capacity);
        (*this).mask = initial_capacity.wrapping_sub(1) as usize;
        // Allocating the table
        (*this).table =
            Zone::new_vector::<LayeredHashMapEntry<KnownCondition<T>>>((*this).zone, initial_capacity as usize);
    }

    pub unsafe fn start_layer(this: *mut Self) {
        ZoneVector::<*mut LayeredHashMapEntry<KnownCondition<T>>>::push_back_move(
            &raw mut (*this).depths_heads,
            &mut std::ptr::null_mut::<LayeredHashMapEntry<KnownCondition<T>>>(),
        );
    }

    pub unsafe fn drop_last_layer(this: *mut Self) {
        let mut entry = *ZoneVector::<*mut LayeredHashMapEntry<KnownCondition<T>>>::back(&raw mut (*this).depths_heads);
        while !entry.is_null() {
            (*this).entry_count = (*this).entry_count.wrapping_sub(1);
            let next = (*entry).depth_neighboring_entry;
            *entry = LayeredHashMapEntry::<KnownCondition<T>>::new();
            entry = next;
        }
        ZoneVector::<*mut LayeredHashMapEntry<KnownCondition<T>>>::pop_back(&raw mut (*this).depths_heads);
    }

    pub unsafe fn find_entry_for_key(
        this: *mut Self,
        key: V<WordWithBits<32>>,
        hash: usize,
    ) -> *mut LayeredHashMapEntry<KnownCondition<T>> {
        let mut i = hash & (*this).mask;
        loop {
            if (*(*this).table.index(i)).hash == 0 {
                return (*this).table.index(i);
            }
            if (*(*this).table.index(i)).hash == hash && (*(*this).table.index(i)).key.base.eq(key.base) {
                return (*this).table.index(i);
            }
            i = Self::next_entry_index(this, i);
        }
    }

    pub unsafe fn insert_new_key(this: *mut Self, key: V<WordWithBits<32>>, value: KnownCondition<T>) {
        Self::resize_if_needed(this);
        let hash = Self::compute_hash(this, key);
        let destination = Self::find_entry_for_key(this, key, hash);
        *destination = LayeredHashMapEntry::<KnownCondition<T>> {
            hash,
            key,
            value,
            depth_neighboring_entry: *ZoneVector::<*mut LayeredHashMapEntry<KnownCondition<T>>>::back(
                &raw mut (*this).depths_heads,
            ),
        };
        *ZoneVector::<*mut LayeredHashMapEntry<KnownCondition<T>>>::back(&raw mut (*this).depths_heads) = destination;
        (*this).entry_count = (*this).entry_count.wrapping_add(1);
    }

    pub unsafe fn get(this: *mut Self, key: V<WordWithBits<32>>) -> optional<KnownCondition<T>> {
        let destination = Self::find_entry_for_key(this, key, Self::compute_hash(this, key));
        if (*destination).hash == 0 {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v_ref((*destination).value)
    }

    pub unsafe fn contains(this: *mut Self, key: V<WordWithBits<32>>) -> bool {
        Self::get(this, key).base.base.base.base.base.has_value()
    }

    pub unsafe fn resize_if_needed(this: *mut Self) {
        if (*this).table.size() as f64 * NEED_RESIZE_PERCENTAGE > (*this).entry_count as f64 {
            return;
        }
        check_le!(
            (*this).table.size(),
            usize::MAX / GROWTH_FACTOR as usize,
            c"table_.size() <= std::numeric_limits<size_t>::max() / kGrowthFactor"
        );
        (*this).table = Zone::new_vector::<LayeredHashMapEntry<KnownCondition<T>>>(
            (*this).zone,
            (*this).table.size().wrapping_mul(GROWTH_FACTOR as usize),
        );
        (*this).mask = (*this).table.size().wrapping_sub(1);
        let mut depth_idx: usize = 0;
        while depth_idx
            < ZoneVector::<*mut LayeredHashMapEntry<KnownCondition<T>>>::size(&raw const (*this).depths_heads)
        {
            // It's important to fill the new hash by inserting data in increasing
            // depth order, in order to avoid holes when later calling drop_last_layer.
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
            // Then, when we'll call drop_last_layer to remove entries from a3's depth,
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
            let mut entry = *ZoneVector::<*mut LayeredHashMapEntry<KnownCondition<T>>>::index(
                &raw mut (*this).depths_heads,
                depth_idx,
            );
            *ZoneVector::<*mut LayeredHashMapEntry<KnownCondition<T>>>::index(
                &raw mut (*this).depths_heads,
                depth_idx,
            ) = std::ptr::null_mut::<LayeredHashMapEntry<KnownCondition<T>>>();
            while !entry.is_null() {
                let new_entry_loc = Self::find_entry_for_key(this, (*entry).key, (*entry).hash);
                *new_entry_loc = *entry;
                let next_entry = (*entry).depth_neighboring_entry;
                (*new_entry_loc).depth_neighboring_entry =
                    *ZoneVector::<*mut LayeredHashMapEntry<KnownCondition<T>>>::index(
                        &raw mut (*this).depths_heads,
                        depth_idx,
                    );
                *ZoneVector::<*mut LayeredHashMapEntry<KnownCondition<T>>>::index(
                    &raw mut (*this).depths_heads,
                    depth_idx,
                ) = new_entry_loc;
                entry = next_entry;
            }
            depth_idx += 1;
        }
    }
}

pub const NEED_RESIZE_PERCENTAGE: f64 = 0.75;

pub const GROWTH_FACTOR: i32 = 2;

pub trait New: Sized {
    unsafe fn new() -> Self;
}

pub type LayeredHashMapEntry_2 = LayeredHashMapEntry<
    KnownCondition<EmitProjectionReducer<ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer>>,
>;

pub type LayeredHashMapEntry_3 = LayeredHashMapEntry<
    KnownCondition<EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer>>,
>;

pub type LayeredHashMapEntry_4 =
    LayeredHashMapEntry<KnownCondition<LateLoadEliminationReducer_2<WasmCodeCoverageReducer>>>;

#[cfg(feature = "unittests")]
pub type LayeredHashMapEntry_5 = LayeredHashMapEntry<
    KnownCondition<MachineOptimizationReducer<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>>,
>;

impl<T: Copy> New for LayeredHashMapEntry<KnownCondition<T>> {
    #[inline(always)]
    unsafe fn new() -> Self { LayeredHashMapEntry::<KnownCondition<T>>::new() }
}
