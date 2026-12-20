// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/late-load-elimination-reducer.cc, src/compiler/turboshaft/late-load-elimination-reducer.h

use crate::builtin_definitions::builtin;
use crate::imports::cout;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::container_utils::{all_equal_Vector_const_OpIndex, all_of_Vector_const_bool};
use crate::src::base::doubly_threaded_list::{
    DoublyThreadedList_b283, DoublyThreadedList_b283_iterator, DoublyThreadedList_ed9f,
    DoublyThreadedList_ed9f_iterator,
};
use crate::src::base::enum_set::EnumSet_ConfigFlags_i8;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_map::{
    SmallMap_map_OpIndex_OpIndex_4_equal_key, SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator,
};
use crate::src::base::vector::{
    Vector_const_MapMaskAndOr, Vector_const_OpIndex, Vector_const_bool,
    base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_2c600,
    base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_a233b,
    base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_e09c5,
};
use crate::src::compiler::heap_refs::{MapRef, ObjectRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::analyzer_iterator::AnalyzerIterator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_2bb6, AssemblerOpInterface_a4ef, AssemblerOpInterface_c410, Assembler_GraphVisitor_0103,
    Assembler_GraphVisitor_0a00, Assembler_GraphVisitor_23d7, EmitProjectionReducer_9ccd,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer_50a8;
use crate::src::compiler::turboshaft::copying_phase::{GraphVisitor_7001, GraphVisitor_98b2, GraphVisitor_dc2a};
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OpIndexIterator, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{
    OpIndex, OptionalOpIndex, V_HeapObject, V_None_, V_Object, op_eq_OptionalOpIndex,
};
use crate::src::compiler::turboshaft::loop_finder::LoopFinder;
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer_7662, MachineOptimizationReducer_9061,
};
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, AssumeMapOp, AtomicRMWOp, CallOp, ChangeOp, ConstantOp, FrameStateOp, GotoOp, LoadOp,
    LoadTrustedPointerOp, OpEffects, Operation, OperationT_FrameStateOp, SaturatedUint8, ShouldSkipOperation, StoreOp,
    TaggedBitcastOp, TryGetBuiltinId, WordBinopOp, constant_op_kind, op_shl_OpIndex, opcode,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, turboshaft_pipeline_kind};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, op_eq, op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::{
    FixedOpIndexSidetable_LoadEliminationReplacement, FixedOpIndexSidetable_SaturatedUint8,
    detail_FixedSidetable_optional_Snapshot_BlockIndex_93324, turboshaft_FixedBlockSidetable_optional_Snapshot_a47ea,
};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable_24f2, NoChangeCallback, SnapshotTableKey_MapMaskAndOr_NoKeyData,
    SnapshotTableKey_bool_NoKeyData, SnapshotTable_MapMaskAndOr, SnapshotTable_MapMaskAndOr_Snapshot,
    SnapshotTable_bool, SnapshotTable_bool_Snapshot, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086, turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b,
};
use crate::src::compiler::turboshaft::snapshot_table_opindex::{
    SparseOpIndexSnapshotTable_MapMaskAndOr, SparseOpIndexSnapshotTable_bool,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_2788, UniformReducerAdapter_796c, UniformReducerAdapter_e4c7,
};
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer_4963;
use crate::src::copies::base::iterator::iterator_range_OpIndexIterator;
use crate::src::copies::lib::__optional::optional::{
    __Cr___optional_storage_base_Snapshot_90d5f, __Cr_optional_Snapshot_e2092, optional_Builtin,
    optional_SnapshotTableKey_bool_NoKeyData,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_const_OpIndex_BaseData_24360, get_0_const_OpIndex_47bc, get_0_const_OpIndex_OpIndex,
    get_1_const_OpIndex_000a, get_1_const_OpIndex_OpIndex, pair_MemoryAddress_3e64, pair_OpIndex_BaseData,
    pair_const_OpIndex_de11, pair_i32_1389,
};
use crate::src::copies::lib::map::{
    __map_iterator_1c6c, map_OpIndex_5337, op_eq___map_iterator_1c6c_ref, op_ne___map_iterator_1c6c_ref,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_iterator_ref_iterator_ref_a464e, container_internal_op_eq_iterator_ref_iterator_ref_dcf23,
    container_internal_op_eq_iterator_ref_iterator_ref_e36b1, container_internal_op_ne_iterator_ref_iterator_ref_41d00,
    container_internal_op_ne_iterator_ref_iterator_ref_4b382, container_internal_op_ne_iterator_ref_iterator_ref_a4f75,
    container_internal_op_ne_iterator_ref_iterator_ref_b4646, raw_hash_set_5e65, raw_hash_set_5e65_iterator,
    raw_hash_set_6103_iterator, raw_hash_set_78a6, raw_hash_set_78a6_iterator, raw_hash_set_795e,
    raw_hash_set_795e_iterator,
};
use crate::src::flags::flags::v8_flags;
use crate::src::objects::heap_object::HeapObject;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::{ZoneCompactSet_MapRef, ZoneCompactSet_MapRef_const_iterator};
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMap_MemoryAddress_a987, ZoneAbslFlatHashMap_OpIndex_BaseData_77c1, ZoneAbslFlatHashMap_i32_7138,
    internal_ZoneVector_Snapshot_1d13f, internal_ZoneVector_Snapshot_c8fb9, internal_ZoneVector_Snapshot_e0308,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashStateBase_MixingHashState, MixingHashState};
