// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/store-store-elimination-reducer-inl.h

use crate::lib::algorithm::max_element;
use crate::lib::functional::EqualToOpIndex;
use crate::lib::initializer_list::InitializerListSnapshotTableSnapshot_5;
use crate::lib::map::MapUsizeOpIndex;
use crate::lib::optional::{OptionalSnapshotTableSnapshot_2, optional};
use crate::lib::set::SetOpIndexZoneAllocator;
use crate::lib::tree::__tree_node_2;
use crate::lib::utility::{PairOpIndexPairConst, pair};
use crate::src::base::intrusive_set::{IntrusiveSet, IntrusiveSetIndex, IntrusiveSetIterator};
use crate::src::base::iterator::iterator_range;
use crate::src::base::macros::make_uint64;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{ConstVector, vector_of, vector_of_initializer_list};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerMaglevAssertTypesReducer, AssemblerOpInterface, Construct, Destroy,
    GraphEmitterMaglevAssertTypesReducer, InputGraph, PhaseZone, ReduceInputGraphStore, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::{Block, Graph, OpIndexIterator};
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{Call, OnValueChange};
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::operations::{
    ConstantOp, ConstantOpKind, LoadOp, LoadOpKind, OPERATION_T_OPCODE, Opcode, Operation, StoreOp,
    should_skip_operation, successor_blocks,
};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::sidetable::{GrowingBlockSidetable, GrowingSidetable};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTableMaybeRedundantStoresTable, SnapshotTableKeyMaybeRedundantStoresKeyData,
    SnapshotTableMaybeRedundantStoresKeyData, SnapshotTableSnapshot,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerMaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::wasm_js_lowering_reducer::WasmJSLoweringReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::heap_object::HeapObject;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMapStoreObservability, ZoneIntrusiveSet, ZoneMapUsizeOpIndex, ZoneSetOpIndex,
    ZoneVectorSnapshotTableSnapshot_4,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicyBase, FlatHashMapPolicyStoreObservability,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeStoreObservability;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorOpIndexPairFlatHashMapPolicy, RawHashSetOpIndexPairPairZoneAllocator, ne_4,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashOpIndex;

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
    pub base: ChangeTrackingSnapshotTableMaybeRedundantStoresTable,
    pub graph: *const Graph,
    pub block_to_snapshot_mapping: GrowingBlockSidetable<OptionalSnapshotTableSnapshot_2>,
    pub key_mapping: ZoneAbslFlatHashMapStoreObservability,
    /// In `active_keys`, we track the keys of all stores that arge gc-observable
    /// or unobservable. Keys that are mapped to the default value (observable) are
    /// removed from the `active_keys`.
    pub active_keys: ZoneIntrusiveSet<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>,
    pub current_block: *const Block,
    /// {successor_snapshots} and {temp_key_vector} are used as temporary vectors
    /// inside functions. We store them as members to avoid reallocation.
    pub successor_snapshots: ZoneVectorSnapshotTableSnapshot_4,
}

impl MaybeRedundantStoresTable {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneAbslFlatHashMapStoreObservability::destroy(&raw mut (*this).key_mapping);
        ChangeTrackingSnapshotTableMaybeRedundantStoresTable::destroy::<12, 12>(
            this as *mut ChangeTrackingSnapshotTableMaybeRedundantStoresTable,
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
    pub unsafe fn call(self, mut key: SnapshotTableKeyMaybeRedundantStoresKeyData) -> *mut IntrusiveSetIndex {
        &raw mut (*SnapshotTableKeyMaybeRedundantStoresKeyData::data(&raw mut key)).active_keys_index
    }
}

impl MaybeRedundantStoresTable {
    #[inline]
    pub unsafe fn construct(this: *mut Self, graph: *const Graph, zone: *mut Zone) {
        ChangeTrackingSnapshotTableMaybeRedundantStoresTable::construct(
            this as *mut ChangeTrackingSnapshotTableMaybeRedundantStoresTable,
            zone,
        );
        (*this).graph = graph;
        (*this).block_to_snapshot_mapping = GrowingBlockSidetable::<OptionalSnapshotTableSnapshot_2>::new(zone);
        ZoneAbslFlatHashMapStoreObservability::construct(&raw mut (*this).key_mapping, zone, 0);
        ZoneIntrusiveSet::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::construct(
            &raw mut (*this).active_keys,
            zone,
            GetActiveKeysIndex { _empty: 0 },
        );
        (*this).current_block = std::ptr::null::<Block>();
        (*this).successor_snapshots = ZoneVectorSnapshotTableSnapshot_4::new(zone);
    }

