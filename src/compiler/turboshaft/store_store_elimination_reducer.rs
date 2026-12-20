// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/store-store-elimination-reducer-inl.h

use crate::lib::__algorithm::max_element::max_element_const_StoreObservability_ptr;
use crate::lib::__functional::operations::equal_to_pair_OpIndex_i32;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_Snapshot_e77b4};
use crate::lib::__utility::pair::{pair, pair_1028};
use crate::lib::initializer_list::std__initializer_list_Snapshot_a8170;
use crate::lib::map::map_OpIndex_usize_9cb4;
use crate::lib::set::set_OpIndex_c1e0;
use crate::src::base::intrusive_set::{IntrusiveSet, IntrusiveSetIndex, IntrusiveSet_iterator};
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::make_uint64;
use crate::src::base::small_vector::base_SmallVector_fb147;
use crate::src::base::vector::{VectorOf_265, base_VectorOf_T_256_de741, base_Vector_d161b};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, Assembler_GraphVisitor_46d9, GraphEmitter_2ebf, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OpIndexIterator};
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer_48ed;
use crate::src::compiler::turboshaft::operations::{
    ConstantOp, LoadOp, LoadOp_Kind, Operation, ShouldSkipOperation, StoreOp, SuccessorBlocks, constant_op_kind,
    opcode, opcode_,
};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::sidetable::{GrowingBlockSidetable, GrowingSidetable};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable_eb02, SnapshotTableKey_0019, SnapshotTable_8e6a, SnapshotTable_Snapshot,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_5f26;
use crate::src::compiler::turboshaft::wasm_js_lowering_reducer::WasmJSLoweringReducer_a4ab;
use crate::src::compiler::write_barrier_kind::kNoWriteBarrier;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::heap_object::HeapObject;
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMap_pair_OpIndex_i32_a1a7, ZoneIntrusiveSet, ZoneMap_OpIndex_usize, ZoneSet_OpIndex,
    internal_ZoneVector_Snapshot_5999f,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy_pair_OpIndex_i32_b5c0;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type_pair_OpIndex_i32_36c9;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_258f9, raw_hash_set_8904, raw_hash_set_8904_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash_pair_OpIndex_i32;

pub type StoreObservability = i32;
pub mod store_observability {
    pub const kUnobservable: i32 = 0;
    pub const kGCObservable: i32 = 1;
    pub const kObservable: i32 = 2;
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
    pub base: ChangeTrackingSnapshotTable_eb02,
    pub graph_: *const Graph,
    pub block_to_snapshot_mapping_: GrowingBlockSidetable<__Cr_optional_Snapshot_e77b4>,
    pub key_mapping_: ZoneAbslFlatHashMap_pair_OpIndex_i32_a1a7,
    /// In `active_keys_`, we track the keys of all stores that arge gc-observable
    /// or unobservable. Keys that are mapped to the default value (observable) are
    /// removed from the `active_keys_`.
    pub active_keys_: ZoneIntrusiveSet<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>,
    pub current_block_: *const Block,
    /// {successor_snapshots_} and {temp_key_vector_} are used as temporary vectors
    /// inside functions. We store them as members to avoid reallocation.
    pub successor_snapshots_: internal_ZoneVector_Snapshot_5999f,
}