use std::mem::offset_of;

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
        rt::large!(loop_finder, LoopFinder);
        LoopFinder::ctor(loop_finder, (*this).phase_zone_, (*this).graph_, EnumSet_ConfigFlags_i8::new());
        let _loop_finder = rt::guard(loop_finder);
        let mut iterator = rt::room!(AnalyzerIterator);
        AnalyzerIterator::ctor(&raw mut iterator, (*this).phase_zone_, (*this).graph_, loop_finder);
        let _iterator = rt::guard(&raw mut iterator);
        let mut compute_start_snapshot: bool = true;
        while AnalyzerIterator::HasNext(&raw const iterator) {
            let block = AnalyzerIterator::Next(&raw mut iterator);
            Self::ProcessBlock(this, block, compute_start_snapshot);
            compute_start_snapshot = true;
            // Consider re-processing for loops.
            let last =
                Operation::TryCast_GotoOp(Block::turboshaft_LastOperation_Graph_ref_const_70277(block, (*this).graph_))
                    as *const GotoOp;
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
                        let mut pred_snapshots = *detail_FixedSidetable_optional_Snapshot_BlockIndex_93324::op_index(
                            &raw mut (*this).block_to_snapshot_mapping_.base,
                            Block::index(loop_1st_pred),
                        );
                        SnapshotTable_bool::StartNewSnapshot_NoChangeCallback(
                            &raw mut (*this).non_aliasing_objects_.base,
                            (*__Cr_optional_Snapshot_e2092::op_arrow(&raw mut pred_snapshots)).alias_snapshot,
                            &NoChangeCallback { _empty: 0 },
                        );
                        SnapshotTable_MapMaskAndOr::StartNewSnapshot_NoChangeCallback(
                            &raw mut (*this).object_maps_.base,
                            (*__Cr_optional_Snapshot_e2092::op_arrow(&raw mut pred_snapshots)).maps_snapshot,
                            &NoChangeCallback { _empty: 0 },
                        );
                        ChangeTrackingSnapshotTable_24f2::StartNewSnapshot(
                            &raw mut (*this).memory_.base,
                            (*__Cr_optional_Snapshot_e2092::op_arrow(&raw mut pred_snapshots)).memory_snapshot,
                        );
                        AnalyzerIterator::MarkLoopForRevisit(&raw mut iterator);
                        compute_start_snapshot = false;
                    } else {
                        Self::SealAndDiscard(this);
                    }
                }
            }
        }
        let mut total_use_counts = FixedOpIndexSidetable_SaturatedUint8::new(
            Graph::op_id_count((*this).graph_) as usize,
            (*this).phase_zone_,
            (*this).graph_,
        );
        // Incorpoare load elimination decisions into int32-truncation data.
        let mut it = map_OpIndex_5337::begin(&raw mut (*this).int32_truncated_loads_);
        while op_ne___map_iterator_1c6c_ref(it, map_OpIndex_5337::end(&raw mut (*this).int32_truncated_loads_)) {
            let load_idx = (*__map_iterator_1c6c::op_arrow(&raw const it)).first;
            let truncations: *mut SmallMap_map_OpIndex_OpIndex_4_equal_key =
                &raw mut (*__map_iterator_1c6c::op_arrow(&raw const it)).second;
            let replacement = Self::GetReplacement(this, load_idx);
            // We distinguish a few different cases.
            if !replacement.IsLoadElimination() {
                // Case 1: This load is not going to be eliminated.
                SaturatedUint8::op_add_assign(
                    FixedOpIndexSidetable_SaturatedUint8::op_index(&raw mut total_use_counts, load_idx),
                    (*Graph::Get((*this).graph_, load_idx)).saturated_use_count,
                );
                // Check if all uses we know so far, are all truncating uses.
                if (*FixedOpIndexSidetable_SaturatedUint8::op_index(&raw mut total_use_counts, load_idx)).IsSaturated()
                    || (*FixedOpIndexSidetable_SaturatedUint8::op_index(&raw mut total_use_counts, load_idx))
                        .GetUnsaturated() as usize
                        > SmallMap_map_OpIndex_OpIndex_4_equal_key::size(truncations)
                {
                    // We do know that we cannot int32-truncate this load, so eliminate
                    // it from the candidates.
                    map_OpIndex_5337::erase(
                        &raw mut (*this).int32_truncated_loads_,
                        __map_iterator_1c6c::op_post_inc(&raw mut it, 0),
                    );
                    continue;
                }
                // Otherwise, keep this candidate.
                __map_iterator_1c6c::op_inc(&raw mut it);
            } else {
                let replaced_by_idx: OpIndex = replacement.replacement();
                let replaced_by: *const Operation = Graph::Get((*this).graph_, replaced_by_idx);
                if !Operation::Is_LoadOp(replaced_by) {
                    // Case 2: This load is replaced by a non-load (e.g. by the value
                    // stored that the load would read). This load cannot be truncated
                    // (because we are not going to have a load anymore), so eliminate it
                    // from the candidates.
                    map_OpIndex_5337::erase(
                        &raw mut (*this).int32_truncated_loads_,
                        __map_iterator_1c6c::op_post_inc(&raw mut it, 0),
                    );
                } else {
                    // Case 3: This load is replaced by another load, so the truncating
                    // and the total uses have to be merged into the replacing use.
                    let it2 =
                        map_OpIndex_5337::find(&raw mut (*this).int32_truncated_loads_, &raw const replaced_by_idx);
                    if op_eq___map_iterator_1c6c_ref(
                        it2,
                        map_OpIndex_5337::end(&raw mut (*this).int32_truncated_loads_),
                    ) {
                        // Case 3a: The replacing load is not tracked, so we assume it has
                        // non-truncating uses, so we can also ignore this load.
                        map_OpIndex_5337::erase(
                            &raw mut (*this).int32_truncated_loads_,
                            __map_iterator_1c6c::op_post_inc(&raw mut it, 0),
                        );
                    } else {
                        // Case 3b: The replacing load might have be a candidate for int32
                        // truncation, we merge the information into that load.
                        SaturatedUint8::op_add_assign(
                            FixedOpIndexSidetable_SaturatedUint8::op_index(&raw mut total_use_counts, replaced_by_idx),
                            (*Graph::Get((*this).graph_, load_idx)).saturated_use_count,
                        );
                        SmallMap_map_OpIndex_OpIndex_4_equal_key::insert_iterator(
                            &raw mut (*__map_iterator_1c6c::op_arrow(&raw const it2)).second,
                            SmallMap_map_OpIndex_OpIndex_4_equal_key::begin(truncations),
                            SmallMap_map_OpIndex_OpIndex_4_equal_key::end(truncations),
                        );
                        map_OpIndex_5337::erase(
                            &raw mut (*this).int32_truncated_loads_,
                            __map_iterator_1c6c::op_post_inc(&raw mut it, 0),
                        );
                    }
                }
            }
        }
        // We have prepared everything and now extract the necessary replacement
        // information.
        let mut begin_1 = map_OpIndex_5337::begin(&raw mut (*this).int32_truncated_loads_);
        let end_1 = map_OpIndex_5337::end(&raw mut (*this).int32_truncated_loads_);
        while op_ne___map_iterator_1c6c_ref(begin_1, end_1) {
            'next: {
                let parts: *const pair_const_OpIndex_de11 = __map_iterator_1c6c::op_deref(&raw const begin_1);
                let load_idx: *const OpIndex = get_0_const_OpIndex_47bc(parts);
                let int32_truncations: *const SmallMap_map_OpIndex_OpIndex_4_equal_key =
                    get_1_const_OpIndex_000a(parts);
                if SmallMap_map_OpIndex_OpIndex_4_equal_key::empty(int32_truncations) {
                    break 'next;
                }
                if (*FixedOpIndexSidetable_SaturatedUint8::op_index(&raw mut total_use_counts, *load_idx))
                    .Is(SmallMap_map_OpIndex_OpIndex_4_equal_key::size(int32_truncations) as i32)
                {
                    let range_2: *const SmallMap_map_OpIndex_OpIndex_4_equal_key = int32_truncations;
                    let mut begin_2 = SmallMap_map_OpIndex_OpIndex_4_equal_key::begin_const(range_2);
                    let end_2 = SmallMap_map_OpIndex_OpIndex_4_equal_key::end_const(range_2);
                    while !SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator::op_eq(
                        &raw const begin_2,
                        &raw const end_2,
                    ) {
                        let parts_2 =
                            *SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator::op_deref(&raw const begin_2);
                        let change_idx: *const OpIndex = get_0_const_OpIndex_OpIndex(&raw const parts_2);
                        let bitcast_idx: *const OpIndex = get_1_const_OpIndex_OpIndex(&raw const parts_2);
                        *FixedOpIndexSidetable_LoadEliminationReplacement::op_index(
                            &raw mut (*this).replacements_,
                            *change_idx,
                        ) = LoadEliminationReplacement::Int32TruncationElimination(*load_idx);
                        *FixedOpIndexSidetable_LoadEliminationReplacement::op_index(
                            &raw mut (*this).replacements_,
                            *bitcast_idx,
                        ) = LoadEliminationReplacement::TaggedBitcastElimination();
                        *FixedOpIndexSidetable_LoadEliminationReplacement::op_index(
                            &raw mut (*this).replacements_,
                            *load_idx,
                        ) = LoadEliminationReplacement::TaggedLoadToInt32Load();
                        SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator::op_inc(&raw mut begin_2);
                    }
                }
            }
            __map_iterator_1c6c::op_inc(&raw mut begin_1);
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
        let mut begin_1 = iterator_range_OpIndexIterator::begin(&raw const range_1);
        let end_1 = iterator_range_OpIndexIterator::end(&raw const range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let op_idx: OpIndex = begin_1.op_deref();
                let op: *mut Operation = Graph::Get((*this).graph_, op_idx);
                if ShouldSkipOptimizationStep() {
                    break 'next;
                }
                if ShouldSkipOperation(op) {
                    break 'next;
                }
                match (*op).opcode {
                    opcode::kLoadTrustedPointer => {
                        if (*v8_flags.p()).turboshaft_trusted_load_elimination.to_bool() {
                            Self::ProcessTrustedLoad(this, op_idx, Operation::Cast_LoadTrustedPointerOp(op));
                        }
                    }
                    opcode::kLoad => {
                        // Eliminate load or update state
                        Self::ProcessLoad(this, op_idx, Operation::Cast_LoadOp(op));
                    }
                    opcode::kStore => {
                        // Update state (+ maybe invalidate aliases)
                        Self::ProcessStore(this, op_idx, Operation::Cast_StoreOp(op));
                    }
                    opcode::kAllocate => {
                        // Create new non-alias
                        Self::ProcessAllocate(this, op_idx, Operation::Cast_AllocateOp(op));
                    }
                    opcode::kCall => {
                        // Invalidate state (+ maybe invalidate aliases)
                        Self::ProcessCall(this, op_idx, Operation::Cast_CallOp(op));
                    }
                    opcode::kAssumeMap => {
                        // Update known maps
                        Self::ProcessAssumeMap(this, op_idx, Operation::Cast_AssumeMapOp(op));
                    }
                    opcode::kChange => {
                        // Check for tagged -> word32 load replacement
                        Self::ProcessChange(this, op_idx, Operation::Cast_ChangeOp(op));
                    }
                    opcode::kWordBinop => {
                        // A WordBinop should never invalidate aliases (since the only time when
                        // it should take a non-aliasing object as input is for Smi checks).
                        Self::DcheckWordBinop(this, op_idx, Operation::Cast_WordBinopOp(op));
                    }
                    opcode::kFrameState
                    | opcode::kDeoptimizeIf
                    | opcode::kComparison
                    | opcode::kTrapIf
                    | opcode::kWasmTrap => {}
                    opcode::kDeoptimize | opcode::kReturn => {}
                    opcode::kAtomicRMW => {
                        Self::ProcessAtomicRMW(this, op_idx, Operation::Cast_AtomicRMWOp(op));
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
                    | opcode::kWasmFXArgBuffer => {
                        // We explicitly break for those operations that have can_write effects
                        // but don't actually write, or cannot interfere with load elimination.
                    }
                    _ => {
                        rt::check!(!Operation::Effects(op).can_write(), V8_Fatal, c"!op.Effects().can_write()");
                        Self::InvalidateAllNonAliasingInputs(this, op);
                    }
                }
                let t_2: OpEffects = Operation::Effects(op);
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

// Returns true if replacing a Load with a RegisterRepresentation
// {expected_reg_rep} and MemoryRepresentation of {expected_loaded_repr} with an
// operation with RegisterRepresentation {actual} is valid. For instance,
// replacing an operation that returns a Float64 by one that returns a Word64 is
// not valid. Similarly, replacing a Tagged with an untagged value is probably
// not valid because of the GC.
pub unsafe fn RepIsCompatible(
    actual: RegisterRepresentation,
    expected_reg_repr: RegisterRepresentation,
    expected_loaded_repr: MemoryRepresentation,
) -> bool {
    if expected_loaded_repr.SizeInBytes()
        != MemoryRepresentation::FromRegisterRepresentation(actual, true).SizeInBytes()
    {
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
        map_OpIndex_5337::op_index(&raw mut (*this).int32_truncated_loads_, &raw const op_idx);
        let existing = MemoryContentTable::Find(&raw mut (*this).memory_, load);
        if existing.valid() {
            let replacement: *const Operation = Graph::Get((*this).graph_, existing);
            if RepIsCompatible(
                *Operation::outputs_rep(replacement).op_index(0),
                *LoadOp::outputs_rep(load).op_index(0),
                (*load).loaded_rep,
            ) {
                *FixedOpIndexSidetable_LoadEliminationReplacement::op_index(&raw mut (*this).replacements_, op_idx) =
                    LoadEliminationReplacement::LoadElimination(existing);
                return;
            }
        }
        // Reset the replacement of {op_idx} to Invalid, in case a previous visit of a
        // loop has set it to something else.
        *FixedOpIndexSidetable_LoadEliminationReplacement::op_index(&raw mut (*this).replacements_, op_idx) =
            LoadEliminationReplacement::None_();
        let base = Operation::TryCast_ConstantOp(Graph::Get((*this).graph_, LoadOp::base(load))) as *const ConstantOp;
        if !base.is_null() && (*base).kind == constant_op_kind::kExternal {
            return;
        }
        MemoryContentTable::Insert_LoadOp_ref(&raw mut (*this).memory_, load, op_idx);
    }

    pub unsafe fn ProcessTrustedLoad(this: *mut Self, op_idx: OpIndex, load: *const LoadTrustedPointerOp) {
        // We need to insert the load into the truncation mapping as a key, because
        // all loads need to be revisited during processing.
        map_OpIndex_5337::op_index(&raw mut (*this).int32_truncated_loads_, &raw const op_idx);
        let existing = MemoryContentTable::Find_LoadTrustedPointerOp_ref(&raw mut (*this).memory_, load);
        if existing.valid() {
            let replacement: *const Operation = Graph::Get((*this).graph_, existing);
            *FixedOpIndexSidetable_LoadEliminationReplacement::op_index(&raw mut (*this).replacements_, op_idx) =
                LoadEliminationReplacement::LoadElimination(existing);
            return;
        }
        // Reset the replacement of {op_idx} to Invalid, in case a previous visit of a
        // loop has set it to something else.
        *FixedOpIndexSidetable_LoadEliminationReplacement::op_index(&raw mut (*this).replacements_, op_idx) =
            LoadEliminationReplacement::None_();
        MemoryContentTable::Insert_LoadTrustedPointerOp_ref(&raw mut (*this).memory_, load, op_idx);
    }

    pub unsafe fn ProcessStore(this: *mut Self, op_idx: OpIndex, store: *const StoreOp) {
        if StoreOp::memory_order(store).base.base.base.base.base.has_value() && (*v8_flags.p()).wasm_shared.to_bool() {
            // The conservative approach (easier to implement, but eliminates less): we
            // need to invalidate all addresses that could be loaded afterwards with a
            // SeqCst Load.
            MemoryContentTable::InvalidateEverything(&raw mut (*this).memory_);
            // Updating aliases if the value stored was known as non-aliasing.
            Self::InvalidateIfAlias(this, StoreOp::value(store));
            return;
        }
        // If we have a raw base and we allow those to be inner pointers, we can
        // overwrite arbitrary values and need to invalidate anything that is
        // potentially aliasing.
        let invalidate_maybe_aliasing: bool = !(*store).kind.tagged_base()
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
        if SparseOpIndexSnapshotTable_bool::HasKeyFor(&raw const (*this).non_aliasing_objects_, value) {
            SparseOpIndexSnapshotTable_bool::Set(&raw mut (*this).non_aliasing_objects_, value, false);
        }
        // If we just stored a map, invalidate all object_maps_.
        if (*store).offset as usize == offset_of!(HeapObject, map_) && !StoreOp::index(store).base.valid() {
            Self::WipeAllMaps(this);
        }
    }

    pub unsafe fn WipeAllMaps(this: *mut Self) {
        let mut begin_1 = SparseOpIndexSnapshotTable_MapMaskAndOr::begin(&raw mut (*this).object_maps_);
        let end_1 = SparseOpIndexSnapshotTable_MapMaskAndOr::end(&raw mut (*this).object_maps_);
        while container_internal_op_ne_iterator_ref_iterator_ref_b4646(&raw const begin_1, &raw const end_1) {
            let it = *raw_hash_set_6103_iterator::op_deref(&raw const begin_1);
            SnapshotTable_MapMaskAndOr::Set(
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

    // Since we only loosely keep track of what can or can't alias, we assume that
    // anything that was guaranteed to not alias with anything (because it's in
    // {non_aliasing_objects_}) can alias with anything when coming back from the
    // call if it was an argument of the call.
    pub unsafe fn ProcessCall(this: *mut Self, op_idx: OpIndex, op: *const CallOp) {
        let callee: *const Operation = Graph::Get((*this).graph_, CallOp::callee(op).base);
        // Some builtins do not create aliases and do not invalidate existing
        // memory, and some even return fresh objects. For such cases, we don't
        // invalidate the state, and record the non-alias if any.
        let mut builtin_id = TryGetBuiltinId(Operation::TryCast_ConstantOp_const(callee), (*this).broker_);
        if builtin_id.to_bool() {
            match *optional_Builtin::op_deref(&raw mut builtin_id) {
                builtin::CreateShallowObjectLiteral => {
                    // This builtin creates a fresh non-aliasing object.
                    SparseOpIndexSnapshotTable_bool::Set(&raw mut (*this).non_aliasing_objects_, op_idx, true);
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

    // The only time an Allocate should flow into a WordBinop is for Smi checks
    // (which, by the way, should be removed by MachineOptimizationReducer (since
    // Allocate never returns a Smi), but there is no guarantee that this happens
    // before load elimination). So, there is no need to invalidate non-aliases, and
    // we just DCHECK in this function that indeed, nothing else than a Smi check
    // happens on non-aliasing objects.
    pub unsafe fn DcheckWordBinop(this: *mut Self, op_idx: OpIndex, binop: *const WordBinopOp) {}

    pub unsafe fn InvalidateAllNonAliasingInputs(this: *mut Self, op: *const Operation) {
        let range_1 = Operation::inputs(op);
        for input in rt::values(range_1.begin(), range_1.end()) {
            Self::InvalidateIfAlias(this, input);
        }
    }

    pub unsafe fn InvalidateIfAlias(this: *mut Self, op_idx: OpIndex) {
        let mut key = SparseOpIndexSnapshotTable_bool::TryGetKeyFor(&raw const (*this).non_aliasing_objects_, op_idx);
        if key.base.base.base.base.base.has_value()
            && *SnapshotTable_bool::Get(
                &raw const (*this).non_aliasing_objects_.base,
                *optional_SnapshotTableKey_bool_NoKeyData::op_deref(&raw mut key),
            )
        {
            SnapshotTable_bool::Set(
                &raw mut (*this).non_aliasing_objects_.base,
                *optional_SnapshotTableKey_bool_NoKeyData::op_deref(&raw mut key),
                false,
            );
        }
        let frame_state = Operation::TryCast_FrameStateOp(Graph::Get((*this).graph_, op_idx)) as *const FrameStateOp;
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
            let range_1 = OperationT_FrameStateOp::inputs_const(frame_state as *const OperationT_FrameStateOp);
            for input in rt::values(range_1.begin(), range_1.end()) {
                Self::InvalidateIfAlias(this, input);
            }
        }
    }

    pub unsafe fn ProcessAllocate(this: *mut Self, op_idx: OpIndex, p2: *const AllocateOp) {
        SparseOpIndexSnapshotTable_bool::Set(&raw mut (*this).non_aliasing_objects_, op_idx, true);
    }

    pub unsafe fn ProcessAssumeMap(this: *mut Self, op_idx: OpIndex, assume_map: *const AssumeMapOp) {
        let object = AssumeMapOp::heap_object(assume_map).base;
        SparseOpIndexSnapshotTable_MapMaskAndOr::Set(
            &raw mut (*this).object_maps_,
            object,
            CombineMinMax(
                SparseOpIndexSnapshotTable_MapMaskAndOr::Get(&raw const (*this).object_maps_, object),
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
    if !Operation::Is_f3d6(&raw const (*change).base.base.base) {
        return false;
    }
    let bitcast = Operation::TryCast_388a(Graph::Get_const(graph, ChangeOp::input_Untagged(change).base));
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
    let load = Operation::TryCast_LoadOp_const(Graph::Get_const(graph, TaggedBitcastOp::input(bitcast)));
    if load.is_null() {
        return false;
    }
    if (*load).loaded_rep.SizeInBytesLog2() != MemoryRepresentation::Int32().SizeInBytesLog2() {
        return false;
    }
    if !bitcast_idx.is_null() {
        *bitcast_idx = ChangeOp::input_Untagged(change).base;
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
            let to_1 = SmallMap_map_OpIndex_OpIndex_4_equal_key::op_index(
                map_OpIndex_5337::op_index(&raw mut (*this).int32_truncated_loads_, &raw const load_idx),
                &raw const op_idx,
            );
            *to_1 = bitcast_idx;
        }
        Self::InvalidateIfAlias(this, ChangeOp::input_Untagged(change).base);
    }

    pub unsafe fn FinishBlock(this: *mut Self, block: *const Block) {
        let mut t_2: LateLoadEliminationAnalyzer_Snapshot = LateLoadEliminationAnalyzer_Snapshot {
            alias_snapshot: SnapshotTable_bool::Seal(&raw mut (*this).non_aliasing_objects_.base),
            maps_snapshot: SnapshotTable_MapMaskAndOr::Seal(&raw mut (*this).object_maps_.base),
            memory_snapshot: turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::Seal(&raw mut (*this).memory_.base.base),
        };
        __Cr_optional_Snapshot_e2092::op_assign_Snapshot_0(
            detail_FixedSidetable_optional_Snapshot_BlockIndex_93324::op_index(
                &raw mut (*this).block_to_snapshot_mapping_.base,
                Block::index(block),
            ),
            &raw mut t_2,
        );
    }

    pub unsafe fn SealAndDiscard(this: *mut Self) {
        SnapshotTable_bool::Seal(&raw mut (*this).non_aliasing_objects_.base);
        SnapshotTable_MapMaskAndOr::Seal(&raw mut (*this).object_maps_.base);
        turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::Seal(&raw mut (*this).memory_.base.base);
    }

    pub unsafe fn StoreLoopSnapshotInForwardPredecessor(this: *mut Self, loop_header: *const Block) {
        let non_aliasing_snapshot = SnapshotTable_bool::Seal(&raw mut (*this).non_aliasing_objects_.base);
        let object_maps_snapshot = SnapshotTable_MapMaskAndOr::Seal(&raw mut (*this).object_maps_.base);
        let memory_snapshot = turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::Seal(&raw mut (*this).memory_.base.base);
        __Cr_optional_Snapshot_e2092::op_assign_Snapshot_0(
            detail_FixedSidetable_optional_Snapshot_BlockIndex_93324::op_index(
                &raw mut (*this).block_to_snapshot_mapping_.base,
                Block::index(Block::NeighboringPredecessor(Block::LastPredecessor(loop_header))),
            ),
            &mut LateLoadEliminationAnalyzer_Snapshot {
                alias_snapshot: non_aliasing_snapshot,
                maps_snapshot: object_maps_snapshot,
                memory_snapshot,
            },
        );
        SnapshotTable_bool::StartNewSnapshot_NoChangeCallback(
            &raw mut (*this).non_aliasing_objects_.base,
            non_aliasing_snapshot,
            &NoChangeCallback { _empty: 0 },
        );
        SnapshotTable_MapMaskAndOr::StartNewSnapshot_NoChangeCallback(
            &raw mut (*this).object_maps_.base,
            object_maps_snapshot,
            &NoChangeCallback { _empty: 0 },
        );
        ChangeTrackingSnapshotTable_24f2::StartNewSnapshot(&raw mut (*this).memory_.base, memory_snapshot);
    }

    pub unsafe fn BackedgeHasSnapshot(this: *const Self, loop_header: *const Block) -> bool {
        __Cr___optional_storage_base_Snapshot_90d5f::has_value(
            &raw const (*detail_FixedSidetable_optional_Snapshot_BlockIndex_93324::op_index_const(
                &raw const (*this).block_to_snapshot_mapping_.base,
                Block::index(Block::LastPredecessor(loop_header)),
            ))
            .base
            .base
            .base
            .base
            .base,
        )
    }

    pub unsafe fn BeginBlock_0(this: *mut Self, block: *const Block) -> bool {
        // Collect the snapshots of all predecessors.
        internal_ZoneVector_Snapshot_1d13f::clear(&raw mut (*this).predecessor_alias_snapshots_);
        internal_ZoneVector_Snapshot_e0308::clear(&raw mut (*this).predecessor_maps_snapshots_);
        internal_ZoneVector_Snapshot_c8fb9::clear(&raw mut (*this).predecessor_memory_snapshots_);
        let range_1 = Block::PredecessorsIterable(block);
        let mut begin_1: PredecessorIterator = range_1.begin();
        let end_1: PredecessorIterator = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let p: *const Block = begin_1.op_deref();
                let mut pred_snapshots = *detail_FixedSidetable_optional_Snapshot_BlockIndex_93324::op_index(
                    &raw mut (*this).block_to_snapshot_mapping_.base,
                    Block::index(p),
                );
                if !__Cr___optional_storage_base_Snapshot_90d5f::has_value(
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
                internal_ZoneVector_Snapshot_1d13f::push_back(
                    &raw mut (*this).predecessor_alias_snapshots_,
                    &raw const (*__Cr_optional_Snapshot_e2092::op_arrow(&raw mut pred_snapshots)).alias_snapshot,
                );
                internal_ZoneVector_Snapshot_c8fb9::push_back(
                    &raw mut (*this).predecessor_memory_snapshots_,
                    &raw const (*__Cr_optional_Snapshot_e2092::op_arrow(&raw mut pred_snapshots)).memory_snapshot,
                );
                internal_ZoneVector_Snapshot_e0308::push_back(
                    &raw mut (*this).predecessor_maps_snapshots_,
                    &raw const (*__Cr_optional_Snapshot_e2092::op_arrow(&raw mut pred_snapshots)).maps_snapshot,
                );
            }
            PredecessorIterator::op_inc(&raw mut begin_1);
        }
        // Note that predecessors are in reverse order, which means that the backedge
        // is at offset 0.
        let mut loop_needs_revisit: bool = false;
        // Start a new snapshot for this block by merging information from
        // predecessors.
        let merge_aliases =
            LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_807 { loop_needs_revisit: &raw mut loop_needs_revisit };
        SnapshotTable_bool::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_e0eba(&raw mut (*this).non_aliasing_objects_.base, base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_2c600(&raw mut (*this).predecessor_alias_snapshots_).to_Vector_const_Snapshot_Snapshot(), &raw const merge_aliases, &NoChangeCallback { _empty: 0 });
        let merge_maps =
            LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_821 { loop_needs_revisit: &raw mut loop_needs_revisit };
        SnapshotTable_MapMaskAndOr::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_c2d2b(&raw mut (*this).object_maps_.base, base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_e09c5(&raw mut (*this).predecessor_maps_snapshots_).to_Vector_const_Snapshot_Snapshot(), &raw const merge_maps, &NoChangeCallback { _empty: 0 });
        // Merging for {memory_} means setting values to Invalid unless all
        // predecessors have the same value.
        // TODO(dmercadier): we could insert of Phis during the pass to merge existing
        // information. This is a bit hard, because we are currently in an analyzer
        // rather than a reducer. Still, we could "prepare" the insertion now and then
        // really insert them during the Reduce phase of the CopyingPhase.
        let merge_memory =
            LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_847 { loop_needs_revisit: &raw mut loop_needs_revisit };
        ChangeTrackingSnapshotTable_24f2::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_a85c3(
            &raw mut (*this).memory_.base,
            base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_a233b(
                &raw mut (*this).predecessor_memory_snapshots_,
            )
            .to_Vector_const_Snapshot_Snapshot(),
            &raw const merge_memory,
        );
        if Block::IsLoop(block) {
            return loop_needs_revisit;
        }
        false
    }

    pub unsafe fn BeginBlock_1(this: *mut Self, block: *const Block) -> bool {
        // Collect the snapshots of all predecessors.
        internal_ZoneVector_Snapshot_1d13f::clear(&raw mut (*this).predecessor_alias_snapshots_);
        internal_ZoneVector_Snapshot_e0308::clear(&raw mut (*this).predecessor_maps_snapshots_);
        internal_ZoneVector_Snapshot_c8fb9::clear(&raw mut (*this).predecessor_memory_snapshots_);
        let range_1 = Block::PredecessorsIterable(block);
        let mut begin_1: PredecessorIterator = range_1.begin();
        let end_1: PredecessorIterator = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let p: *const Block = begin_1.op_deref();
                let mut pred_snapshots = *detail_FixedSidetable_optional_Snapshot_BlockIndex_93324::op_index(
                    &raw mut (*this).block_to_snapshot_mapping_.base,
                    Block::index(p),
                );
                if !__Cr___optional_storage_base_Snapshot_90d5f::has_value(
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
                internal_ZoneVector_Snapshot_1d13f::push_back(
                    &raw mut (*this).predecessor_alias_snapshots_,
                    &raw const (*__Cr_optional_Snapshot_e2092::op_arrow(&raw mut pred_snapshots)).alias_snapshot,
                );
                internal_ZoneVector_Snapshot_c8fb9::push_back(
                    &raw mut (*this).predecessor_memory_snapshots_,
                    &raw const (*__Cr_optional_Snapshot_e2092::op_arrow(&raw mut pred_snapshots)).memory_snapshot,
                );
                internal_ZoneVector_Snapshot_e0308::push_back(
                    &raw mut (*this).predecessor_maps_snapshots_,
                    &raw const (*__Cr_optional_Snapshot_e2092::op_arrow(&raw mut pred_snapshots)).maps_snapshot,
                );
            }
            PredecessorIterator::op_inc(&raw mut begin_1);
        }
        // Note that predecessors are in reverse order, which means that the backedge
        // is at offset 0.
        let mut loop_needs_revisit: bool = false;
        // Start a new snapshot for this block by merging information from
        // predecessors.
        let merge_aliases =
            LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_807 { loop_needs_revisit: &raw mut loop_needs_revisit };
        SnapshotTable_bool::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_7bed4(&raw mut (*this).non_aliasing_objects_.base, base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_2c600(&raw mut (*this).predecessor_alias_snapshots_).to_Vector_const_Snapshot_Snapshot(), &raw const merge_aliases, &NoChangeCallback { _empty: 0 });
        let merge_maps =
            LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_821 { loop_needs_revisit: &raw mut loop_needs_revisit };
        SnapshotTable_MapMaskAndOr::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_dfa20(&raw mut (*this).object_maps_.base, base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_e09c5(&raw mut (*this).predecessor_maps_snapshots_).to_Vector_const_Snapshot_Snapshot(), &raw const merge_maps, &NoChangeCallback { _empty: 0 });
        // Merging for {memory_} means setting values to Invalid unless all
        // predecessors have the same value.
        // TODO(dmercadier): we could insert of Phis during the pass to merge existing
        // information. This is a bit hard, because we are currently in an analyzer
        // rather than a reducer. Still, we could "prepare" the insertion now and then
        // really insert them during the Reduce phase of the CopyingPhase.
        let merge_memory =
            LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_847 { loop_needs_revisit: &raw mut loop_needs_revisit };
        ChangeTrackingSnapshotTable_24f2::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_a9aee(
            &raw mut (*this).memory_.base,
            base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_a233b(
                &raw mut (*this).predecessor_memory_snapshots_,
            )
            .to_Vector_const_Snapshot_Snapshot(),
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
pub struct LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_807 {
    // The backedge doesn't think that {key} is no-alias, but the loop
    // header previously thought it was --> need to revisit.
    pub loop_needs_revisit: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_807 {
    // The backedge doesn't think that {key} is no-alias, but the loop
    // header previously thought it was --> need to revisit.
    pub loop_needs_revisit: *mut bool,
}

impl LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_807 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey_bool_NoKeyData,
        predecessors: Vector_const_bool,
    ) -> bool {
        all_of_Vector_const_bool(predecessors)
    }
}

impl LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_807 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey_bool_NoKeyData,
        predecessors: Vector_const_bool,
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
pub struct LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_821 {
    pub loop_needs_revisit: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_821 {
    pub loop_needs_revisit: *mut bool,
}

impl LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_821 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey_MapMaskAndOr_NoKeyData,
        predecessors: Vector_const_MapMaskAndOr,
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

impl LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_821 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey_MapMaskAndOr_NoKeyData,
        predecessors: Vector_const_MapMaskAndOr,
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
pub struct LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_847 {
    // {key} had a value in the loop header, but the backedge and the forward
    // edge don't agree on its value, which means that the loop invalidated
    // some memory data, and thus needs to be revisited.
    pub loop_needs_revisit: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_847 {
    // {key} had a value in the loop header, but the backedge and the forward
    // edge don't agree on its value, which means that the loop invalidated
    // some memory data, and thus needs to be revisited.
    pub loop_needs_revisit: *mut bool,
}

impl LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_847 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
        predecessors: Vector_const_OpIndex,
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

impl LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_847 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
        predecessors: Vector_const_OpIndex,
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
pub unsafe fn ComputeMinMaxHash(maps: ZoneCompactSet_MapRef) -> MapMaskAndOr {
    let mut minmax = MapMaskAndOr::new();
    let mut begin_1 = ZoneCompactSet_MapRef::begin(&raw const maps);
    let end_1 = ZoneCompactSet_MapRef::end(&raw const maps);
    while begin_1.op_ne(end_1) {
        let map: MapRef = begin_1.op_deref();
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

// Returns true if {a} and {b} could have a map in common.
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
    // We want to be able to eliminate loads with different tagged/compressed
    // representations. Therefore we canonicalize the representation before
    // creating a MemoryAddress.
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
    // Pointers to the previous and the next Keys at the same base.
    pub prev_same_base: *mut turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    pub next_same_base: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    // Pointers to either the next/previous Keys at the same offset.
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
    // List of every value at this base that has an offset rather than an index.
    pub with_offsets: DoublyThreadedList_b283,
    // List of every value at this base that has a valid index.
    pub with_indices: DoublyThreadedList_b283,
}

impl BaseData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { with_offsets: DoublyThreadedList_b283::new(), with_indices: DoublyThreadedList_b283::new() }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        DoublyThreadedList_b283::ctor(&raw mut (*this).with_offsets, &raw mut (*p1).with_offsets);
        DoublyThreadedList_b283::ctor(&raw mut (*this).with_indices, &raw mut (*p1).with_indices);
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
    pub const kNone: i32 = 0;
    pub const kLoadElimination: i32 = 1;
    pub const kTaggedLoadToInt32Load: i32 = 2;
    pub const kTaggedBitcastElimination: i32 = 3;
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
    pub non_aliasing_objects_: *mut SparseOpIndexSnapshotTable_bool,
    pub object_maps_: *mut SparseOpIndexSnapshotTable_MapMaskAndOr,
    pub replacements_: *mut FixedOpIndexSidetable_LoadEliminationReplacement,
    // A map containing all of the keys, for fast lookup of a specific
    // MemoryAddress.
    pub all_keys_: ZoneAbslFlatHashMap_MemoryAddress_a987,
    // Map from base OpIndex to keys associated with this base.
    pub base_keys_: ZoneAbslFlatHashMap_OpIndex_BaseData_77c1,
    // Map from offsets to keys associated with this offset.
    pub offset_keys_: ZoneAbslFlatHashMap_i32_7138,
    // List of all of the keys that have a valid index.
    pub index_keys_: DoublyThreadedList_ed9f,
}

impl MemoryContentTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashMap_i32_7138::dtor(&raw mut (*this).offset_keys_);
        ZoneAbslFlatHashMap_OpIndex_BaseData_77c1::dtor(&raw mut (*this).base_keys_);
        ZoneAbslFlatHashMap_MemoryAddress_a987::dtor(&raw mut (*this).all_keys_);
        ChangeTrackingSnapshotTable_24f2::dtor(this as *mut ChangeTrackingSnapshotTable_24f2);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        non_aliasing_objects: *mut SparseOpIndexSnapshotTable_bool,
        object_maps: *mut SparseOpIndexSnapshotTable_MapMaskAndOr,
        replacements: *mut FixedOpIndexSidetable_LoadEliminationReplacement,
    ) {
        ChangeTrackingSnapshotTable_24f2::ctor(this as *mut ChangeTrackingSnapshotTable_24f2, zone);
        (*this).non_aliasing_objects_ = non_aliasing_objects;
        (*this).object_maps_ = object_maps;
        (*this).replacements_ = replacements;
        ZoneAbslFlatHashMap_MemoryAddress_a987::ctor(&raw mut (*this).all_keys_, zone, 0);
        ZoneAbslFlatHashMap_OpIndex_BaseData_77c1::ctor(&raw mut (*this).base_keys_, zone, 0);
        ZoneAbslFlatHashMap_i32_7138::ctor(&raw mut (*this).offset_keys_, zone, 0);
        (*this).index_keys_ = DoublyThreadedList_ed9f::new();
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

    // Invalidate all previous known memory that could alias with {store}.
    #[inline]
    pub unsafe fn Invalidate(this: *mut Self, store: *const StoreOp) {
        Self::Invalidate_OpIndex(this, StoreOp::base(store), StoreOp::index(store), (*store).offset);
    }

    #[inline]
    pub unsafe fn Invalidate_OpIndex(this: *mut Self, mut base: OpIndex, index: OptionalOpIndex, offset: i32) {
        base = Self::ResolveBase(this, base);
        if SparseOpIndexSnapshotTable_bool::Get((*this).non_aliasing_objects_, base) {
            // Since {base} is non-aliasing, it's enough to just iterate the values at
            // this base.
            let base_keys =
                raw_hash_set_5e65::find_OpIndex(&raw mut (*this).base_keys_.base.base.base, &raw const base);
            if container_internal_op_eq_iterator_ref_iterator_ref_e36b1(
                &raw const base_keys,
                &raw_hash_set_5e65::end(&raw mut (*this).base_keys_.base.base.base),
            ) {
                return;
            }
            let mut it = DoublyThreadedList_b283::begin(
                &raw const (*raw_hash_set_5e65_iterator::op_arrow(&raw const base_keys)).second.with_offsets,
            );
            while !DoublyThreadedList_b283_iterator::op_eq(
                &raw mut it,
                DoublyThreadedList_b283::end(
                    &raw const (*raw_hash_set_5e65_iterator::op_arrow(&raw const base_keys)).second.with_offsets,
                ),
            ) {
                let mut key = DoublyThreadedList_b283_iterator::op_deref(&raw mut it);
                if index.base.valid()
                    || offset == (*turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::data(&raw mut key)).mem.offset
                {
                    // Overwrites {key}.
                    it = DoublyThreadedList_b283::RemoveAt(
                        &raw mut (*raw_hash_set_5e65_iterator::op_arrow(&raw const base_keys)).second.with_offsets,
                        &raw mut it,
                    );
                    ChangeTrackingSnapshotTable_24f2::Set(
                        this as *mut ChangeTrackingSnapshotTable_24f2,
                        key,
                        OpIndex::Invalid(),
                    );
                } else {
                    DoublyThreadedList_b283_iterator::op_inc(&raw mut it);
                }
            }
            // Invalidating all of the value with valid Index at base {base}.
            let mut it = DoublyThreadedList_b283::begin(
                &raw const (*raw_hash_set_5e65_iterator::op_arrow(&raw const base_keys)).second.with_indices,
            );
            while !DoublyThreadedList_b283_iterator::op_eq(
                &raw mut it,
                DoublyThreadedList_b283::end(
                    &raw const (*raw_hash_set_5e65_iterator::op_arrow(&raw const base_keys)).second.with_indices,
                ),
            ) {
                let mut key = DoublyThreadedList_b283_iterator::op_deref(&raw mut it);
                it = DoublyThreadedList_b283::RemoveAt(
                    &raw mut (*raw_hash_set_5e65_iterator::op_arrow(&raw const base_keys)).second.with_indices,
                    &raw mut it,
                );
                ChangeTrackingSnapshotTable_24f2::Set(
                    this as *mut ChangeTrackingSnapshotTable_24f2,
                    key,
                    OpIndex::Invalid(),
                );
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
            let mut it = DoublyThreadedList_ed9f::begin(&raw const (*this).index_keys_);
            while !DoublyThreadedList_ed9f_iterator::op_eq(
                &raw mut it,
                DoublyThreadedList_ed9f::end(&raw const (*this).index_keys_),
            ) {
                let mut key = DoublyThreadedList_ed9f_iterator::op_deref(&raw mut it);
                it = DoublyThreadedList_ed9f::RemoveAt(&raw mut (*this).index_keys_, &raw mut it);
                ChangeTrackingSnapshotTable_24f2::Set(
                    this as *mut ChangeTrackingSnapshotTable_24f2,
                    key,
                    OpIndex::Invalid(),
                );
            }
            Self::InvalidateAtOffset(this, offset, base);
        }
    }

    // Invalidates all Keys that are not known as non-aliasing.
    #[inline]
    pub unsafe fn InvalidateMaybeAliasing(this: *mut Self, base: OptionalOpIndex) {
        let base_maps: MapMaskAndOr = if base.has_value() {
            SparseOpIndexSnapshotTable_MapMaskAndOr::Get((*this).object_maps_, base.value())
        } else {
            MapMaskAndOr { or_: 0, and_: u64::MAX as usize }
        };
        // We find current active keys through {base_keys_} so that we can bail out
        // for whole buckets non-aliasing bases (if we had gone through
        // {offset_keys_} instead, then for each key we would've had to check
        // whether it was non-aliasing or not).
        let mut begin_1 = raw_hash_set_5e65::begin(&raw mut (*this).base_keys_.base.base.base);
        let end_1 = raw_hash_set_5e65::end(&raw mut (*this).base_keys_.base.base.base);
        while container_internal_op_ne_iterator_ref_iterator_ref_a4f75(&raw const begin_1, &raw const end_1) {
            'next: {
                let base_keys: *mut __Cr_pair_const_OpIndex_BaseData_24360 =
                    raw_hash_set_5e65_iterator::op_deref(&raw const begin_1);
                let other_base = (*base_keys).first;
                if SparseOpIndexSnapshotTable_bool::Get((*this).non_aliasing_objects_, other_base) {
                    break 'next;
                }
                if base.has_value() && !Self::BasesCouldAlias(this, base.value(), base_maps, other_base) {
                    break 'next;
                }
                let mut it = DoublyThreadedList_b283::begin(&raw const (*base_keys).second.with_offsets);
                while !DoublyThreadedList_b283_iterator::op_eq(
                    &raw mut it,
                    DoublyThreadedList_b283::end(&raw const (*base_keys).second.with_offsets),
                ) {
                    let key = DoublyThreadedList_b283_iterator::op_deref(&raw mut it);
                    // It's important to remove with RemoveAt before Setting the key to
                    // invalid, otherwise OnKeyChange will remove {key} from {base_keys},
                    // which will invalidate {it}.
                    it = DoublyThreadedList_b283::RemoveAt(&raw mut (*base_keys).second.with_offsets, &raw mut it);
                    ChangeTrackingSnapshotTable_24f2::Set(
                        this as *mut ChangeTrackingSnapshotTable_24f2,
                        key,
                        OpIndex::Invalid(),
                    );
                }
                let mut it = DoublyThreadedList_b283::begin(&raw const (*base_keys).second.with_indices);
                while !DoublyThreadedList_b283_iterator::op_eq(
                    &raw mut it,
                    DoublyThreadedList_b283::end(&raw const (*base_keys).second.with_indices),
                ) {
                    let key = DoublyThreadedList_b283_iterator::op_deref(&raw mut it);
                    it = DoublyThreadedList_b283::RemoveAt(&raw mut (*base_keys).second.with_indices, &raw mut it);
                    ChangeTrackingSnapshotTable_24f2::Set(
                        this as *mut ChangeTrackingSnapshotTable_24f2,
                        key,
                        OpIndex::Invalid(),
                    );
                }
            }
            raw_hash_set_5e65_iterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn InvalidateEverything(this: *mut Self) {
        let mut begin_1 = raw_hash_set_5e65::begin(&raw mut (*this).base_keys_.base.base.base);
        let end_1 = raw_hash_set_5e65::end(&raw mut (*this).base_keys_.base.base.base);
        while container_internal_op_ne_iterator_ref_iterator_ref_a4f75(&raw const begin_1, &raw const end_1) {
            let base_keys: *mut __Cr_pair_const_OpIndex_BaseData_24360 =
                raw_hash_set_5e65_iterator::op_deref(&raw const begin_1);
            let mut it = DoublyThreadedList_b283::begin(&raw const (*base_keys).second.with_offsets);
            while !DoublyThreadedList_b283_iterator::op_eq(
                &raw mut it,
                DoublyThreadedList_b283::end(&raw const (*base_keys).second.with_offsets),
            ) {
                let key = DoublyThreadedList_b283_iterator::op_deref(&raw mut it);
                // It's important to remove with RemoveAt before Setting the key to
                // invalid, otherwise OnKeyChange will remove {key} from {base_keys},
                // which will invalidate {it}.
                it = DoublyThreadedList_b283::RemoveAt(&raw mut (*base_keys).second.with_offsets, &raw mut it);
                ChangeTrackingSnapshotTable_24f2::Set(
                    this as *mut ChangeTrackingSnapshotTable_24f2,
                    key,
                    OpIndex::Invalid(),
                );
            }
            let mut it = DoublyThreadedList_b283::begin(&raw const (*base_keys).second.with_indices);
            while !DoublyThreadedList_b283_iterator::op_eq(
                &raw mut it,
                DoublyThreadedList_b283::end(&raw const (*base_keys).second.with_indices),
            ) {
                let key = DoublyThreadedList_b283_iterator::op_deref(&raw mut it);
                it = DoublyThreadedList_b283::RemoveAt(&raw mut (*base_keys).second.with_indices, &raw mut it);
                ChangeTrackingSnapshotTable_24f2::Set(
                    this as *mut ChangeTrackingSnapshotTable_24f2,
                    key,
                    OpIndex::Invalid(),
                );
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
        if container_internal_op_eq_iterator_ref_iterator_ref_dcf23(
            &raw const key,
            &raw_hash_set_795e::end(&raw mut (*this).all_keys_.base.base.base),
        ) {
            return OpIndex::Invalid();
        }
        *turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::Get(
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
        let kElementSizeLog2: u8 = 0;
        let mem = MemoryAddress::new(
            base,
            OptionalOpIndex::new_OpIndex(OpIndex::Invalid()),
            offset,
            kElementSizeLog2,
            MemoryRepresentation::TrustedPointer(),
        );
        let key = raw_hash_set_795e::find_MemoryAddress(&raw mut (*this).all_keys_.base.base.base, &raw const mem);
        if container_internal_op_eq_iterator_ref_iterator_ref_dcf23(
            &raw const key,
            &raw_hash_set_795e::end(&raw mut (*this).all_keys_.base.base.base),
        ) {
            return OpIndex::Invalid();
        }
        *turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::Get(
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
        let kElementSizeLog2: u8 = 0;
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
        if container_internal_op_eq_iterator_ref_iterator_ref_a464e(
            &raw const offset_keys,
            &raw_hash_set_78a6::end(&raw mut (*this).offset_keys_.base.base.base),
        ) {
            return;
        }
        let mut it = DoublyThreadedList_ed9f::begin(
            &raw const (*raw_hash_set_78a6_iterator::op_arrow(&raw const offset_keys)).second,
        );
        while !DoublyThreadedList_ed9f_iterator::op_eq(
            &raw mut it,
            DoublyThreadedList_ed9f::end(
                &raw const (*raw_hash_set_78a6_iterator::op_arrow(&raw const offset_keys)).second,
            ),
        ) {
            let key = DoublyThreadedList_ed9f_iterator::op_deref(&raw mut it);
            // TODO(dmercadier): check known maps for key.data().mem.base and don't
            // invalidate if maps cannot be string maps.
            it = DoublyThreadedList_ed9f::RemoveAt(
                &raw mut (*raw_hash_set_78a6_iterator::op_arrow(&raw const offset_keys)).second,
                &raw mut it,
            );
            ChangeTrackingSnapshotTable_24f2::Set(
                this as *mut ChangeTrackingSnapshotTable_24f2,
                key,
                OpIndex::Invalid(),
            );
        }
    }

    // To avoid pathological execution times, we cap the maximum number of
    // keys we track. This is safe, because *not* tracking objects (even
    // though we could) only makes us miss out on possible optimizations.
    // TODO(dmercadier/jkummerow): Find a more elegant solution to keep
    // execution time in check. One example of a test case can be found in
    // crbug.com/v8/14370.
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
        if container_internal_op_ne_iterator_ref_iterator_ref_4b382(
            &raw const existing_key,
            &raw_hash_set_795e::end(&raw mut (*this).all_keys_.base.base.base),
        ) {
            ChangeTrackingSnapshotTable_24f2::Set(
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
        let key = ChangeTrackingSnapshotTable_24f2::NewKey(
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
        raw_hash_set_795e::insert(
            &raw mut (*this).all_keys_.base.base.base,
            &mut pair_MemoryAddress_3e64::new_8887(mem, key),
        );
        ChangeTrackingSnapshotTable_24f2::Set(this as *mut ChangeTrackingSnapshotTable_24f2, key, value);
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
        if container_internal_op_ne_iterator_ref_iterator_ref_4b382(
            &raw const existing_key,
            &raw_hash_set_795e::end(&raw mut (*this).all_keys_.base.base.base),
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
        let key = ChangeTrackingSnapshotTable_24f2::NewKey(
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
        raw_hash_set_795e::insert(
            &raw mut (*this).all_keys_.base.base.base,
            &mut pair_MemoryAddress_3e64::new_8887(mem, key),
        );
        // Call `SetNoNotify` to avoid calls to `OnNewKey` and `OnValueChanged`.
        ChangeTrackingSnapshotTable_24f2::SetNoNotify(this as *mut ChangeTrackingSnapshotTable_24f2, key, value);
    }

    #[inline]
    pub unsafe fn InvalidateAtOffset(this: *mut Self, offset: i32, base: OpIndex) {
        let base_maps = SparseOpIndexSnapshotTable_MapMaskAndOr::Get((*this).object_maps_, base);
        let offset_keys = raw_hash_set_78a6::find_i32(&raw mut (*this).offset_keys_.base.base.base, &raw const offset);
        if container_internal_op_eq_iterator_ref_iterator_ref_a464e(
            &raw const offset_keys,
            &raw_hash_set_78a6::end(&raw mut (*this).offset_keys_.base.base.base),
        ) {
            return;
        }
        let mut it = DoublyThreadedList_ed9f::begin(
            &raw const (*raw_hash_set_78a6_iterator::op_arrow(&raw const offset_keys)).second,
        );
        while !DoublyThreadedList_ed9f_iterator::op_eq(
            &raw mut it,
            DoublyThreadedList_ed9f::end(
                &raw const (*raw_hash_set_78a6_iterator::op_arrow(&raw const offset_keys)).second,
            ),
        ) {
            let mut key = DoublyThreadedList_ed9f_iterator::op_deref(&raw mut it);
            // It can overwrite previous stores to any base (except non-aliasing
            // ones).
            if SparseOpIndexSnapshotTable_bool::Get(
                (*this).non_aliasing_objects_,
                (*turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::data(&raw mut key)).mem.base,
            ) {
                DoublyThreadedList_ed9f_iterator::op_inc(&raw mut it);
                continue;
            }
            if !Self::BasesCouldAlias_SnapshotTableKey_OpIndex_KeyData(this, base, base_maps, key) {
                DoublyThreadedList_ed9f_iterator::op_inc(&raw mut it);
                continue;
            }
            it = DoublyThreadedList_ed9f::RemoveAt(
                &raw mut (*raw_hash_set_78a6_iterator::op_arrow(&raw const offset_keys)).second,
                &raw mut it,
            );
            ChangeTrackingSnapshotTable_24f2::Set(
                this as *mut ChangeTrackingSnapshotTable_24f2,
                key,
                OpIndex::Invalid(),
            );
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
            SparseOpIndexSnapshotTable_MapMaskAndOr::Get((*this).object_maps_, other)
        };
        if is_empty(other_maps) {
            return true;
        }
        CouldHaveSameMap(base_maps, other_maps)
    }

    #[inline]
    pub unsafe fn ResolveBase(this: *mut Self, mut base: OpIndex) -> OpIndex {
        while (*FixedOpIndexSidetable_LoadEliminationReplacement::op_index((*this).replacements_, base))
            .IsLoadElimination()
        {
            base = (*FixedOpIndexSidetable_LoadEliminationReplacement::op_index((*this).replacements_, base))
                .replacement();
        }
        base
    }

    #[inline]
    pub unsafe fn AddKeyInBaseOffsetMaps(this: *mut Self, mut key: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776) {
        // Inserting in {base_keys_}.
        let base = (*turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::data(&raw mut key)).mem.base;
        let base_keys = raw_hash_set_5e65::find_OpIndex(&raw mut (*this).base_keys_.base.base.base, &raw const base);
        if container_internal_op_ne_iterator_ref_iterator_ref_a4f75(
            &raw const base_keys,
            &raw_hash_set_5e65::end(&raw mut (*this).base_keys_.base.base.base),
        ) {
            if (*turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::data(&raw mut key)).mem.index.base.valid() {
                DoublyThreadedList_b283::PushFront(
                    &raw mut (*raw_hash_set_5e65_iterator::op_arrow(&raw const base_keys)).second.with_indices,
                    key,
                );
            } else {
                DoublyThreadedList_b283::PushFront(
                    &raw mut (*raw_hash_set_5e65_iterator::op_arrow(&raw const base_keys)).second.with_offsets,
                    key,
                );
            }
        } else {
            let mut data = BaseData::new();
            if (*turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::data(&raw mut key)).mem.index.base.valid() {
                DoublyThreadedList_b283::PushFront(&raw mut data.with_indices, key);
            } else {
                DoublyThreadedList_b283::PushFront(&raw mut data.with_offsets, key);
            }
            {
                let mut t_1 = rt::room!(pair_OpIndex_BaseData);
                pair_OpIndex_BaseData::ctor_OpIndex_ref_BaseData_0(&raw mut t_1, base, &raw mut data);
                raw_hash_set_5e65::insert(&raw mut (*this).base_keys_.base.base.base, &raw mut t_1)
            };
        }
        if (*turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::data(&raw mut key)).mem.index.base.valid() {
            // Inserting in {index_keys_}.
            DoublyThreadedList_ed9f::PushFront(&raw mut (*this).index_keys_, key);
        } else {
            // Inserting in {offset_keys_}.
            let offset = (*turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::data(&raw mut key)).mem.offset;
            let offset_keys =
                raw_hash_set_78a6::find_i32(&raw mut (*this).offset_keys_.base.base.base, &raw const offset);
            if container_internal_op_ne_iterator_ref_iterator_ref_41d00(
                &raw const offset_keys,
                &raw_hash_set_78a6::end(&raw mut (*this).offset_keys_.base.base.base),
            ) {
                DoublyThreadedList_ed9f::PushFront(
                    &raw mut (*raw_hash_set_78a6_iterator::op_arrow(&raw const offset_keys)).second,
                    key,
                );
            } else {
                let mut list = DoublyThreadedList_ed9f::new();
                DoublyThreadedList_ed9f::PushFront(&raw mut list, key);
                {
                    let mut t_2 = rt::room!(pair_i32_1389);
                    pair_i32_1389::ctor_i32_ref_1f41(&raw mut t_2, offset, &raw mut list);
                    raw_hash_set_78a6::insert(&raw mut (*this).offset_keys_.base.base.base, &raw mut t_2)
                };
            }
        }
    }

    #[inline]
    pub unsafe fn RemoveKeyFromBaseOffsetMaps(this: *mut Self, key: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776) {
        // Removing from {base_keys_}.
        DoublyThreadedList_b283::Remove(key);
        DoublyThreadedList_ed9f::Remove(key);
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
    pub replacements_: FixedOpIndexSidetable_LoadEliminationReplacement,
    // We map: Load-index -> Change-index -> Bitcast-index
    pub int32_truncated_loads_: map_OpIndex_5337,
    // TODO(dmercadier): {non_aliasing_objects_} tends to be weak for
    // backing-stores, because they are often stored into an object right after
    // being created, and often don't have other aliases throughout their
    // lifetime. It would be more useful to have a more precise tracking of
    // aliases. Storing a non-aliasing object into a potentially-aliasing one
    // probably always means that the former becomes potentially-aliasing.
    // However, storing a non-aliasing object into another non-aliasing object
    // should be reasonably not-too-hard to track.
    pub non_aliasing_objects_: SparseOpIndexSnapshotTable_bool,
    pub object_maps_: SparseOpIndexSnapshotTable_MapMaskAndOr,
    pub memory_: MemoryContentTable,
    pub block_to_snapshot_mapping_: turboshaft_FixedBlockSidetable_optional_Snapshot_a47ea,
    // {predecessor_alias_napshots_}, {predecessor_maps_snapshots_} and
    // {predecessor_memory_snapshots_} are used as temporary vectors when starting
    // to process a block. We store them as members to avoid reallocation.
    pub predecessor_alias_snapshots_: internal_ZoneVector_Snapshot_1d13f,
    pub predecessor_maps_snapshots_: internal_ZoneVector_Snapshot_e0308,
    pub predecessor_memory_snapshots_: internal_ZoneVector_Snapshot_c8fb9,
}

impl LateLoadEliminationAnalyzer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MemoryContentTable::dtor(&raw mut (*this).memory_);
        SparseOpIndexSnapshotTable_MapMaskAndOr::dtor(&raw mut (*this).object_maps_);
        SparseOpIndexSnapshotTable_bool::dtor(&raw mut (*this).non_aliasing_objects_);
        map_OpIndex_5337::dtor(&raw mut (*this).int32_truncated_loads_);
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
        (*this).replacements_ = FixedOpIndexSidetable_LoadEliminationReplacement::new(
            Graph::op_id_count(graph) as usize,
            phase_zone,
            graph,
        );
        map_OpIndex_5337::ctor(&raw mut (*this).int32_truncated_loads_);
        SparseOpIndexSnapshotTable_bool::ctor(&raw mut (*this).non_aliasing_objects_, phase_zone);
        SparseOpIndexSnapshotTable_MapMaskAndOr::ctor(&raw mut (*this).object_maps_, phase_zone);
        MemoryContentTable::ctor(
            &raw mut (*this).memory_,
            phase_zone,
            &raw mut (*this).non_aliasing_objects_,
            &raw mut (*this).object_maps_,
            &raw mut (*this).replacements_,
        );
        (*this).block_to_snapshot_mapping_ =
            turboshaft_FixedBlockSidetable_optional_Snapshot_a47ea::new(Graph::block_count(graph) as usize, phase_zone);
        (*this).predecessor_alias_snapshots_ = internal_ZoneVector_Snapshot_1d13f::new(phase_zone);
        (*this).predecessor_maps_snapshots_ = internal_ZoneVector_Snapshot_e0308::new(phase_zone);
        (*this).predecessor_memory_snapshots_ = internal_ZoneVector_Snapshot_c8fb9::new(phase_zone);
    }

    #[inline]
    pub unsafe fn GetReplacement(this: *mut Self, index: OpIndex) -> LoadEliminationReplacement {
        *FixedOpIndexSidetable_LoadEliminationReplacement::op_index(&raw mut (*this).replacements_, index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationAnalyzer_Snapshot {
    pub alias_snapshot: SnapshotTable_bool_Snapshot,
    pub maps_snapshot: SnapshotTable_MapMaskAndOr_Snapshot,
    pub memory_snapshot: turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducer_9dc1 {
    pub base: BranchEliminationReducer_50a8,
    pub broker: *mut JSHeapBroker,
    pub matcher_: *const OperationMatcher,
    // Only wasm needs NaNs to be deterministic.
    pub ensure_deterministic_nan: bool,
    pub raw_base_assumption_: LateLoadEliminationAnalyzer_RawBaseAssumption,
    pub analyzer_: LateLoadEliminationAnalyzer,
}

impl LateLoadEliminationReducer_9dc1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineOptimizationReducer_7662::ctor(this as *mut MachineOptimizationReducer_7662);
        (*this).raw_base_assumption_ =
            if PipelineData::pipeline_kind(Assembler_GraphVisitor_0a00::data(Self::Asm(this)))
                == turboshaft_pipeline_kind::kCSA
            {
                late_load_elimination_analyzer_raw_base_assumption::kMaybeInnerPointer
            } else {
                late_load_elimination_analyzer_raw_base_assumption::kNoInnerPointer
            };
        LateLoadEliminationAnalyzer::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_0a00::data(Self::Asm(this)),
            Assembler_GraphVisitor_0a00::modifiable_input_graph(Self::Asm(this)),
            Assembler_GraphVisitor_0a00::phase_zone(Self::Asm(this)),
            PipelineData::broker(Assembler_GraphVisitor_0a00::data(Self::Asm(this))),
            (*this).raw_base_assumption_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateLoadEliminationAnalyzer::dtor(&raw mut (*this).analyzer_);
        MachineOptimizationReducer_7662::dtor(this as *mut MachineOptimizationReducer_7662);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducer_fce6 {
    pub base: EmitProjectionReducer_9ccd,
    pub broker: *mut JSHeapBroker,
    pub matcher_: *const OperationMatcher,
    // Only wasm needs NaNs to be deterministic.
    pub ensure_deterministic_nan: bool,
    pub raw_base_assumption_: LateLoadEliminationAnalyzer_RawBaseAssumption,
    pub analyzer_: LateLoadEliminationAnalyzer,
}

impl LateLoadEliminationReducer_fce6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineOptimizationReducer_9061::ctor(this as *mut MachineOptimizationReducer_9061);
        (*this).raw_base_assumption_ =
            if PipelineData::pipeline_kind(Assembler_GraphVisitor_23d7::data(Self::Asm(this)))
                == turboshaft_pipeline_kind::kCSA
            {
                late_load_elimination_analyzer_raw_base_assumption::kMaybeInnerPointer
            } else {
                late_load_elimination_analyzer_raw_base_assumption::kNoInnerPointer
            };
        LateLoadEliminationAnalyzer::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_23d7::data(Self::Asm(this)),
            Assembler_GraphVisitor_23d7::modifiable_input_graph(Self::Asm(this)),
            Assembler_GraphVisitor_23d7::phase_zone(Self::Asm(this)),
            PipelineData::broker(Assembler_GraphVisitor_23d7::data(Self::Asm(this))),
            (*this).raw_base_assumption_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateLoadEliminationAnalyzer::dtor(&raw mut (*this).analyzer_);
        MachineOptimizationReducer_9061::dtor(this as *mut MachineOptimizationReducer_9061);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateLoadEliminationReducer_4d0e {
    pub base: WasmCodeCoverageReducer_4963,
    pub raw_base_assumption_: LateLoadEliminationAnalyzer_RawBaseAssumption,
    pub analyzer_: LateLoadEliminationAnalyzer,
}

impl LateLoadEliminationReducer_4d0e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCodeCoverageReducer_4963::ctor(this as *mut WasmCodeCoverageReducer_4963);
        (*this).raw_base_assumption_ =
            if PipelineData::pipeline_kind(Assembler_GraphVisitor_0103::data(Self::Asm(this)))
                == turboshaft_pipeline_kind::kCSA
            {
                late_load_elimination_analyzer_raw_base_assumption::kMaybeInnerPointer
            } else {
                late_load_elimination_analyzer_raw_base_assumption::kNoInnerPointer
            };
        LateLoadEliminationAnalyzer::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_0103::data(Self::Asm(this)),
            Assembler_GraphVisitor_0103::modifiable_input_graph(Self::Asm(this)),
            Assembler_GraphVisitor_0103::phase_zone(Self::Asm(this)),
            PipelineData::broker(Assembler_GraphVisitor_0103::data(Self::Asm(this))),
            (*this).raw_base_assumption_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateLoadEliminationAnalyzer::dtor(&raw mut (*this).analyzer_);
        WasmCodeCoverageReducer_4963::dtor(this as *mut WasmCodeCoverageReducer_4963);
    }
}

impl LateLoadEliminationReducer_9dc1 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_0a00 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_0a00
    }
}

impl LateLoadEliminationReducer_fce6 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_23d7 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_23d7
    }
}

impl LateLoadEliminationReducer_4d0e {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_0103 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_0103
    }
}

impl LateLoadEliminationReducer_9dc1 {
    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            LateLoadEliminationAnalyzer::Run(&raw mut (*this).analyzer_);
        }
    }
}

impl LateLoadEliminationReducer_fce6 {
    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            LateLoadEliminationAnalyzer::Run(&raw mut (*this).analyzer_);
        }
    }
}

impl LateLoadEliminationReducer_4d0e {
    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            LateLoadEliminationAnalyzer::Run(&raw mut (*this).analyzer_);
        }
    }
}

impl LateLoadEliminationReducer_9dc1 {
    #[inline]
    pub unsafe fn ReduceInputGraphLoad(this: *mut Self, ig_index: OpIndex, load: *const LoadOp) -> OpIndex {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index);
            if replacement.IsLoadElimination() {
                let replacement_ig_index: OpIndex = replacement.replacement();
                let replacement_idx = GraphVisitor_dc2a::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_dc2a,
                    replacement_ig_index,
                    -1,
                );
                // The replacement might itself be a load that int32-truncated.
                if LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, replacement_ig_index)
                    .IsTaggedLoadToInt32Load()
                {}
                return replacement_idx;
            } else if replacement.IsTaggedLoadToInt32Load() {
                let mut loaded_rep = (*load).loaded_rep;
                let mut result_rep = (*load).result_rep;
                loaded_rep = MemoryRepresentation::Int32();
                result_rep = RegisterRepresentation::Word32();
                return AssemblerOpInterface_c410::Load(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_dc2a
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
                    GraphVisitor_dc2a::MapToNewGraph_0(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_dc2a,
                        LoadOp::base(load),
                        -1,
                    ),
                    GraphVisitor_dc2a::MapToNewGraph_0_OptionalOpIndex(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_dc2a,
                        LoadOp::index(load),
                        -1,
                    ),
                    (*load).kind,
                    loaded_rep,
                    result_rep,
                    (*load).offset,
                    (*load).element_size_log2,
                );
            }
        }
        UniformReducerAdapter_796c::ReduceInputGraphLoad(this as *mut UniformReducerAdapter_796c, ig_index, load)
    }
}

impl LateLoadEliminationReducer_fce6 {
    #[inline]
    pub unsafe fn ReduceInputGraphLoad(this: *mut Self, ig_index: OpIndex, load: *const LoadOp) -> OpIndex {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index);
            if replacement.IsLoadElimination() {
                let replacement_ig_index: OpIndex = replacement.replacement();
                let replacement_idx = GraphVisitor_7001::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_7001,
                    replacement_ig_index,
                    -1,
                );
                // The replacement might itself be a load that int32-truncated.
                if LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, replacement_ig_index)
                    .IsTaggedLoadToInt32Load()
                {}
                return replacement_idx;
            } else if replacement.IsTaggedLoadToInt32Load() {
                let mut loaded_rep = (*load).loaded_rep;
                let mut result_rep = (*load).result_rep;
                loaded_rep = MemoryRepresentation::Int32();
                result_rep = RegisterRepresentation::Word32();
                return AssemblerOpInterface_a4ef::Load(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_7001.base.base.base.base.base.base.base.base,
                    GraphVisitor_7001::MapToNewGraph_0(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_7001,
                        LoadOp::base(load),
                        -1,
                    ),
                    GraphVisitor_7001::MapToNewGraph_0_OptionalOpIndex(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_7001,
                        LoadOp::index(load),
                        -1,
                    ),
                    (*load).kind,
                    loaded_rep,
                    result_rep,
                    (*load).offset,
                    (*load).element_size_log2,
                );
            }
        }
        UniformReducerAdapter_2788::ReduceInputGraphLoad(this as *mut UniformReducerAdapter_2788, ig_index, load)
    }
}

impl LateLoadEliminationReducer_4d0e {
    #[inline]
    pub unsafe fn ReduceInputGraphLoad(this: *mut Self, ig_index: OpIndex, load: *const LoadOp) -> OpIndex {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index);
            if replacement.IsLoadElimination() {
                let replacement_ig_index: OpIndex = replacement.replacement();
                let replacement_idx = GraphVisitor_98b2::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2,
                    replacement_ig_index,
                    -1,
                );
                // The replacement might itself be a load that int32-truncated.
                if LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, replacement_ig_index)
                    .IsTaggedLoadToInt32Load()
                {}
                return replacement_idx;
            } else if replacement.IsTaggedLoadToInt32Load() {
                let mut loaded_rep = (*load).loaded_rep;
                let mut result_rep = (*load).result_rep;
                loaded_rep = MemoryRepresentation::Int32();
                result_rep = RegisterRepresentation::Word32();
                return AssemblerOpInterface_2bb6::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_df2f8(&raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, GraphVisitor_98b2::MapToNewGraph_0(&raw mut (*Self::Asm(this)).base_GraphVisitor_98b2, LoadOp::base(load), -1), GraphVisitor_98b2::MapToNewGraph_0_OptionalOpIndex(&raw mut (*Self::Asm(this)).base_GraphVisitor_98b2, LoadOp::index(load), -1), (*load).kind, loaded_rep, result_rep, (*load).offset, (*load).element_size_log2);
            }
        }
        UniformReducerAdapter_e4c7::ReduceInputGraphLoad(this as *mut UniformReducerAdapter_e4c7, ig_index, load)
    }
}