    #[inline]
    pub unsafe fn on_value_change(
        this: *mut Self,
        key: SnapshotTableKeyMaybeRedundantStoresKeyData,
        old_value: StoreObservability,
        new_value: StoreObservability,
    ) {
        if matches!(new_value, StoreObservability::Observable) {
            IntrusiveSet::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::remove(
                &raw mut (*this).active_keys.base,
                key,
            );
        } else if matches!(old_value, StoreObservability::Observable) {
            IntrusiveSet::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::add(
                &raw mut (*this).active_keys.base,
                key,
            );
        }
    }

    #[inline]
    pub unsafe fn begin_block(this: *mut Self, block: *const Block) {
        // Seal the current block first.
        if !SnapshotTableMaybeRedundantStoresKeyData::is_sealed(this as *mut SnapshotTableMaybeRedundantStoresKeyData) {
            // If we bind a new block while the previous one is still unsealed, we
            // finalize it.
            Self::seal(this, std::ptr::null_mut::<bool>());
        }
        // Collect the snapshots of all successors.
        {
            let mut successors = rt::room!(SmallVector<*mut Block, 4>);
            successor_blocks(&raw mut successors, Block::last_operation(block, (*this).graph));
            let _successors = rt::guard(&raw mut successors);
            ZoneVectorSnapshotTableSnapshot_4::clear(&raw mut (*this).successor_snapshots);
            for at_1 in rt::each(
                <SmallVector<*mut Block, 4>>::begin(&raw mut successors),
                <SmallVector<*mut Block, 4>>::end(&raw mut successors),
            ) {
                let successor = *at_1 as *const Block;
                let mut successor_snapshot = *GrowingSidetable::<OptionalSnapshotTableSnapshot_2, BlockIndex>::index(
                    &raw mut (*this).block_to_snapshot_mapping.base,
                    Block::index(successor),
                );
                // When we visit the loop for the first time, the loop header hasn't
                // been visited yet, so we ignore it.
                if !successor_snapshot.base.base.base.base.base.has_value() {
                    continue;
                }
                ZoneVectorSnapshotTableSnapshot_4::push_back(
                    &raw mut (*this).successor_snapshots,
                    OptionalSnapshotTableSnapshot_2::deref_mut(&raw mut successor_snapshot),
                );
            }
        }
        // Start a new snapshot for this block by merging information from
        // successors.
        ChangeTrackingSnapshotTableMaybeRedundantStoresTable::start_new_snapshot_with_merge_fun::<
            MaybeRedundantStoresTableBeginBlockClosure,
        >(
            this as *mut ChangeTrackingSnapshotTableMaybeRedundantStoresTable,
            vector_of::<
                ZoneVectorSnapshotTableSnapshot_4,
                SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>,
            >(&raw mut (*this).successor_snapshots)
            .to_snapshot_table_snapshot_vector(),
            &MaybeRedundantStoresTableBeginBlockClosure { _empty: 0 },
        );
        (*this).current_block = block;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeRedundantStoresTableBeginBlockClosure {
    pub _empty: u8,
}

impl MaybeRedundantStoresTableBeginBlockClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKeyMaybeRedundantStoresKeyData,
        successors: ConstVector<StoreObservability>,
    ) -> StoreObservability {
        let new_observability = *max_element::<*const StoreObservability>(successors.begin(), successors.end());
        new_observability
    }
}

impl MaybeRedundantStoresTable {
    #[inline]
    pub unsafe fn get_observability(this: *mut Self, base: OpIndex, offset: i32, size: u8) -> StoreObservability {
        let mut key = Self::map_to_key(this, base, offset, size);
        if (*SnapshotTableKeyMaybeRedundantStoresKeyData::data(&raw mut key)).size < size {
            return StoreObservability::Observable;
        }
        *SnapshotTableMaybeRedundantStoresKeyData::get_2(this as *const SnapshotTableMaybeRedundantStoresKeyData, key)
    }