impl MaybeRedundantStoresTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashMap_pair_OpIndex_i32_a1a7::internal_dtor_1916a(&raw mut (*this).key_mapping_);
        ChangeTrackingSnapshotTable_eb02::dtor::<12, 12>(this as *mut ChangeTrackingSnapshotTable_eb02);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *const Graph, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_eb02::ctor(this as *mut ChangeTrackingSnapshotTable_eb02, zone);
        (*this).graph_ = graph;
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_e77b4>::new(zone);
        ZoneAbslFlatHashMap_pair_OpIndex_i32_a1a7::internal_ctor_Zone_ptr_usize_b0273(
            &raw mut (*this).key_mapping_,
            zone,
            0,
        );
        ZoneIntrusiveSet::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::ctor(
            &raw mut (*this).active_keys_,
            zone,
            MaybeRedundantStoresTable_GetActiveKeysIndex { _empty: 0 },
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).successor_snapshots_ = internal_ZoneVector_Snapshot_5999f::new(zone);
    }

    #[inline]
    pub unsafe fn OnValueChange(
        this: *mut Self,
        key: SnapshotTableKey_0019,
        old_value: StoreObservability,
        new_value: StoreObservability,
    ) {
        if new_value == store_observability::kObservable {
            IntrusiveSet::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::Remove_SnapshotTableKey_0019(&raw mut (*this).active_keys_.base, key);
        } else if old_value == store_observability::kObservable {
            IntrusiveSet::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::Add_SnapshotTableKey_0019(&raw mut (*this).active_keys_.base, key);
        }
    }

    #[inline]
    pub unsafe fn BeginBlock(this: *mut Self, block: *const Block) {
        // Seal the current block first.
        if !SnapshotTable_8e6a::IsSealed(this as *mut SnapshotTable_8e6a) {
            // If we bind a new block while the previous one is still unsealed, we
            // finalize it.
            Self::Seal(this, std::ptr::null_mut::<bool>());
        }
        // Collect the snapshots of all successors.
        {
            let mut successors = rt::room!(base_SmallVector_fb147<*mut Block, 4>);
            SuccessorBlocks(
                &raw mut successors,
                Block::turboshaft_LastOperation_Graph_ref_const_7c866(block, (*this).graph_),
            );
            let _successors = rt::guard(&raw mut successors);
            internal_ZoneVector_Snapshot_5999f::internal_clear_b4641(&raw mut (*this).successor_snapshots_);
            for at_1 in rt::each(
                <base_SmallVector_fb147<*mut Block, 4>>::begin(&raw mut successors),
                <base_SmallVector_fb147<*mut Block, 4>>::end(&raw mut successors),
            ) {
                let successor = *at_1 as *const Block;
                let mut successor_snapshot =
                    *GrowingSidetable::<__Cr_optional_Snapshot_e77b4, BlockIndex>::detail_op_index_BlockIndex_8a14b(
                        &raw mut (*this).block_to_snapshot_mapping_.base,
                        Block::index(successor),
                    );
                // When we visit the loop for the first time, the loop header hasn't
                // been visited yet, so we ignore it.
                if !successor_snapshot.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    continue;
                }
                internal_ZoneVector_Snapshot_5999f::internal_push_back_T_8c5cf(
                    &raw mut (*this).successor_snapshots_,
                    __Cr_optional_Snapshot_e77b4::__Cr_op_deref_67575(&raw mut successor_snapshot),
                );
            }
        }
        // Start a new snapshot for this block by merging information from
        // successors.
        ChangeTrackingSnapshotTable_eb02::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_241bb(
            this as *mut ChangeTrackingSnapshotTable_eb02,
            base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<StoreObservability, MaybeRedundantStoresKeyData>>(
                &raw mut (*this).successor_snapshots_,
            )
            .to_Vector_const_Snapshot(),
            &MaybeRedundantStoresTable_BeginBlock_Lambda { _empty: 0 },
        );
        (*this).current_block_ = block;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeRedundantStoresTable_BeginBlock_Lambda {
    pub _empty: u8,
}

impl MaybeRedundantStoresTable_BeginBlock_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey_0019,
        successors: base_Vector_d161b<i32>,
    ) -> StoreObservability {
        let new_observability = *max_element_const_StoreObservability_ptr(successors.begin(), successors.end());
        new_observability
    }
}

impl MaybeRedundantStoresTable {
    #[inline]
    pub unsafe fn GetObservability(this: *mut Self, base: OpIndex, offset: i32, size: u8) -> StoreObservability {
        let mut key = Self::map_to_key(this, base, offset, size);
        if (*SnapshotTableKey_0019::data(&raw mut key)).size < size {
            return store_observability::kObservable;
        }
        *SnapshotTable_8e6a::turboshaft_Get_T_const_6e83d(this as *const SnapshotTable_8e6a, key)
    }