impl LateLoadEliminationReducer_9dc1 {
    #[inline]
    pub unsafe fn ReduceInputGraphChange(this: *mut Self, ig_index: OpIndex, change: *const ChangeOp) -> OpIndex {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index);
            if replacement.IsInt32TruncationElimination() {
                return GraphVisitor_dc2a::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_dc2a,
                    replacement.replacement(),
                    -1,
                );
            }
        }
        UniformReducerAdapter_796c::ReduceInputGraphChange(this as *mut UniformReducerAdapter_796c, ig_index, change)
    }
}

impl LateLoadEliminationReducer_fce6 {
    #[inline]
    pub unsafe fn ReduceInputGraphChange(this: *mut Self, ig_index: OpIndex, change: *const ChangeOp) -> OpIndex {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index);
            if replacement.IsInt32TruncationElimination() {
                return GraphVisitor_7001::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_7001,
                    replacement.replacement(),
                    -1,
                );
            }
        }
        UniformReducerAdapter_2788::ReduceInputGraphChange(this as *mut UniformReducerAdapter_2788, ig_index, change)
    }
}

impl LateLoadEliminationReducer_4d0e {
    #[inline]
    pub unsafe fn ReduceInputGraphChange(this: *mut Self, ig_index: OpIndex, change: *const ChangeOp) -> OpIndex {
        if (*v8_flags.p()).turboshaft_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index);
            if replacement.IsInt32TruncationElimination() {
                return GraphVisitor_98b2::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2,
                    replacement.replacement(),
                    -1,
                );
            }
        }
        UniformReducerAdapter_e4c7::ReduceInputGraphChange(this as *mut UniformReducerAdapter_e4c7, ig_index, change)
    }
}

