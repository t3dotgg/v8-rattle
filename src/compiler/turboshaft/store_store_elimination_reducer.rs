// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/store-store-elimination-reducer-inl.h

use crate::lib::algorithm::max_element;
use crate::lib::functional::{equal_to, less};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{LazySynthThreeWayComparatorUsizeOpIndexVoid, MapUsizeOpIndex, MapValueCompareUsizeVoidOpIndex};
use crate::lib::optional::optional;
use crate::lib::set::SetOpIndexZoneAllocator;
use crate::lib::utility::pair;
use crate::src::base::intrusive_set::{IntrusiveSet, IntrusiveSetIndex, IntrusiveSetIterator};
use crate::src::base::iterator::iterator_range;
use crate::src::base::macros::make_uint64;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::template_meta_programming::list::List1WasmJSLoweringReducer;
use crate::src::base::vector::{ConstVector, vector_of, vector_of_initializer_list};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerMaglevAssertTypesReducer, AssemblerOpInterfaceMaglevAssertTypesReducer, GraphEmitter,
    InputGraph, StackBottom,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy, PhaseZone};
use crate::src::compiler::turboshaft::copying_phase::{Analyze, GraphVisitor};
use crate::src::compiler::turboshaft::graph::{Block, Graph, OpIndexIterator};
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::operations::{
    ConstantOp, ConstantOpKind, LoadOp, LoadOpKind, OPERATION_T_OPCODE, Opcode, Operation, StoreOp,
    should_skip_operation, successor_blocks,
};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::sidetable::{GrowingBlockSidetable, GrowingSidetableSnapshotTableSnapshot_2};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable, OnValueChange, SnapshotTableKeyStoreObservability, SnapshotTableSnapshot,
    SnapshotTableStoreObservability,
};
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{ReduceInputGraphStore_2, UniformReducerAdapter};
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::wasm_js_lowering_reducer::WasmJSLoweringReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::heap_object::HeapObject;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMapStoreObservability, ZoneIntrusiveSet, ZoneMap, ZoneSetOpIndex, ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorOpIndexPair, RawHashSetStoreObservability, ne_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StoreObservability {
    Unobservable = 0,
    GCObservable = 1,
    Observable = 2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeRedundantStoresKeyData {
    pub base: OpIndex,
    pub offset: i32,
    pub size: u8,
    pub active_keys_index: IntrusiveSetIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeRedundantStoresTable {
    pub base: ChangeTrackingSnapshotTable<MaybeRedundantStoresTable, StoreObservability, MaybeRedundantStoresKeyData>,
    pub graph: *const Graph,
    pub block_to_snapshot_mapping:
        GrowingBlockSidetable<optional<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>>,
    pub key_mapping: ZoneAbslFlatHashMapStoreObservability,
    /// In `active_keys`, we track the keys of all stores that arge gc-observable
    /// or unobservable. Keys that are mapped to the default value (observable) are
    /// removed from the `active_keys`.
    pub active_keys: ZoneIntrusiveSet<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>,
    pub current_block: *const Block,
    /// {successor_snapshots} and {temp_key_vector} are used as temporary vectors
    /// inside functions. We store them as members to avoid reallocation.
    pub successor_snapshots: ZoneVector<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>,
}

impl MaybeRedundantStoresTable {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneAbslFlatHashMapStoreObservability::destroy(&raw mut (*this).key_mapping);
        ChangeTrackingSnapshotTable::<Self, StoreObservability, MaybeRedundantStoresKeyData>::destroy::<12, 12>(
            this as *mut ChangeTrackingSnapshotTable<Self, StoreObservability, MaybeRedundantStoresKeyData>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetActiveKeysIndex {
    pub _empty: u8,
}

impl GetActiveKeysIndex {
    #[inline]
    pub unsafe fn call(self, mut key: SnapshotTableKeyStoreObservability) -> *mut IntrusiveSetIndex {
        &raw mut (*SnapshotTableKeyStoreObservability::data(&raw mut key)).active_keys_index
    }
}

impl MaybeRedundantStoresTable {
    #[inline]
    pub unsafe fn construct(this: *mut Self, graph: *const Graph, zone: *mut Zone) {
        ChangeTrackingSnapshotTable::<Self, StoreObservability, MaybeRedundantStoresKeyData>::construct(
            this as *mut ChangeTrackingSnapshotTable<Self, StoreObservability, MaybeRedundantStoresKeyData>,
            zone,
        );
        (*this).graph = graph;
        (*this).block_to_snapshot_mapping = GrowingBlockSidetable::<
            optional<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>,
        >::new(zone);
        ZoneAbslFlatHashMapStoreObservability::construct(&raw mut (*this).key_mapping, zone, 0);
        ZoneIntrusiveSet::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::construct(
            &raw mut (*this).active_keys,
            zone,
            GetActiveKeysIndex { _empty: 0 },
        );
        (*this).current_block = std::ptr::null::<Block>();
        (*this).successor_snapshots =
            ZoneVector::<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>::new(zone);
    }

    #[inline]
    pub unsafe fn on_value_change(
        this: *mut Self,
        key: SnapshotTableKeyStoreObservability,
        old_value: StoreObservability,
        new_value: StoreObservability,
    ) {
        if matches!(new_value, StoreObservability::Observable) {
            IntrusiveSet::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::remove(
                &raw mut (*this).active_keys.base,
                key,
            );
        } else if matches!(old_value, StoreObservability::Observable) {
            IntrusiveSet::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::add(
                &raw mut (*this).active_keys.base,
                key,
            );
        }
    }

    #[inline]
    pub unsafe fn begin_block(this: *mut Self, block: *const Block) {
        // Seal the current block first.
        if !SnapshotTableStoreObservability::is_sealed(this as *mut SnapshotTableStoreObservability) {
            // If we bind a new block while the previous one is still unsealed, we
            // finalize it.
            Self::seal(this, std::ptr::null_mut::<bool>());
        }
        // Collect the snapshots of all successors.
        {
            let mut successors = rt::room!(SmallVector<*mut Block, 4>);
            successor_blocks(&raw mut successors, Block::last_operation(block, (*this).graph));
            let _successors = rt::guard(&raw mut successors);
            ZoneVector::<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>::clear(
                &raw mut (*this).successor_snapshots,
            );
            for at_1 in rt::each(
                <SmallVector<*mut Block, 4>>::begin_mut(&raw mut successors),
                <SmallVector<*mut Block, 4>>::end_mut(&raw mut successors),
            ) {
                let successor = *at_1 as *const Block;
                let mut successor_snapshot = *GrowingSidetableSnapshotTableSnapshot_2::index(
                    &raw mut (*this).block_to_snapshot_mapping.base,
                    Block::index(successor),
                );
                // When we visit the loop for the first time, the loop header hasn't
                // been visited yet, so we ignore it.
                if !successor_snapshot.base.base.base.base.base.has_value() {
                    continue;
                }
                ZoneVector::<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>::push_back_copy(
                    &raw mut (*this).successor_snapshots,
                    optional::<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>::deref_mut(
                        &raw mut successor_snapshot,
                    ),
                );
            }
        }
        // Start a new snapshot for this block by merging information from
        // successors.
        ChangeTrackingSnapshotTable::<Self, StoreObservability, MaybeRedundantStoresKeyData>::start_new_snapshot_with_merge_fun(this as *mut ChangeTrackingSnapshotTable<Self, StoreObservability, MaybeRedundantStoresKeyData>, vector_of::<ZoneVector<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>, SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>(&raw mut (*this).successor_snapshots).to_snapshot_table_snapshot_vector(), |key: SnapshotTableKeyStoreObservability, successors: ConstVector<StoreObservability>| -> StoreObservability {
            let new_observability = *max_element::<*const StoreObservability>(successors.begin(), successors.end());
            new_observability
        });
        (*this).current_block = block;
    }

    #[inline]
    pub unsafe fn get_observability(this: *mut Self, base: OpIndex, offset: i32, size: u8) -> StoreObservability {
        let mut key = Self::map_to_key(this, base, offset, size);
        if (*SnapshotTableKeyStoreObservability::data(&raw mut key)).size < size {
            return StoreObservability::Observable;
        }
        *SnapshotTableStoreObservability::get(this as *const SnapshotTableStoreObservability, key)
    }

    #[inline]
    pub unsafe fn mark_store_as_unobservable(this: *mut Self, base: OpIndex, offset: i32, size: u8) {
        // We can only shadow stores to the exact same `base`+`offset` and keep
        // everything else because they might or might not alias.
        let mut key = Self::map_to_key(this, base, offset, size);
        // If the `size` we want to mark unobservable here is less than the size we
        // have seen for this key before, we do not overwrite the entire field, so
        // preceeding stores are not (fully) unobservable.
        if size < (*SnapshotTableKeyStoreObservability::data(&raw mut key)).size {
            return;
        }
        ChangeTrackingSnapshotTable::<Self, StoreObservability, MaybeRedundantStoresKeyData>::set(
            this as *mut ChangeTrackingSnapshotTable<Self, StoreObservability, MaybeRedundantStoresKeyData>,
            key,
            StoreObservability::Unobservable,
        );
    }

    #[inline]
    pub unsafe fn mark_potentially_aliasing_stores_as_observable(this: *mut Self, base: OpIndex, offset: i32) {
        // For now, we consider all stores to the same offset as potentially
        // aliasing. We might improve this to eliminate more precisely, if we have
        // some sort of aliasing information.
        let mut begin = IntrusiveSet::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::begin(
            &raw const (*this).active_keys.base,
        );
        let end = IntrusiveSet::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::end(
            &raw const (*this).active_keys.base,
        );
        while IntrusiveSetIterator::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::ne(&raw const begin, end)
        {
            let mut key =
                IntrusiveSetIterator::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::deref(&raw mut begin);
            if (*SnapshotTableKeyStoreObservability::data(&raw mut key)).offset == offset {
                ChangeTrackingSnapshotTable::<Self, StoreObservability, MaybeRedundantStoresKeyData>::set(
                    this as *mut ChangeTrackingSnapshotTable<Self, StoreObservability, MaybeRedundantStoresKeyData>,
                    key,
                    StoreObservability::Observable,
                );
            }
            IntrusiveSetIterator::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn mark_all_stores_as_observable(this: *mut Self) {
        let mut begin = IntrusiveSet::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::begin(
            &raw const (*this).active_keys.base,
        );
        let end = IntrusiveSet::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::end(
            &raw const (*this).active_keys.base,
        );
        while IntrusiveSetIterator::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::ne(&raw const begin, end)
        {
            let key =
                IntrusiveSetIterator::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::deref(&raw mut begin);
            ChangeTrackingSnapshotTable::<Self, StoreObservability, MaybeRedundantStoresKeyData>::set(
                this as *mut ChangeTrackingSnapshotTable<Self, StoreObservability, MaybeRedundantStoresKeyData>,
                key,
                StoreObservability::Observable,
            );
            IntrusiveSetIterator::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn invalidate_bases_in_range(this: *mut Self, start: BlockIndex, end: BlockIndex) {
        let mut begin = IntrusiveSet::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::begin(
            &raw const (*this).active_keys.base,
        );
        let end_2 = IntrusiveSet::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::end(
            &raw const (*this).active_keys.base,
        );
        while IntrusiveSetIterator::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::ne(
            &raw const begin,
            end_2,
        ) {
            let mut key =
                IntrusiveSetIterator::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::deref(&raw mut begin);
            let base_block =
                Graph::block_of((*this).graph, (*SnapshotTableKeyStoreObservability::data(&raw mut key)).base);
            if base_block.ge(start) && base_block.le(end) {
                ChangeTrackingSnapshotTable::<Self, StoreObservability, MaybeRedundantStoresKeyData>::set(
                    this as *mut ChangeTrackingSnapshotTable<Self, StoreObservability, MaybeRedundantStoresKeyData>,
                    key,
                    StoreObservability::Observable,
                );
            }
            IntrusiveSetIterator::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn mark_all_stores_as_gc_observable(this: *mut Self) {
        let mut begin = IntrusiveSet::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::begin(
            &raw const (*this).active_keys.base,
        );
        let end = IntrusiveSet::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::end(
            &raw const (*this).active_keys.base,
        );
        while IntrusiveSetIterator::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::ne(&raw const begin, end)
        {
            let key =
                IntrusiveSetIterator::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::deref(&raw mut begin);
            let current = *SnapshotTableStoreObservability::get(this as *const SnapshotTableStoreObservability, key);
            if matches!(current, StoreObservability::Unobservable) {
                ChangeTrackingSnapshotTable::<Self, StoreObservability, MaybeRedundantStoresKeyData>::set(
                    this as *mut ChangeTrackingSnapshotTable<Self, StoreObservability, MaybeRedundantStoresKeyData>,
                    key,
                    StoreObservability::GCObservable,
                );
            }
            IntrusiveSetIterator::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn seal(this: *mut Self, snapshot_has_changed: *mut bool) {
        let snapshot = GrowingSidetableSnapshotTableSnapshot_2::index(
            &raw mut (*this).block_to_snapshot_mapping.base,
            Block::index((*this).current_block),
        );
        if snapshot_has_changed.is_null() {
            optional::<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>::assign_v(
                snapshot,
                SnapshotTableStoreObservability::seal(this as *mut SnapshotTableStoreObservability),
            );
        } else if !(*snapshot).base.base.base.base.base.has_value() {
            // Finishing a loop for the 1st time; we'll always reprocess it.
            *snapshot_has_changed = true;
            optional::<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>::assign_v(
                snapshot,
                SnapshotTableStoreObservability::seal(this as *mut SnapshotTableStoreObservability),
            );
        } else {
            // Finishing a loop for the 2nd time or more; we'll reprocess it only if
            // the previous and current snapshots disagree.
            let new_snapshot = SnapshotTableStoreObservability::seal(this as *mut SnapshotTableStoreObservability);
            *snapshot_has_changed = false;
            ChangeTrackingSnapshotTable::<Self, StoreObservability, MaybeRedundantStoresKeyData>::start_new_snapshot_with_merge_fun(this as *mut ChangeTrackingSnapshotTable<Self, StoreObservability, MaybeRedundantStoresKeyData>, vector_of_initializer_list::<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>(initializer_list::of(&[*optional::<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>::value_mut(snapshot), new_snapshot])), move |key: SnapshotTableKeyStoreObservability, successors: ConstVector<StoreObservability>| -> StoreObservability {
                if *successors.index(0) != *successors.index(1) {
                    *snapshot_has_changed = true;
                }
                *max_element::<*const StoreObservability>(successors.begin(), successors.end())
            });
            optional::<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>::assign_v(
                snapshot,
                SnapshotTableStoreObservability::seal(this as *mut SnapshotTableStoreObservability),
            );
        }
        (*this).current_block = std::ptr::null::<Block>();
    }

    #[inline]
    pub unsafe fn map_to_key(
        this: *mut Self,
        base: OpIndex,
        offset: i32,
        size: u8,
    ) -> SnapshotTableKeyStoreObservability {
        let mut p = pair::<OpIndex, i32>::with_u1(base, offset);
        let it = RawHashSetStoreObservability::find_mut::<
            pair<OpIndex, i32>,
            map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).key_mapping.base.base.base, &raw const p);
        if ne_2::<
            FlatHashMapPolicy<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>,
            Hash<pair<OpIndex, i32>>,
            equal_to<pair<OpIndex, i32>>,
            pair<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>,
            map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>,
        >(
            &raw const it,
            &RawHashSetStoreObservability::end_mut::<
                map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>,
            >(&raw mut (*this).key_mapping.base.base.base),
        ) {
            return (*RawHashSetIteratorOpIndexPair::arrow(&raw const it)).second;
        }
        let mut new_key =
            ChangeTrackingSnapshotTable::<Self, StoreObservability, MaybeRedundantStoresKeyData>::new_key::<12>(
                this as *mut ChangeTrackingSnapshotTable<Self, StoreObservability, MaybeRedundantStoresKeyData>,
                MaybeRedundantStoresKeyData { base, offset, size, active_keys_index: IntrusiveSetIndex::new() },
                StoreObservability::Observable,
            );
        RawHashSetStoreObservability::emplace::<*mut SnapshotTableKeyStoreObservability, ()>(
            &raw mut (*this).key_mapping.base.base.base,
            &raw mut p,
            &raw mut new_key,
        );
        new_key
    }
}

rt::forward!(MaybeRedundantStoresTable as OnValueChange<StoreObservability, MaybeRedundantStoresKeyData>: on_value_change(this: *mut Self, key: SnapshotTableKeyStoreObservability, old_value: StoreObservability, new_value: StoreObservability) = Self::on_value_change);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundantStoreAnalysis {
    pub graph: *const Graph,
    pub table: MaybeRedundantStoresTable,
    pub eliminable_stores: *mut ZoneSetOpIndex,
    pub mergeable_store_pairs: *mut ZoneMap<OpIndex, usize, less<OpIndex>>,
    pub last_field_initialization_store: OpIndex,
}

impl RedundantStoreAnalysis {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaybeRedundantStoresTable::destroy(&raw mut (*this).table); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, graph: *const Graph, phase_zone: *mut Zone) {
        (*this).graph = graph;
        MaybeRedundantStoresTable::construct(&raw mut (*this).table, graph, phase_zone);
        (*this).eliminable_stores = std::ptr::null_mut::<ZoneSetOpIndex>();
        (*this).mergeable_store_pairs = std::ptr::null_mut::<ZoneMap<OpIndex, usize, less<OpIndex>>>();
        (*this).last_field_initialization_store = OpIndex::invalid();
    }

    #[inline]
    pub unsafe fn run(
        this: *mut Self,
        eliminable_stores: *mut ZoneSetOpIndex,
        mergeable_store_pairs: *mut ZoneMap<OpIndex, usize, less<OpIndex>>,
    ) {
        (*this).eliminable_stores = eliminable_stores;
        (*this).mergeable_store_pairs = mergeable_store_pairs;
        let mut processed = Graph::block_count((*this).graph);
        while processed > 0 {
            let block_index = BlockIndex::with_id(processed - 1);
            let block = Graph::get_block_index((*this).graph, block_index);
            Self::process_block(this, block);
            // If this block is a loop header, check if this loop needs to be
            // revisited.
            if Block::is_loop(block) {
                let back_edge = Block::last_predecessor(block);
                // Objects allocated inside the loop body belong to a specific loop
                // iteration and are distinct across iterations. We must invalidate
                // their store observability across the backedge so that stores to a
                // fresh object in one iteration are not incorrectly eliminated by
                // stores to an object from the next iteration.
                // Note that checking the BlockIndex range [block_index,
                // back_edge->index()] is a slight overapproximation since some blocks
                // in this range might not belong to the loop. However, this is
                // conservative and safe, and using LoopFinder here would be both more
                // complicated and significantly more expensive.
                MaybeRedundantStoresTable::invalidate_bases_in_range(
                    &raw mut (*this).table,
                    block_index,
                    Block::index(back_edge),
                );
                let mut needs_revisit = false;
                MaybeRedundantStoresTable::seal(&raw mut (*this).table, &raw mut needs_revisit);
                if needs_revisit {
                    // We need a +2 to process the backedge at the next iteration:
                    //   - the `--processed` at the end of the loop will undo a +1.
                    //   - `block_index` is computed with `processed - 1`, which will undo
                    //     another +1.
                    processed = Block::index(back_edge).id().wrapping_add(BACKEDGE_ADJUST as u32);
                }
            }
            processed = processed.wrapping_sub(1);
        }
        (*this).eliminable_stores = std::ptr::null_mut::<ZoneSetOpIndex>();
        (*this).mergeable_store_pairs = std::ptr::null_mut::<ZoneMap<OpIndex, usize, less<OpIndex>>>();
    }
}

/// We need a +2 to process the backedge at the next iteration:
///   - the `--processed` at the end of the loop will undo a +1.
///   - `block_index` is computed with `processed - 1`, which will undo
///     another +1.
pub const BACKEDGE_ADJUST: i32 = 2;

impl RedundantStoreAnalysis {
    #[inline]
    pub unsafe fn process_block(this: *mut Self, block: *const Block) {
        MaybeRedundantStoresTable::begin_block(&raw mut (*this).table, block);
        let op_range = Graph::operation_indices((*this).graph, block);
        let mut it = iterator_range::<OpIndexIterator>::end_2(&raw const op_range);
        while it.ne(iterator_range::<OpIndexIterator>::begin_2(&raw const op_range)) {
            OpIndexIterator::dec(&raw mut it);
            let index = it.deref();
            let op = Graph::get((*this).graph, index);
            if should_skip_operation(op) {
                continue;
            }
            match (*op).opcode {
                Opcode::Store => {
                    let store = Operation::cast::<StoreOp>(op);
                    // TODO(nicohartmann@): Use the new effect flags to distinguish heap
                    // access once available.
                    let is_on_heap_store: bool = (*store).kind.tagged_base_bit();
                    let is_fixed_offset_store = !StoreOp::index(store).base.valid();
                    let size = (*store).stored_rep.size_in_bytes();
                    // For now we consider only stores of fixed offsets of objects on the
                    // heap.
                    if is_on_heap_store && is_fixed_offset_store {
                        // If we're revisiting a loop, then {eliminable_stores} and
                        // {mergeable_store_pairs} might contain {index} because a previous
                        // visit of the loop decided that it could be eliminated/merged; we
                        // remove it now and might add it back below if it can still be
                        // eliminated.
                        SetOpIndexZoneAllocator::erase_k_2::<(), ()>(
                            (*this).eliminable_stores as *mut SetOpIndexZoneAllocator,
                            &raw const index,
                        );
                        MapUsizeOpIndex::erase_k::<
                            MapValueCompareUsizeVoidOpIndex,
                            OpIndex,
                            LazySynthThreeWayComparatorUsizeOpIndexVoid,
                        >(
                            (*this).mergeable_store_pairs as *mut MapUsizeOpIndex, &raw const index
                        );
                        let mut is_eliminable_store = false;
                        match MaybeRedundantStoresTable::get_observability(
                            &raw mut (*this).table,
                            StoreOp::base(store),
                            (*store).offset,
                            size,
                        ) {
                            StoreObservability::Unobservable => {
                                SetOpIndexZoneAllocator::insert_copy_2(
                                    (*this).eliminable_stores as *mut SetOpIndexZoneAllocator,
                                    &raw const index,
                                );
                                (*this).last_field_initialization_store = OpIndex::invalid();
                                is_eliminable_store = true;
                            }
                            StoreObservability::GCObservable => {
                                if (*store).maybe_initializing_or_transitioning {
                                    // We cannot eliminate this store, but we mark all following
                                    // stores to the same `base+offset` as unobservable.
                                    MaybeRedundantStoresTable::mark_store_as_unobservable(
                                        &raw mut (*this).table,
                                        StoreOp::base(store),
                                        (*store).offset,
                                        size,
                                    );
                                } else {
                                    SetOpIndexZoneAllocator::insert_copy_2(
                                        (*this).eliminable_stores as *mut SetOpIndexZoneAllocator,
                                        &raw const index,
                                    );
                                    (*this).last_field_initialization_store = OpIndex::invalid();
                                    is_eliminable_store = true;
                                }
                            }
                            StoreObservability::Observable => {
                                // We cannot eliminate this store, but we mark all following
                                // stores to the same `base+offset` as unobservable.
                                MaybeRedundantStoresTable::mark_store_as_unobservable(
                                    &raw mut (*this).table,
                                    StoreOp::base(store),
                                    (*store).offset,
                                    size,
                                );
                            }
                        }
                        // Try to merge 2 consecutive 32-bit stores into a single 64-bit
                        // one.
                        if !is_eliminable_store
                            && (*store).maybe_initializing_or_transitioning
                            && (*store).kind.eq(LoadOpKind::tagged_base())
                            && matches!((*store).write_barrier, WriteBarrierKind::NoWriteBarrier)
                            && (*store).stored_rep.is_compressible_tagged()
                        {
                            if (*this).last_field_initialization_store.valid()
                                && Graph::next_index((*this).graph, index).eq((*this).last_field_initialization_store)
                            {
                                let store0 = store;
                                let store1 = Operation::cast::<StoreOp>(Graph::get(
                                    (*this).graph,
                                    (*this).last_field_initialization_store,
                                ));
                                let mut low = Self::try_get_raw_uint32_constant(this, StoreOp::value(store0));
                                let mut high = Self::try_get_raw_uint32_constant(this, StoreOp::value(store1));
                                // TODO(dmercadier): for now, we only apply this optimization
                                // when storing read-only values, because otherwise the GC will
                                // lose track of Handles when we convert them to a raw Word64.
                                // However, if we were to keep the reloc info up-to-date, then
                                // this might work for any object. To do this, we might need to
                                // delay this optimization to later (instruction selector for
                                // instance).
                                if StoreOp::base(store0).eq(StoreOp::base(store1))
                                    && high.base.base.base.base.base.has_value()
                                    && low.base.base.base.base.base.has_value()
                                    && (*store1).offset.wrapping_sub((*store0).offset) == 4
                                {
                                    let merged = make_uint64(
                                        *optional::<u32>::deref_mut(&raw mut high),
                                        *optional::<u32>::deref_mut(&raw mut low),
                                    );
                                    MapUsizeOpIndex::insert_pair(
                                        (*this).mergeable_store_pairs as *mut MapUsizeOpIndex,
                                        &mut pair::<OpIndex, usize>::with_u1(index, merged),
                                    );
                                    SetOpIndexZoneAllocator::insert_copy_2(
                                        (*this).eliminable_stores as *mut SetOpIndexZoneAllocator,
                                        &raw const (*this).last_field_initialization_store,
                                    );
                                    (*this).last_field_initialization_store = OpIndex::invalid();
                                }
                            } else {
                                (*this).last_field_initialization_store = index;
                            }
                        }
                    }
                }
                Opcode::Load => {
                    let load = Operation::cast::<LoadOp>(op);
                    // TODO(nicohartmann@): Use the new effect flags to distinguish heap
                    // access once available.
                    let is_on_heap_load: bool = (*load).kind.tagged_base_bit();
                    let is_fixed_offset_load = !LoadOp::index(load).base.valid();
                    // For now we consider only loads of fields of objects on the heap.
                    if is_on_heap_load {
                        if is_fixed_offset_load {
                            MaybeRedundantStoresTable::mark_potentially_aliasing_stores_as_observable(
                                &raw mut (*this).table,
                                LoadOp::base(load),
                                (*load).offset,
                            );
                        } else {
                            // A dynamically indexed load might alias any fixed offset.
                            MaybeRedundantStoresTable::mark_all_stores_as_observable(&raw mut (*this).table);
                        }
                    }
                }
                _ => {
                    let effects = Operation::effects(op);
                    if effects.can_read_mutable_memory() {
                        MaybeRedundantStoresTable::mark_all_stores_as_observable(&raw mut (*this).table);
                    } else if effects.requires_consistent_heap() {
                        MaybeRedundantStoresTable::mark_all_stores_as_gc_observable(&raw mut (*this).table);
                    }
                }
            }
        }
    }

    /// If {index} is a non-movable constant (ie, either a Int32/Smi or a read-only
    /// HeapObject), then returns its value as a uint32_t.
    #[inline]
    pub unsafe fn try_get_raw_uint32_constant(this: *mut Self, index: OpIndex) -> optional<u32> {
        let cst = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(Graph::get((*this).graph, index));
        if cst.is_null() {
            return optional::<u32>::new_2();
        }
        match (*cst).kind {
            ConstantOpKind::Word32 => optional::<u32>::from_v(ConstantOp::word32(cst)),
            ConstantOpKind::Smi => optional::<u32>::from_v_usize(ConstantOp::smi(cst).base.ptr()),
            ConstantOpKind::HeapObject | ConstantOpKind::CompressedHeapObject => {
                if HeapLayout::in_read_only_space(ConstantOp::handle(cst).deref_heap_object()) {
                    optional::<u32>::from_v(HeapObject::ptr(ConstantOp::handle(cst).arrow_heap_object().arrow()) as u32)
                } else {
                    optional::<u32>::new_2()
                }
            }
            ConstantOpKind::Word64
            | ConstantOpKind::Float32
            | ConstantOpKind::Float64
            | ConstantOpKind::Number
            | ConstantOpKind::TaggedIndex
            | ConstantOpKind::External
            | ConstantOpKind::TrustedHeapObject
            | ConstantOpKind::RelocatableWasmCall
            | ConstantOpKind::RelocatableWasmStubCall
            | ConstantOpKind::RelocatableWasmIndirectCallTarget
            | ConstantOpKind::RelocatableWasmCanonicalSignatureId
            | ConstantOpKind::RelocatableWasmCodePointer => optional::<u32>::new_2(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreStoreEliminationReducer<Next> {
    pub base: Next,
    pub analysis: RedundantStoreAnalysis,
    pub eliminable_stores: ZoneSetOpIndex,
    pub mergeable_store_pairs: ZoneMap<OpIndex, usize, less<OpIndex>>,
}

impl<Next: Copy> StoreStoreEliminationReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy>(this: *mut Self)
    where
        Next: Construct<(), (), (), (), (), (), (), (), (), ()>,
        T: InputGraph + PhaseZone,
    {
        <Next as Construct<(), (), (), (), (), (), (), (), (), ()>>::construct(this as *mut Next);
        RedundantStoreAnalysis::construct(
            &raw mut (*this).analysis,
            <T as InputGraph>::input_graph(Self::asm::<T>(this)),
            <T as PhaseZone>::phase_zone(Self::asm::<T>(this)),
        );
        ZoneSetOpIndex::construct(
            &raw mut (*this).eliminable_stores,
            <T as PhaseZone>::phase_zone(Self::asm::<T>(this)),
        );
        ZoneMap::<OpIndex, usize, less<OpIndex>>::construct(
            &raw mut (*this).mergeable_store_pairs,
            <T as PhaseZone>::phase_zone(Self::asm::<T>(this)),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: Destroy,
    {
        ZoneMap::<OpIndex, usize, less<OpIndex>>::destroy(&raw mut (*this).mergeable_store_pairs);
        ZoneSetOpIndex::destroy(&raw mut (*this).eliminable_stores);
        RedundantStoreAnalysis::destroy(&raw mut (*this).analysis);
        <Next as Destroy>::destroy(this as *mut Next);
    }

    #[inline]
    pub unsafe fn asm<T: Copy>(this: *mut Self) -> *mut T {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut T
    }

    #[inline]
    pub unsafe fn analyze(this: *mut Self) {
        if V8_FLAGS.turbo_store_elimination.to_bool() {
            RedundantStoreAnalysis::run(
                &raw mut (*this).analysis,
                &raw mut (*this).eliminable_stores,
                &raw mut (*this).mergeable_store_pairs,
            );
        }
    }
}

impl<Next: Copy, T: Copy> Construct<T, (), (), (), (), (), (), (), (), ()> for StoreStoreEliminationReducer<Next>
where
    Next: Construct<(), (), (), (), (), (), (), (), (), ()>,
    T: InputGraph + PhaseZone,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { StoreStoreEliminationReducer::<Next>::construct::<T>(this) }
}

impl<Next: Copy> Destroy for StoreStoreEliminationReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StoreStoreEliminationReducer::<Next>::destroy(this) }
}

impl StoreStoreEliminationReducer<WasmJSLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_store(this: *mut Self, ig_index: OpIndex, store: *const StoreOp) -> OpIndex {
        if should_skip_optimization_step() {
            return UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_input_graph_store_4::<MaglevAssertTypesReducer, StoreStoreEliminationReducer<WasmJSLoweringReducer>>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, ig_index, store);
        }
        if SetOpIndexZoneAllocator::count::<()>(&raw const (*this).eliminable_stores.base, &raw const ig_index) > 0 {
            return OpIndex::invalid();
        } else if MapUsizeOpIndex::count(&raw const (*this).mergeable_store_pairs.base, &raw const ig_index) > 0 {
            let value = AssemblerOpInterfaceMaglevAssertTypesReducer::word64_constant_3::<
                StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>,
                ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>,
                AssemblerMaglevAssertTypesReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                *MapUsizeOpIndex::index_copy(&raw mut (*this).mergeable_store_pairs.base, &raw const ig_index),
            )
            .base;
            AssemblerOpInterfaceMaglevAssertTypesReducer::store_i32_3::<
                StoreStoreEliminationReducer<WasmJSLoweringReducer>,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph_op_index_op_index::<
                    AssemblerMaglevAssertTypesReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                    StoreOp::base(store),
                    -1,
                ),
                value,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::uint64(),
                WriteBarrierKind::NoWriteBarrier,
                (*store).offset,
                false,
                TRUSTED_POINTER_NULL_TAG,
            );
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_input_graph_store_4::<MaglevAssertTypesReducer, StoreStoreEliminationReducer<WasmJSLoweringReducer>>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, ig_index, store)
    }
}

impl<Next: Copy> Analyze<()> for StoreStoreEliminationReducer<Next> {
    #[inline(always)]
    unsafe fn analyze(this: *mut Self) { StoreStoreEliminationReducer::<Next>::analyze(this) }
}

rt::forward!(StoreStoreEliminationReducer<WasmJSLoweringReducer> as ReduceInputGraphStore_2<(), (), (), (), (), (), (), (), ()>: reduce_input_graph_store(this: *mut Self, ig_index: OpIndex, store: *const StoreOp) -> OpIndex = StoreStoreEliminationReducer::<WasmJSLoweringReducer>::reduce_input_graph_store);
