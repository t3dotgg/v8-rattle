// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/late-load-elimination-reducer.cc, src/compiler/turboshaft/late-load-elimination-reducer.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::cout;
use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__optional::optional::{
    __Cr___optional_storage_base_Snapshot_90d5f, __Cr_optional_15d95, optional_SnapshotTableKey_bool_NoKeyData,
};
use crate::lib::__tree::{__tree_iterator_96fd, __tree_node_97bc};
use crate::lib::__utility::pair::{
    __Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, __Cr_get_T_616_631ff, __Cr_get_T_616_81f49, pair,
    pair_const_OpIndex_0ba2, pair_const_i32_9ae8,
};
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_c0603, __map_iterator, map_OpIndex_5337};
use crate::src::base::container_utils::{all_equal_Vector_const_OpIndex, all_of_Vector_const_bool};
use crate::src::base::doubly_threaded_list::{DoublyThreadedList, DoublyThreadedList_iterator};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_map::{
    SmallMap_map_OpIndex_OpIndex_4_equal_key, SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator,
};
use crate::src::base::vector::{base_VectorOf_T_256_de741, base_Vector_d161b};
use crate::src::compiler::heap_refs::{MapRef, ObjectRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::analyzer_iterator::AnalyzerIterator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, Assembler_GraphVisitor_0103, Assembler_GraphVisitor_0a00, Assembler_GraphVisitor_23d7,
    EmitProjectionReducer, GraphEmitter_12b0, GraphEmitter_7f85, GraphEmitter_fd6c, ReducerBase,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::copying_phase::{GraphVisitor, GraphVisitor_7001, GraphVisitor_98b2};
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OpIndexIterator, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{
    Float, None_, OpIndex, OptionalOpIndex, UntaggedUnion, V, Word, op_eq_OptionalOpIndex,
};
use crate::src::compiler::turboshaft::loop_finder::LoopFinder;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::LoopStackCheckElisionReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer, MachineOptimizationReducer_7662,
};
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, AssumeMapOp, AtomicRMWOp, CallOp, ChangeOp, ConstantOp, FrameStateOp, GotoOp, LoadOp,
    LoadTrustedPointerOp, OpMaskT_ChangeOp_da8f, OpMaskT_TaggedBitcastOp_190f, Operation, OperationT, SaturatedUint8,
    ShouldSkipOperation, StoreOp, TaggedBitcastOp, TryGetBuiltinId, WordBinopOp, constant_op_kind, op_shl_OpIndex,
    opcode, opcode_, turboshaft_mask_73b94, turboshaft_mask_93ab5,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, turboshaft_pipeline_kind};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, op_eq, op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::{
    FixedBlockSidetable, FixedOpIndexSidetable, detail_FixedSidetable_optional_Snapshot_BlockIndex_93324,
};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable_24f2, NoChangeCallback, NoKeyData, SnapshotTable, SnapshotTableKey,
    SnapshotTable_Snapshot, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b,
};
use crate::src::compiler::turboshaft::snapshot_table_opindex::SparseOpIndexSnapshotTable;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducer_5969, ValueNumberingReducer_60ea, ValueNumberingReducer_dc90,
};
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer_4963;
use crate::src::flags::flags::v8_flags;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSet_MapRef_const_iterator};
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMap_MemoryAddress_a987, ZoneAbslFlatHashMap_OpIndex_BaseData_77c1, ZoneAbslFlatHashMap_i32_7138,
    ZoneVector, internal_ZoneVector_Snapshot_c8fb9,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapPolicy_OpIndex_2593, FlatHashMapPolicy_i32_2a0c,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    map_slot_type, map_slot_type_OpIndex_10c9, map_slot_type_i32_ec83,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_iterator_ref_iterator_ref_929b3, container_internal_op_ne_iterator_ref_iterator_ref_258f9,
    raw_hash_set_5e65, raw_hash_set_5e65_iterator, raw_hash_set_6103_iterator, raw_hash_set_78a6,
    raw_hash_set_78a6_iterator, raw_hash_set_795e, raw_hash_set_795e_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashStateBase_MixingHashState, MixingHashState};
use rt::offset_of;

pub unsafe fn op_shl(os: *mut ostream, mem: *const MemoryAddress) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(
        crate::src::compiler::turboshaft::representations::op_shl(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                crate::src::compiler::turboshaft::index::op_shl(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_OpIndex(
                                            op_shl_char_traits_i8_i8_ptr(os, c"MemoryAddress{base=".as_ptr()),
                                            (*mem).base,
                                        ),
                                        c", index=".as_ptr(),
                                    ),
                                    (*mem).index,
                                ),
                                c", offset=".as_ptr(),
                            ),
                            (*mem).offset,
                        ),
                        c", elem_size_log2=".as_ptr(),
                    ),
                    (*mem).element_size_log2 as u32,
                ),
                c", repr=".as_ptr(),
            ),
            (*mem).representation,
        ),
        c"}".as_ptr(),
    )
}

impl LateLoadEliminationAnalyzer {
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(loop_finder, LoopFinder);
        LoopFinder::ctor(loop_finder, (*this).phase_zone_, (*this).graph_, EnumSet::<u8, i8>::base_new_cc213());
        let _loop_finder = rt::guard(loop_finder);
        rt::local!(iterator, AnalyzerIterator);
        AnalyzerIterator::ctor(iterator, (*this).phase_zone_, (*this).graph_, loop_finder);
        let _iterator = rt::guard(iterator);
        let mut compute_start_snapshot = true;
        while AnalyzerIterator::HasNext(iterator) {
            let block = AnalyzerIterator::Next(iterator);
            Self::ProcessBlock(this, block, compute_start_snapshot);
            compute_start_snapshot = true;
            // Consider re-processing for loops.
            let last =
                Operation::turboshaft_TryCast_1029_2b969::<GotoOp, { OperationT::<GotoOp>::turboshaft_opcode_ae64e }>(
                    Block::turboshaft_LastOperation_Graph_ref_const_70277(block, (*this).graph_),
                ) as *const GotoOp;
            if !last.is_null() {
                if Block::IsLoop((*last).destination)
                    && Block::LastPredecessor((*last).destination) as *const Block == block
                {
                    let loop_header = (*last).destination as *const Block;
                    // {block} is the backedge of a loop. We recompute the loop header's
                    // initial snapshots, and if they differ from its original snapshot,
                    // then we revisit the loop.
                    if Self::BeginBlock_1(this, loop_header) {
                        // We set the snapshot of the loop's 1st predecessor to the newly
                        // computed snapshot. It's not quite correct, but this predecessor
                        // is guaranteed to end with a Goto, and we are now visiting the
                        // loop, which means that we don't really care about this
                        // predecessor anymore.
                        // The reason for saving this snapshot is to prevent infinite
                        // looping, since the next time we reach this point, the backedge
                        // snapshot could still invalidate things from the forward edge
                        // snapshot. By restricting the forward edge snapshot, we prevent
                        // this.
                        let loop_1st_pred =
                            Block::NeighboringPredecessor(Block::LastPredecessor(loop_header)) as *const Block;
                        Self::FinishBlock(this, loop_1st_pred);
                        // And we start a new fresh snapshot from this predecessor.
                        let mut pred_snapshots =
                            *detail_FixedSidetable_optional_Snapshot_BlockIndex_93324::op_index_BlockIndex(
                                &raw mut (*this).block_to_snapshot_mapping_.base,
                                Block::index(loop_1st_pred),
                            );
                        <SnapshotTable<bool>>::StartNewSnapshot(
                            &raw mut (*this).non_aliasing_objects_.base,
                            (*__Cr_optional_15d95::<LateLoadEliminationAnalyzer_Snapshot>::__Cr_op_arrow_35013(
                                &raw mut pred_snapshots,
                            ))
                            .alias_snapshot,
                            &NoChangeCallback { _empty: 0 },
                        );
                        <SnapshotTable<MapMaskAndOr>>::StartNewSnapshot(
                            &raw mut (*this).object_maps_.base,
                            (*__Cr_optional_15d95::<LateLoadEliminationAnalyzer_Snapshot>::__Cr_op_arrow_35013(
                                &raw mut pred_snapshots,
                            ))
                            .maps_snapshot,
                            &NoChangeCallback { _empty: 0 },
                        );
                        ChangeTrackingSnapshotTable_24f2::turboshaft_StartNewSnapshot_Snapshot_8ae30(
                            &raw mut (*this).memory_.base,
                            (*__Cr_optional_15d95::<LateLoadEliminationAnalyzer_Snapshot>::__Cr_op_arrow_35013(
                                &raw mut pred_snapshots,
                            ))
                            .memory_snapshot,
                        );
                        AnalyzerIterator::MarkLoopForRevisit(iterator);
                        compute_start_snapshot = false;
                    } else {
                        Self::SealAndDiscard(this);
                    }
                }
            }
        }
        let mut total_use_counts =
            FixedOpIndexSidetable::<SaturatedUint8>::turboshaft_new_usize_Zone_ptr_Graph_ptr_d3faf(
                Graph::op_id_count((*this).graph_) as usize,
                (*this).phase_zone_,
                (*this).graph_,
            );
        // Incorpoare load elimination decisions into int32-truncation data.
        let mut it = map_OpIndex_5337::begin::<__tree_node_97bc>(&raw mut (*this).int32_truncated_loads_);
        while __Cr_op_ne_T_T_c0603::<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key, __tree_node_97bc>(
            it,
            map_OpIndex_5337::end::<__tree_node_97bc>(&raw mut (*this).int32_truncated_loads_),
        ) {
            let load_idx = (*__map_iterator::<__tree_iterator_96fd>::__Cr_op_arrow_const_f7497(&raw const it)).first;
            let truncations =
                &raw mut (*__map_iterator::<__tree_iterator_96fd>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            let replacement = Self::GetReplacement(this, load_idx);
            // We distinguish a few different cases.
            if !replacement.IsLoadElimination() {
                // Case 1: This load is not going to be eliminated.
                SaturatedUint8::op_add_assign(
                    FixedOpIndexSidetable::<SaturatedUint8>::op_index(&raw mut total_use_counts, load_idx),
                    (*Graph::Get((*this).graph_, load_idx)).saturated_use_count,
                );
                // Check if all uses we know so far, are all truncating uses.
                if (*FixedOpIndexSidetable::<SaturatedUint8>::op_index(&raw mut total_use_counts, load_idx))
                    .IsSaturated()
                    || (*FixedOpIndexSidetable::<SaturatedUint8>::op_index(&raw mut total_use_counts, load_idx))
                        .GetUnsaturated() as usize
                        > SmallMap_map_OpIndex_OpIndex_4_equal_key::size(truncations)
                {
                    // We do know that we cannot int32-truncate this load, so eliminate
                    // it from the candidates.
                    map_OpIndex_5337::erase___map_iterator_1c6c(
                        &raw mut (*this).int32_truncated_loads_,
                        __map_iterator::<__tree_iterator_96fd>::op_post_inc(&raw mut it, 0),
                    );
                    continue;
                }
                // Otherwise, keep this candidate.
                __map_iterator::<__tree_iterator_96fd>::op_inc(&raw mut it);
            } else {
                let replaced_by_idx = replacement.replacement();
                let replaced_by = Graph::Get((*this).graph_, replaced_by_idx) as *const Operation;
                if !Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<LoadOp>::turboshaft_opcode_52898 }>(
                    replaced_by,
                ) {
                    // Case 2: This load is replaced by a non-load (e.g. by the value
                    // stored that the load would read). This load cannot be truncated
                    // (because we are not going to have a load anymore), so eliminate it
                    // from the candidates.
                    map_OpIndex_5337::erase___map_iterator_1c6c(
                        &raw mut (*this).int32_truncated_loads_,
                        __map_iterator::<__tree_iterator_96fd>::op_post_inc(&raw mut it, 0),
                    );
                } else {
                    // Case 3: This load is replaced by another load, so the truncating
                    // and the total uses have to be merged into the replacing use.
                    let it2 = map_OpIndex_5337::find_OpIndex_ref(
                        &raw mut (*this).int32_truncated_loads_,
                        &raw const replaced_by_idx,
                    );
                    if __Cr_op_eq_T_T_414b9::<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key, __tree_node_97bc>(
                        it2,
                        map_OpIndex_5337::end::<__tree_node_97bc>(&raw mut (*this).int32_truncated_loads_),
                    ) {
                        // Case 3a: The replacing load is not tracked, so we assume it has
                        // non-truncating uses, so we can also ignore this load.
                        map_OpIndex_5337::erase___map_iterator_1c6c(
                            &raw mut (*this).int32_truncated_loads_,
                            __map_iterator::<__tree_iterator_96fd>::op_post_inc(&raw mut it, 0),
                        );
                    } else {
                        // Case 3b: The replacing load might have be a candidate for int32
                        // truncation, we merge the information into that load.
                        SaturatedUint8::op_add_assign(
                            FixedOpIndexSidetable::<SaturatedUint8>::op_index(
                                &raw mut total_use_counts,
                                replaced_by_idx,
                            ),
                            (*Graph::Get((*this).graph_, load_idx)).saturated_use_count,
                        );
                        SmallMap_map_OpIndex_OpIndex_4_equal_key::insert_iterator(
                            &raw mut (*__map_iterator::<__tree_iterator_96fd>::__Cr_op_arrow_const_f7497(
                                &raw const it2,
                            ))
                            .second,
                            SmallMap_map_OpIndex_OpIndex_4_equal_key::begin(truncations),
                            SmallMap_map_OpIndex_OpIndex_4_equal_key::end(truncations),
                        );
                        map_OpIndex_5337::erase___map_iterator_1c6c(
                            &raw mut (*this).int32_truncated_loads_,
                            __map_iterator::<__tree_iterator_96fd>::op_post_inc(&raw mut it, 0),
                        );
                    }
                }
            }
        }
        // We have prepared everything and now extract the necessary replacement
        // information.
        let mut begin_1 = map_OpIndex_5337::begin::<__tree_node_97bc>(&raw mut (*this).int32_truncated_loads_);
        let end_1 = map_OpIndex_5337::end::<__tree_node_97bc>(&raw mut (*this).int32_truncated_loads_);
        while __Cr_op_ne_T_T_c0603::<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key, __tree_node_97bc>(
            begin_1, end_1,
        ) {
            'next: {
                let parts = __map_iterator::<__tree_iterator_96fd>::__Cr_op_deref_const_c8ca7(&raw const begin_1)
                    as *const pair<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key>;
                let load_idx = __Cr_get_T_604_b0417::<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key>(parts);
                let int32_truncations =
                    __Cr_get_T_604_94f2d::<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key>(parts);
                if SmallMap_map_OpIndex_OpIndex_4_equal_key::empty(int32_truncations) {
                    break 'next;
                }
                if (*FixedOpIndexSidetable::<SaturatedUint8>::op_index(&raw mut total_use_counts, *load_idx))
                    .Is(SmallMap_map_OpIndex_OpIndex_4_equal_key::size(int32_truncations) as i32)
                {
                    // All uses of this load are int32-truncating loads, so we replace them.
                    let mut begin_2 = SmallMap_map_OpIndex_OpIndex_4_equal_key::begin_const(int32_truncations);
                    let end_2 = SmallMap_map_OpIndex_OpIndex_4_equal_key::end_const(int32_truncations);
                    while !SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator::base_op_eq_const_iterator_ref_const_181a5(&raw const begin_2, &raw const end_2) {
                        let parts_2 = *SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator::base_op_deref_const_4b696(&raw const begin_2);
                        let change_idx = __Cr_get_T_616_81f49::<OpIndex, OpIndex>(&raw const parts_2);
                        let bitcast_idx = __Cr_get_T_616_631ff::<OpIndex, OpIndex>(&raw const parts_2);
                        *FixedOpIndexSidetable::<LoadEliminationReplacement>::op_index(&raw mut (*this).replacements_, *change_idx) = LoadEliminationReplacement::Int32TruncationElimination(*load_idx);
                        *FixedOpIndexSidetable::<LoadEliminationReplacement>::op_index(&raw mut (*this).replacements_, *bitcast_idx) = LoadEliminationReplacement::TaggedBitcastElimination();
                        *FixedOpIndexSidetable::<LoadEliminationReplacement>::op_index(&raw mut (*this).replacements_, *load_idx) = LoadEliminationReplacement::TaggedLoadToInt32Load();
                        SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator::base_op_inc_c565b(&raw mut begin_2);
                    }
                }
            }
            __map_iterator::<__tree_iterator_96fd>::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn ProcessBlock(this: *mut Self, block: *const Block, compute_start_snapshot: bool) {
        if compute_start_snapshot {
            Self::BeginBlock_0(this, block);
        }
        if Block::IsLoop(block) && Self::BackedgeHasSnapshot(this, block) {
            // Update the associated snapshot for the forward edge with the merged
            // snapshot information from the forward- and backward edge.
            // This will make sure that when evaluating whether a loop needs to be
            // revisited, the inner loop compares the merged state with the backedge
            // preventing us from exponential revisits for loops where the backedge
            // invalidates loads which are eliminatable on the forward edge.
            Self::StoreLoopSnapshotInForwardPredecessor(this, block);
        }
        let range_1 = Graph::OperationIndices((*this).graph_, block);
        let mut begin_1 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let op_idx = begin_1.op_deref();
                let op = Graph::Get((*this).graph_, op_idx);
                if ShouldSkipOptimizationStep() {
                    break 'next;
                }
                if ShouldSkipOperation(op) {
                    break 'next;
                }
                match (*op).opcode {
                    opcode::kLoadTrustedPointer => {
                        if (*v8_flags.p()).turboshaft_trusted_load_elimination.to_bool() {
                            Self::ProcessTrustedLoad(this, op_idx, Operation::Cast::<LoadTrustedPointerOp>(op));
                        }
                    }
                    opcode::kLoad => {
                        // Eliminate load or update state
                        Self::ProcessLoad(this, op_idx, Operation::Cast::<LoadOp>(op));
                    }
                    opcode::kStore => {
                        // Update state (+ maybe invalidate aliases)
                        Self::ProcessStore(this, op_idx, Operation::Cast::<StoreOp>(op));
                    }
                    opcode::kAllocate => {
                        // Create new non-alias
                        Self::ProcessAllocate(this, op_idx, Operation::Cast::<AllocateOp>(op));
                    }
                    opcode::kCall => {
                        // Invalidate state (+ maybe invalidate aliases)
                        Self::ProcessCall(this, op_idx, Operation::Cast::<CallOp>(op));
                    }
                    opcode::kAssumeMap => {
                        // Update known maps
                        Self::ProcessAssumeMap(this, op_idx, Operation::Cast::<AssumeMapOp>(op));
                    }
                    opcode::kChange => {
                        // Check for tagged -> word32 load replacement
                        Self::ProcessChange(this, op_idx, Operation::Cast::<ChangeOp>(op));
                    }
                    opcode::kWordBinop => {
                        // A WordBinop should never invalidate aliases (since the only time when
                        // it should take a non-aliasing object as input is for Smi checks).
                        Self::DcheckWordBinop(this, op_idx, Operation::Cast::<WordBinopOp>(op));
                    }
                    opcode::kFrameState
                    | opcode::kDeoptimizeIf
                    | opcode::kComparison
                    | opcode::kTrapIf
                    | opcode::kWasmTrap => {
                        // We explicitly break for these opcodes so that we don't call
                        // InvalidateAllNonAliasingInputs on their inputs, since they don't
                        // really create aliases. (and also, they don't write so it's
                        // fine to break)
                    }
                    opcode::kDeoptimize | opcode::kReturn => {
                        // We explicitly break for these opcodes so that we don't call
                        // InvalidateAllNonAliasingInputs on their inputs, since they are block
                        // terminators without successors, meaning that it's not useful for the
                        // rest of the analysis to invalidate anything here.
                    }
                    opcode::kAtomicRMW => {
                        Self::ProcessAtomicRMW(this, op_idx, Operation::Cast::<AtomicRMWOp>(op));
                    }
                    opcode::kCatchBlockBegin => {
                        // Throwing an exception can have arbitrary side effects (e.g., via
                        // debugger pause-on-exception), even when the throwing operation itself
                        // does not have `can_write` effects on its non-throwing path.
                        MemoryContentTable::InvalidateMaybeAliasing(
                            &raw mut (*this).memory_,
                            OptionalOpIndex::Nullopt(),
                        );
                    }
                    opcode::kRetain
                    | opcode::kDidntThrow
                    | opcode::kCheckException
                    | opcode::kAtomicWord32Pair
                    | opcode::kMemoryBarrier
                    | opcode::kParameter
                    | opcode::kDebugBreak
                    | opcode::kJSStackCheck
                    | opcode::kWasmStackCheck
                    | opcode::kSimd128LaneMemory
                    | opcode::kGlobalSet
                    | opcode::kArraySet
                    | opcode::kStructSet
                    | opcode::kSetStackPointer
                    | opcode::kMemoryCopy
                    | opcode::kMemoryFill
                    | opcode::kWasmIncCoverageCounter
                    | opcode::kWasmFXArgBuffer => {}
                    _ => {
                        // Operations that `can_write` should invalidate the state. All such
                        // operations should be already handled above, which means that we don't
                        // need a `if (can_write) { Invalidate(); }` here.
                        rt::check!(!Operation::Effects(op).can_write(), V8_Fatal, c"!op.Effects().can_write()");
                        Self::InvalidateAllNonAliasingInputs(this, op);
                    }
                }
                let t_2 = Operation::Effects(op);
                if t_2.can_allocate() {
                    // String maps can be invalidated by the GC. Unfortunately, there is no
                    // way to know if a particular load at offset 0 loads a string map or not.
                    // So, to be safe, we invalidate every load at offset 0 whenever we see an
                    // allocation.
                    MemoryContentTable::InvalidatePotentialLoadedStringMaps(&raw mut (*this).memory_);
                    Self::WipeAllMaps(this);
                }
            }
            Graph_OpIndexIterator::op_inc(&raw mut begin_1);
        }
        Self::FinishBlock(this, block);
    }
}