impl LateLoadEliminationReducer_9dc1 {
    #[inline]
    pub unsafe fn ReduceInputGraphTaggedBitcast(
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
        UniformReducerAdapter_796c::ReduceInputGraphTaggedBitcast(
            this as *mut UniformReducerAdapter_796c,
            ig_index,
            bitcast,
        )
    }
}

impl LateLoadEliminationReducer_fce6 {
    #[inline]
    pub unsafe fn ReduceInputGraphTaggedBitcast(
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
        UniformReducerAdapter_2788::ReduceInputGraphTaggedBitcast(
            this as *mut UniformReducerAdapter_2788,
            ig_index,
            bitcast,
        )
    }
}

impl LateLoadEliminationReducer_4d0e {
    #[inline]
    pub unsafe fn ReduceInputGraphTaggedBitcast(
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
        UniformReducerAdapter_e4c7::ReduceInputGraphTaggedBitcast(
            this as *mut UniformReducerAdapter_e4c7,
            ig_index,
            bitcast,
        )
    }
}

impl LateLoadEliminationReducer_9dc1 {
    #[inline]
    pub unsafe fn ReduceAssumeMap(this: *mut Self, p1: V_HeapObject, p2: ZoneCompactSet_MapRef) -> V_None_ {
        // AssumeMaps are currently not used after Load Elimination. We thus remove
        // them now. If they ever become needed for later optimizations, we could
        // consider leaving them in the graph and just ignoring them in the
        // Instruction Selector.
        V_None_::new()
    }
}