    #[inline]
    pub unsafe fn MarkStoreAsUnobservable(this: *mut Self, base: OpIndex, offset: i32, size: u8) {
        // We can only shadow stores to the exact same `base`+`offset` and keep
        // everything else because they might or might not alias.
        let mut key = Self::map_to_key(this, base, offset, size);
        // If the `size` we want to mark unobservable here is less than the size we
        // have seen for this key before, we do not overwrite the entire field, so
        // preceeding stores are not (fully) unobservable.
        if size < (*SnapshotTableKey_0019::data(&raw mut key)).size {
            return;
        }
        ChangeTrackingSnapshotTable_eb02::Set_SnapshotTableKey_0019(
            this as *mut ChangeTrackingSnapshotTable_eb02,
            key,
            store_observability::kUnobservable,
        );
    }

    #[inline]
    pub unsafe fn MarkPotentiallyAliasingStoresAsObservable(this: *mut Self, base: OpIndex, offset: i32) {
        // For now, we consider all stores to the same offset as potentially
        // aliasing. We might improve this to eliminate more precisely, if we have
        // some sort of aliasing information.
        let mut begin_1 = IntrusiveSet::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::begin(
            &raw const (*this).active_keys_.base,
        );
        let end_1 = IntrusiveSet::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::end(
            &raw const (*this).active_keys_.base,
        );
        while IntrusiveSet_iterator::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::op_ne(
            &raw const begin_1,
            end_1,
        ) {
            let mut key = IntrusiveSet_iterator::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::base_op_deref_96390(&raw mut begin_1);
            if (*SnapshotTableKey_0019::data(&raw mut key)).offset == offset {
                ChangeTrackingSnapshotTable_eb02::Set_SnapshotTableKey_0019(
                    this as *mut ChangeTrackingSnapshotTable_eb02,
                    key,
                    store_observability::kObservable,
                );
            }
            IntrusiveSet_iterator::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::base_op_inc_68063(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn MarkAllStoresAsObservable(this: *mut Self) {
        let mut begin_1 = IntrusiveSet::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::begin(
            &raw const (*this).active_keys_.base,
        );
        let end_1 = IntrusiveSet::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::end(
            &raw const (*this).active_keys_.base,
        );
        while IntrusiveSet_iterator::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::op_ne(
            &raw const begin_1,
            end_1,
        ) {
            let key = IntrusiveSet_iterator::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::base_op_deref_96390(&raw mut begin_1);
            ChangeTrackingSnapshotTable_eb02::Set_SnapshotTableKey_0019(
                this as *mut ChangeTrackingSnapshotTable_eb02,
                key,
                store_observability::kObservable,
            );
            IntrusiveSet_iterator::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::base_op_inc_68063(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn InvalidateBasesInRange(this: *mut Self, start: BlockIndex, end: BlockIndex) {
        let mut begin_1 = IntrusiveSet::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::begin(
            &raw const (*this).active_keys_.base,
        );
        let end_1 = IntrusiveSet::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::end(
            &raw const (*this).active_keys_.base,
        );
        while IntrusiveSet_iterator::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::op_ne(
            &raw const begin_1,
            end_1,
        ) {
            let mut key = IntrusiveSet_iterator::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::base_op_deref_96390(&raw mut begin_1);
            let base_block = Graph::BlockOf((*this).graph_, (*SnapshotTableKey_0019::data(&raw mut key)).base);
            if base_block.op_ge(start) && base_block.op_le(end) {
                ChangeTrackingSnapshotTable_eb02::Set_SnapshotTableKey_0019(
                    this as *mut ChangeTrackingSnapshotTable_eb02,
                    key,
                    store_observability::kObservable,
                );
            }
            IntrusiveSet_iterator::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::base_op_inc_68063(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn MarkAllStoresAsGCObservable(this: *mut Self) {
        let mut begin_1 = IntrusiveSet::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::begin(
            &raw const (*this).active_keys_.base,
        );
        let end_1 = IntrusiveSet::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::end(
            &raw const (*this).active_keys_.base,
        );
        while IntrusiveSet_iterator::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::op_ne(
            &raw const begin_1,
            end_1,
        ) {
            let key = IntrusiveSet_iterator::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::base_op_deref_96390(&raw mut begin_1);
            let current = *SnapshotTable_8e6a::turboshaft_Get_T_const_6e83d(this as *const SnapshotTable_8e6a, key);
            if current == store_observability::kUnobservable {
                ChangeTrackingSnapshotTable_eb02::Set_SnapshotTableKey_0019(
                    this as *mut ChangeTrackingSnapshotTable_eb02,
                    key,
                    store_observability::kGCObservable,
                );
            }
            IntrusiveSet_iterator::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::base_op_inc_68063(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn Seal(this: *mut Self, mut snapshot_has_changed: *mut bool) {
        let snapshot = GrowingSidetable::<__Cr_optional_Snapshot_e77b4, BlockIndex>::detail_op_index_BlockIndex_8a14b(
            &raw mut (*this).block_to_snapshot_mapping_.base,
            Block::index((*this).current_block_),
        );
        if snapshot_has_changed.is_null() {
            __Cr_optional_Snapshot_e77b4::__Cr_op_assign_T_444_1bbeb(
                snapshot,
                SnapshotTable_8e6a::turboshaft_Seal_6d017(this as *mut SnapshotTable_8e6a),
            );
        } else if !(*snapshot).base.base.base.base.base.__Cr_has_value_const_bef97() {
            // Finishing a loop for the 1st time; we'll always reprocess it.
            *snapshot_has_changed = true;
            __Cr_optional_Snapshot_e77b4::__Cr_op_assign_T_444_1bbeb(
                snapshot,
                SnapshotTable_8e6a::turboshaft_Seal_6d017(this as *mut SnapshotTable_8e6a),
            );
        } else {
            // Finishing a loop for the 2nd time or more; we'll reprocess it only if
            // the previous and current snapshots disagree.
            let new_snapshot = SnapshotTable_8e6a::turboshaft_Seal_6d017(this as *mut SnapshotTable_8e6a);
            *snapshot_has_changed = false;
            ChangeTrackingSnapshotTable_eb02::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_7e680(this as *mut ChangeTrackingSnapshotTable_eb02, VectorOf_265::<SnapshotTable_Snapshot<StoreObservability, MaybeRedundantStoresKeyData>>(std__initializer_list_Snapshot_a8170 { __begin_: &[*__Cr_optional_Snapshot_e77b4::__Cr_value_f7c19(snapshot), new_snapshot] as *const [SnapshotTable_Snapshot<StoreObservability, MaybeRedundantStoresKeyData>; 2] as *const SnapshotTable_Snapshot<StoreObservability, MaybeRedundantStoresKeyData>, __size_: 2 }), &MaybeRedundantStoresTable_Seal_Lambda { snapshot_has_changed: &raw mut snapshot_has_changed });
            __Cr_optional_Snapshot_e77b4::__Cr_op_assign_T_444_1bbeb(
                snapshot,
                SnapshotTable_8e6a::turboshaft_Seal_6d017(this as *mut SnapshotTable_8e6a),
            );
        }
        (*this).current_block_ = std::ptr::null::<Block>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeRedundantStoresTable_Seal_Lambda {
    pub snapshot_has_changed: *mut *mut bool,
}

impl MaybeRedundantStoresTable_Seal_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey_0019,
        successors: base_Vector_d161b<i32>,
    ) -> StoreObservability {
        if *successors.op_index(0) != *successors.op_index(1) {
            **(*this).snapshot_has_changed = true;
        }
        *max_element_const_StoreObservability_ptr(successors.begin(), successors.end())
    }
}

impl MaybeRedundantStoresTable {
    #[inline]
    pub unsafe fn map_to_key(this: *mut Self, base: OpIndex, offset: i32, size: u8) -> SnapshotTableKey_0019 {
        let mut p = pair::<OpIndex, i32>::__Cr_new_T_T_155_a811d(base, offset);
        let it = raw_hash_set_8904::find_pair_OpIndex_i32(&raw mut (*this).key_mapping_.base.base.base, &raw const p);
        if container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
            FlatHashMapPolicy_pair_OpIndex_i32_b5c0,
            Hash_pair_OpIndex_i32,
            equal_to_pair_OpIndex_i32,
            pair_1028,
            map_slot_type_pair_OpIndex_i32_36c9,
        >(
            &raw const it,
            &raw_hash_set_8904::end::<map_slot_type_pair_OpIndex_i32_36c9>(
                &raw mut (*this).key_mapping_.base.base.base,
            ),
        ) {
            return (*raw_hash_set_8904_iterator::op_arrow(&raw const it)).second;
        }
        let mut new_key = ChangeTrackingSnapshotTable_eb02::NewKey::<12>(
            this as *mut ChangeTrackingSnapshotTable_eb02,
            MaybeRedundantStoresKeyData { base, offset, size, active_keys_index: IntrusiveSetIndex::new() },
            store_observability::kObservable,
        );
        raw_hash_set_8904::emplace_b24f(&raw mut (*this).key_mapping_.base.base.base, &raw mut p, &raw mut new_key);
        new_key
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeRedundantStoresTable_GetActiveKeysIndex {
    pub _empty: u8,
}

impl MaybeRedundantStoresTable_GetActiveKeysIndex {
    #[inline]
    pub unsafe fn call(self, mut key: SnapshotTableKey_0019) -> *mut IntrusiveSetIndex {
        &raw mut (*SnapshotTableKey_0019::data(&raw mut key)).active_keys_index
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundantStoreAnalysis {
    pub graph_: *const Graph,
    pub table_: MaybeRedundantStoresTable,
    pub eliminable_stores_: *mut ZoneSet_OpIndex,
    pub mergeable_store_pairs_: *mut ZoneMap_OpIndex_usize,
    pub last_field_initialization_store_: OpIndex,
}

impl RedundantStoreAnalysis {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaybeRedundantStoresTable::dtor(&raw mut (*this).table_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *const Graph, phase_zone: *mut Zone) {
        (*this).graph_ = graph;
        MaybeRedundantStoresTable::ctor(&raw mut (*this).table_, graph, phase_zone);
        (*this).eliminable_stores_ = std::ptr::null_mut::<ZoneSet_OpIndex>();
        (*this).mergeable_store_pairs_ = std::ptr::null_mut::<ZoneMap_OpIndex_usize>();
        (*this).last_field_initialization_store_ = OpIndex::Invalid();
    }

    #[inline]
    pub unsafe fn Run(
        this: *mut Self,
        eliminable_stores: *mut ZoneSet_OpIndex,
        mergeable_store_pairs: *mut ZoneMap_OpIndex_usize,
    ) {
        (*this).eliminable_stores_ = eliminable_stores;
        (*this).mergeable_store_pairs_ = mergeable_store_pairs;
        let mut processed = Graph::block_count((*this).graph_);
        while processed > 0 {
            let block_index = BlockIndex::new_u32(processed - 1);
            let block = Graph::Get_BlockIndex_const((*this).graph_, block_index);
            Self::ProcessBlock(this, block);
            // If this block is a loop header, check if this loop needs to be
            // revisited.
            if Block::IsLoop(block) {
                let back_edge = Block::LastPredecessor(block);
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
                MaybeRedundantStoresTable::InvalidateBasesInRange(
                    &raw mut (*this).table_,
                    block_index,
                    Block::index(back_edge),
                );
                let mut needs_revisit = false;
                MaybeRedundantStoresTable::Seal(&raw mut (*this).table_, &raw mut needs_revisit);
                if needs_revisit {
                    // We need a +2 to process the backedge at the next iteration:
                    //   - the `--processed` at the end of the loop will undo a +1.
                    //   - `block_index` is computed with `processed - 1`, which will undo
                    //     another +1.
                    processed =
                        Block::index(back_edge).id().wrapping_add(RedundantStoreAnalysis_Run_kBackedgeAdjust as u32);
                }
            }
            processed = processed.wrapping_sub(1);
        }
        (*this).eliminable_stores_ = std::ptr::null_mut::<ZoneSet_OpIndex>();
        (*this).mergeable_store_pairs_ = std::ptr::null_mut::<ZoneMap_OpIndex_usize>();
    }
}

/// We need a +2 to process the backedge at the next iteration:
///   - the `--processed` at the end of the loop will undo a +1.
///   - `block_index` is computed with `processed - 1`, which will undo
///     another +1.
pub const RedundantStoreAnalysis_Run_kBackedgeAdjust: i32 = 2;

impl RedundantStoreAnalysis {
    #[inline]
    pub unsafe fn ProcessBlock(this: *mut Self, block: *const Block) {
        MaybeRedundantStoresTable::BeginBlock(&raw mut (*this).table_, block);
        let op_range = Graph::OperationIndices((*this).graph_, block);
        let mut it = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const op_range);
        while it.op_ne(iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const op_range)) {
            Graph_OpIndexIterator::op_dec(&raw mut it);
            let index = it.op_deref();
            let op = Graph::Get_const((*this).graph_, index);
            if ShouldSkipOperation(op) {
                continue;
            }
            match (*op).opcode {
                opcode::kStore => {
                    let store = Operation::Cast_const::<StoreOp>(op);
                    // TODO(nicohartmann@): Use the new effect flags to distinguish heap
                    // access once available.
                    let is_on_heap_store: bool = (*store).kind.tagged_base();
                    let is_fixed_offset_store = !StoreOp::index(store).base.valid();
                    let size = (*store).stored_rep.SizeInBytes();
                    // For now we consider only stores of fixed offsets of objects on the
                    // heap.
                    if is_on_heap_store && is_fixed_offset_store {
                        // If we're revisiting a loop, then {eliminable_stores_} and
                        // {mergeable_store_pairs_} might contain {index} because a previous
                        // visit of the loop decided that it could be eliminated/merged; we
                        // remove it now and might add it back below if it can still be
                        // eliminated.
                        set_OpIndex_c1e0::erase_OpIndex_ref(
                            (*this).eliminable_stores_ as *mut set_OpIndex_c1e0,
                            &raw const index,
                        );
                        map_OpIndex_usize_9cb4::erase_OpIndex_ref(
                            (*this).mergeable_store_pairs_ as *mut map_OpIndex_usize_9cb4,
                            &raw const index,
                        );
                        let mut is_eliminable_store = false;
                        match MaybeRedundantStoresTable::GetObservability(
                            &raw mut (*this).table_,
                            StoreOp::base(store),
                            (*store).offset,
                            size,
                        ) {
                            store_observability::kUnobservable => {
                                set_OpIndex_c1e0::__Cr_insert_OpIndex_ref_1a1ff(
                                    (*this).eliminable_stores_ as *mut set_OpIndex_c1e0,
                                    &raw const index,
                                );
                                (*this).last_field_initialization_store_ = OpIndex::Invalid();
                                is_eliminable_store = true;
                            }
                            store_observability::kGCObservable => {
                                if (*store).maybe_initializing_or_transitioning {
                                    // We cannot eliminate this store, but we mark all following
                                    // stores to the same `base+offset` as unobservable.
                                    MaybeRedundantStoresTable::MarkStoreAsUnobservable(
                                        &raw mut (*this).table_,
                                        StoreOp::base(store),
                                        (*store).offset,
                                        size,
                                    );
                                } else {
                                    set_OpIndex_c1e0::__Cr_insert_OpIndex_ref_1a1ff(
                                        (*this).eliminable_stores_ as *mut set_OpIndex_c1e0,
                                        &raw const index,
                                    );
                                    (*this).last_field_initialization_store_ = OpIndex::Invalid();
                                    is_eliminable_store = true;
                                }
                            }
                            store_observability::kObservable => {
                                // We cannot eliminate this store, but we mark all following
                                // stores to the same `base+offset` as unobservable.
                                MaybeRedundantStoresTable::MarkStoreAsUnobservable(
                                    &raw mut (*this).table_,
                                    StoreOp::base(store),
                                    (*store).offset,
                                    size,
                                );
                            }
                            _ => {}
                        }
                        // Try to merge 2 consecutive 32-bit stores into a single 64-bit
                        // one.
                        if !is_eliminable_store
                            && (*store).maybe_initializing_or_transitioning
                            && (*store).kind.op_eq(LoadOp_Kind::TaggedBase())
                            && (*store).write_barrier == kNoWriteBarrier
                            && (*store).stored_rep.IsCompressibleTagged()
                        {
                            if (*this).last_field_initialization_store_.valid()
                                && Graph::NextIndex((*this).graph_, index)
                                    .op_eq((*this).last_field_initialization_store_)
                            {
                                let store0 = store;
                                let store1 = Operation::Cast_const::<StoreOp>(Graph::Get_const(
                                    (*this).graph_,
                                    (*this).last_field_initialization_store_,
                                ));
                                let mut low = Self::TryGetRawUint32Constant(this, StoreOp::value(store0));
                                let mut high = Self::TryGetRawUint32Constant(this, StoreOp::value(store1));
                                // TODO(dmercadier): for now, we only apply this optimization
                                // when storing read-only values, because otherwise the GC will
                                // lose track of Handles when we convert them to a raw Word64.
                                // However, if we were to keep the reloc info up-to-date, then
                                // this might work for any object. To do this, we might need to
                                // delay this optimization to later (instruction selector for
                                // instance).
                                if StoreOp::base(store0).op_eq(StoreOp::base(store1))
                                    && high.base.base.base.base.base.__Cr_has_value_const_bef97()
                                    && low.base.base.base.base.base.__Cr_has_value_const_bef97()
                                    && (*store1).offset.wrapping_sub((*store0).offset) == 4
                                {
                                    let merged = make_uint64(
                                        *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut high),
                                        *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut low),
                                    );
                                    map_OpIndex_usize_9cb4::insert_pair_const_OpIndex_usize_ref(
                                        (*this).mergeable_store_pairs_ as *mut map_OpIndex_usize_9cb4,
                                        &mut pair::<OpIndex, usize>::__Cr_new_T_T_155_a811d(index, merged),
                                    );
                                    set_OpIndex_c1e0::__Cr_insert_OpIndex_ref_1a1ff(
                                        (*this).eliminable_stores_ as *mut set_OpIndex_c1e0,
                                        &raw const (*this).last_field_initialization_store_,
                                    );
                                    (*this).last_field_initialization_store_ = OpIndex::Invalid();
                                }
                            } else {
                                (*this).last_field_initialization_store_ = index;
                            }
                        }
                    }
                }
                opcode::kLoad => {
                    let load = Operation::Cast_const::<LoadOp>(op);
                    // TODO(nicohartmann@): Use the new effect flags to distinguish heap
                    // access once available.
                    let is_on_heap_load: bool = (*load).kind.tagged_base();
                    let is_fixed_offset_load = !LoadOp::index(load).base.valid();
                    // For now we consider only loads of fields of objects on the heap.
                    if is_on_heap_load {
                        if is_fixed_offset_load {
                            MaybeRedundantStoresTable::MarkPotentiallyAliasingStoresAsObservable(
                                &raw mut (*this).table_,
                                LoadOp::base(load),
                                (*load).offset,
                            );
                        } else {
                            // A dynamically indexed load might alias any fixed offset.
                            MaybeRedundantStoresTable::MarkAllStoresAsObservable(&raw mut (*this).table_);
                        }
                    }
                }
                _ => {
                    let effects = Operation::Effects(op);
                    if effects.can_read_mutable_memory() {
                        MaybeRedundantStoresTable::MarkAllStoresAsObservable(&raw mut (*this).table_);
                    } else if effects.requires_consistent_heap() {
                        MaybeRedundantStoresTable::MarkAllStoresAsGCObservable(&raw mut (*this).table_);
                    }
                }
            }
        }
    }

    /// If {index} is a non-movable constant (ie, either a Int32/Smi or a read-only
    /// HeapObject), then returns its value as a uint32_t.
    #[inline]
    pub unsafe fn TryGetRawUint32Constant(this: *mut Self, index: OpIndex) -> __Cr_optional_15d95<u32> {
        let cst = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(Graph::Get_const(
            (*this).graph_,
            index,
        ));
        if cst.is_null() {
            return __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
        }
        match (*cst).kind {
            constant_op_kind::kWord32 => {
                return __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(ConstantOp::word32(cst));
            }
            constant_op_kind::kSmi => {
                return __Cr_optional_15d95::<u32>::__Cr_new_usize_0_usize_ref_389_f7184(
                    ConstantOp::smi(cst).base.ptr(),
                );
            }
            constant_op_kind::kHeapObject | constant_op_kind::kCompressedHeapObject => {
                if HeapLayout::InReadOnlySpace(ConstantOp::handle(cst).internal_op_deref_const_34859()) {
                    return __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(HeapObject::ptr(
                        ConstantOp::handle(cst).internal_op_arrow_const_3ce6b().op_arrow(),
                    ) as u32);
                } else {
                    return __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
                }
            }
            constant_op_kind::kWord64
            | constant_op_kind::kFloat32
            | constant_op_kind::kFloat64
            | constant_op_kind::kNumber
            | constant_op_kind::kTaggedIndex
            | constant_op_kind::kExternal
            | constant_op_kind::kTrustedHeapObject
            | constant_op_kind::kRelocatableWasmCall
            | constant_op_kind::kRelocatableWasmStubCall
            | constant_op_kind::kRelocatableWasmIndirectCallTarget
            | constant_op_kind::kRelocatableWasmCanonicalSignatureId
            | constant_op_kind::kRelocatableWasmCodePointer => return __Cr_optional_15d95::<u32>::__Cr_new_dfa05(),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreStoreEliminationReducer<Next> {
    pub base: Next,
    pub analysis_: RedundantStoreAnalysis,
    pub eliminable_stores_: ZoneSet_OpIndex,
    pub mergeable_store_pairs_: ZoneMap_OpIndex_usize,
}

impl StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab> {
    #[inline]
    pub unsafe fn turboshaft_ctor_25479(this: *mut Self) {
        WasmJSLoweringReducer_a4ab::ctor(this as *mut WasmJSLoweringReducer_a4ab);
        RedundantStoreAnalysis::ctor(
            &raw mut (*this).analysis_,
            Assembler_GraphVisitor_46d9::input_graph(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
            Assembler_GraphVisitor_46d9::phase_zone(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
        );
        ZoneSet_OpIndex::ctor(
            &raw mut (*this).eliminable_stores_,
            Assembler_GraphVisitor_46d9::phase_zone(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
        );
        ZoneMap_OpIndex_usize::ctor(
            &raw mut (*this).mergeable_store_pairs_,
            Assembler_GraphVisitor_46d9::phase_zone(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_969d9(this: *mut Self) {
        ZoneMap_OpIndex_usize::dtor(&raw mut (*this).mergeable_store_pairs_);
        ZoneSet_OpIndex::internal_dtor_76297(&raw mut (*this).eliminable_stores_);
        RedundantStoreAnalysis::dtor(&raw mut (*this).analysis_);
        WasmJSLoweringReducer_a4ab::dtor(this as *mut WasmJSLoweringReducer_a4ab);
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphStore_OpIndex_StoreOp_ref_2e7fd(
        this: *mut Self,
        ig_index: OpIndex,
        store: *const StoreOp,
    ) -> OpIndex {
        if ShouldSkipOptimizationStep() {
            return UniformReducerAdapter::<ValueNumberingReducer_5f26>::turboshaft_ReduceInputGraphStore_OpIndex_StoreOp_ref_a692b(this as *mut UniformReducerAdapter<ValueNumberingReducer_5f26>, ig_index, store);
        }
        if set_OpIndex_c1e0::count_OpIndex_ref(&raw const (*this).eliminable_stores_.base, &raw const ig_index) > 0 {
            return OpIndex::Invalid();
        } else if map_OpIndex_usize_9cb4::count(&raw const (*this).mergeable_store_pairs_.base, &raw const ig_index) > 0
        {
            let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Word64Constant_usize_4c5d4(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this))
                    .base_GraphVisitor_d752
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                *map_OpIndex_usize_9cb4::op_index_OpIndex_ref(
                    &raw mut (*this).mergeable_store_pairs_.base,
                    &raw const ig_index,
                ),
            )
            .base;
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_83f03(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, GraphVisitor::<MaglevAssertTypesReducer_48ed>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_df0b1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752, StoreOp::base(store), -1), value, LoadOp_Kind::TaggedBase(), MemoryRepresentation::Uint64(), kNoWriteBarrier, (*store).offset, false, kTrustedPointerNullTag);
            return OpIndex::Invalid();
        }
        UniformReducerAdapter::<ValueNumberingReducer_5f26>::turboshaft_ReduceInputGraphStore_OpIndex_StoreOp_ref_a692b(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_5f26>,
            ig_index,
            store,
        )
    }
}

impl<Next: Copy> StoreStoreEliminationReducer<Next> {
    #[inline]
    pub unsafe fn Asm<T: Copy>(this: *mut Self) -> *mut T {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut T
    }

    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        if (*v8_flags.p()).turbo_store_elimination.to_bool() {
            RedundantStoreAnalysis::Run(
                &raw mut (*this).analysis_,
                &raw mut (*this).eliminable_stores_,
                &raw mut (*this).mergeable_store_pairs_,
            );
        }
    }
}