/// Returns true if replacing a Load with a RegisterRepresentation
/// {expected_reg_rep} and MemoryRepresentation of {expected_loaded_repr} with an
/// operation with RegisterRepresentation {actual} is valid. For instance,
/// replacing an operation that returns a Float64 by one that returns a Word64 is
/// not valid. Similarly, replacing a Tagged with an untagged value is probably
/// not valid because of the GC.
pub unsafe fn RepIsCompatible(
    actual: RegisterRepresentation,
    expected_reg_repr: RegisterRepresentation,
    expected_loaded_repr: MemoryRepresentation,
) -> bool {
    if expected_loaded_repr.SizeInBytes()
        != MemoryRepresentation::FromRegisterRepresentation(actual, true).SizeInBytes()
    {
        // The replacement was truncated when being stored or should be truncated
        // (or sign-extended) during the load. Since we don't have enough
        // truncations operators in Turboshaft (eg, we don't have Int32 to Int8
        // truncation), we just prevent load elimination in this case.

        // TODO(dmercadier): add more truncations operators to Turboshaft, and
        // insert the correct truncation when there is a mismatch between
        // {expected_loaded_repr} and {actual}.

        return false;
    }
    // Ideally, this should be a DCHECK, since MemoryRepresentation is part of
    // MemoryAddress, and compatible MemoryRepresentations imply compatible
    // RegisterRerpesentations. However, Turbofan sometimes creates an
    // Int64Constant/Int32Constant to represent a Smi, and then stores it with
    // Tagged MemoryRepresentation; thus we reach this point with incompatible
    // RegisterRepresentations.
    // TODO(manoskouk): Make this into a DCHECK in ProcessLoad when possible.
    op_eq_MaybeRegisterRepresentation(expected_reg_repr.base, actual.base)
}

impl LateLoadEliminationAnalyzer {
    pub unsafe fn ProcessLoad(this: *mut Self, op_idx: OpIndex, load: *const LoadOp) {
        if (*load).kind.is_atomic() && (*v8_flags.p()).wasm_shared.to_bool() {
            MemoryContentTable::InvalidateEverything(&raw mut (*this).memory_);
            return;
        }
        if !(*load).kind.load_eliminable() {
            return;
        }
        if (*load).kind.is_atomic() {
            MemoryContentTable::Invalidate_OpIndex(
                &raw mut (*this).memory_,
                LoadOp::base(load),
                LoadOp::index(load),
                (*load).offset,
            );
            return;
        }
        // We need to insert the load into the truncation mapping as a key, because
        // all loads need to be revisited during processing.
        map_OpIndex_5337::__Cr_op_index_OpIndex_ref_ce992(&raw mut (*this).int32_truncated_loads_, &raw const op_idx);
        let existing = MemoryContentTable::Find(&raw mut (*this).memory_, load);
        if existing.valid() {
            let replacement = Graph::Get((*this).graph_, existing) as *const Operation;
            if RepIsCompatible(
                *Operation::outputs_rep(replacement).op_index(0),
                *LoadOp::outputs_rep(load).op_index(0),
                (*load).loaded_rep,
            ) {
                *FixedOpIndexSidetable::<LoadEliminationReplacement>::op_index(
                    &raw mut (*this).replacements_,
                    op_idx,
                ) = LoadEliminationReplacement::LoadElimination(existing);
                return;
            }
        }
        // Reset the replacement of {op_idx} to Invalid, in case a previous visit of a
        // loop has set it to something else.
        *FixedOpIndexSidetable::<LoadEliminationReplacement>::op_index(&raw mut (*this).replacements_, op_idx) =
            LoadEliminationReplacement::None_();
        // TODO(dmercadier): if we precisely track maps, then we could know from the
        // map what we are loading in some cases. For instance, if the elements_kind
        // of the map is *_DOUBLE_ELEMENTS, then a load at offset
        // JSObject::kElementsOffset always load a FixedDoubleArray, with map
        // fixed_double_array_map.

        let base = Operation::turboshaft_TryCast_1029_2b969::<ConstantOp, { opcode_ }>(Graph::Get(
            (*this).graph_,
            LoadOp::base(load),
        )) as *const ConstantOp;
        if !base.is_null() && (*base).kind == constant_op_kind::kExternal {
            return;
        }
        MemoryContentTable::Insert_LoadOp_ref(&raw mut (*this).memory_, load, op_idx);
    }

    pub unsafe fn ProcessTrustedLoad(this: *mut Self, op_idx: OpIndex, load: *const LoadTrustedPointerOp) {
        // We need to insert the load into the truncation mapping as a key, because
        // all loads need to be revisited during processing.
        map_OpIndex_5337::__Cr_op_index_OpIndex_ref_ce992(&raw mut (*this).int32_truncated_loads_, &raw const op_idx);
        let existing = MemoryContentTable::Find_LoadTrustedPointerOp_ref(&raw mut (*this).memory_, load);
        if existing.valid() {
            // All trusted loads have the same representation and they can't alias with
            // any other loads.
            *FixedOpIndexSidetable::<LoadEliminationReplacement>::op_index(&raw mut (*this).replacements_, op_idx) =
                LoadEliminationReplacement::LoadElimination(existing);
            return;
        }
        // Reset the replacement of {op_idx} to Invalid, in case a previous visit of a
        // loop has set it to something else.
        *FixedOpIndexSidetable::<LoadEliminationReplacement>::op_index(&raw mut (*this).replacements_, op_idx) =
            LoadEliminationReplacement::None_();
        MemoryContentTable::Insert_LoadTrustedPointerOp_ref(&raw mut (*this).memory_, load, op_idx);
    }

    pub unsafe fn ProcessStore(this: *mut Self, op_idx: OpIndex, store: *const StoreOp) {
        if StoreOp::memory_order(store).base.base.base.base.base.__Cr_has_value_const_bef97()
            && (*v8_flags.p()).wasm_shared.to_bool()
        {
            // The conservative approach (easier to implement, but eliminates less): we
            // need to invalidate all addresses that could be loaded afterwards with a
            // SeqCst Load.
            MemoryContentTable::InvalidateEverything(&raw mut (*this).memory_);
            // TODO(manoskouk): The optimized approach (harder to implement, but
            // eliminates more): We need to add a field allow_seq_cst_replacement to
            // keys. We set this field to true in the beginning.  Only if this field is
            // true should a seq_cst load be eliminated. The DisallowSeqCstReplacement
            // should iterate all valid keys, and set their allow_seq_cst_replacement
            // bit to false.

            // Updating aliases if the value stored was known as non-aliasing.
            Self::InvalidateIfAlias(this, StoreOp::value(store));
            return;
        }
        // If we have a raw base and we allow those to be inner pointers, we can
        // overwrite arbitrary values and need to invalidate anything that is
        // potentially aliasing.
        let invalidate_maybe_aliasing = !(*store).kind.tagged_base()
            && (*this).raw_base_assumption_ == late_load_elimination_analyzer_raw_base_assumption::kMaybeInnerPointer;
        if invalidate_maybe_aliasing {
            MemoryContentTable::InvalidateMaybeAliasing(
                &raw mut (*this).memory_,
                OptionalOpIndex::new_OpIndex(StoreOp::base(store)),
            );
        }
        if !(*store).kind.load_eliminable() {
            return;
        }
        // Updating the known stored values.
        if !invalidate_maybe_aliasing {
            MemoryContentTable::Invalidate(&raw mut (*this).memory_, store);
        }
        MemoryContentTable::Insert(&raw mut (*this).memory_, store);
        // Updating aliases if the value stored was known as non-aliasing.
        let value = StoreOp::value(store);
        if SparseOpIndexSnapshotTable::<bool>::HasKeyFor(&raw const (*this).non_aliasing_objects_, value) {
            SparseOpIndexSnapshotTable::<bool>::Set(&raw mut (*this).non_aliasing_objects_, value, false);
        }
        // If we just stored a map, invalidate all object_maps_.
        if (*store).offset as usize == offset_of!(HeapObject, map_) && !StoreOp::index(store).base.valid() {
            Self::WipeAllMaps(this);
        }
    }