    #[inline]
    pub unsafe fn mark_store_as_unobservable(this: *mut Self, base: OpIndex, offset: i32, size: u8) {
        // We can only shadow stores to the exact same `base`+`offset` and keep
        // everything else because they might or might not alias.
        let mut key = Self::map_to_key(this, base, offset, size);
        // If the `size` we want to mark unobservable here is less than the size we
        // have seen for this key before, we do not overwrite the entire field, so
        // preceeding stores are not (fully) unobservable.
        if size < (*SnapshotTableKeyMaybeRedundantStoresKeyData::data(&raw mut key)).size {
            return;
        }
        ChangeTrackingSnapshotTableMaybeRedundantStoresTable::set(
            this as *mut ChangeTrackingSnapshotTableMaybeRedundantStoresTable,
            key,
            StoreObservability::Unobservable,
        );
    }

    #[inline]
    pub unsafe fn mark_potentially_aliasing_stores_as_observable(this: *mut Self, base: OpIndex, offset: i32) {
        // For now, we consider all stores to the same offset as potentially
        // aliasing. We might improve this to eliminate more precisely, if we have
        // some sort of aliasing information.
        let mut begin = IntrusiveSet::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::begin(
            &raw const (*this).active_keys.base,
        );
        let end = IntrusiveSet::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::end(
            &raw const (*this).active_keys.base,
        );
        while IntrusiveSetIterator::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::ne(
            &raw const begin,
            end,
        ) {
            let mut key =
                IntrusiveSetIterator::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::deref(
                    &raw mut begin,
                );
            if (*SnapshotTableKeyMaybeRedundantStoresKeyData::data(&raw mut key)).offset == offset {
                ChangeTrackingSnapshotTableMaybeRedundantStoresTable::set(
                    this as *mut ChangeTrackingSnapshotTableMaybeRedundantStoresTable,
                    key,
                    StoreObservability::Observable,
                );
            }
            IntrusiveSetIterator::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::inc(
                &raw mut begin,
            );
        }
    }

    #[inline]
    pub unsafe fn mark_all_stores_as_observable(this: *mut Self) {
        let mut begin = IntrusiveSet::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::begin(
            &raw const (*this).active_keys.base,
        );
        let end = IntrusiveSet::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::end(
            &raw const (*this).active_keys.base,
        );
        while IntrusiveSetIterator::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::ne(
            &raw const begin,
            end,
        ) {
            let key = IntrusiveSetIterator::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::deref(
                &raw mut begin,
            );
            ChangeTrackingSnapshotTableMaybeRedundantStoresTable::set(
                this as *mut ChangeTrackingSnapshotTableMaybeRedundantStoresTable,
                key,
                StoreObservability::Observable,
            );
            IntrusiveSetIterator::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::inc(
                &raw mut begin,
            );
        }
    }

    #[inline]
    pub unsafe fn invalidate_bases_in_range(this: *mut Self, start: BlockIndex, end: BlockIndex) {
        let mut begin = IntrusiveSet::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::begin(
            &raw const (*this).active_keys.base,
        );
        let end_2 = IntrusiveSet::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::end(
            &raw const (*this).active_keys.base,
        );
        while IntrusiveSetIterator::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::ne(
            &raw const begin,
            end_2,
        ) {
            let mut key =
                IntrusiveSetIterator::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::deref(
                    &raw mut begin,
                );
            let base_block =
                Graph::block_of((*this).graph, (*SnapshotTableKeyMaybeRedundantStoresKeyData::data(&raw mut key)).base);
            if base_block.ge(start) && base_block.le(end) {
                ChangeTrackingSnapshotTableMaybeRedundantStoresTable::set(
                    this as *mut ChangeTrackingSnapshotTableMaybeRedundantStoresTable,
                    key,
                    StoreObservability::Observable,
                );
            }
            IntrusiveSetIterator::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::inc(
                &raw mut begin,
            );
        }
    }