impl LateLoadEliminationReducer_fce6 {
    #[inline]
    pub unsafe fn ReduceAssumeMap(this: *mut Self, p1: V_HeapObject, p2: ZoneCompactSet_MapRef) -> V_None_ {
        // AssumeMaps are currently not used after Load Elimination. We thus remove
        // them now. If they ever become needed for later optimizations, we could
        // consider leaving them in the graph and just ignoring them in the
        // Instruction Selector.
        V_None_::new()
    }
}

impl LateLoadEliminationReducer_4d0e {
    #[inline]
    pub unsafe fn ReduceAssumeMap(this: *mut Self, p1: V_HeapObject, p2: ZoneCompactSet_MapRef) -> V_None_ {
        // AssumeMaps are currently not used after Load Elimination. We thus remove
        // them now. If they ever become needed for later optimizations, we could
        // consider leaving them in the graph and just ignoring them in the
        // Instruction Selector.
        V_None_::new()
    }
}

impl LateLoadEliminationReducer_9dc1 {
    #[inline]
    pub unsafe fn ReduceInputGraphLoadTrustedPointer(
        this: *mut Self,
        ig_index: V_Object,
        load: *const LoadTrustedPointerOp,
    ) -> V_Object {
        if (*v8_flags.p()).turboshaft_trusted_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index.base);
            if replacement.IsLoadElimination() {
                let replacement_ig_index: OpIndex = replacement.replacement();
                let replacement_idx = GraphVisitor_dc2a::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_dc2a,
                    replacement_ig_index,
                    -1,
                );
                return V_Object::new_OpIndex(replacement_idx);
            }
        }
        V_Object::new_OpIndex(UniformReducerAdapter_796c::ReduceInputGraphLoadTrustedPointer(
            this as *mut UniformReducerAdapter_796c,
            ig_index.base,
            load,
        ))
    }
}