    pub unsafe fn WipeAllMaps(this: *mut Self) {
        let mut begin_1 = SparseOpIndexSnapshotTable::<MapMaskAndOr>::begin(&raw mut (*this).object_maps_);
        let end_1 = SparseOpIndexSnapshotTable::<MapMaskAndOr>::end(&raw mut (*this).object_maps_);
        while container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
            FlatHashMapPolicy_OpIndex_2593,
            Hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
            pair_const_OpIndex_0ba2,
            map_slot_type_OpIndex_10c9,
        >(&raw const begin_1, &raw const end_1)
        {
            let it = *raw_hash_set_6103_iterator::container_internal_op_deref_const_30d7d(&raw const begin_1);
            <SnapshotTable<MapMaskAndOr>>::Set_SnapshotTableKey_MapMaskAndOr_NoKeyData(
                &raw mut (*this).object_maps_.base,
                it.second,
                MapMaskAndOr { or_: 0, and_: u64::MAX as usize },
            );
            raw_hash_set_6103_iterator::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn ProcessAtomicRMW(this: *mut Self, op_idx: OpIndex, store: *const AtomicRMWOp) {
        if !(*v8_flags.p()).wasm_shared.to_bool() {
            if op_eq_MaybeRegisterRepresentation((*store).base_rep.base, RegisterRepresentation::WordPtr().base) {
                return;
            }
            MemoryContentTable::InvalidateMaybeAliasing(
                &raw mut (*this).memory_,
                OptionalOpIndex::new_OpIndex(AtomicRMWOp::base(store).base),
            );
            return;
        }
        MemoryContentTable::InvalidateEverything(&raw mut (*this).memory_);
        // Updating aliases if the value stored was known as non-aliasing.
        Self::InvalidateIfAlias(this, AtomicRMWOp::value(store));
    }

    /// Since we only loosely keep track of what can or can't alias, we assume that
    /// anything that was guaranteed to not alias with anything (because it's in
    /// {non_aliasing_objects_}) can alias with anything when coming back from the
    /// call if it was an argument of the call.
    pub unsafe fn ProcessCall(this: *mut Self, op_idx: OpIndex, op: *const CallOp) {
        let callee = Graph::Get((*this).graph_, CallOp::callee(op).base) as *const Operation;
        // Some builtins do not create aliases and do not invalidate existing
        // memory, and some even return fresh objects. For such cases, we don't
        // invalidate the state, and record the non-alias if any.
        let mut builtin_id = TryGetBuiltinId(
            Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(callee),
            (*this).broker_,
        );
        if builtin_id.__Cr_to_bool_const_b2e93() {
            match *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut builtin_id) {
                builtin::CreateShallowObjectLiteral => {
                    // This builtin creates a fresh non-aliasing object.
                    SparseOpIndexSnapshotTable::<bool>::Set(&raw mut (*this).non_aliasing_objects_, op_idx, true);
                    return;
                }
                _ => {}
            }
        }
        // Not a builtin call, or not a builtin that we know doesn't invalidate
        // memory.
        Self::InvalidateAllNonAliasingInputs(this, &raw const (*op).base.base);
        // Keep in mind that "can_write" really means "can write to already allocated
        // memory" and excludes writes to memory that the call itself allocates.
        // Hence, InvalidateAllNonAliasingInputs must be called before this can_write
        // bailout, to account for the fact that some builtins may create fresh
        // objects that copy their inputs, thus creating aliases.
        if !CallOp::Effects(op).can_write() {
            return;
        }
        // The call could modify arbitrary memory, so we invalidate every
        // potentially-aliasing object.
        MemoryContentTable::InvalidateMaybeAliasing(&raw mut (*this).memory_, OptionalOpIndex::Nullopt());
        // This call could transition objects, thus invalidating their maps.
        // TODO(dmercadier): we should only wipe unstable maps here, except that we
        // don't know which maps are stable or not because we compact maps in
        // MapMaskAndOr. I'm really not sure how much benefits this MapMaskAndOr
        // structure brings, so we could instead consider to record exact maps, in
        // which case we'd be able to only invalidate unstable ones.
        Self::WipeAllMaps(this);
    }

    /// The only time an Allocate should flow into a WordBinop is for Smi checks
    /// (which, by the way, should be removed by MachineOptimizationReducer (since
    /// Allocate never returns a Smi), but there is no guarantee that this happens
    /// before load elimination). So, there is no need to invalidate non-aliases, and
    /// we just DCHECK in this function that indeed, nothing else than a Smi check
    /// happens on non-aliasing objects.
    pub unsafe fn DcheckWordBinop(this: *mut Self, op_idx: OpIndex, binop: *const WordBinopOp) {}

    pub unsafe fn InvalidateAllNonAliasingInputs(this: *mut Self, op: *const Operation) {
        let range_1 = Operation::inputs(op);
        for input in rt::values(range_1.begin(), range_1.end()) {
            Self::InvalidateIfAlias(this, input);
        }
    }

    pub unsafe fn InvalidateIfAlias(this: *mut Self, op_idx: OpIndex) {
        let mut key =
            SparseOpIndexSnapshotTable::<bool>::TryGetKeyFor(&raw const (*this).non_aliasing_objects_, op_idx);
        if key.base.base.base.base.base.__Cr_has_value_const_bef97()
            && *<SnapshotTable<bool>>::turboshaft_Get_T_const_c099d(
                &raw const (*this).non_aliasing_objects_.base,
                *optional_SnapshotTableKey_bool_NoKeyData::__Cr_op_deref_67575(&raw mut key),
            )
        {
            <SnapshotTable<bool>>::Set_SnapshotTableKey_bool_NoKeyData(
                &raw mut (*this).non_aliasing_objects_.base,
                *optional_SnapshotTableKey_bool_NoKeyData::__Cr_op_deref_67575(&raw mut key),
                false,
            );
        }
        let frame_state = Operation::turboshaft_TryCast_1029_2b969::<
            FrameStateOp,
            { OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 },
        >(Graph::Get((*this).graph_, op_idx)) as *const FrameStateOp;
        if !frame_state.is_null() {
            // We also mark the arguments of FrameState passed on to calls as
            // potentially-aliasing, because they could be accessed by the caller with a
            // function_name.arguments[index].
            // TODO(dmercadier): this is more conservative that we'd like, since only a
            // few functions use .arguments. Using a native-context-specific protector
            // for .arguments might allow to avoid invalidating frame states' content.
            // Actually, FrameStates should know if they are inlined or not, and they
            // should know what their inputs are (ie, locals, parameters, etc.). So, we
            // should be able to inspect FrameStates and invalidate only Parameters.
            let range_1 = OperationT::<FrameStateOp>::turboshaft_inputs_const_2a652(
                frame_state as *const OperationT<FrameStateOp>,
            );
            for input in rt::values(range_1.begin(), range_1.end()) {
                Self::InvalidateIfAlias(this, input);
            }
        }
    }

    pub unsafe fn ProcessAllocate(this: *mut Self, op_idx: OpIndex, p2: *const AllocateOp) {
        SparseOpIndexSnapshotTable::<bool>::Set(&raw mut (*this).non_aliasing_objects_, op_idx, true);
    }

    pub unsafe fn ProcessAssumeMap(this: *mut Self, op_idx: OpIndex, assume_map: *const AssumeMapOp) {
        let object = AssumeMapOp::heap_object(assume_map).base;
        SparseOpIndexSnapshotTable::<MapMaskAndOr>::Set_MapMaskAndOr(
            &raw mut (*this).object_maps_,
            object,
            CombineMinMax(
                SparseOpIndexSnapshotTable::<MapMaskAndOr>::turboshaft_Get_OpIndex_const_fe996(
                    &raw const (*this).object_maps_,
                    object,
                ),
                ComputeMinMaxHash((*assume_map).maps),
            ),
        );
    }
}

pub unsafe fn IsInt32TruncatedLoadPattern(
    graph: *const Graph,
    change_idx: OpIndex,
    change: *const ChangeOp,
    bitcast_idx: *mut OpIndex,
    load_idx: *mut OpIndex,
) -> bool {
    if !Operation::turboshaft_Is_const_1005_782df::<
        { turboshaft_mask_73b94 },
        { OpMaskT_ChangeOp_da8f::turboshaft_value_07b30 },
    >(&raw const (*change).base.base.base)
    {
        return false;
    }
    let bitcast = Operation::turboshaft_TryCast_const_1024_ea395::<
        TaggedBitcastOp,
        { turboshaft_mask_93ab5 },
        { OpMaskT_TaggedBitcastOp_190f::turboshaft_value_4ec99 },
    >(Graph::Get_const(graph, ChangeOp::input::<UntaggedUnion<Word, Float>>(change).base));
    if bitcast.is_null() {
        return false;
    }
    // We require that the bitcast has no other uses. This could be slightly
    // generalized by allowing multiple int32-truncating uses, but that is more
    // expensive to detect and it is very unlikely that we ever see such a case
    // (e.g. because of GVN).
    if !(*bitcast).base.base.base.saturated_use_count.Is(1) {
        return false;
    }
    let load = Operation::turboshaft_TryCast_const_1024_c504d::<
        LoadOp,
        { OperationT::<LoadOp>::turboshaft_opcode_52898 },
    >(Graph::Get_const(graph, TaggedBitcastOp::input(bitcast)));
    if load.is_null() {
        return false;
    }
    if (*load).loaded_rep.SizeInBytesLog2() != MemoryRepresentation::Int32().SizeInBytesLog2() {
        return false;
    }
    if !bitcast_idx.is_null() {
        *bitcast_idx = ChangeOp::input::<UntaggedUnion<Word, Float>>(change).base;
    }
    if !load_idx.is_null() {
        *load_idx = TaggedBitcastOp::input(bitcast);
    }
    true
}

impl LateLoadEliminationAnalyzer {
    pub unsafe fn ProcessChange(this: *mut Self, op_idx: OpIndex, change: *const ChangeOp) {
        // We look for this special case:
        // TruncateWord64ToWord32(BitcastTaggedToWordPtrForTagAndSmiBits(Load(x))) =>
        // Load(x)
        // where the new Load uses Int32 rather than the tagged representation.
        let mut bitcast_idx = OpIndex::new();
        let mut load_idx = OpIndex::new();
        if IsInt32TruncatedLoadPattern((*this).graph_, op_idx, change, &raw mut bitcast_idx, &raw mut load_idx) {
            let to_1 = SmallMap_map_OpIndex_OpIndex_4_equal_key::op_index_OpIndex_ref(
                map_OpIndex_5337::__Cr_op_index_OpIndex_ref_ce992(
                    &raw mut (*this).int32_truncated_loads_,
                    &raw const load_idx,
                ),
                &raw const op_idx,
            );
            *to_1 = bitcast_idx;
        }
        Self::InvalidateIfAlias(this, ChangeOp::input::<UntaggedUnion<Word, Float>>(change).base);
    }

    pub unsafe fn FinishBlock(this: *mut Self, block: *const Block) {
        let mut t_2 = LateLoadEliminationAnalyzer_Snapshot {
            alias_snapshot: <SnapshotTable<bool>>::turboshaft_Seal_94597(&raw mut (*this).non_aliasing_objects_.base),
            maps_snapshot: <SnapshotTable<MapMaskAndOr>>::turboshaft_Seal_94597(&raw mut (*this).object_maps_.base),
            memory_snapshot: turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::turboshaft_Seal_6d017(
                &raw mut (*this).memory_.base.base,
            ),
        };
        __Cr_optional_15d95::<LateLoadEliminationAnalyzer_Snapshot>::__Cr_op_assign_T_444_0ee33(
            detail_FixedSidetable_optional_Snapshot_BlockIndex_93324::op_index_BlockIndex(
                &raw mut (*this).block_to_snapshot_mapping_.base,
                Block::index(block),
            ),
            &raw mut t_2,
        );
    }

    /// Seals the current snapshot, but discards it. This is used when considering
    /// whether a loop should be revisited or not: we recompute the loop header's
    /// snapshots, and then revisit the loop if the snapshots contain
    /// modifications. If the snapshots are unchanged, we discard them and don't
    /// revisit the loop.
    pub unsafe fn SealAndDiscard(this: *mut Self) {
        <SnapshotTable<bool>>::turboshaft_Seal_94597(&raw mut (*this).non_aliasing_objects_.base);
        <SnapshotTable<MapMaskAndOr>>::turboshaft_Seal_94597(&raw mut (*this).object_maps_.base);
        turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::turboshaft_Seal_6d017(&raw mut (*this).memory_.base.base);
    }

    pub unsafe fn StoreLoopSnapshotInForwardPredecessor(this: *mut Self, loop_header: *const Block) {
        let non_aliasing_snapshot =
            <SnapshotTable<bool>>::turboshaft_Seal_94597(&raw mut (*this).non_aliasing_objects_.base);
        let object_maps_snapshot =
            <SnapshotTable<MapMaskAndOr>>::turboshaft_Seal_94597(&raw mut (*this).object_maps_.base);
        let memory_snapshot =
            turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::turboshaft_Seal_6d017(&raw mut (*this).memory_.base.base);
        __Cr_optional_15d95::<LateLoadEliminationAnalyzer_Snapshot>::__Cr_op_assign_T_444_0ee33(
            detail_FixedSidetable_optional_Snapshot_BlockIndex_93324::op_index_BlockIndex(
                &raw mut (*this).block_to_snapshot_mapping_.base,
                Block::index(Block::NeighboringPredecessor(Block::LastPredecessor(loop_header))),
            ),
            &mut LateLoadEliminationAnalyzer_Snapshot {
                alias_snapshot: non_aliasing_snapshot,
                maps_snapshot: object_maps_snapshot,
                memory_snapshot,
            },
        );
        <SnapshotTable<bool>>::StartNewSnapshot(
            &raw mut (*this).non_aliasing_objects_.base,
            non_aliasing_snapshot,
            &NoChangeCallback { _empty: 0 },
        );
        <SnapshotTable<MapMaskAndOr>>::StartNewSnapshot(
            &raw mut (*this).object_maps_.base,
            object_maps_snapshot,
            &NoChangeCallback { _empty: 0 },
        );
        ChangeTrackingSnapshotTable_24f2::turboshaft_StartNewSnapshot_Snapshot_8ae30(
            &raw mut (*this).memory_.base,
            memory_snapshot,
        );
    }

    /// Returns true if the loop's backedge already has snapshot data (meaning that
    /// it was already visited).
    pub unsafe fn BackedgeHasSnapshot(this: *const Self, loop_header: *const Block) -> bool {
        __Cr___optional_storage_base_Snapshot_90d5f::__Cr_has_value_const_8f61d(
            detail_FixedSidetable_optional_Snapshot_BlockIndex_93324::op_index_BlockIndex_const(
                &raw const (*this).block_to_snapshot_mapping_.base,
                Block::index(Block::LastPredecessor(loop_header)),
            ) as *const __Cr___optional_storage_base_Snapshot_90d5f,
        )
    }

