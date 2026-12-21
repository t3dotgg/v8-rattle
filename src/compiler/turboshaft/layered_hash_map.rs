// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/layered-hash-map.h

use crate::lib::bit::bit_ceil;
use crate::lib::memory::New;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::src::base::logging::check_le;
use crate::src::base::vector::Vector;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::KnownCondition;
use crate::src::compiler::turboshaft::fast_hash::fast_hash;
use crate::src::compiler::turboshaft::index::{V, Word32};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;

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
    pub depths_heads: ZoneVector<Ptr<LayeredHashMapEntry<Value>>>,
    pub zone: Ptr<Zone>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayeredHashMapEntry<Value> {
    pub hash: usize,
    pub key: V<Word32>,
    pub value: Value,
    pub depth_neighboring_entry: Ptr<LayeredHashMapEntry<Value>>,
}

impl<T: Copy> LayeredHashMapEntry<KnownCondition<T>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { hash: 0, key: V::new(), value: KnownCondition::new(), depth_neighboring_entry: Ptr::null() }
    }
}

impl<T: Copy> LayeredHashMap<KnownCondition<T>> {
    #[inline]
    pub unsafe fn next_entry_index(&self, index: usize) -> usize { index.wrapping_add(1) & self.mask }

    #[inline]
    pub unsafe fn compute_hash(&self, key: V<Word32>) -> usize {
        let hash = rt::zeroed!(fast_hash<V<Word32>>).call_word32(key);
        if hash == 0 { 1 } else { hash }
    }

    pub unsafe fn construct(&self, zone: Ptr<Zone>, mut initial_capacity: u32) {
        self.m().entry_count = 0;
        self.m().table = Vector::<LayeredHashMapEntry<KnownCondition<T>>>::new();
        self.m().depths_heads = ZoneVector::<Ptr<LayeredHashMapEntry<KnownCondition<T>>>>::new(zone);
        self.m().zone = zone;
        // Setting the minimal capacity to 16
        initial_capacity = initial_capacity.max(16);
        // {initial_capacity} should be a power of 2, so that we can compute offset
        // in {table} with a mask rather than a modulo.
        initial_capacity = bit_ceil(initial_capacity);
        self.m().mask = initial_capacity.wrapping_sub(1) as usize;
        // Allocating the table
        self.m().table = self.zone.new_vector::<LayeredHashMapEntry<KnownCondition<T>>>(initial_capacity as usize);
    }

    pub unsafe fn start_layer(&self) { self.depths_heads.push_back(Ptr::to(&mut Ptr::null())); }

    pub unsafe fn drop_last_layer(&self) {
        // DCHECK_GT(depths_heads.size(), 0);
        let mut entry = *self.depths_heads.back_mut();
        while !entry.is_null() {
            self.m().entry_count = self.entry_count.wrapping_sub(1);
            let next = entry.depth_neighboring_entry;
            *entry.m() = LayeredHashMapEntry::new();
            entry = next;
        }
        self.depths_heads.pop_back();
    }

    pub unsafe fn find_entry_for_key(
        &self,
        key: V<Word32>,
        hash: usize,
    ) -> Ptr<LayeredHashMapEntry<KnownCondition<T>>> {
        let mut i = hash & self.mask;
        loop {
            if self.table.index(i).hash == 0 {
                return self.table.index(i);
            }
            if self.table.index(i).hash == hash && self.table.index(i).key.eq(key.base) {
                return self.table.index(i);
            }
            i = self.next_entry_index(i);
        }
    }

    pub unsafe fn insert_new_key(&self, key: V<Word32>, value: KnownCondition<T>)
    where
        Self: HasNeedResizePercentage,
    {
        self.resize_if_needed();
        let hash = self.compute_hash(key);
        let destination = self.find_entry_for_key(key, hash);
        // DCHECK_EQ(destination->hash, 0);
        *destination.m() = LayeredHashMapEntry::<KnownCondition<T>> {
            hash,
            key,
            value,
            depth_neighboring_entry: *self.depths_heads.back_mut(),
        };
        *self.depths_heads.back_mut().m() = destination;
        self.m().entry_count = self.entry_count.wrapping_add(1);
    }

    pub unsafe fn get(&self, key: V<Word32>) -> optional_3<KnownCondition<T>> {
        let destination = self.find_entry_for_key(key, self.compute_hash(key));
        if destination.hash == 0 {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        optional_3::from_value_2(destination.value)
    }

    pub unsafe fn contains(&self, key: V<Word32>) -> bool { self.get(key).base.has_value() }

    pub unsafe fn resize_if_needed(&self)
    where
        Self: HasNeedResizePercentage,
    {
        if self.table.size() as f64 * <Self as HasNeedResizePercentage>::value() > self.entry_count as f64 {
            return;
        }
        check_le!(
            self.table.size(),
            usize::MAX / GROWTH_FACTOR as usize,
            c"table_.size() <= std::numeric_limits<size_t>::max() / kGrowthFactor"
        );
        self.m().table = self.zone.new_vector::<LayeredHashMapEntry<KnownCondition<T>>>(
            self.table.size().wrapping_mul(GROWTH_FACTOR as usize),
        );
        self.m().mask = self.table.size().wrapping_sub(1);
        // DCHECK_EQ(base::bits::count_population(mask), sizeof(mask) * 8 - base::bits::count_leading_zeros(mask));
        let mut depth_idx: usize = 0;
        while depth_idx < self.depths_heads.size() {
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
            let mut entry = *self.depths_heads.index_mut(depth_idx);
            *self.depths_heads.index_mut(depth_idx).m() = Ptr::null();
            while !entry.is_null() {
                let new_entry_loc = self.find_entry_for_key(entry.key, entry.hash);
                *new_entry_loc.m() = *entry;
                let next_entry = entry.depth_neighboring_entry;
                new_entry_loc.m().depth_neighboring_entry = *self.depths_heads.index_mut(depth_idx);
                *self.depths_heads.index_mut(depth_idx).m() = new_entry_loc;
                entry = next_entry;
            }
            depth_idx += 1;
        }
    }
}

pub const NEED_RESIZE_PERCENTAGE: f64 = 0.75;

pub const GROWTH_FACTOR: i32 = 2;

impl<T: Copy> New for LayeredHashMapEntry<KnownCondition<T>> {
    #[inline(always)]
    unsafe fn new() -> Self { LayeredHashMapEntry::<KnownCondition<T>>::new() }
}

#[cfg(feature = "unittests")]
rt::forward!(LayeredHashMap<KnownCondition<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>> as HasNeedResizePercentage: value() -> f64 = const NEED_RESIZE_PERCENTAGE);
rt::forward!(LayeredHashMap<KnownCondition<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>> as HasNeedResizePercentage: value() -> f64 = const NEED_RESIZE_PERCENTAGE);
rt::forward!(LayeredHashMap<KnownCondition<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>> as HasNeedResizePercentage: value() -> f64 = const NEED_RESIZE_PERCENTAGE);
rt::forward!(LayeredHashMap<KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>> as HasNeedResizePercentage: value() -> f64 = const NEED_RESIZE_PERCENTAGE);
#[cfg(feature = "unittests")]
rt::forward!(LayeredHashMap<KnownCondition<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>>> as HasNeedResizePercentage: value() -> f64 = const NEED_RESIZE_PERCENTAGE);

pub trait HasNeedResizePercentage: Sized {
    unsafe fn value() -> f64;
}