    #[inline]
    pub unsafe fn mark_all_stores_as_gc_observable(this: *mut Self) {
        let mut begin = IntrusiveSet::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::begin(
            &raw const (*this).active_keys.base,
        );
        let end = IntrusiveSet::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::end(
            &raw const (*this).active_keys.base,
        );
        while IntrusiveSetIterator::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::ne(
            &raw const begin,
            end,
        ) {
            let key = IntrusiveSetIterator::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::deref(
                &raw mut begin,
            );
            let current = *SnapshotTableMaybeRedundantStoresKeyData::get_2(
                this as *const SnapshotTableMaybeRedundantStoresKeyData,
                key,
            );
            if matches!(current, StoreObservability::Unobservable) {
                ChangeTrackingSnapshotTableMaybeRedundantStoresTable::set(
                    this as *mut ChangeTrackingSnapshotTableMaybeRedundantStoresTable,
                    key,
                    StoreObservability::GCObservable,
                );
            }
            IntrusiveSetIterator::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::inc(
                &raw mut begin,
            );
        }
    }

    #[inline]
    pub unsafe fn seal(this: *mut Self, mut snapshot_has_changed: *mut bool) {
        let snapshot = GrowingSidetable::<OptionalSnapshotTableSnapshot_2, BlockIndex>::index(
            &raw mut (*this).block_to_snapshot_mapping.base,
            Block::index((*this).current_block),
        );
        if snapshot_has_changed.is_null() {
            OptionalSnapshotTableSnapshot_2::assign_v(
                snapshot,
                SnapshotTableMaybeRedundantStoresKeyData::seal_2(this as *mut SnapshotTableMaybeRedundantStoresKeyData),
            );
        } else if !(*snapshot).base.base.base.base.base.has_value() {
            // Finishing a loop for the 1st time; we'll always reprocess it.
            *snapshot_has_changed = true;
            OptionalSnapshotTableSnapshot_2::assign_v(
                snapshot,
                SnapshotTableMaybeRedundantStoresKeyData::seal_2(this as *mut SnapshotTableMaybeRedundantStoresKeyData),
            );
        } else {
            // Finishing a loop for the 2nd time or more; we'll reprocess it only if
            // the previous and current snapshots disagree.
            let new_snapshot =
                SnapshotTableMaybeRedundantStoresKeyData::seal_2(this as *mut SnapshotTableMaybeRedundantStoresKeyData);
            *snapshot_has_changed = false;
            ChangeTrackingSnapshotTableMaybeRedundantStoresTable::start_new_snapshot_with_merge_fun::<SealClosure>(
                this as *mut ChangeTrackingSnapshotTableMaybeRedundantStoresTable,
                vector_of_initializer_list::<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>(
                    InitializerListSnapshotTableSnapshot_5 {
                        __begin: &[*OptionalSnapshotTableSnapshot_2::value_mut(snapshot), new_snapshot]
                            as *const [SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>; 2]
                            as *const SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>,
                        __size: 2,
                    },
                ),
                &SealClosure { snapshot_has_changed: &raw mut snapshot_has_changed },
            );
            OptionalSnapshotTableSnapshot_2::assign_v(
                snapshot,
                SnapshotTableMaybeRedundantStoresKeyData::seal_2(this as *mut SnapshotTableMaybeRedundantStoresKeyData),
            );
        }
        (*this).current_block = std::ptr::null::<Block>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SealClosure {
    pub snapshot_has_changed: *mut *mut bool,
}

impl SealClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKeyMaybeRedundantStoresKeyData,
        successors: ConstVector<StoreObservability>,
    ) -> StoreObservability {
        if *successors.index(0) != *successors.index(1) {
            **(*this).snapshot_has_changed = true;
        }
        *max_element::<*const StoreObservability>(successors.begin(), successors.end())
    }
}

impl MaybeRedundantStoresTable {
    #[inline]
    pub unsafe fn map_to_key(
        this: *mut Self,
        base: OpIndex,
        offset: i32,
        size: u8,
    ) -> SnapshotTableKeyMaybeRedundantStoresKeyData {
        let mut p = pair::<OpIndex, i32>::with_u1(base, offset);
        let it = RawHashSetOpIndexPairPairZoneAllocator::find::<
            pair<OpIndex, i32>,
            MapSlotTypeStoreObservability,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).key_mapping.base.base.base, &raw const p);
        if ne_4::<
            FlatHashMapPolicyStoreObservability,
            HashOpIndex,
            EqualToOpIndex,
            PairOpIndexPairConst,
            MapSlotTypeStoreObservability,
        >(
            &raw const it,
            &RawHashSetOpIndexPairPairZoneAllocator::end::<MapSlotTypeStoreObservability>(
                &raw mut (*this).key_mapping.base.base.base,
            ),
        ) {
            return (*RawHashSetIteratorOpIndexPairFlatHashMapPolicy::arrow(&raw const it)).second;
        }
        let mut new_key = ChangeTrackingSnapshotTableMaybeRedundantStoresTable::new_key::<12>(
            this as *mut ChangeTrackingSnapshotTableMaybeRedundantStoresTable,
            MaybeRedundantStoresKeyData { base, offset, size, active_keys_index: IntrusiveSetIndex::new() },
            StoreObservability::Observable,
        );
        RawHashSetOpIndexPairPairZoneAllocator::emplace::<*mut SnapshotTableKeyMaybeRedundantStoresKeyData>(
            &raw mut (*this).key_mapping.base.base.base,
            &raw mut p,
            &raw mut new_key,
        );
        new_key
    }
}