    /// BeginBlock initializes the various SnapshotTables for {block}, and returns
    /// true if {block} is a loop that should be revisited.
    pub unsafe fn BeginBlock_0(this: *mut Self, block: *const Block) -> bool {
        // Collect the snapshots of all predecessors.
        ZoneVector::<SnapshotTable_Snapshot<bool>>::internal_clear_b4641(&raw mut (*this).predecessor_alias_snapshots_);
        ZoneVector::<SnapshotTable_Snapshot<MapMaskAndOr>>::internal_clear_b4641(
            &raw mut (*this).predecessor_maps_snapshots_,
        );
        internal_ZoneVector_Snapshot_c8fb9::internal_clear_b4641(&raw mut (*this).predecessor_memory_snapshots_);
        let range_1 = Block::PredecessorsIterable(block);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let p = begin_1.op_deref();
                let mut pred_snapshots = *detail_FixedSidetable_optional_Snapshot_BlockIndex_93324::op_index_BlockIndex(
                    &raw mut (*this).block_to_snapshot_mapping_.base,
                    Block::index(p),
                );
                // When we visit the loop for the first time, the loop header hasn't
                // been visited yet, so we ignore it.
                if !__Cr___optional_storage_base_Snapshot_90d5f::__Cr_has_value_const_8f61d(
                    &raw const pred_snapshots.base.base.base.base.base,
                ) {
                    break 'next;
                }
                // Note that the backedge snapshot of an inner loop in kFirstVisit will
                // also be taken into account if we are in the kSecondVisit of an outer
                // loop. The data in the backedge snapshot could be out-dated, but if it
                // is, then it's fine: if the backedge of the outer-loop was more
                // restrictive than its forward incoming edge, then the forward incoming
                // edge of the inner loop should reflect this restriction.
                ZoneVector::<SnapshotTable_Snapshot<bool>>::internal_push_back_T_8c5cf(
                    &raw mut (*this).predecessor_alias_snapshots_,
                    &raw const (*__Cr_optional_15d95::<LateLoadEliminationAnalyzer_Snapshot>::__Cr_op_arrow_35013(
                        &raw mut pred_snapshots,
                    ))
                    .alias_snapshot,
                );
                internal_ZoneVector_Snapshot_c8fb9::internal_push_back_T_8c5cf(
                    &raw mut (*this).predecessor_memory_snapshots_,
                    &raw const (*__Cr_optional_15d95::<LateLoadEliminationAnalyzer_Snapshot>::__Cr_op_arrow_35013(
                        &raw mut pred_snapshots,
                    ))
                    .memory_snapshot,
                );
                ZoneVector::<SnapshotTable_Snapshot<MapMaskAndOr>>::internal_push_back_T_8c5cf(
                    &raw mut (*this).predecessor_maps_snapshots_,
                    &raw const (*__Cr_optional_15d95::<LateLoadEliminationAnalyzer_Snapshot>::__Cr_op_arrow_35013(
                        &raw mut pred_snapshots,
                    ))
                    .maps_snapshot,
                );
            }
            PredecessorIterator::op_inc(&raw mut begin_1);
        }
        // Note that predecessors are in reverse order, which means that the backedge
        // is at offset 0.
        let mut loop_needs_revisit = false;
        // Start a new snapshot for this block by merging information from
        // predecessors.
        let merge_aliases = LateLoadEliminationAnalyzer_BeginBlock_Lambda_807::<false> {
            loop_needs_revisit: &raw mut loop_needs_revisit,
        };
        <SnapshotTable<bool>>::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_e0eba(&raw mut (*this).non_aliasing_objects_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<bool>>(&raw mut (*this).predecessor_alias_snapshots_).to_Vector_const_Snapshot(), &raw const merge_aliases, &NoChangeCallback { _empty: 0 });
        let merge_maps = LateLoadEliminationAnalyzer_BeginBlock_Lambda_821::<false> {
            loop_needs_revisit: &raw mut loop_needs_revisit,
        };
        <SnapshotTable<MapMaskAndOr>>::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_c2d2b(&raw mut (*this).object_maps_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<MapMaskAndOr>>(&raw mut (*this).predecessor_maps_snapshots_).to_Vector_const_Snapshot(), &raw const merge_maps, &NoChangeCallback { _empty: 0 });
        // Merging for {memory_} means setting values to Invalid unless all
        // predecessors have the same value.
        // TODO(dmercadier): we could insert of Phis during the pass to merge existing
        // information. This is a bit hard, because we are currently in an analyzer
        // rather than a reducer. Still, we could "prepare" the insertion now and then
        // really insert them during the Reduce phase of the CopyingPhase.
        let merge_memory = LateLoadEliminationAnalyzer_BeginBlock_Lambda_847::<false> {
            loop_needs_revisit: &raw mut loop_needs_revisit,
        };
        ChangeTrackingSnapshotTable_24f2::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_a85c3(
            &raw mut (*this).memory_.base,
            base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, KeyData>>(
                &raw mut (*this).predecessor_memory_snapshots_,
            )
            .to_Vector_const_Snapshot(),
            &raw const merge_memory,
        );
        if Block::IsLoop(block) {
            return loop_needs_revisit;
        }
        false
    }

    pub unsafe fn BeginBlock_1(this: *mut Self, block: *const Block) -> bool {
        // Collect the snapshots of all predecessors.
        ZoneVector::<SnapshotTable_Snapshot<bool>>::internal_clear_b4641(&raw mut (*this).predecessor_alias_snapshots_);
        ZoneVector::<SnapshotTable_Snapshot<MapMaskAndOr>>::internal_clear_b4641(
            &raw mut (*this).predecessor_maps_snapshots_,
        );
        internal_ZoneVector_Snapshot_c8fb9::internal_clear_b4641(&raw mut (*this).predecessor_memory_snapshots_);
        let range_1 = Block::PredecessorsIterable(block);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let p = begin_1.op_deref();
                let mut pred_snapshots = *detail_FixedSidetable_optional_Snapshot_BlockIndex_93324::op_index_BlockIndex(
                    &raw mut (*this).block_to_snapshot_mapping_.base,
                    Block::index(p),
                );
                // When we visit the loop for the first time, the loop header hasn't
                // been visited yet, so we ignore it.
                if !__Cr___optional_storage_base_Snapshot_90d5f::__Cr_has_value_const_8f61d(
                    &raw const pred_snapshots.base.base.base.base.base,
                ) {
                    break 'next;
                }
                // Note that the backedge snapshot of an inner loop in kFirstVisit will
                // also be taken into account if we are in the kSecondVisit of an outer
                // loop. The data in the backedge snapshot could be out-dated, but if it
                // is, then it's fine: if the backedge of the outer-loop was more
                // restrictive than its forward incoming edge, then the forward incoming
                // edge of the inner loop should reflect this restriction.
                ZoneVector::<SnapshotTable_Snapshot<bool>>::internal_push_back_T_8c5cf(
                    &raw mut (*this).predecessor_alias_snapshots_,
                    &raw const (*__Cr_optional_15d95::<LateLoadEliminationAnalyzer_Snapshot>::__Cr_op_arrow_35013(
                        &raw mut pred_snapshots,
                    ))
                    .alias_snapshot,
                );
                internal_ZoneVector_Snapshot_c8fb9::internal_push_back_T_8c5cf(
                    &raw mut (*this).predecessor_memory_snapshots_,
                    &raw const (*__Cr_optional_15d95::<LateLoadEliminationAnalyzer_Snapshot>::__Cr_op_arrow_35013(
                        &raw mut pred_snapshots,
                    ))
                    .memory_snapshot,
                );
                ZoneVector::<SnapshotTable_Snapshot<MapMaskAndOr>>::internal_push_back_T_8c5cf(
                    &raw mut (*this).predecessor_maps_snapshots_,
                    &raw const (*__Cr_optional_15d95::<LateLoadEliminationAnalyzer_Snapshot>::__Cr_op_arrow_35013(
                        &raw mut pred_snapshots,
                    ))
                    .maps_snapshot,
                );
            }
            PredecessorIterator::op_inc(&raw mut begin_1);
        }
        // Note that predecessors are in reverse order, which means that the backedge
        // is at offset 0.
        let mut loop_needs_revisit = false;
        // Start a new snapshot for this block by merging information from
        // predecessors.
        let merge_aliases = LateLoadEliminationAnalyzer_BeginBlock_Lambda_807::<true> {
            loop_needs_revisit: &raw mut loop_needs_revisit,
        };
        <SnapshotTable<bool>>::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_7bed4(&raw mut (*this).non_aliasing_objects_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<bool>>(&raw mut (*this).predecessor_alias_snapshots_).to_Vector_const_Snapshot(), &raw const merge_aliases, &NoChangeCallback { _empty: 0 });
        let merge_maps = LateLoadEliminationAnalyzer_BeginBlock_Lambda_821::<true> {
            loop_needs_revisit: &raw mut loop_needs_revisit,
        };
        <SnapshotTable<MapMaskAndOr>>::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_dfa20(&raw mut (*this).object_maps_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<MapMaskAndOr>>(&raw mut (*this).predecessor_maps_snapshots_).to_Vector_const_Snapshot(), &raw const merge_maps, &NoChangeCallback { _empty: 0 });
        // Merging for {memory_} means setting values to Invalid unless all
        // predecessors have the same value.
        // TODO(dmercadier): we could insert of Phis during the pass to merge existing
        // information. This is a bit hard, because we are currently in an analyzer
        // rather than a reducer. Still, we could "prepare" the insertion now and then
        // really insert them during the Reduce phase of the CopyingPhase.
        let merge_memory = LateLoadEliminationAnalyzer_BeginBlock_Lambda_847::<true> {
            loop_needs_revisit: &raw mut loop_needs_revisit,
        };
        ChangeTrackingSnapshotTable_24f2::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_a9aee(
            &raw mut (*this).memory_.base,
            base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, KeyData>>(
                &raw mut (*this).predecessor_memory_snapshots_,
            )
            .to_Vector_const_Snapshot(),
            &raw const merge_memory,
        );
        if Block::IsLoop(block) {
            return loop_needs_revisit;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationAnalyzer_BeginBlock_Lambda_807<const FOR_LOOP_REVISIT: bool> {
    /// The backedge doesn't think that {key} is no-alias, but the loop
    /// header previously thought it was --> need to revisit.
    pub loop_needs_revisit: *mut bool,
}

impl LateLoadEliminationAnalyzer_BeginBlock_Lambda_807<false> {
    #[inline]
    pub unsafe fn turboshaft_call_SnapshotTableKey_bool_NoKeyData_Vector_const_bo_28e93(
        this: *const Self,
        key: SnapshotTableKey<bool, NoKeyData>,
        predecessors: base_Vector_d161b<bool>,
    ) -> bool {
        all_of_Vector_const_bool(predecessors)
    }
}

impl LateLoadEliminationAnalyzer_BeginBlock_Lambda_807<true> {
    #[inline]
    pub unsafe fn turboshaft_call_SnapshotTableKey_bool_NoKeyData_Vector_const_bo_32125(
        this: *const Self,
        key: SnapshotTableKey<bool, NoKeyData>,
        predecessors: base_Vector_d161b<bool>,
    ) -> bool {
        if *predecessors.op_index(1) && !*predecessors.op_index(0) {
            // The backedge doesn't think that {key} is no-alias, but the loop
            // header previously thought it was --> need to revisit.
            *(*this).loop_needs_revisit = true;
        }
        all_of_Vector_const_bool(predecessors)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationAnalyzer_BeginBlock_Lambda_821<const FOR_LOOP_REVISIT: bool> {
    pub loop_needs_revisit: *mut bool,
}

impl LateLoadEliminationAnalyzer_BeginBlock_Lambda_821<true> {
    #[inline]
    pub unsafe fn turboshaft_call_SnapshotTableKey_MapMaskAndOr_NoKeyData_Vector__6d66a(
        this: *const Self,
        key: SnapshotTableKey<MapMaskAndOr, NoKeyData>,
        predecessors: base_Vector_d161b<MapMaskAndOr>,
    ) -> MapMaskAndOr {
        let mut minmax = MapMaskAndOr::new();
        for pred in rt::values(predecessors.begin(), predecessors.end()) {
            if is_empty(pred) {
                // One of the predecessors doesn't have maps for this object, so we have
                // to assume that this object could have any map.
                minmax = MapMaskAndOr { or_: 0, and_: u64::MAX as usize };
                break;
            }
            minmax = CombineMinMax(minmax, pred);
        }
        if minmax.op_ne(*predecessors.op_index(1)) {
            *(*this).loop_needs_revisit = true;
        }
        minmax
    }
}

impl LateLoadEliminationAnalyzer_BeginBlock_Lambda_821<false> {
    #[inline]
    pub unsafe fn turboshaft_call_SnapshotTableKey_MapMaskAndOr_NoKeyData_Vector__fca60(
        this: *const Self,
        key: SnapshotTableKey<MapMaskAndOr, NoKeyData>,
        predecessors: base_Vector_d161b<MapMaskAndOr>,
    ) -> MapMaskAndOr {
        let mut minmax = MapMaskAndOr::new();
        for pred in rt::values(predecessors.begin(), predecessors.end()) {
            if is_empty(pred) {
                // One of the predecessors doesn't have maps for this object, so we have
                // to assume that this object could have any map.
                minmax = MapMaskAndOr { or_: 0, and_: u64::MAX as usize };
                break;
            }
            minmax = CombineMinMax(minmax, pred);
        }
        minmax
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationAnalyzer_BeginBlock_Lambda_847<const FOR_LOOP_REVISIT: bool> {
    /// {key} had a value in the loop header, but the backedge and the forward
    /// edge don't agree on its value, which means that the loop invalidated
    /// some memory data, and thus needs to be revisited.
    pub loop_needs_revisit: *mut bool,
}

impl LateLoadEliminationAnalyzer_BeginBlock_Lambda_847<true> {
    #[inline]
    pub unsafe fn turboshaft_call_SnapshotTableKey_OpIndex_KeyData_Vector_const_O_358d9(
        this: *const Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
        predecessors: base_Vector_d161b<OpIndex>,
    ) -> OpIndex {
        if (*predecessors.op_index(1)).valid() && (*predecessors.op_index(0)).op_ne(*predecessors.op_index(1)) {
            // {key} had a value in the loop header, but the backedge and the forward
            // edge don't agree on its value, which means that the loop invalidated
            // some memory data, and thus needs to be revisited.
            *(*this).loop_needs_revisit = true;
        }
        if all_equal_Vector_const_OpIndex(predecessors) { *predecessors.op_index(0) } else { OpIndex::Invalid() }
    }
}

impl LateLoadEliminationAnalyzer_BeginBlock_Lambda_847<false> {
    #[inline]
    pub unsafe fn turboshaft_call_SnapshotTableKey_OpIndex_KeyData_Vector_const_O_09947(
        this: *const Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
        predecessors: base_Vector_d161b<OpIndex>,
    ) -> OpIndex {
        if all_equal_Vector_const_OpIndex(predecessors) { *predecessors.op_index(0) } else { OpIndex::Invalid() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapMaskAndOr {
    pub or_: usize,
    pub and_: usize,
}

impl MapMaskAndOr {
    #[inline]
    pub unsafe fn new() -> Self { Self { or_: 0, and_: u64::MAX as usize } }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.or_ == other.or_ && self.and_ == other.and_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }
}

#[inline]
pub unsafe fn is_empty(minmax: MapMaskAndOr) -> bool { minmax.or_ == 0 && minmax.and_ as u64 == u64::MAX }

#[inline]
pub unsafe fn ComputeMapHash(map: MapRef) -> usize {
    // `map.hash_value()` is probably not a good enough hash, since most user maps
    // will have the same upper bits, so we re-hash. We're using xorshift64* (from
    // "An experimental exploration of Marsaglia’s xorshift generators, scrambled"
    // by Vigna in ACM Transactions on Mathematical Software, Volume 42).
    let mut hash = ObjectRef::hash_value(&raw const map.base.base);
    hash ^= hash >> 12;
    hash ^= hash << 25;
    hash ^= hash >> 27;
    hash.wrapping_mul(0x2545f4914f6cdd1d)
}

#[inline]
pub unsafe fn ComputeMinMaxHash(maps: ZoneCompactSet<MapRef>) -> MapMaskAndOr {
    let mut minmax = MapMaskAndOr::new();
    let mut begin_1 = ZoneCompactSet::<MapRef>::begin(&raw const maps);
    let end_1 = ZoneCompactSet::<MapRef>::end(&raw const maps);
    while begin_1.op_ne(end_1) {
        let map = begin_1.op_deref();
        let hash = ComputeMapHash(map);
        minmax.or_ |= hash;
        minmax.and_ &= hash;
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
    }
    minmax
}

#[inline]
pub unsafe fn CombineMinMax(a: MapMaskAndOr, b: MapMaskAndOr) -> MapMaskAndOr {
    MapMaskAndOr { or_: a.or_ | b.or_, and_: a.and_ & b.and_ }
}

/// Returns true if {a} and {b} could have a map in common.
#[inline]
pub unsafe fn CouldHaveSameMap(a: MapMaskAndOr, b: MapMaskAndOr) -> bool {
    (a.and_ & b.or_) == a.and_ && (b.and_ & a.or_) == b.and_
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryAddress {
    pub base: OpIndex,
    pub index: OptionalOpIndex,
    pub offset: i32,
    pub element_size_log2: u8,
    pub representation: MemoryRepresentation,
}

impl MemoryAddress {
    #[inline]
    pub unsafe fn new(
        base: OpIndex,
        index: OptionalOpIndex,
        offset: i32,
        element_size_log2: u8,
        representation: MemoryRepresentation,
    ) -> Self {
        Self { base, index, offset, element_size_log2, representation: Self::Canonicalize(representation) }
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        self.base.op_eq(other.base)
            && op_eq_OptionalOpIndex(self.index, other.index)
            && self.offset == other.offset
            && self.element_size_log2 == other.element_size_log2
            && op_eq(self.representation, other.representation)
    }
}

#[inline]
pub unsafe fn AbslHashValue_MixingHashState(h: MixingHashState, mem: *const MemoryAddress) -> MixingHashState {
    HashStateBase_MixingHashState::combine_OpIndex_4519(
        h,
        (*mem).base,
        (*mem).index,
        &raw const (*mem).offset,
        &raw const (*mem).element_size_log2,
        &(*mem).representation.value(),
    )
}

impl MemoryAddress {
    /// We want to be able to eliminate loads with different tagged/compressed
    /// representations. Therefore we canonicalize the representation before
    /// creating a MemoryAddress.
    #[inline]
    pub unsafe fn Canonicalize(repr: MemoryRepresentation) -> MemoryRepresentation {
        match repr.to_Enum() {
            13 | 12 => MemoryRepresentation::AnyTagged(),
            16 | 15 => MemoryRepresentation::AnyUncompressedTagged(),
            _ => repr,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyData {
    pub mem: MemoryAddress,
    /// Pointers to the previous and the next Keys at the same base.
    pub prev_same_base: *mut turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    pub next_same_base: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    /// Pointers to either the next/previous Keys at the same offset.
    pub prev_same_offset: *mut turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    pub next_same_offset: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffsetListTraits {
    pub _empty: u8,
}

impl OffsetListTraits {
    #[inline]
    pub unsafe fn prev(
        mut t: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    ) -> *mut *mut turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776 {
        &raw mut (*turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::data(&raw mut t)).prev_same_offset
    }

    #[inline]
    pub unsafe fn next(
        mut t: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    ) -> *mut turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776 {
        &raw mut (*turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::data(&raw mut t)).next_same_offset
    }

    #[inline]
    pub unsafe fn non_empty(t: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776) -> bool { t.valid() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseListTraits {
    pub _empty: u8,
}

impl BaseListTraits {
    #[inline]
    pub unsafe fn prev(
        mut t: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    ) -> *mut *mut turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776 {
        &raw mut (*turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::data(&raw mut t)).prev_same_base
    }

    #[inline]
    pub unsafe fn next(
        mut t: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    ) -> *mut turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776 {
        &raw mut (*turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::data(&raw mut t)).next_same_base
    }

    #[inline]
    pub unsafe fn non_empty(t: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776) -> bool { t.valid() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseData {
    /// List of every value at this base that has an offset rather than an index.
    pub with_offsets: DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>,
    /// List of every value at this base that has a valid index.
    pub with_indices: DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>,
}

impl BaseData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            with_offsets:
                DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::base_new_8aee1(
                ),
            with_indices:
                DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::base_new_8aee1(
                ),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::ctor_DoublyThreadedList_b283_ref(&raw mut (*this).with_offsets, &raw mut (*p1).with_offsets);
        DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::ctor_DoublyThreadedList_b283_ref(&raw mut (*this).with_indices, &raw mut (*p1).with_indices);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationReplacement {
    pub kind_: LoadEliminationReplacement_Kind,
    pub replacement_: OpIndex,
}

pub type LoadEliminationReplacement_Kind = i32;
pub mod load_elimination_replacement_kind {
    /// We don't replace the operation
    pub const kNone: i32 = 0;
    /// We load eliminate a load operation
    pub const kLoadElimination: i32 = 1;
    /// The following replacements are used for the special case optimization:
    /// TruncateWord64ToWord32(
    ///     BitcastTaggedToWordPtrForTagAndSmiBits(Load(x, Tagged)))
    /// =>
    /// Load(x, Int32)
    ///
    /// Turn a tagged load into a direct int32 load.
    pub const kTaggedLoadToInt32Load: i32 = 2;
    /// Remove this (now unused) bitcast.
    pub const kTaggedBitcastElimination: i32 = 3;
    /// Replace truncation by the updated load.
    pub const kInt32TruncationElimination: i32 = 4;
}

impl LoadEliminationReplacement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { kind_: load_elimination_replacement_kind::kNone, replacement_: OpIndex::new() }
    }

    #[inline]
    pub unsafe fn None_() -> Self { Self::new() }

    #[inline]
    pub unsafe fn LoadElimination(replacement: OpIndex) -> Self {
        Self::new_Kind(load_elimination_replacement_kind::kLoadElimination, replacement)
    }

    #[inline]
    pub unsafe fn TaggedLoadToInt32Load() -> Self {
        Self::new_Kind(load_elimination_replacement_kind::kTaggedLoadToInt32Load, OpIndex::new())
    }

    #[inline]
    pub unsafe fn TaggedBitcastElimination() -> Self {
        Self::new_Kind(load_elimination_replacement_kind::kTaggedBitcastElimination, OpIndex::new())
    }

    #[inline]
    pub unsafe fn Int32TruncationElimination(replacement: OpIndex) -> Self {
        Self::new_Kind(load_elimination_replacement_kind::kInt32TruncationElimination, replacement)
    }

    #[inline]
    pub unsafe fn IsLoadElimination(self) -> bool { self.kind_ == load_elimination_replacement_kind::kLoadElimination }

    #[inline]
    pub unsafe fn IsTaggedLoadToInt32Load(self) -> bool {
        self.kind_ == load_elimination_replacement_kind::kTaggedLoadToInt32Load
    }

    #[inline]
    pub unsafe fn IsTaggedBitcastElimination(self) -> bool {
        self.kind_ == load_elimination_replacement_kind::kTaggedBitcastElimination
    }

    #[inline]
    pub unsafe fn IsInt32TruncationElimination(self) -> bool {
        self.kind_ == load_elimination_replacement_kind::kInt32TruncationElimination
    }

    #[inline]
    pub unsafe fn replacement(self) -> OpIndex { self.replacement_ }

    #[inline]
    pub unsafe fn new_Kind(kind: LoadEliminationReplacement_Kind, replacement: OpIndex) -> Self {
        Self { kind_: kind, replacement_: replacement }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryContentTable {
    pub base: ChangeTrackingSnapshotTable_24f2,
    pub non_aliasing_objects_: *mut SparseOpIndexSnapshotTable<bool>,
    pub object_maps_: *mut SparseOpIndexSnapshotTable<MapMaskAndOr>,
    pub replacements_: *mut FixedOpIndexSidetable<LoadEliminationReplacement>,
    /// A map containing all of the keys, for fast lookup of a specific
    /// MemoryAddress.
    pub all_keys_: ZoneAbslFlatHashMap_MemoryAddress_a987,
    /// Map from base OpIndex to keys associated with this base.
    pub base_keys_: ZoneAbslFlatHashMap_OpIndex_BaseData_77c1,
    /// Map from offsets to keys associated with this offset.
    pub offset_keys_: ZoneAbslFlatHashMap_i32_7138,
    /// List of all of the keys that have a valid index.
    pub index_keys_: DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>,
}

impl MemoryContentTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashMap_i32_7138::internal_dtor_33c20(&raw mut (*this).offset_keys_);
        ZoneAbslFlatHashMap_OpIndex_BaseData_77c1::internal_dtor_e725c(&raw mut (*this).base_keys_);
        ZoneAbslFlatHashMap_MemoryAddress_a987::internal_dtor_29b21(&raw mut (*this).all_keys_);
        ChangeTrackingSnapshotTable_24f2::dtor::<8, 8>(this as *mut ChangeTrackingSnapshotTable_24f2);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        non_aliasing_objects: *mut SparseOpIndexSnapshotTable<bool>,
        object_maps: *mut SparseOpIndexSnapshotTable<MapMaskAndOr>,
        replacements: *mut FixedOpIndexSidetable<LoadEliminationReplacement>,
    ) {
        ChangeTrackingSnapshotTable_24f2::ctor(this as *mut ChangeTrackingSnapshotTable_24f2, zone);
        (*this).non_aliasing_objects_ = non_aliasing_objects;
        (*this).object_maps_ = object_maps;
        (*this).replacements_ = replacements;
        ZoneAbslFlatHashMap_MemoryAddress_a987::internal_ctor_Zone_ptr_usize_eb2f7(&raw mut (*this).all_keys_, zone, 0);
        ZoneAbslFlatHashMap_OpIndex_BaseData_77c1::internal_ctor_Zone_ptr_usize_ff2fc(
            &raw mut (*this).base_keys_,
            zone,
            0,
        );
        ZoneAbslFlatHashMap_i32_7138::internal_ctor_Zone_ptr_usize_ba7a5(&raw mut (*this).offset_keys_, zone, 0);
        (*this).index_keys_ =
            DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::base_new_8aee1();
    }

    #[inline]
    pub unsafe fn OnNewKey(this: *mut Self, key: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, value: OpIndex) {
        if value.valid() {
            Self::AddKeyInBaseOffsetMaps(this, key);
        }
    }

    #[inline]
    pub unsafe fn OnValueChange(
        this: *mut Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
        old_value: OpIndex,
        new_value: OpIndex,
    ) {
        if old_value.valid() && !new_value.valid() {
            Self::RemoveKeyFromBaseOffsetMaps(this, key);
        } else if new_value.valid() && !old_value.valid() {
            Self::AddKeyInBaseOffsetMaps(this, key);
        }
    }

    /// Invalidate all previous known memory that could alias with {store}.
    #[inline]
    pub unsafe fn Invalidate(this: *mut Self, store: *const StoreOp) {
        Self::Invalidate_OpIndex(this, StoreOp::base(store), StoreOp::index(store), (*store).offset);
    }

    #[inline]
    pub unsafe fn Invalidate_OpIndex(this: *mut Self, mut base: OpIndex, index: OptionalOpIndex, offset: i32) {
        base = Self::ResolveBase(this, base);
        if SparseOpIndexSnapshotTable::<bool>::turboshaft_Get_OpIndex_const_c69bd((*this).non_aliasing_objects_, base) {
            // Since {base} is non-aliasing, it's enough to just iterate the values at
            // this base.
            let base_keys =
                raw_hash_set_5e65::find_OpIndex_ref_3509(&raw mut (*this).base_keys_.base.base.base, &raw const base);
            if container_internal_op_eq_iterator_ref_iterator_ref_929b3::<
                FlatHashMapPolicy<OpIndex, BaseData>,
                Hash<OpIndex>,
                __Cr_equal_to_7c429<OpIndex>,
                pair<OpIndex, BaseData>,
                map_slot_type<OpIndex, BaseData>,
            >(
                &raw const base_keys,
                &raw_hash_set_5e65::end::<map_slot_type<OpIndex, BaseData>>(&raw mut (*this).base_keys_.base.base.base),
            ) {
                return;
            }
            let mut it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::begin(
                &raw const (*raw_hash_set_5e65_iterator::op_arrow(&raw const base_keys)).second.with_offsets,
            );
            while !DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::base_op_eq_end_iterator_33a26(&raw mut it, DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::end(&raw const (*raw_hash_set_5e65_iterator::op_arrow(&raw const base_keys)).second.with_offsets)) {
                let mut key = DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::op_deref(&raw mut it);
                if index.base.valid() || offset == (*turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::data(&raw mut key)).mem.offset {
                    // Overwrites {key}.
                    it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::base_RemoveAt_iterator_ref_d7943(&raw mut (*raw_hash_set_5e65_iterator::op_arrow(&raw const base_keys)).second.with_offsets, &raw mut it);
                    ChangeTrackingSnapshotTable_24f2::turboshaft_Set_SnapshotTableKey_OpIndex_KeyData_OpIndex_627d5(this as *mut ChangeTrackingSnapshotTable_24f2, key, OpIndex::Invalid());
                } else {
                    DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::base_op_inc_e001c(&raw mut it);
                }
            }
            // Invalidating all of the value with valid Index at base {base}.
            let mut it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::begin(
                &raw const (*raw_hash_set_5e65_iterator::op_arrow(&raw const base_keys)).second.with_indices,
            );
            while !DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::base_op_eq_end_iterator_33a26(&raw mut it, DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::end(&raw const (*raw_hash_set_5e65_iterator::op_arrow(&raw const base_keys)).second.with_indices)) {
                let mut key = DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::op_deref(&raw mut it);
                it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::base_RemoveAt_iterator_ref_d7943(&raw mut (*raw_hash_set_5e65_iterator::op_arrow(&raw const base_keys)).second.with_indices, &raw mut it);
                ChangeTrackingSnapshotTable_24f2::turboshaft_Set_SnapshotTableKey_OpIndex_KeyData_OpIndex_627d5(this as *mut ChangeTrackingSnapshotTable_24f2, key, OpIndex::Invalid());
            }
        } else {
            // {base} could alias with other things, so we iterate the whole state.
            if index.base.valid() {
                Self::InvalidateMaybeAliasing(this, OptionalOpIndex::new_OpIndex(base));
                return;
            }
            // Invalidating all of the values with valid Index.
            // TODO(dmercadier): we could keep keys that don't alias here, but that
            // would require doing a map lookup on the base of each key. A better
            // alternative would probably be to have 2 {non_alias_index_keys_} and
            // {maybe_alias_index_keys_} tables instead of just {index_keys_}. This
            // has the downside that when a base stops being non-alias, all of its
            // indexed memory cells have to be moved. This could be worked around by
            // having these 2 tables contain BaseData.with_indices values instead of
            // Keys, so that a whole BaseData.with_indices can be removed in a single
            // operation from the global {non_alias_index_keys_}.
            let mut it =
                DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::begin(
                    &raw const (*this).index_keys_,
                );
            while !DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::base_op_eq_end_iterator_ebd02(&raw mut it, DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::end(&raw const (*this).index_keys_)) {
                let mut key = DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::op_deref(&raw mut it);
                it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::base_RemoveAt_iterator_ref_8af6d(&raw mut (*this).index_keys_, &raw mut it);
                ChangeTrackingSnapshotTable_24f2::turboshaft_Set_SnapshotTableKey_OpIndex_KeyData_OpIndex_627d5(this as *mut ChangeTrackingSnapshotTable_24f2, key, OpIndex::Invalid());
            }
            Self::InvalidateAtOffset(this, offset, base);
        }
    }

    /// Invalidates all Keys that are not known as non-aliasing.
    #[inline]
    pub unsafe fn InvalidateMaybeAliasing(this: *mut Self, base: OptionalOpIndex) {
        let base_maps: MapMaskAndOr = if base.has_value() {
            SparseOpIndexSnapshotTable::<MapMaskAndOr>::turboshaft_Get_OpIndex_const_fe996(
                (*this).object_maps_,
                base.value(),
            )
        } else {
            MapMaskAndOr { or_: 0, and_: u64::MAX as usize }
        };
        // We find current active keys through {base_keys_} so that we can bail out
        // for whole buckets non-aliasing bases (if we had gone through
        // {offset_keys_} instead, then for each key we would've had to check
        // whether it was non-aliasing or not).
        let mut begin_1 =
            raw_hash_set_5e65::begin::<map_slot_type<OpIndex, BaseData>>(&raw mut (*this).base_keys_.base.base.base);
        let end_1 =
            raw_hash_set_5e65::end::<map_slot_type<OpIndex, BaseData>>(&raw mut (*this).base_keys_.base.base.base);
        while container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
            FlatHashMapPolicy<OpIndex, BaseData>,
            Hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
            pair<OpIndex, BaseData>,
            map_slot_type<OpIndex, BaseData>,
        >(&raw const begin_1, &raw const end_1)
        {
            'next: {
                let base_keys = raw_hash_set_5e65_iterator::container_internal_op_deref_const_30d7d(&raw const begin_1);
                let other_base = (*base_keys).first;
                if SparseOpIndexSnapshotTable::<bool>::turboshaft_Get_OpIndex_const_c69bd(
                    (*this).non_aliasing_objects_,
                    other_base,
                ) {
                    break 'next;
                }
                if base.has_value() && !Self::BasesCouldAlias(this, base.value(), base_maps, other_base) {
                    break 'next;
                }
                let mut it =
                    DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::begin(
                        &raw const (*base_keys).second.with_offsets,
                    );
                while !DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::base_op_eq_end_iterator_33a26(&raw mut it, DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::end(&raw const (*base_keys).second.with_offsets)) {
                    let key = DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::op_deref(&raw mut it);
                    // It's important to remove with RemoveAt before Setting the key to
                    // invalid, otherwise OnKeyChange will remove {key} from {base_keys},
                    // which will invalidate {it}.
                    it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::base_RemoveAt_iterator_ref_d7943(&raw mut (*base_keys).second.with_offsets, &raw mut it);
                    ChangeTrackingSnapshotTable_24f2::turboshaft_Set_SnapshotTableKey_OpIndex_KeyData_OpIndex_627d5(this as *mut ChangeTrackingSnapshotTable_24f2, key, OpIndex::Invalid());
                }
                let mut it =
                    DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::begin(
                        &raw const (*base_keys).second.with_indices,
                    );
                while !DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::base_op_eq_end_iterator_33a26(&raw mut it, DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::end(&raw const (*base_keys).second.with_indices)) {
                    let key = DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::op_deref(&raw mut it);
                    it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::base_RemoveAt_iterator_ref_d7943(&raw mut (*base_keys).second.with_indices, &raw mut it);
                    ChangeTrackingSnapshotTable_24f2::turboshaft_Set_SnapshotTableKey_OpIndex_KeyData_OpIndex_627d5(this as *mut ChangeTrackingSnapshotTable_24f2, key, OpIndex::Invalid());
                }
            }
            raw_hash_set_5e65_iterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn InvalidateEverything(this: *mut Self) {
        let mut begin_1 =
            raw_hash_set_5e65::begin::<map_slot_type<OpIndex, BaseData>>(&raw mut (*this).base_keys_.base.base.base);
        let end_1 =
            raw_hash_set_5e65::end::<map_slot_type<OpIndex, BaseData>>(&raw mut (*this).base_keys_.base.base.base);
        while container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
            FlatHashMapPolicy<OpIndex, BaseData>,
            Hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
            pair<OpIndex, BaseData>,
            map_slot_type<OpIndex, BaseData>,
        >(&raw const begin_1, &raw const end_1)
        {
            let base_keys = raw_hash_set_5e65_iterator::container_internal_op_deref_const_30d7d(&raw const begin_1);
            let mut it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::begin(
                &raw const (*base_keys).second.with_offsets,
            );
            while !DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::base_op_eq_end_iterator_33a26(&raw mut it, DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::end(&raw const (*base_keys).second.with_offsets)) {
                let key = DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::op_deref(&raw mut it);
                // It's important to remove with RemoveAt before Setting the key to
                // invalid, otherwise OnKeyChange will remove {key} from {base_keys},
                // which will invalidate {it}.
                it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::base_RemoveAt_iterator_ref_d7943(&raw mut (*base_keys).second.with_offsets, &raw mut it);
                ChangeTrackingSnapshotTable_24f2::turboshaft_Set_SnapshotTableKey_OpIndex_KeyData_OpIndex_627d5(this as *mut ChangeTrackingSnapshotTable_24f2, key, OpIndex::Invalid());
            }
            let mut it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::begin(
                &raw const (*base_keys).second.with_indices,
            );
            while !DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::base_op_eq_end_iterator_33a26(&raw mut it, DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::end(&raw const (*base_keys).second.with_indices)) {
                let key = DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::op_deref(&raw mut it);
                it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::base_RemoveAt_iterator_ref_d7943(&raw mut (*base_keys).second.with_indices, &raw mut it);
                ChangeTrackingSnapshotTable_24f2::turboshaft_Set_SnapshotTableKey_OpIndex_KeyData_OpIndex_627d5(this as *mut ChangeTrackingSnapshotTable_24f2, key, OpIndex::Invalid());
            }
            raw_hash_set_5e65_iterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn Find(this: *mut Self, load: *const LoadOp) -> OpIndex {
        let base = Self::ResolveBase(this, LoadOp::base(load));
        let index = LoadOp::index(load);
        let offset = (*load).offset;
        let element_size_log2 = if index.base.valid() { (*load).element_size_log2 as i32 } else { 0i32 } as u8;
        let mem = MemoryAddress::new(base, index, offset, element_size_log2, (*load).loaded_rep);
        let key = raw_hash_set_795e::find_MemoryAddress(&raw mut (*this).all_keys_.base.base.base, &raw const mem);
        if container_internal_op_eq_iterator_ref_iterator_ref_929b3::<
            FlatHashMapPolicy<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>,
            Hash<MemoryAddress>,
            __Cr_equal_to_7c429<MemoryAddress>,
            pair<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>,
            map_slot_type<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>,
        >(
            &raw const key,
            &raw_hash_set_795e::end::<map_slot_type<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>>(
                &raw mut (*this).all_keys_.base.base.base,
            ),
        ) {
            return OpIndex::Invalid();
        }
        *turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::turboshaft_Get_T_const_6e83d(
            this as *const turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b,
            (*raw_hash_set_795e_iterator::op_arrow(&raw const key)).second,
        )
    }

    #[inline]
    pub unsafe fn Insert(this: *mut Self, store: *const StoreOp) {
        if op_eq((*store).stored_rep, MemoryRepresentation::TrustedPointer()) {
            // We do not track stores of trusted pointers in MemoryContentTable
            // because LoadTrustedPointerOp expects any entry with
            // MemoryRepresentation::TrustedPointer() to be a LoadTrustedPointerOp.
            return;
        }
        let base = Self::ResolveBase(this, StoreOp::base(store));
        let index = StoreOp::index(store);
        let offset = (*store).offset;
        let element_size_log2 = if index.base.valid() { (*store).element_size_log2 as i32 } else { 0i32 } as u8;
        let value = StoreOp::value(store);
        if (*store).kind.is_immutable() {
            Self::InsertImmutable(this, base, index, offset, element_size_log2, (*store).stored_rep, value);
        } else {
            Self::Insert_OpIndex(this, base, index, offset, element_size_log2, (*store).stored_rep, value);
        }
    }

    #[inline]
    pub unsafe fn Insert_LoadOp_ref(this: *mut Self, load: *const LoadOp, load_idx: OpIndex) {
        let base = Self::ResolveBase(this, LoadOp::base(load));
        let index = LoadOp::index(load);
        let offset = (*load).offset;
        let element_size_log2 = if index.base.valid() { (*load).element_size_log2 as i32 } else { 0i32 } as u8;
        if (*load).kind.is_immutable() {
            Self::InsertImmutable(this, base, index, offset, element_size_log2, (*load).loaded_rep, load_idx);
        } else {
            Self::Insert_OpIndex(this, base, index, offset, element_size_log2, (*load).loaded_rep, load_idx);
        }
    }

    #[inline]
    pub unsafe fn Find_LoadTrustedPointerOp_ref(this: *mut Self, load: *const LoadTrustedPointerOp) -> OpIndex {
        let base = Self::ResolveBase(this, LoadTrustedPointerOp::base(load).base);
        let offset = (*load).offset;
        let kElementSizeLog2: u8 = 0; // Unused;
        let mem = MemoryAddress::new(
            base,
            OptionalOpIndex::new_OpIndex(OpIndex::Invalid()),
            offset,
            kElementSizeLog2,
            MemoryRepresentation::TrustedPointer(),
        );
        let key = raw_hash_set_795e::find_MemoryAddress(&raw mut (*this).all_keys_.base.base.base, &raw const mem);
        if container_internal_op_eq_iterator_ref_iterator_ref_929b3::<
            FlatHashMapPolicy<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>,
            Hash<MemoryAddress>,
            __Cr_equal_to_7c429<MemoryAddress>,
            pair<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>,
            map_slot_type<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>,
        >(
            &raw const key,
            &raw_hash_set_795e::end::<map_slot_type<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>>(
                &raw mut (*this).all_keys_.base.base.base,
            ),
        ) {
            return OpIndex::Invalid();
        }
        *turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::turboshaft_Get_T_const_6e83d(
            this as *const turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b,
            (*raw_hash_set_795e_iterator::op_arrow(&raw const key)).second,
        )
    }

    #[inline]
    pub unsafe fn Insert_LoadTrustedPointerOp_ref(
        this: *mut Self,
        load: *const LoadTrustedPointerOp,
        load_idx: OpIndex,
    ) {
        let base = Self::ResolveBase(this, LoadTrustedPointerOp::base(load).base);
        let offset = (*load).offset;
        let kElementSizeLog2: u8 = 0; // Unused;
        if (*load).kind.is_immutable() {
            Self::InsertImmutable(
                this,
                base,
                OptionalOpIndex::new_OpIndex(OpIndex::Invalid()),
                offset,
                kElementSizeLog2,
                MemoryRepresentation::TrustedPointer(),
                load_idx,
            );
        } else {
            Self::Insert_OpIndex(
                this,
                base,
                OptionalOpIndex::new_OpIndex(OpIndex::Invalid()),
                offset,
                kElementSizeLog2,
                MemoryRepresentation::TrustedPointer(),
                load_idx,
            );
        }
    }

    #[inline]
    pub unsafe fn InvalidatePotentialLoadedStringMaps(this: *mut Self) {
        let kMapOffset = offset_of!(HeapObject, map_) as i32;
        let offset_keys =
            raw_hash_set_78a6::find_i32(&raw mut (*this).offset_keys_.base.base.base, &raw const kMapOffset);
        if container_internal_op_eq_iterator_ref_iterator_ref_929b3::<
            FlatHashMapPolicy_i32_2a0c,
            Hash<i32>,
            __Cr_equal_to_7c429<i32>,
            pair_const_i32_9ae8,
            map_slot_type_i32_ec83,
        >(
            &raw const offset_keys,
            &raw_hash_set_78a6::end::<map_slot_type_i32_ec83>(&raw mut (*this).offset_keys_.base.base.base),
        ) {
            return;
        }
        let mut it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::begin(
            &raw const (*raw_hash_set_78a6_iterator::op_arrow(&raw const offset_keys)).second,
        );
        while !DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::base_op_eq_end_iterator_ebd02(&raw mut it, DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::end(&raw const (*raw_hash_set_78a6_iterator::op_arrow(&raw const offset_keys)).second)) {
            let key = DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::op_deref(&raw mut it);
            // TODO(dmercadier): check known maps for key.data().mem.base and don't
            // invalidate if maps cannot be string maps.
            it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::base_RemoveAt_iterator_ref_8af6d(&raw mut (*raw_hash_set_78a6_iterator::op_arrow(&raw const offset_keys)).second, &raw mut it);
            ChangeTrackingSnapshotTable_24f2::turboshaft_Set_SnapshotTableKey_OpIndex_KeyData_OpIndex_627d5(this as *mut ChangeTrackingSnapshotTable_24f2, key, OpIndex::Invalid());
        }
    }

    /// To avoid pathological execution times, we cap the maximum number of
    /// keys we track. This is safe, because *not* tracking objects (even
    /// though we could) only makes us miss out on possible optimizations.
    /// TODO(dmercadier/jkummerow): Find a more elegant solution to keep
    /// execution time in check. One example of a test case can be found in
    /// crbug.com/v8/14370.
    pub const kMaxKeys: usize = 10000;

    #[inline]
    pub unsafe fn Insert_OpIndex(
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        offset: i32,
        element_size_log2: u8,
        representation: MemoryRepresentation,
        value: OpIndex,
    ) {
        let mem = MemoryAddress::new(base, index, offset, element_size_log2, representation);
        let existing_key =
            raw_hash_set_795e::find_MemoryAddress(&raw mut (*this).all_keys_.base.base.base, &raw const mem);
        if container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
            FlatHashMapPolicy<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>,
            Hash<MemoryAddress>,
            __Cr_equal_to_7c429<MemoryAddress>,
            pair<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>,
            map_slot_type<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>,
        >(
            &raw const existing_key,
            &raw_hash_set_795e::end::<map_slot_type<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>>(
                &raw mut (*this).all_keys_.base.base.base,
            ),
        ) {
            ChangeTrackingSnapshotTable_24f2::turboshaft_Set_SnapshotTableKey_OpIndex_KeyData_OpIndex_627d5(
                this as *mut ChangeTrackingSnapshotTable_24f2,
                (*raw_hash_set_795e_iterator::op_arrow(&raw const existing_key)).second,
                value,
            );
            return;
        }
        if raw_hash_set_795e::size(&raw const (*this).all_keys_.base.base.base) > Self::kMaxKeys {
            if (*v8_flags.p()).trace_turbo_bailouts.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    cout.p(),
                    c"Bailing out in Late Load Elimination because of kMaxKeys [1]\n".as_ptr(),
                );
            }
            return;
        }
        // Creating a new key.
        let key = ChangeTrackingSnapshotTable_24f2::turboshaft_NewKey_KeyData_OpIndex_f7f88(
            this as *mut ChangeTrackingSnapshotTable_24f2,
            KeyData {
                mem,
                prev_same_base: std::ptr::null_mut::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>(),
                next_same_base: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new(),
                prev_same_offset: std::ptr::null_mut::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>(),
                next_same_offset: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new(),
            },
            OpIndex::new(),
        );
        raw_hash_set_795e::insert_pair_MemoryAddress_3e64_ref(
            &raw mut (*this).all_keys_.base.base.base,
            &mut pair::<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>::__Cr_new_T_T_155_a811d(
                mem, key,
            ),
        );
        ChangeTrackingSnapshotTable_24f2::turboshaft_Set_SnapshotTableKey_OpIndex_KeyData_OpIndex_627d5(
            this as *mut ChangeTrackingSnapshotTable_24f2,
            key,
            value,
        );
    }

    #[inline]
    pub unsafe fn InsertImmutable(
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        offset: i32,
        element_size_log2: u8,
        representation: MemoryRepresentation,
        value: OpIndex,
    ) {
        let mem = MemoryAddress::new(base, index, offset, element_size_log2, representation);
        let existing_key =
            raw_hash_set_795e::find_MemoryAddress(&raw mut (*this).all_keys_.base.base.base, &raw const mem);
        if container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
            FlatHashMapPolicy<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>,
            Hash<MemoryAddress>,
            __Cr_equal_to_7c429<MemoryAddress>,
            pair<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>,
            map_slot_type<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>,
        >(
            &raw const existing_key,
            &raw_hash_set_795e::end::<map_slot_type<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>>(
                &raw mut (*this).all_keys_.base.base.base,
            ),
        ) {
            ChangeTrackingSnapshotTable_24f2::SetNoNotify(
                this as *mut ChangeTrackingSnapshotTable_24f2,
                (*raw_hash_set_795e_iterator::op_arrow(&raw const existing_key)).second,
                value,
            );
            return;
        }
        if raw_hash_set_795e::size(&raw const (*this).all_keys_.base.base.base) > Self::kMaxKeys {
            if (*v8_flags.p()).trace_turbo_bailouts.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    cout.p(),
                    c"Bailing out in Late Load Elimination because of kMaxKeys [2]\n".as_ptr(),
                );
            }
            return;
        }
        // Creating a new key.
        let key = ChangeTrackingSnapshotTable_24f2::turboshaft_NewKey_KeyData_OpIndex_f7f88(
            this as *mut ChangeTrackingSnapshotTable_24f2,
            KeyData {
                mem,
                prev_same_base: std::ptr::null_mut::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>(),
                next_same_base: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new(),
                prev_same_offset: std::ptr::null_mut::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>(),
                next_same_offset: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new(),
            },
            OpIndex::new(),
        );
        raw_hash_set_795e::insert_pair_MemoryAddress_3e64_ref(
            &raw mut (*this).all_keys_.base.base.base,
            &mut pair::<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>::__Cr_new_T_T_155_a811d(
                mem, key,
            ),
        );
        // Call `SetNoNotify` to avoid calls to `OnNewKey` and `OnValueChanged`.
        ChangeTrackingSnapshotTable_24f2::SetNoNotify(this as *mut ChangeTrackingSnapshotTable_24f2, key, value);
    }

    #[inline]
    pub unsafe fn InvalidateAtOffset(this: *mut Self, offset: i32, base: OpIndex) {
        let base_maps =
            SparseOpIndexSnapshotTable::<MapMaskAndOr>::turboshaft_Get_OpIndex_const_fe996((*this).object_maps_, base);
        let offset_keys = raw_hash_set_78a6::find_i32(&raw mut (*this).offset_keys_.base.base.base, &raw const offset);
        if container_internal_op_eq_iterator_ref_iterator_ref_929b3::<
            FlatHashMapPolicy_i32_2a0c,
            Hash<i32>,
            __Cr_equal_to_7c429<i32>,
            pair_const_i32_9ae8,
            map_slot_type_i32_ec83,
        >(
            &raw const offset_keys,
            &raw_hash_set_78a6::end::<map_slot_type_i32_ec83>(&raw mut (*this).offset_keys_.base.base.base),
        ) {
            return;
        }
        let mut it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::begin(
            &raw const (*raw_hash_set_78a6_iterator::op_arrow(&raw const offset_keys)).second,
        );
        while !DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::base_op_eq_end_iterator_ebd02(&raw mut it, DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::end(&raw const (*raw_hash_set_78a6_iterator::op_arrow(&raw const offset_keys)).second)) {
            let mut key = DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::op_deref(&raw mut it);
            // It can overwrite previous stores to any base (except non-aliasing
            // ones).
            if SparseOpIndexSnapshotTable::<bool>::turboshaft_Get_OpIndex_const_c69bd((*this).non_aliasing_objects_, (*turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::data(&raw mut key)).mem.base) {
                DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::base_op_inc_1d76c(&raw mut it);
                continue;
            }
            if !Self::BasesCouldAlias_SnapshotTableKey_OpIndex_KeyData(this, base, base_maps, key) {
                DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::base_op_inc_1d76c(&raw mut it);
                continue;
            }
            it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::base_RemoveAt_iterator_ref_8af6d(&raw mut (*raw_hash_set_78a6_iterator::op_arrow(&raw const offset_keys)).second, &raw mut it);
            ChangeTrackingSnapshotTable_24f2::turboshaft_Set_SnapshotTableKey_OpIndex_KeyData_OpIndex_627d5(this as *mut ChangeTrackingSnapshotTable_24f2, key, OpIndex::Invalid());
        }
    }

    #[inline]
    pub unsafe fn BasesCouldAlias_SnapshotTableKey_OpIndex_KeyData(
        this: *mut Self,
        base: OpIndex,
        base_maps: MapMaskAndOr,
        mut other: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    ) -> bool {
        Self::BasesCouldAlias(
            this,
            base,
            base_maps,
            (*turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::data(&raw mut other)).mem.base,
        )
    }

    #[inline]
    pub unsafe fn BasesCouldAlias(this: *mut Self, base: OpIndex, base_maps: MapMaskAndOr, other: OpIndex) -> bool {
        if is_empty(base_maps) {
            return true;
        }
        let other_maps: MapMaskAndOr = if other.op_eq(base) {
            base_maps
        } else {
            SparseOpIndexSnapshotTable::<MapMaskAndOr>::turboshaft_Get_OpIndex_const_fe996((*this).object_maps_, other)
        };
        if is_empty(other_maps) {
            return true;
        }
        CouldHaveSameMap(base_maps, other_maps)
    }

    #[inline]
    pub unsafe fn ResolveBase(this: *mut Self, mut base: OpIndex) -> OpIndex {
        while (*FixedOpIndexSidetable::<LoadEliminationReplacement>::op_index((*this).replacements_, base))
            .IsLoadElimination()
        {
            base = (*FixedOpIndexSidetable::<LoadEliminationReplacement>::op_index((*this).replacements_, base))
                .replacement();
        }
        base
    }

    #[inline]
    pub unsafe fn AddKeyInBaseOffsetMaps(this: *mut Self, mut key: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776) {
        // Inserting in {base_keys_}.
        let base = (*turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::data(&raw mut key)).mem.base;
        let base_keys =
            raw_hash_set_5e65::find_OpIndex_ref_3509(&raw mut (*this).base_keys_.base.base.base, &raw const base);
        if container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
            FlatHashMapPolicy<OpIndex, BaseData>,
            Hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
            pair<OpIndex, BaseData>,
            map_slot_type<OpIndex, BaseData>,
        >(
            &raw const base_keys,
            &raw_hash_set_5e65::end::<map_slot_type<OpIndex, BaseData>>(&raw mut (*this).base_keys_.base.base.base),
        ) {
            if (*turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::data(&raw mut key)).mem.index.base.valid() {
                DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::base_PushFront_SnapshotTableKey_OpIndex_KeyData_f9633(&raw mut (*raw_hash_set_5e65_iterator::op_arrow(&raw const base_keys)).second.with_indices, key);
            } else {
                DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::base_PushFront_SnapshotTableKey_OpIndex_KeyData_f9633(&raw mut (*raw_hash_set_5e65_iterator::op_arrow(&raw const base_keys)).second.with_offsets, key);
            }
        } else {
            let mut data = BaseData::new();
            if (*turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::data(&raw mut key)).mem.index.base.valid() {
                DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::base_PushFront_SnapshotTableKey_OpIndex_KeyData_f9633(&raw mut data.with_indices, key);
            } else {
                DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::base_PushFront_SnapshotTableKey_OpIndex_KeyData_f9633(&raw mut data.with_offsets, key);
            }
            {
                rt::local!(t_1, pair<OpIndex, BaseData>);
                pair::<OpIndex, BaseData>::ctor_OpIndex_ref(t_1, base, &raw mut data);
                raw_hash_set_5e65::insert_pair_OpIndex_BaseData_ref(&raw mut (*this).base_keys_.base.base.base, t_1);
            }
        }
        if (*turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::data(&raw mut key)).mem.index.base.valid() {
            // Inserting in {index_keys_}.
            DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::base_PushFront_SnapshotTableKey_OpIndex_KeyData_caa6a(&raw mut (*this).index_keys_, key);
        } else {
            // Inserting in {offset_keys_}.
            let offset = (*turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::data(&raw mut key)).mem.offset;
            let offset_keys =
                raw_hash_set_78a6::find_i32(&raw mut (*this).offset_keys_.base.base.base, &raw const offset);
            if container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
                FlatHashMapPolicy_i32_2a0c,
                Hash<i32>,
                __Cr_equal_to_7c429<i32>,
                pair_const_i32_9ae8,
                map_slot_type_i32_ec83,
            >(
                &raw const offset_keys,
                &raw_hash_set_78a6::end::<map_slot_type_i32_ec83>(&raw mut (*this).offset_keys_.base.base.base),
            ) {
                DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::base_PushFront_SnapshotTableKey_OpIndex_KeyData_caa6a(&raw mut (*raw_hash_set_78a6_iterator::op_arrow(&raw const offset_keys)).second, key);
            } else {
                let mut list = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::base_new_8aee1();
                DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::base_PushFront_SnapshotTableKey_OpIndex_KeyData_caa6a(&raw mut list, key);
                {
                    rt::local!(t_2, pair_const_i32_9ae8);
                    pair_const_i32_9ae8::ctor_i32_ref_DoublyThreadedList_ed9f_ref_155(t_2, offset, &raw mut list);
                    raw_hash_set_78a6::insert_pair_i32_1389_ref(&raw mut (*this).offset_keys_.base.base.base, t_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RemoveKeyFromBaseOffsetMaps(this: *mut Self, key: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776) {
        // Removing from {base_keys_}.
        DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::base_Remove_SnapshotTableKey_OpIndex_KeyData_0eedc(key);
        DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::base_Remove_SnapshotTableKey_OpIndex_KeyData_fd7e3(key);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationAnalyzer {
    pub data_: *mut PipelineData,
    pub graph_: *mut Graph,
    pub phase_zone_: *mut Zone,
    pub broker_: *mut JSHeapBroker,
    pub raw_base_assumption_: LateLoadEliminationAnalyzer_RawBaseAssumption,
    pub replacements_: FixedOpIndexSidetable<LoadEliminationReplacement>,
    /// We map: Load-index -> Change-index -> Bitcast-index
    pub int32_truncated_loads_: map_OpIndex_5337,
    /// TODO(dmercadier): {non_aliasing_objects_} tends to be weak for
    /// backing-stores, because they are often stored into an object right after
    /// being created, and often don't have other aliases throughout their
    /// lifetime. It would be more useful to have a more precise tracking of
    /// aliases. Storing a non-aliasing object into a potentially-aliasing one
    /// probably always means that the former becomes potentially-aliasing.
    /// However, storing a non-aliasing object into another non-aliasing object
    /// should be reasonably not-too-hard to track.
    pub non_aliasing_objects_: SparseOpIndexSnapshotTable<bool>,
    pub object_maps_: SparseOpIndexSnapshotTable<MapMaskAndOr>,
    pub memory_: MemoryContentTable,
    pub block_to_snapshot_mapping_: FixedBlockSidetable<__Cr_optional_15d95<LateLoadEliminationAnalyzer_Snapshot>>,
    /// {predecessor_alias_napshots_}, {predecessor_maps_snapshots_} and
    /// {predecessor_memory_snapshots_} are used as temporary vectors when starting
    /// to process a block. We store them as members to avoid reallocation.
    pub predecessor_alias_snapshots_: ZoneVector<SnapshotTable_Snapshot<bool>>,
    pub predecessor_maps_snapshots_: ZoneVector<SnapshotTable_Snapshot<MapMaskAndOr>>,
    pub predecessor_memory_snapshots_: internal_ZoneVector_Snapshot_c8fb9,
}

impl LateLoadEliminationAnalyzer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MemoryContentTable::dtor(&raw mut (*this).memory_);
        SparseOpIndexSnapshotTable::<MapMaskAndOr>::turboshaft_dtor_8f763(&raw mut (*this).object_maps_);
        SparseOpIndexSnapshotTable::<bool>::turboshaft_dtor_bebe3(&raw mut (*this).non_aliasing_objects_);
        map_OpIndex_5337::__Cr_dtor_4bc79(&raw mut (*this).int32_truncated_loads_);
    }
}

pub type LateLoadEliminationAnalyzer_RawBaseAssumption = i32;
pub mod late_load_elimination_analyzer_raw_base_assumption {
    pub const kNoInnerPointer: i32 = 0;
    pub const kMaybeInnerPointer: i32 = 1;
}

impl LateLoadEliminationAnalyzer {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        data: *mut PipelineData,
        graph: *mut Graph,
        phase_zone: *mut Zone,
        broker: *mut JSHeapBroker,
        raw_base_assumption: LateLoadEliminationAnalyzer_RawBaseAssumption,
    ) {
        (*this).data_ = data;
        (*this).graph_ = graph;
        (*this).phase_zone_ = phase_zone;
        (*this).broker_ = broker;
        (*this).raw_base_assumption_ = raw_base_assumption;
        (*this).replacements_ =
            FixedOpIndexSidetable::<LoadEliminationReplacement>::turboshaft_new_usize_Zone_ptr_Graph_ptr_0868d(
                Graph::op_id_count(graph) as usize,
                phase_zone,
                graph,
            );
        map_OpIndex_5337::ctor(&raw mut (*this).int32_truncated_loads_);
        SparseOpIndexSnapshotTable::<bool>::turboshaft_ctor_Zone_ptr_671d6(
            &raw mut (*this).non_aliasing_objects_,
            phase_zone,
        );
        SparseOpIndexSnapshotTable::<MapMaskAndOr>::turboshaft_ctor_Zone_ptr_07952(
            &raw mut (*this).object_maps_,
            phase_zone,
        );
        MemoryContentTable::ctor(
            &raw mut (*this).memory_,
            phase_zone,
            &raw mut (*this).non_aliasing_objects_,
            &raw mut (*this).object_maps_,
            &raw mut (*this).replacements_,
        );
        (*this).block_to_snapshot_mapping_ = FixedBlockSidetable::<
            __Cr_optional_15d95<LateLoadEliminationAnalyzer_Snapshot>,
        >::turboshaft_new_usize_Zone_ptr_b5543(
            Graph::block_count(graph) as usize, phase_zone
        );
        (*this).predecessor_alias_snapshots_ = ZoneVector::<SnapshotTable_Snapshot<bool>>::new(phase_zone);
        (*this).predecessor_maps_snapshots_ = ZoneVector::<SnapshotTable_Snapshot<MapMaskAndOr>>::new(phase_zone);
        (*this).predecessor_memory_snapshots_ = internal_ZoneVector_Snapshot_c8fb9::new(phase_zone);
    }

    #[inline]
    pub unsafe fn GetReplacement(this: *mut Self, index: OpIndex) -> LoadEliminationReplacement {
        *FixedOpIndexSidetable::<LoadEliminationReplacement>::op_index(&raw mut (*this).replacements_, index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationAnalyzer_Snapshot {
    pub alias_snapshot: SnapshotTable_Snapshot<bool>,
    pub maps_snapshot: SnapshotTable_Snapshot<MapMaskAndOr>,
    pub memory_snapshot: SnapshotTable_Snapshot<OpIndex, KeyData>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_LateLoadEliminationReducer_5058f<Next> {
    pub base: Next,
    pub raw_base_assumption_: LateLoadEliminationAnalyzer_RawBaseAssumption,
    pub analyzer_: LateLoadEliminationAnalyzer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_LateLoadEliminationReducer_19d5f<T> {
    pub base: T,
    pub broker: *mut JSHeapBroker,
    pub matcher_: *const OperationMatcher,
    /// Only wasm needs NaNs to be deterministic.
    pub ensure_deterministic_nan: bool,
    pub raw_base_assumption_: LateLoadEliminationAnalyzer_RawBaseAssumption,
    pub analyzer_: LateLoadEliminationAnalyzer,
}

pub type LateLoadEliminationReducer_9dc1 = turboshaft_LateLoadEliminationReducer_19d5f<
    BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer_dc90>>,
>;

impl LateLoadEliminationReducer_9dc1 {
    #[inline]
    pub unsafe fn turboshaft_ctor_3d00f(this: *mut Self) {
        MachineOptimizationReducer_7662::turboshaft_ctor_b5f05(this as *mut MachineOptimizationReducer_7662);
        (*this).raw_base_assumption_ = if PipelineData::pipeline_kind(Assembler_GraphVisitor_0a00::data(Self::Asm::<
            Assembler_GraphVisitor_0a00,
        >(this)))
            == turboshaft_pipeline_kind::kCSA
        {
            late_load_elimination_analyzer_raw_base_assumption::kMaybeInnerPointer
        } else {
            late_load_elimination_analyzer_raw_base_assumption::kNoInnerPointer
        };
        LateLoadEliminationAnalyzer::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_0a00::data(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
            Assembler_GraphVisitor_0a00::modifiable_input_graph(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
            Assembler_GraphVisitor_0a00::phase_zone(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
            PipelineData::broker(Assembler_GraphVisitor_0a00::data(Self::Asm::<Assembler_GraphVisitor_0a00>(this))),
            (*this).raw_base_assumption_,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_4158f(this: *mut Self) {
        LateLoadEliminationAnalyzer::dtor(&raw mut (*this).analyzer_);
        MachineOptimizationReducer_7662::turboshaft_dtor_e70b5(this as *mut MachineOptimizationReducer_7662);
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphLoad_OpIndex_LoadOp_ref_b3c05(
        this: *mut Self,
        ig_index: OpIndex,
        load: *const LoadOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index);
            if replacement.IsLoadElimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx = GraphVisitor::<LoopStackCheckElisionReducer<Self>>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_f7dc0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a, replacement_ig_index, -1);
                // The replacement might itself be a load that int32-truncated.
                LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, replacement_ig_index)
                    .IsTaggedLoadToInt32Load();
                return replacement_idx;
            } else if replacement.IsTaggedLoadToInt32Load() {
                let loaded_rep = MemoryRepresentation::Int32();
                let result_rep = RegisterRepresentation::Word32();
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_7f85>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_7e987(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a.base.base.base.base.base.base.base.base.base.base, GraphVisitor::<LoopStackCheckElisionReducer<Self>>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_f7dc0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a, LoadOp::base(load), -1), GraphVisitor::<LoopStackCheckElisionReducer<Self>>::turboshaft_MapToNewGraph_0_OptionalOpIndex_i32_464_5afd5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a, LoadOp::index(load), -1), (*load).kind, loaded_rep, result_rep, (*load).offset, (*load).element_size_log2);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_dc90>::turboshaft_ReduceInputGraphLoad_OpIndex_LoadOp_ref_1cc4f(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_dc90>,
            ig_index,
            load,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphChange_OpIndex_ChangeOp_ref_d13d0(
        this: *mut Self,
        ig_index: OpIndex,
        change: *const ChangeOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index);
            if replacement.IsInt32TruncationElimination() {
                return GraphVisitor::<LoopStackCheckElisionReducer<Self>>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_f7dc0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a, replacement.replacement(), -1);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_dc90>::turboshaft_ReduceInputGraphChange_OpIndex_ChangeOp_ref_a8f02(this as *mut UniformReducerAdapter<ValueNumberingReducer_dc90>, ig_index, change)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphTaggedBitcast_OpIndex_TaggedBitcastOp_ref_92695(
        this: *mut Self,
        ig_index: OpIndex,
        bitcast: *const TaggedBitcastOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index);
            if replacement.IsTaggedBitcastElimination() {
                return OpIndex::Invalid();
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_dc90>::turboshaft_ReduceInputGraphTaggedBitcast_OpIndex_TaggedBitcastOp_ref_1dd7a(this as *mut UniformReducerAdapter<ValueNumberingReducer_dc90>, ig_index, bitcast)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceAssumeMap_V_HeapObject_ZoneCompactSet_MapRef_7684f(
        this: *mut Self,
        p1: V<HeapObject>,
        p2: ZoneCompactSet<MapRef>,
    ) -> V<None_> {
        // AssumeMaps are currently not used after Load Elimination. We thus remove
        // them now. If they ever become needed for later optimizations, we could
        // consider leaving them in the graph and just ignoring them in the
        // Instruction Selector.
        V::<None_>::new()
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphLoadTrustedPointer_V_Object_LoadTrustedPointerOp_ref_e447f(
        this: *mut Self,
        ig_index: V<Object>,
        load: *const LoadTrustedPointerOp,
    ) -> V<Object> {
        if (*v8_flags.p()).turboshaft_trusted_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index.base);
            if replacement.IsLoadElimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx = GraphVisitor::<LoopStackCheckElisionReducer<Self>>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_f7dc0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a, replacement_ig_index, -1);
                return V::<Object>::new_OpIndex(replacement_idx);
            }
        }
        V::<Object>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_dc90>::turboshaft_ReduceInputGraphLoadTrustedPointer_OpIndex_LoadTrustedPointerOp_ref_1ddfc(this as *mut UniformReducerAdapter<ValueNumberingReducer_dc90>, ig_index.base, load))
    }
}

impl turboshaft_LateLoadEliminationReducer_19d5f<EmitProjectionReducer<ValueNumberingReducer_5969>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_4410e(this: *mut Self) {
        MachineOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer_5969>>::turboshaft_ctor_8bf6c(
            this as *mut MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_5969>>,
        );
        (*this).raw_base_assumption_ = if PipelineData::pipeline_kind(Assembler_GraphVisitor_23d7::data(Self::Asm::<
            Assembler_GraphVisitor_23d7,
        >(this)))
            == turboshaft_pipeline_kind::kCSA
        {
            late_load_elimination_analyzer_raw_base_assumption::kMaybeInnerPointer
        } else {
            late_load_elimination_analyzer_raw_base_assumption::kNoInnerPointer
        };
        LateLoadEliminationAnalyzer::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_23d7::data(Self::Asm::<Assembler_GraphVisitor_23d7>(this)),
            Assembler_GraphVisitor_23d7::modifiable_input_graph(Self::Asm::<Assembler_GraphVisitor_23d7>(this)),
            Assembler_GraphVisitor_23d7::phase_zone(Self::Asm::<Assembler_GraphVisitor_23d7>(this)),
            PipelineData::broker(Assembler_GraphVisitor_23d7::data(Self::Asm::<Assembler_GraphVisitor_23d7>(this))),
            (*this).raw_base_assumption_,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_28e70(this: *mut Self) {
        LateLoadEliminationAnalyzer::dtor(&raw mut (*this).analyzer_);
        MachineOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer_5969>>::turboshaft_dtor_117d3(
            this as *mut MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_5969>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphLoad_OpIndex_LoadOp_ref_3cb4f(
        this: *mut Self,
        ig_index: OpIndex,
        load: *const LoadOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index);
            if replacement.IsLoadElimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx = GraphVisitor_7001::turboshaft_MapToNewGraph_0_OpIndex_i32_237_186ce(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_23d7>(this)).base_GraphVisitor_7001,
                    replacement_ig_index,
                    -1,
                );
                // The replacement might itself be a load that int32-truncated.
                LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, replacement_ig_index)
                    .IsTaggedLoadToInt32Load();
                return replacement_idx;
            } else if replacement.IsTaggedLoadToInt32Load() {
                let loaded_rep = MemoryRepresentation::Int32();
                let result_rep = RegisterRepresentation::Word32();
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_12b0>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_772d8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_23d7>(this)).base_GraphVisitor_7001.base.base.base.base.base.base.base.base, GraphVisitor_7001::turboshaft_MapToNewGraph_0_OpIndex_i32_237_186ce(&raw mut (*Self::Asm::<Assembler_GraphVisitor_23d7>(this)).base_GraphVisitor_7001, LoadOp::base(load), -1), GraphVisitor_7001::turboshaft_MapToNewGraph_0_OptionalOpIndex_i32_464_09735(&raw mut (*Self::Asm::<Assembler_GraphVisitor_23d7>(this)).base_GraphVisitor_7001, LoadOp::index(load), -1), (*load).kind, loaded_rep, result_rep, (*load).offset, (*load).element_size_log2);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_5969>::turboshaft_ReduceInputGraphLoad_OpIndex_LoadOp_ref_25a35(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_5969>,
            ig_index,
            load,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphChange_OpIndex_ChangeOp_ref_eb705(
        this: *mut Self,
        ig_index: OpIndex,
        change: *const ChangeOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index);
            if replacement.IsInt32TruncationElimination() {
                return GraphVisitor_7001::turboshaft_MapToNewGraph_0_OpIndex_i32_237_186ce(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_23d7>(this)).base_GraphVisitor_7001,
                    replacement.replacement(),
                    -1,
                );
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_5969>::turboshaft_ReduceInputGraphChange_OpIndex_ChangeOp_ref_ff25e(this as *mut UniformReducerAdapter<ValueNumberingReducer_5969>, ig_index, change)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphTaggedBitcast_OpIndex_TaggedBitcastOp_ref_608e6(
        this: *mut Self,
        ig_index: OpIndex,
        bitcast: *const TaggedBitcastOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index);
            if replacement.IsTaggedBitcastElimination() {
                return OpIndex::Invalid();
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_5969>::turboshaft_ReduceInputGraphTaggedBitcast_OpIndex_TaggedBitcastOp_ref_9ee73(this as *mut UniformReducerAdapter<ValueNumberingReducer_5969>, ig_index, bitcast)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceAssumeMap_V_HeapObject_ZoneCompactSet_MapRef_299b1(
        this: *mut Self,
        p1: V<HeapObject>,
        p2: ZoneCompactSet<MapRef>,
    ) -> V<None_> {
        // AssumeMaps are currently not used after Load Elimination. We thus remove
        // them now. If they ever become needed for later optimizations, we could
        // consider leaving them in the graph and just ignoring them in the
        // Instruction Selector.
        V::<None_>::new()
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphLoadTrustedPointer_V_Object_LoadTrustedPointerOp_ref_ec200(
        this: *mut Self,
        ig_index: V<Object>,
        load: *const LoadTrustedPointerOp,
    ) -> V<Object> {
        if (*v8_flags.p()).turboshaft_trusted_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index.base);
            if replacement.IsLoadElimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx = GraphVisitor_7001::turboshaft_MapToNewGraph_0_OpIndex_i32_237_186ce(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_23d7>(this)).base_GraphVisitor_7001,
                    replacement_ig_index,
                    -1,
                );
                return V::<Object>::new_OpIndex(replacement_idx);
            }
        }
        V::<Object>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_5969>::turboshaft_ReduceInputGraphLoadTrustedPointer_OpIndex_LoadTrustedPointerOp_ref_d12a8(this as *mut UniformReducerAdapter<ValueNumberingReducer_5969>, ig_index.base, load))
    }
}

impl turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963> {
    #[inline]
    pub unsafe fn turboshaft_ctor_3f40e(this: *mut Self) {
        WasmCodeCoverageReducer_4963::ctor(this as *mut WasmCodeCoverageReducer_4963);
        (*this).raw_base_assumption_ = if PipelineData::pipeline_kind(Assembler_GraphVisitor_0103::data(Self::Asm::<
            Assembler_GraphVisitor_0103,
        >(this)))
            == turboshaft_pipeline_kind::kCSA
        {
            late_load_elimination_analyzer_raw_base_assumption::kMaybeInnerPointer
        } else {
            late_load_elimination_analyzer_raw_base_assumption::kNoInnerPointer
        };
        LateLoadEliminationAnalyzer::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_0103::data(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
            Assembler_GraphVisitor_0103::modifiable_input_graph(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
            Assembler_GraphVisitor_0103::phase_zone(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
            PipelineData::broker(Assembler_GraphVisitor_0103::data(Self::Asm::<Assembler_GraphVisitor_0103>(this))),
            (*this).raw_base_assumption_,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_4a2f8(this: *mut Self) {
        LateLoadEliminationAnalyzer::dtor(&raw mut (*this).analyzer_);
        WasmCodeCoverageReducer_4963::dtor(this as *mut WasmCodeCoverageReducer_4963);
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphLoad_OpIndex_LoadOp_ref_916fd(
        this: *mut Self,
        ig_index: OpIndex,
        load: *const LoadOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index);
            if replacement.IsLoadElimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx = GraphVisitor_98b2::turboshaft_MapToNewGraph_0_OpIndex_i32_237_bfb02(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2,
                    replacement_ig_index,
                    -1,
                );
                // The replacement might itself be a load that int32-truncated.
                LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, replacement_ig_index)
                    .IsTaggedLoadToInt32Load();
                return replacement_idx;
            } else if replacement.IsTaggedLoadToInt32Load() {
                let loaded_rep = MemoryRepresentation::Int32();
                let result_rep = RegisterRepresentation::Word32();
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_df2f8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, GraphVisitor_98b2::turboshaft_MapToNewGraph_0_OpIndex_i32_237_bfb02(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2, LoadOp::base(load), -1), GraphVisitor_98b2::turboshaft_MapToNewGraph_0_OptionalOpIndex_i32_464_63bd5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2, LoadOp::index(load), -1), (*load).kind, loaded_rep, result_rep, (*load).offset, (*load).element_size_log2);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_60ea>::turboshaft_ReduceInputGraphLoad_OpIndex_LoadOp_ref_3489d(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_60ea>,
            ig_index,
            load,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphChange_OpIndex_ChangeOp_ref_f3498(
        this: *mut Self,
        ig_index: OpIndex,
        change: *const ChangeOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index);
            if replacement.IsInt32TruncationElimination() {
                return GraphVisitor_98b2::turboshaft_MapToNewGraph_0_OpIndex_i32_237_bfb02(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2,
                    replacement.replacement(),
                    -1,
                );
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_60ea>::turboshaft_ReduceInputGraphChange_OpIndex_ChangeOp_ref_07449(this as *mut UniformReducerAdapter<ValueNumberingReducer_60ea>, ig_index, change)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphTaggedBitcast_OpIndex_TaggedBitcastOp_ref_084f6(
        this: *mut Self,
        ig_index: OpIndex,
        bitcast: *const TaggedBitcastOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index);
            if replacement.IsTaggedBitcastElimination() {
                return OpIndex::Invalid();
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_60ea>::turboshaft_ReduceInputGraphTaggedBitcast_OpIndex_TaggedBitcastOp_ref_74218(this as *mut UniformReducerAdapter<ValueNumberingReducer_60ea>, ig_index, bitcast)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceAssumeMap_V_HeapObject_ZoneCompactSet_MapRef_2c513(
        this: *mut Self,
        p1: V<HeapObject>,
        p2: ZoneCompactSet<MapRef>,
    ) -> V<None_> {
        // AssumeMaps are currently not used after Load Elimination. We thus remove
        // them now. If they ever become needed for later optimizations, we could
        // consider leaving them in the graph and just ignoring them in the
        // Instruction Selector.
        V::<None_>::new()
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphLoadTrustedPointer_V_Object_LoadTrustedPointerOp_ref_f3fbd(
        this: *mut Self,
        ig_index: V<Object>,
        load: *const LoadTrustedPointerOp,
    ) -> V<Object> {
        if (*v8_flags.p()).turboshaft_trusted_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index.base);
            if replacement.IsLoadElimination() {
                let replacement_ig_index = replacement.replacement();
                let replacement_idx = GraphVisitor_98b2::turboshaft_MapToNewGraph_0_OpIndex_i32_237_bfb02(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2,
                    replacement_ig_index,
                    -1,
                );
                return V::<Object>::new_OpIndex(replacement_idx);
            }
        }
        V::<Object>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_60ea>::turboshaft_ReduceInputGraphLoadTrustedPointer_OpIndex_LoadTrustedPointerOp_ref_b4a2d(this as *mut UniformReducerAdapter<ValueNumberingReducer_60ea>, ig_index.base, load))
    }
}

impl<Next: Copy> turboshaft_LateLoadEliminationReducer_5058f<Next> {
    #[inline]
    pub unsafe fn Asm<T: Copy>(this: *mut Self) -> *mut T { (this as *mut u8).sub(32) as *mut T }

    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            LateLoadEliminationAnalyzer::Run(&raw mut (*this).analyzer_);
        }
    }
}

impl<T: Copy> turboshaft_LateLoadEliminationReducer_19d5f<T> {
    #[inline]
    pub unsafe fn Asm<U: Copy>(this: *mut Self) -> *mut U { (this as *mut u8).sub(32) as *mut U }

    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            LateLoadEliminationAnalyzer::Run(&raw mut (*this).analyzer_);
        }
    }
}