impl LateLoadEliminationReducer_fce6 {
    #[inline]
    pub unsafe fn ReduceInputGraphLoadTrustedPointer(
        this: *mut Self,
        ig_index: V_Object,
        load: *const LoadTrustedPointerOp,
    ) -> V_Object {
        if (*v8_flags.p()).turboshaft_trusted_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index.base);
            if replacement.IsLoadElimination() {
                let replacement_ig_index: OpIndex = replacement.replacement();
                let replacement_idx = GraphVisitor_7001::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_7001,
                    replacement_ig_index,
                    -1,
                );
                return V_Object::new_OpIndex(replacement_idx);
            }
        }
        V_Object::new_OpIndex(UniformReducerAdapter_2788::ReduceInputGraphLoadTrustedPointer(
            this as *mut UniformReducerAdapter_2788,
            ig_index.base,
            load,
        ))
    }
}

impl LateLoadEliminationReducer_4d0e {
    #[inline]
    pub unsafe fn ReduceInputGraphLoadTrustedPointer(
        this: *mut Self,
        ig_index: V_Object,
        load: *const LoadTrustedPointerOp,
    ) -> V_Object {
        if (*v8_flags.p()).turboshaft_trusted_load_elimination.to_bool() {
            let replacement = LateLoadEliminationAnalyzer::GetReplacement(&raw mut (*this).analyzer_, ig_index.base);
            if replacement.IsLoadElimination() {
                let replacement_ig_index: OpIndex = replacement.replacement();
                let replacement_idx = GraphVisitor_98b2::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2,
                    replacement_ig_index,
                    -1,
                );
                return V_Object::new_OpIndex(replacement_idx);
            }
        }
        V_Object::new_OpIndex(UniformReducerAdapter_e4c7::ReduceInputGraphLoadTrustedPointer(
            this as *mut UniformReducerAdapter_e4c7,
            ig_index.base,
            load,
        ))
    }
}