impl OnValueChange<StoreObservability, MaybeRedundantStoresKeyData> for MaybeRedundantStoresTable {
    #[inline(always)]
    unsafe fn on_value_change(
        this: *mut Self,
        key: SnapshotTableKeyMaybeRedundantStoresKeyData,
        old_value: StoreObservability,
        new_value: StoreObservability,
    ) {
        MaybeRedundantStoresTable::on_value_change(this, key, old_value, new_value)
    }
}

impl Call<StoreObservability, MaybeRedundantStoresKeyData> for MaybeRedundantStoresTableBeginBlockClosure {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: SnapshotTableKeyMaybeRedundantStoresKeyData,
        successors: ConstVector<StoreObservability>,
    ) -> StoreObservability {
        MaybeRedundantStoresTableBeginBlockClosure::call(this, key, successors)
    }
}

impl Call<StoreObservability, MaybeRedundantStoresKeyData> for SealClosure {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: SnapshotTableKeyMaybeRedundantStoresKeyData,
        successors: ConstVector<StoreObservability>,
    ) -> StoreObservability {
        SealClosure::call(this, key, successors)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundantStoreAnalysis {
    pub graph: *const Graph,
    pub table: MaybeRedundantStoresTable,
    pub eliminable_stores: *mut ZoneSetOpIndex,
    pub mergeable_store_pairs: *mut ZoneMapUsizeOpIndex,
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
        (*this).mergeable_store_pairs = std::ptr::null_mut::<ZoneMapUsizeOpIndex>();
        (*this).last_field_initialization_store = OpIndex::invalid();
    }

    #[inline]
    pub unsafe fn run(
        this: *mut Self,
        eliminable_stores: *mut ZoneSetOpIndex,
        mergeable_store_pairs: *mut ZoneMapUsizeOpIndex,
    ) {
        (*this).eliminable_stores = eliminable_stores;
        (*this).mergeable_store_pairs = mergeable_store_pairs;
        let mut processed = Graph::block_count((*this).graph);
        while processed > 0 {
            let block_index = BlockIndex::with_id(processed - 1);
            let block = Graph::get_block_index_const((*this).graph, block_index);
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
        (*this).mergeable_store_pairs = std::ptr::null_mut::<ZoneMapUsizeOpIndex>();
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
                    let store = Operation::cast_const::<StoreOp>(op);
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
                        SetOpIndexZoneAllocator::erase_k::<(), ()>(
                            (*this).eliminable_stores as *mut SetOpIndexZoneAllocator,
                            &raw const index,
                        );
                        MapUsizeOpIndex::erase_k::<(), ()>(
                            (*this).mergeable_store_pairs as *mut MapUsizeOpIndex,
                            &raw const index,
                        );
                        let mut is_eliminable_store = false;
                        match MaybeRedundantStoresTable::get_observability(
                            &raw mut (*this).table,
                            StoreOp::base(store),
                            (*store).offset,
                            size,
                        ) {
                            StoreObservability::Unobservable => {
                                SetOpIndexZoneAllocator::insert::<__tree_node_2<OpIndex>, (), (), ()>(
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
                                    SetOpIndexZoneAllocator::insert::<__tree_node_2<OpIndex>, (), (), ()>(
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
                                let store1 = Operation::cast_const::<StoreOp>(Graph::get(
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
                                    MapUsizeOpIndex::insert_pair_3::<(), ()>(
                                        (*this).mergeable_store_pairs as *mut MapUsizeOpIndex,
                                        &mut pair::<OpIndex, usize>::with_u1(index, merged),
                                    );
                                    SetOpIndexZoneAllocator::insert::<__tree_node_2<OpIndex>, (), (), ()>(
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
                    let load = Operation::cast_const::<LoadOp>(op);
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
    pub mergeable_store_pairs: ZoneMapUsizeOpIndex,
}

impl<Next: Copy> StoreStoreEliminationReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy>(this: *mut Self)
    where
        Next: Construct<(), (), (), (), (), ()>,
        T: InputGraph + PhaseZone,
    {
        <Next as Construct<(), (), (), (), (), ()>>::construct(this as *mut Next);
        RedundantStoreAnalysis::construct(
            &raw mut (*this).analysis,
            <T as InputGraph>::input_graph(Self::asm::<T>(this)),
            <T as PhaseZone>::phase_zone(Self::asm::<T>(this)),
        );
        ZoneSetOpIndex::construct(
            &raw mut (*this).eliminable_stores,
            <T as PhaseZone>::phase_zone(Self::asm::<T>(this)),
        );
        ZoneMapUsizeOpIndex::construct(
            &raw mut (*this).mergeable_store_pairs,
            <T as PhaseZone>::phase_zone(Self::asm::<T>(this)),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: Destroy,
    {
        ZoneMapUsizeOpIndex::destroy(&raw mut (*this).mergeable_store_pairs);
        ZoneSetOpIndex::destroy_2(&raw mut (*this).eliminable_stores);
        RedundantStoreAnalysis::destroy(&raw mut (*this).analysis);
        <Next as Destroy>::destroy(this as *mut Next);
    }

    #[inline]
    pub unsafe fn asm<T: Copy>(this: *mut Self) -> *mut T {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut T
    }

    #[inline]
    pub unsafe fn analyze(this: *mut Self) {
        if (*V8_FLAGS.p()).turbo_store_elimination.to_bool() {
            RedundantStoreAnalysis::run(
                &raw mut (*this).analysis,
                &raw mut (*this).eliminable_stores,
                &raw mut (*this).mergeable_store_pairs,
            );
        }
    }
}

impl<Next: Copy, T: Copy> Construct<T, (), (), (), (), ()> for StoreStoreEliminationReducer<Next>
where
    Next: Construct<(), (), (), (), (), ()>,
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
            return UniformReducerAdapter::<ValueNumberingReducerMaglevAssertTypesReducer>::reduce_input_graph_store(
                this as *mut UniformReducerAdapter<ValueNumberingReducerMaglevAssertTypesReducer>,
                ig_index,
                store,
            );
        }
        if SetOpIndexZoneAllocator::count::<()>(&raw const (*this).eliminable_stores.base, &raw const ig_index) > 0 {
            return OpIndex::invalid();
        } else if MapUsizeOpIndex::count(&raw const (*this).mergeable_store_pairs.base, &raw const ig_index) > 0 {
            let value = AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::word64_constant(
                &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                *MapUsizeOpIndex::index(&raw mut (*this).mergeable_store_pairs.base, &raw const ig_index),
            )
            .base;
            AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::store(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph_op_index_op_index_duplication_optimization_reducer_no_can_be_invalid(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack, StoreOp::base(store), -1), value, LoadOpKind::tagged_base(), MemoryRepresentation::uint64(), WriteBarrierKind::NoWriteBarrier, (*store).offset, false, TRUSTED_POINTER_NULL_TAG);
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<ValueNumberingReducerMaglevAssertTypesReducer>::reduce_input_graph_store(
            this as *mut UniformReducerAdapter<ValueNumberingReducerMaglevAssertTypesReducer>,
            ig_index,
            store,
        )
    }
}

impl ReduceInputGraphStore for StoreStoreEliminationReducer<WasmJSLoweringReducer> {
    #[inline(always)]
    unsafe fn reduce_input_graph_store(this: *mut Self, ig_index: OpIndex, store: *const StoreOp) -> OpIndex {
        StoreStoreEliminationReducer::<WasmJSLoweringReducer>::reduce_input_graph_store(this, ig_index, store)
    }
}
