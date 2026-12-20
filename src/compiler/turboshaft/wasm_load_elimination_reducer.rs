// Copyright 2023 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-load-elimination-reducer.cc, src/compiler/turboshaft/wasm-load-elimination-reducer.h

use crate::src::base::container_utils::{all_equal_Vector_const_OpIndex, all_of_Vector_const_bool};
use crate::src::base::doubly_threaded_list::{
    DoublyThreadedList_2ad2, DoublyThreadedList_2ad2_iterator, DoublyThreadedList_49c2,
    DoublyThreadedList_49c2_iterator,
};
use crate::src::base::enum_set::EnumSet_ConfigFlags_i8;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::{
    Vector_const_OpIndex, Vector_const_bool, base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_2c600,
    base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_44146,
};
use crate::src::common::globals::kTaggedSize;
use crate::src::compiler::turboshaft::analyzer_iterator::AnalyzerIterator;
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface_09ac, Assembler_GraphVisitor_a13d};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor_2eb8;
use crate::src::compiler::turboshaft::fast_hash::fast_hash_combine_OpIndex_i32_81e0;
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OpIndexIterator, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{OpIndex, OptionalOpIndex, V_Any, V_None_, V_Object, V_Word32};
use crate::src::compiler::turboshaft::loop_finder::LoopFinder;
use crate::src::compiler::turboshaft::operations::{
    AnyConvertExternOp, ArrayAtomicRMWOp, ArrayGetOp, ArrayLengthOp, ArraySetOp, AssertNotNullOp, CallOp, GlobalSetOp,
    GotoOp, LoadOp, Operation, OperationT_PhiOp, PhiOp, ShouldSkipOperation, StoreOp, StringAsWtf16Op,
    StringPrepareForGetCodeUnitOp, StructAtomicRMWOp, StructGetOp, StructSetOp, WasmAllocateArrayOp,
    WasmAllocateStructOp, WasmTypeAnnotationOp, WasmTypeCastOp, WordBinopOp, opcode,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, turboshaft_pipeline_kind};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::{
    FixedOpIndexSidetable_OpIndex, detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d,
    turboshaft_FixedBlockSidetable_optional_Snapshot_53c55,
};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable_cc27, NoChangeCallback, SnapshotTableKey_bool_NoKeyData, SnapshotTable_bool,
    SnapshotTable_bool_Snapshot, turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
    turboshaft_SnapshotTable_OpIndex_KeyData_219c9, turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172,
};
use crate::src::compiler::turboshaft::snapshot_table_opindex::SparseOpIndexSnapshotTable_bool;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_5133;
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::WasmGCTypedOptimizationReducer_50fe;
use crate::src::copies::base::iterator::iterator_range_OpIndexIterator;
use crate::src::copies::lib::__optional::optional::{
    __Cr___optional_storage_base_Snapshot_ee4aa, __Cr_optional_Snapshot_355c8, optional_SnapshotTableKey_bool_NoKeyData,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_const_OpIndex_BaseData_6c8c3, get_0_OpIndex_OpIndex, get_1_OpIndex_OpIndex, pair_OpIndex_OpIndex,
    pair_const_i32_71f1, pair_df50,
};
use crate::src::copies::lib::unordered_map::{
    __hash_map_iterator_213d, op_eq___hash_map_iterator_213d_ref, op_eq___hash_map_iterator_65f4_ref,
    op_eq___hash_map_iterator_9ceb_ref, unordered_map_58b8, unordered_map_OpIndex_BaseData_1ecf,
    unordered_map_i32_a4c7,
};
use crate::src::flags::flags::v8_flags;
use crate::src::wasm::struct_types::{StructType, StructTypeBase};
use crate::src::wasm::value_type::{ModuleTypeIndex, TypeIndex};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_objects::WasmStruct;
use crate::src::wasm::wasm_subtyping::HeapTypesUnrelated;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneUnorderedMap_4b2b, ZoneUnorderedMap_OpIndex_BaseData, ZoneUnorderedMap_i32_a6c2,
    ZoneVector_pair_OpIndex_OpIndex, internal_ZoneVector_Snapshot_1d13f, internal_ZoneVector_Snapshot_67270,
};

impl WasmLoadEliminationAnalyzer {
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
                        let mut pred_snapshots = *detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d::op_index(
                            &raw mut (*this).block_to_snapshot_mapping_.base,
                            Block::index(loop_1st_pred),
                        );
                        SnapshotTable_bool::StartNewSnapshot_NoChangeCallback(
                            &raw mut (*this).non_aliasing_objects_.base,
                            (*__Cr_optional_Snapshot_355c8::op_arrow(&raw mut pred_snapshots)).alias_snapshot,
                            &NoChangeCallback { _empty: 0 },
                        );
                        ChangeTrackingSnapshotTable_cc27::StartNewSnapshot(
                            &raw mut (*this).memory_.base,
                            (*__Cr_optional_Snapshot_355c8::op_arrow(&raw mut pred_snapshots)).memory_snapshot,
                        );
                        AnalyzerIterator::MarkLoopForRevisit(&raw mut iterator);
                        compute_start_snapshot = false;
                    } else {
                        Self::SealAndDiscard(this);
                    }
                }
            }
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
                    opcode::kStructGet => {
                        Self::ProcessStructGet(this, op_idx, Operation::Cast_StructGetOp(op));
                    }
                    opcode::kStructSet => {
                        Self::ProcessStructSet(this, op_idx, Operation::Cast_StructSetOp(op));
                    }
                    opcode::kStructAtomicRMW => {
                        Self::ProcessStructAtomicRMW(this, op_idx, Operation::Cast_StructAtomicRMWOp(op));
                    }
                    opcode::kArrayAtomicRMW => {
                        Self::ProcessArrayAtomicRMW(this, op_idx, Operation::Cast_ArrayAtomicRMWOp(op));
                    }
                    opcode::kArrayLength => {
                        Self::ProcessArrayLength(this, op_idx, Operation::Cast_ArrayLengthOp(op));
                    }
                    opcode::kWasmAllocateArray => {
                        Self::ProcessWasmAllocateArray(this, op_idx, Operation::Cast_WasmAllocateArrayOp(op));
                    }
                    opcode::kWasmAllocateStruct => {
                        Self::ProcessWasmAllocateStruct(this, op_idx, Operation::Cast_WasmAllocateStructOp(op));
                    }
                    opcode::kStringAsWtf16 => {
                        Self::ProcessStringAsWtf16(this, op_idx, Operation::Cast_StringAsWtf16Op(op));
                    }
                    opcode::kStringPrepareForGetCodeUnit => {
                        Self::ProcessStringPrepareForGetCodeUnit(
                            this,
                            op_idx,
                            Operation::Cast_StringPrepareForGetCodeUnitOp(op),
                        );
                    }
                    opcode::kAnyConvertExtern => {
                        Self::ProcessAnyConvertExtern(this, op_idx, Operation::Cast_AnyConvertExternOp(op));
                    }
                    opcode::kAssertNotNull => {
                        // TODO(14108): We'll probably want to handle WasmTypeCast as
                        // a "load-like" instruction too, to eliminate repeated casts.
                        Self::ProcessAssertNotNull(this, op_idx, Operation::Cast_AssertNotNullOp(op));
                    }
                    opcode::kCall => {
                        // Invalidate state (+ maybe invalidate aliases).
                        Self::ProcessCall(this, op_idx, Operation::Cast_CallOp(op));
                    }
                    opcode::kPhi => {
                        // Invalidate aliases.
                        Self::ProcessPhi(this, op_idx, Operation::Cast_PhiOp(op));
                    }
                    opcode::kLoad => {
                        Self::ProcessLoad(this, op_idx, Operation::Cast_LoadOp(op));
                    }
                    opcode::kStore => {
                        Self::ProcessStore(this, op_idx, Operation::Cast_StoreOp(op));
                    }
                    opcode::kAtomicRMW | opcode::kAtomicWord32Pair => {
                        // Despite this being unrelated to struct operations, we have to
                        // invalidate the state because linear-memory atomic operations could be
                        // used to sync among threads.
                        if (*v8_flags.p()).wasm_shared.to_bool() {
                            WasmMemoryContentTable::InvalidateMutableSharedBase(&raw mut (*this).memory_);
                        }
                    }
                    opcode::kCatchBlockBegin => {
                        // Throwing an exception can have arbitrary side effects (e.g., via
                        // debugger pause-on-exception), even when the throwing operation itself
                        // does not have `can_write` effects on its non-throwing path.
                        WasmMemoryContentTable::InvalidateMaybeAliasing_0(&raw mut (*this).memory_);
                    }
                    opcode::kGlobalSet => {
                        Self::InvalidateIfAlias(this, GlobalSetOp::value(Operation::Cast_GlobalSetOp(op)).base);
                    }
                    opcode::kMemoryCopy
                    | opcode::kMemoryFill
                    | opcode::kAssumeMap
                    | opcode::kRetain
                    | opcode::kDidntThrow
                    | opcode::kCheckException
                    | opcode::kMemoryBarrier
                    | opcode::kJSStackCheck
                    | opcode::kWasmStackCheck
                    | opcode::kSimd128LaneMemory
                    | opcode::kWasmIncCoverageCounter
                    | opcode::kParameter
                    | opcode::kSetStackPointer
                    | opcode::kWasmFXArgBuffer => {
                        // We explicitly break for those operations that have can_write effects
                        // but don't actually write, or cannot interfere with load elimination.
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
                    | opcode::kWasmTrap
                    | opcode::kIsNull
                    | opcode::kIsRootConstant
                    | opcode::kWasmTypeCheck
                    | opcode::kWasmTypeAnnotation
                    | opcode::kWasmTypeCast => {}
                    opcode::kDeoptimize | opcode::kReturn | opcode::kTailCall | opcode::kUnreachable => {}
                    opcode::kArrayGet => {
                        Self::ProcessArrayGet(this, op_idx, Operation::Cast_ArrayGetOp(op));
                    }
                    opcode::kArraySet => {
                        Self::ProcessArraySet(this, op_idx, Operation::Cast_ArraySetOp(op));
                    }
                    _ => {
                        // Operations that `can_write` should invalidate the state. In the Wasm
                        // pipeline, all such Wasm-only operations should be already handled
                        // explicitly above, so the CHECK ensures that we didn't forget any. In
                        // the JS pipeline, we run this reducer as part of Wasm-in-JS inlining
                        // and before `MachineLoweringReducer`. Thus, there are several more JS
                        // and Simplified operations that we didn't handle above and that shall
                        // invalidate the state.
                        if PipelineData::pipeline_kind((*this).memory_.data_) == turboshaft_pipeline_kind::kWasm {
                            rt::check!(!Operation::Effects(op).can_write(), V8_Fatal, c"!op.Effects().can_write()");
                        } else if Operation::Effects(op).can_write() {
                            WasmMemoryContentTable::InvalidateMaybeAliasing_0(&raw mut (*this).memory_);
                        }
                        // Even if the operation doesn't write, it could create an alias to its
                        // input by returning it. This happens for instance in Phis and in
                        // Change (although ChangeOp is already handled earlier by calling
                        // ProcessChange). We are conservative here by calling
                        // InvalidateAllNonAliasingInputs for all operations even though only
                        // few can actually create aliases to fresh allocations, the reason
                        // being that missing such a case would be a security issue, and it
                        // should be rare for fresh allocations to be used outside of
                        // Call/Store/Load/Change anyways.
                        Self::InvalidateAllNonAliasingInputs(this, op);
                    }
                }
            }
            Graph_OpIndexIterator::op_inc(&raw mut begin_1);
        }
        Self::FinishBlock(this, block);
    }
}

// Returns true if replacing a load with a RegisterRepresentation
// {expected_reg_rep} and size {in_memory_size} with an
// operation with RegisterRepresentation {actual} is valid. For instance,
// replacing an operation that returns a Float64 by one that returns a Word64 is
// not valid. Similarly, replacing a Tagged with an untagged value is probably
// not valid because of the GC.
pub unsafe fn RepIsCompatible(
    actual: RegisterRepresentation,
    expected_reg_repr: RegisterRepresentation,
    in_memory_size: u8,
) -> bool {
    if in_memory_size != MemoryRepresentation::FromRegisterRepresentation(actual, true).SizeInBytes() {
        // TODO(jkummerow): support eliminating repeated loads of the same i8/i16
        // field.
        return false;
    }
    op_eq_MaybeRegisterRepresentation(expected_reg_repr.base, actual.base)
}

impl WasmLoadEliminationAnalyzer {
    pub unsafe fn ProcessStructGet(this: *mut Self, op_idx: OpIndex, get: *const StructGetOp) {
        // struct.atomic.get and struct.get operations can provide values that could
        // be used to load-eliminate operations for the same field. It is invalid to
        // substitute an atomic operation with a non-atomic one.
        // Also, we are not allowed to conceptually move a seqcst operation
        // backwards past an atomic seqcst store. We also cannot move any memory
        // access backwards past an atomic load.
        // For these reasons, we are strict here and completely erase the mutable,
        // shared-base state when we encounter an atomic load.
        // TODO(manoskouk): Improve this.
        if StructGetOp::is_atomic(get) {
            WasmMemoryContentTable::InvalidateMutableSharedBase(&raw mut (*this).memory_);
            return;
        }
        let existing = WasmMemoryContentTable::Find(&raw mut (*this).memory_, get);
        if existing.valid() {
            let replacement: *const Operation = Graph::Get((*this).graph_, existing);
            if StructGetOp::is_get_desc(get)
                || RepIsCompatible(
                    *Operation::outputs_rep(replacement).op_index(0),
                    *StructGetOp::outputs_rep(get).op_index(0),
                    StructType::field((*get).type_, (*get).field_index as u32).base.value_kind_size(),
                )
            {
                *FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, op_idx) = existing;
                return;
            }
        }
        *FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, op_idx) = OpIndex::Invalid();
        WasmMemoryContentTable::Insert_StructGetOp_ref(&raw mut (*this).memory_, get, op_idx);
    }

    pub unsafe fn ProcessStructSet(this: *mut Self, op_idx: OpIndex, set: *const StructSetOp) {
        if WasmMemoryContentTable::HasValueWithIncorrectMutability(&raw mut (*this).memory_, set) {
            // This struct.set is unreachable. We don't have a good way to annotate
            // it as such, so we use "replace with itself" as a sentinel.
            // TODO(jkummerow): Check how often this case is triggered in practice.
            *FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, op_idx) = op_idx;
            return;
        }
        // It is invalid to move a seqcst operation backwards past a seqcst store.
        // Therefore we would have to erase at least all seqcst loads in the state
        // here. We currently do not have an efficient way to do that. As a strict
        // solution we erase all mutable shared-base state (including for release
        // stores).
        if (*set).memory_order.base.base.base.base.base.has_value() {
            WasmMemoryContentTable::InvalidateMutableSharedBase(&raw mut (*this).memory_);
        }
        WasmMemoryContentTable::Invalidate(&raw mut (*this).memory_, set);
        // For now we do not load-eliminate loads with atomic-store values.
        // TODO(manoskouk): Can we improve this?
        if !(*set).memory_order.base.base.base.base.base.has_value() {
            WasmMemoryContentTable::Insert(&raw mut (*this).memory_, set);
        }
        // Updating aliases if the value stored was known as non-aliasing.
        Self::InvalidateIfAlias(this, StructSetOp::value(set).base);
    }

    pub unsafe fn ProcessStructAtomicRMW(this: *mut Self, op_idx: OpIndex, op: *const StructAtomicRMWOp) {
        // We always have to invalidate this StructAtomicRMWOp in case it is applied
        // on a non-shared struct.
        WasmMemoryContentTable::Invalidate_StructAtomicRMWOp_ref(&raw mut (*this).memory_, op);
        // See ProcessStructGet/Set.
        WasmMemoryContentTable::InvalidateMutableSharedBase(&raw mut (*this).memory_);
        // Updating aliases if the value stored was known as non-aliasing.
        Self::InvalidateIfAlias(this, StructAtomicRMWOp::value(op).base);
    }

    pub unsafe fn ProcessArrayAtomicRMW(this: *mut Self, op_idx: OpIndex, op: *const ArrayAtomicRMWOp) {
        // Despite this being unrelated to struct operations, we have to invalidate
        // the state because array atomic operations could be used to sync among
        // threads.
        WasmMemoryContentTable::InvalidateMutableSharedBase(&raw mut (*this).memory_);
        // Updating aliases if the value stored was known as non-aliasing.
        Self::InvalidateIfAlias(this, ArrayAtomicRMWOp::value(op).base);
    }

    pub unsafe fn ProcessLoad(this: *mut Self, op_idx: OpIndex, op: *const LoadOp) {
        if (*op).kind.is_atomic() && (*v8_flags.p()).wasm_shared.to_bool() {
            // Despite this being unrelated to struct operations, we have to invalidate
            // the state because linear-memory atomic operations could be used to sync
            // among threads.
            WasmMemoryContentTable::InvalidateMutableSharedBase(&raw mut (*this).memory_);
        }
    }

    pub unsafe fn ProcessStore(this: *mut Self, op_idx: OpIndex, op: *const StoreOp) {
        if (*op).kind.is_atomic() && (*v8_flags.p()).wasm_shared.to_bool() {
            // Despite this being unrelated to struct operations, we have to invalidate
            // the state because linear-memory atomic operations could be used to sync
            // among threads.
            WasmMemoryContentTable::InvalidateMutableSharedBase(&raw mut (*this).memory_);
        }
        // Updating aliases if the value stored was known as non-aliasing (e.g.,
        // storing a struct reference into an exception values array).
        Self::InvalidateIfAlias(this, StoreOp::value(op));
    }

    pub unsafe fn ProcessArrayGet(this: *mut Self, op_idx: OpIndex, op: *const ArrayGetOp) {
        if (*op).memory_order.base.base.base.base.base.has_value() {
            // Despite this being unrelated to struct operations, we have to invalidate
            // the state because array atomic operations could be used to sync
            // among threads.
            WasmMemoryContentTable::InvalidateMutableSharedBase(&raw mut (*this).memory_);
        }
    }

    pub unsafe fn ProcessArraySet(this: *mut Self, op_idx: OpIndex, op: *const ArraySetOp) {
        if (*op).memory_order.base.base.base.base.base.has_value() {
            // Despite this being unrelated to struct operations, we have to invalidate
            // the state because array atomic operations could be used to sync
            // among threads.
            WasmMemoryContentTable::InvalidateMutableSharedBase(&raw mut (*this).memory_);
        }
        // Updating aliases if the value stored was known as non-aliasing.
        Self::InvalidateIfAlias(this, ArraySetOp::value(op).base);
    }

    pub unsafe fn ProcessArrayLength(this: *mut Self, op_idx: OpIndex, length: *const ArrayLengthOp) {
        let existing = WasmMemoryContentTable::FindLoadLike(
            &raw mut (*this).memory_,
            ArrayLengthOp::array(length).base,
            WasmLoadEliminationAnalyzer_ProcessArrayLength_offset,
        );
        if existing.valid() {
            *FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, op_idx) = existing;
            return;
        }
        *FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, op_idx) = OpIndex::Invalid();
        WasmMemoryContentTable::InsertLoadLike(
            &raw mut (*this).memory_,
            ArrayLengthOp::array(length).base,
            WasmLoadEliminationAnalyzer_ProcessArrayLength_offset,
            op_idx,
        );
    }
}

pub const WasmLoadEliminationAnalyzer_ProcessArrayLength_offset: i32 = kArrayLengthFieldIndex;

impl WasmLoadEliminationAnalyzer {
    pub unsafe fn ProcessWasmAllocateArray(this: *mut Self, op_idx: OpIndex, alloc_: *const WasmAllocateArrayOp) {
        SparseOpIndexSnapshotTable_bool::Set(&raw mut (*this).non_aliasing_objects_, op_idx, true);
        WasmMemoryContentTable::InsertLoadLike(
            &raw mut (*this).memory_,
            op_idx,
            WasmLoadEliminationAnalyzer_ProcessWasmAllocateArray_offset,
            WasmAllocateArrayOp::length(alloc_).base,
        );
    }
}

pub const WasmLoadEliminationAnalyzer_ProcessWasmAllocateArray_offset: i32 = kArrayLengthFieldIndex;

impl WasmLoadEliminationAnalyzer {
    pub unsafe fn ProcessWasmAllocateStruct(this: *mut Self, op_idx: OpIndex, alloc_: *const WasmAllocateStructOp) {
        SparseOpIndexSnapshotTable_bool::Set(&raw mut (*this).non_aliasing_objects_, op_idx, true);
    }

    pub unsafe fn ProcessStringAsWtf16(this: *mut Self, op_idx: OpIndex, op: *const StringAsWtf16Op) {
        let existing = WasmMemoryContentTable::FindLoadLike(
            &raw mut (*this).memory_,
            StringAsWtf16Op::string(op).base,
            WasmLoadEliminationAnalyzer_ProcessStringAsWtf16_offset,
        );
        if existing.valid() {
            *FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, op_idx) = existing;
            return;
        }
        *FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, op_idx) = OpIndex::Invalid();
        WasmMemoryContentTable::InsertLoadLike(
            &raw mut (*this).memory_,
            StringAsWtf16Op::string(op).base,
            WasmLoadEliminationAnalyzer_ProcessStringAsWtf16_offset,
            op_idx,
        );
    }
}

pub const WasmLoadEliminationAnalyzer_ProcessStringAsWtf16_offset: i32 = kStringAsWtf16Index;

impl WasmLoadEliminationAnalyzer {
    pub unsafe fn ProcessStringPrepareForGetCodeUnit(
        this: *mut Self,
        op_idx: OpIndex,
        prep: *const StringPrepareForGetCodeUnitOp,
    ) {
        let existing = WasmMemoryContentTable::FindLoadLike(
            &raw mut (*this).memory_,
            StringPrepareForGetCodeUnitOp::string(prep),
            WasmLoadEliminationAnalyzer_ProcessStringPrepareForGetCodeUnit_offset,
        );
        if existing.valid() {
            *FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, op_idx) = existing;
            return;
        }
        *FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, op_idx) = OpIndex::Invalid();
        WasmMemoryContentTable::InsertLoadLike(
            &raw mut (*this).memory_,
            StringPrepareForGetCodeUnitOp::string(prep),
            WasmLoadEliminationAnalyzer_ProcessStringPrepareForGetCodeUnit_offset,
            op_idx,
        );
    }
}

pub const WasmLoadEliminationAnalyzer_ProcessStringPrepareForGetCodeUnit_offset: i32 =
    kStringPrepareForGetCodeunitIndex;

impl WasmLoadEliminationAnalyzer {
    pub unsafe fn ProcessAnyConvertExtern(this: *mut Self, op_idx: OpIndex, convert: *const AnyConvertExternOp) {
        let existing = WasmMemoryContentTable::FindLoadLike(
            &raw mut (*this).memory_,
            AnyConvertExternOp::object(convert).base,
            WasmLoadEliminationAnalyzer_ProcessAnyConvertExtern_offset,
        );
        if existing.valid() {
            *FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, op_idx) = existing;
            return;
        }
        *FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, op_idx) = OpIndex::Invalid();
        WasmMemoryContentTable::InsertLoadLike(
            &raw mut (*this).memory_,
            AnyConvertExternOp::object(convert).base,
            WasmLoadEliminationAnalyzer_ProcessAnyConvertExtern_offset,
            op_idx,
        );
    }
}

pub const WasmLoadEliminationAnalyzer_ProcessAnyConvertExtern_offset: i32 = kAnyConvertExternIndex;

impl WasmLoadEliminationAnalyzer {
    pub unsafe fn ProcessAssertNotNull(this: *mut Self, op_idx: OpIndex, assert_: *const AssertNotNullOp) {
        let existing = WasmMemoryContentTable::FindLoadLike(
            &raw mut (*this).memory_,
            AssertNotNullOp::object(assert_).base,
            WasmLoadEliminationAnalyzer_ProcessAssertNotNull_offset,
        );
        if existing.valid() {
            *FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, op_idx) = existing;
            return;
        }
        *FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, op_idx) = OpIndex::Invalid();
        WasmMemoryContentTable::InsertLoadLike(
            &raw mut (*this).memory_,
            AssertNotNullOp::object(assert_).base,
            WasmLoadEliminationAnalyzer_ProcessAssertNotNull_offset,
            op_idx,
        );
    }
}

pub const WasmLoadEliminationAnalyzer_ProcessAssertNotNull_offset: i32 = kAssertNotNullIndex;

impl WasmLoadEliminationAnalyzer {
    // Since we only loosely keep track of what can or can't alias, we assume that
    // anything that was guaranteed to not alias with anything (because it's in
    // {non_aliasing_objects_}) can alias with anything when coming back from the
    // call if it was an argument of the call.
    pub unsafe fn ProcessCall(this: *mut Self, op_idx: OpIndex, op: *const CallOp) {
        // Not a builtin call, or not a builtin that we know doesn't invalidate
        // memory.
        Self::InvalidateAllNonAliasingInputs(this, &raw const (*op).base.base);
        if !CallOp::Effects(op).can_write() {
            return;
        }
        // The call could modify arbitrary memory, so we invalidate every
        // potentially-aliasing object.
        WasmMemoryContentTable::InvalidateMaybeAliasing_0(&raw mut (*this).memory_);
    }

    pub unsafe fn InvalidateAllNonAliasingInputs(this: *mut Self, op: *const Operation) {
        let range_1 = Operation::inputs(op);
        for input in rt::values(range_1.begin(), range_1.end()) {
            Self::InvalidateIfAlias(this, input);
        }
    }

    pub unsafe fn InvalidateIfAlias(this: *mut Self, mut op_idx: OpIndex) {
        op_idx = WasmMemoryContentTable::ResolveBase(&raw mut (*this).memory_, op_idx);
        let mut key = SparseOpIndexSnapshotTable_bool::TryGetKeyFor(&raw const (*this).non_aliasing_objects_, op_idx);
        if key.base.base.base.base.base.has_value()
            && *SnapshotTable_bool::Get(
                &raw const (*this).non_aliasing_objects_.base,
                *optional_SnapshotTableKey_bool_NoKeyData::op_deref(&raw mut key),
            )
        {
            // A known non-aliasing object was passed as input to an operation that
            // could create aliases (such as a Call or Store), so we have to consider
            // going forward that this object could actually have aliases.
            SnapshotTable_bool::Set(
                &raw mut (*this).non_aliasing_objects_.base,
                *optional_SnapshotTableKey_bool_NoKeyData::op_deref(&raw mut key),
                false,
            );
        }
    }

    // The only time an Allocate should flow into a WordBinop is for Smi checks
    // (which, by the way, should be removed by MachineOptimizationReducer (since
    // Allocate never returns a Smi), but there is no guarantee that this happens
    // before load elimination). So, there is no need to invalidate non-aliases, and
    // we just DCHECK in this function that indeed, nothing else than a Smi check
    // happens on non-aliasing objects.
    pub unsafe fn DcheckWordBinop(this: *mut Self, op_idx: OpIndex, binop: *const WordBinopOp) {}

    pub unsafe fn MaybeReplacePhi(this: *mut Self, phi: *const PhiOp) -> OpIndex {
        let inputs = OperationT_PhiOp::inputs_const(phi as *const OperationT_PhiOp);
        let mut same_inputs: bool = true;
        let first = WasmMemoryContentTable::ResolveBase(&raw mut (*this).memory_, *inputs.front());
        let range_1: Vector_const_OpIndex = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if WasmMemoryContentTable::ResolveBase(&raw mut (*this).memory_, *input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        OpIndex::Invalid()
    }

    pub unsafe fn ProcessPhi(this: *mut Self, op_idx: OpIndex, phi: *const PhiOp) {
        Self::InvalidateAllNonAliasingInputs(this, &raw const (*phi).base.base);
        *FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, op_idx) =
            Self::MaybeReplacePhi(this, phi);
    }

    pub unsafe fn FinishBlock(this: *mut Self, block: *const Block) {
        let a_1 = WasmLoadEliminationAnalyzer_Snapshot {
            alias_snapshot: SnapshotTable_bool::Seal(&raw mut (*this).non_aliasing_objects_.base),
            memory_snapshot: turboshaft_SnapshotTable_OpIndex_KeyData_219c9::Seal(&raw mut (*this).memory_.base.base),
        };
        __Cr_optional_Snapshot_355c8::op_assign_Snapshot_0(
            detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d::op_index(
                &raw mut (*this).block_to_snapshot_mapping_.base,
                Block::index(block),
            ),
            a_1,
        );
    }

    pub unsafe fn SealAndDiscard(this: *mut Self) {
        SnapshotTable_bool::Seal(&raw mut (*this).non_aliasing_objects_.base);
        turboshaft_SnapshotTable_OpIndex_KeyData_219c9::Seal(&raw mut (*this).memory_.base.base);
    }

    pub unsafe fn StoreLoopSnapshotInForwardPredecessor(this: *mut Self, loop_header: *const Block) {
        let non_aliasing_snapshot = SnapshotTable_bool::Seal(&raw mut (*this).non_aliasing_objects_.base);
        let memory_snapshot = turboshaft_SnapshotTable_OpIndex_KeyData_219c9::Seal(&raw mut (*this).memory_.base.base);
        __Cr_optional_Snapshot_355c8::op_assign_Snapshot_0(
            detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d::op_index(
                &raw mut (*this).block_to_snapshot_mapping_.base,
                Block::index(Block::NeighboringPredecessor(Block::LastPredecessor(loop_header))),
            ),
            WasmLoadEliminationAnalyzer_Snapshot { alias_snapshot: non_aliasing_snapshot, memory_snapshot },
        );
        SnapshotTable_bool::StartNewSnapshot_NoChangeCallback(
            &raw mut (*this).non_aliasing_objects_.base,
            non_aliasing_snapshot,
            &NoChangeCallback { _empty: 0 },
        );
        ChangeTrackingSnapshotTable_cc27::StartNewSnapshot(&raw mut (*this).memory_.base, memory_snapshot);
    }

    pub unsafe fn BackedgeHasSnapshot(this: *const Self, loop_header: *const Block) -> bool {
        __Cr___optional_storage_base_Snapshot_ee4aa::has_value(
            &raw const (*detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d::op_index_const(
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
        internal_ZoneVector_Snapshot_67270::clear(&raw mut (*this).predecessor_memory_snapshots_);
        let range_1 = Block::PredecessorsIterable(block);
        let mut begin_1: PredecessorIterator = range_1.begin();
        let end_1: PredecessorIterator = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let p: *const Block = begin_1.op_deref();
                let mut pred_snapshots = *detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d::op_index(
                    &raw mut (*this).block_to_snapshot_mapping_.base,
                    Block::index(p),
                );
                if !__Cr___optional_storage_base_Snapshot_ee4aa::has_value(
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
                    &raw const (*__Cr_optional_Snapshot_355c8::op_arrow(&raw mut pred_snapshots)).alias_snapshot,
                );
                internal_ZoneVector_Snapshot_67270::push_back(
                    &raw mut (*this).predecessor_memory_snapshots_,
                    &raw const (*__Cr_optional_Snapshot_355c8::op_arrow(&raw mut pred_snapshots)).memory_snapshot,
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
            WasmLoadEliminationAnalyzer_BeginBlock_0_Lambda_672 { loop_needs_revisit: &raw mut loop_needs_revisit };
        SnapshotTable_bool::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_00471(&raw mut (*this).non_aliasing_objects_.base, base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_2c600(&raw mut (*this).predecessor_alias_snapshots_).to_Vector_const_Snapshot_Snapshot(), &raw const merge_aliases, &NoChangeCallback { _empty: 0 });
        // Merging for {memory_} means setting values to Invalid unless all
        // predecessors have the same value.
        // TODO(dmercadier): we could insert of Phis during the pass to merge existing
        // information. This is a bit hard, because we are currently in an analyzer
        // rather than a reducer. Still, we could "prepare" the insertion now and then
        // really insert them during the Reduce phase of the CopyingPhase.
        let merge_memory =
            WasmLoadEliminationAnalyzer_BeginBlock_0_Lambda_691 { loop_needs_revisit: &raw mut loop_needs_revisit };
        ChangeTrackingSnapshotTable_cc27::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_bbd89(
            &raw mut (*this).memory_.base,
            base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_44146(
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
        internal_ZoneVector_Snapshot_67270::clear(&raw mut (*this).predecessor_memory_snapshots_);
        let range_1 = Block::PredecessorsIterable(block);
        let mut begin_1: PredecessorIterator = range_1.begin();
        let end_1: PredecessorIterator = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let p: *const Block = begin_1.op_deref();
                let mut pred_snapshots = *detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d::op_index(
                    &raw mut (*this).block_to_snapshot_mapping_.base,
                    Block::index(p),
                );
                if !__Cr___optional_storage_base_Snapshot_ee4aa::has_value(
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
                    &raw const (*__Cr_optional_Snapshot_355c8::op_arrow(&raw mut pred_snapshots)).alias_snapshot,
                );
                internal_ZoneVector_Snapshot_67270::push_back(
                    &raw mut (*this).predecessor_memory_snapshots_,
                    &raw const (*__Cr_optional_Snapshot_355c8::op_arrow(&raw mut pred_snapshots)).memory_snapshot,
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
            WasmLoadEliminationAnalyzer_BeginBlock_1_Lambda_672 { loop_needs_revisit: &raw mut loop_needs_revisit };
        SnapshotTable_bool::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_b851f(&raw mut (*this).non_aliasing_objects_.base, base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_2c600(&raw mut (*this).predecessor_alias_snapshots_).to_Vector_const_Snapshot_Snapshot(), &raw const merge_aliases, &NoChangeCallback { _empty: 0 });
        // Merging for {memory_} means setting values to Invalid unless all
        // predecessors have the same value.
        // TODO(dmercadier): we could insert of Phis during the pass to merge existing
        // information. This is a bit hard, because we are currently in an analyzer
        // rather than a reducer. Still, we could "prepare" the insertion now and then
        // really insert them during the Reduce phase of the CopyingPhase.
        let merge_memory =
            WasmLoadEliminationAnalyzer_BeginBlock_1_Lambda_691 { loop_needs_revisit: &raw mut loop_needs_revisit };
        ChangeTrackingSnapshotTable_cc27::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_d8db4(
            &raw mut (*this).memory_.base,
            base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_44146(
                &raw mut (*this).predecessor_memory_snapshots_,
            )
            .to_Vector_const_Snapshot_Snapshot(),
            &raw const merge_memory,
        );
        ZoneVector_pair_OpIndex_OpIndex::clear(&raw mut (*this).phi_replacements_backups_);
        // Back up and clear all existing loop Phi replacements. Clearing is
        // necessary because loop Phis can depend on each other, and are
        // conceptually processed in parallel.
        let range_2 = Graph::OperationIndices((*this).graph_, block);
        let mut begin_2 = iterator_range_OpIndexIterator::begin(&raw const range_2);
        let end_2 = iterator_range_OpIndexIterator::end(&raw const range_2);
        while begin_2.op_ne(end_2) {
            let op_idx: OpIndex = begin_2.op_deref();
            if Operation::Is_PhiOp(Graph::Get((*this).graph_, op_idx))
                && (*FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, op_idx)).valid()
            {
                ZoneVector_pair_OpIndex_OpIndex::push_back(
                    &raw mut (*this).phi_replacements_backups_,
                    &mut pair_OpIndex_OpIndex::new_OpIndex_ref_OpIndex_ref_0(
                        op_idx,
                        *FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, op_idx),
                    ),
                );
                *FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, op_idx) = OpIndex::Invalid();
            }
            Graph_OpIndexIterator::op_inc(&raw mut begin_2);
        }
        // Check if any loop Phi replacement would change.
        //
        // Note that we need to update {replacements_} while doing so in order to
        // emulate what the actual loop revisitation will do, so that dependent Phis
        // are properly updated. For instance, if we have
        //
        //     phi1: phi(0, 0)
        //     phi2: phi(0, phi1)
        //
        // The the main loop (re)visitation will update replacements_[phi1], which
        // will allow phi2 to be replaced in turn. If, here, we don't update
        // replacements_, then we will think that phi2 cannot be replaced, but given
        // that its old replacements_ was valid, we'll think that it got
        // invalidated, which will trigger revisiting the loop infinitely.
        //
        // However, it's important to also wipe the {replacements_} once we've
        // determined that we need to revisit the loop. The reason is that looking
        // at Phis multiple times can find more replacements. For instance:
        //
        //     phi1: phi(0, phi2)
        //     phi2: phi(0, 0)
        //
        // Starting with empty {replacements_}, we'll compute Invalid for {phi1}
        // because we don't have a replacement for {phi2}, and then we'll compute
        // `0` for {phi2}. If we then compute replacements again starting with those
        // non-empty replacements_, we will compute `0` for {phi1} as well. So if
        // here (to decide whether we need to revisit the loop or not), we start
        // from empty {replacements_} and we do actually decide to revisit the loop
        // and don't wipe {replacements_}, then ProcessPhi could compute additional
        // replacements, which we won't be able to recompute here at the next
        // revisit check, leading to an infinite loop.
        //
        // We could be more ambitious: whenever a loop Phi is replaced, we could
        // revisit any other loop Phis for which it is an input, until we find no
        // more replacements. That would cost more time, but would yield more
        // optimizations. For example, consider a chain of Phis, which before the
        // loop are all set to o.x, and inside the loop we have:
        //   phi1 = phi2; phi2 = phi3; ...; phiN-1 = phiN; phiN = o.x.
        // Checking them all only once, in order, we'll replace only phiN. Visiting
        // either the entire block N times, or visiting each Phi consumer of a
        // replaced Phi, we could replace all of them.
        for at_3 in rt::each(
            ZoneVector_pair_OpIndex_OpIndex::begin(&raw mut (*this).phi_replacements_backups_),
            ZoneVector_pair_OpIndex_OpIndex::end(&raw mut (*this).phi_replacements_backups_),
        ) {
            let mut parts = *at_3;
            let phi_idx: *mut OpIndex = get_0_OpIndex_OpIndex(&raw mut parts);
            let backup: *mut OpIndex = get_1_OpIndex_OpIndex(&raw mut parts);
            let phi: *const PhiOp = Operation::Cast_PhiOp(Graph::Get((*this).graph_, *phi_idx));
            let new_replacement = Self::MaybeReplacePhi(this, phi);
            *FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, *phi_idx) = new_replacement;
            if new_replacement.op_ne(*backup) {
                loop_needs_revisit = true;
                break;
            }
        }
        if !loop_needs_revisit {
            // If we're not going to revisit, restore the replacements we had.
            for at_4 in rt::each(
                ZoneVector_pair_OpIndex_OpIndex::begin(&raw mut (*this).phi_replacements_backups_),
                ZoneVector_pair_OpIndex_OpIndex::end(&raw mut (*this).phi_replacements_backups_),
            ) {
                let mut parts_2 = *at_4;
                let phi_idx: *mut OpIndex = get_0_OpIndex_OpIndex(&raw mut parts_2);
                let backup: *mut OpIndex = get_1_OpIndex_OpIndex(&raw mut parts_2);
                *FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, *phi_idx) = *backup;
            }
        } else {
            // Otherwise, clear the {replacements_} (cf explanation above).
            for at_5 in rt::each(
                ZoneVector_pair_OpIndex_OpIndex::begin(&raw mut (*this).phi_replacements_backups_),
                ZoneVector_pair_OpIndex_OpIndex::end(&raw mut (*this).phi_replacements_backups_),
            ) {
                let mut parts_3 = *at_5;
                let phi_idx: *mut OpIndex = get_0_OpIndex_OpIndex(&raw mut parts_3);
                let backup: *mut OpIndex = get_1_OpIndex_OpIndex(&raw mut parts_3);
                *FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, *phi_idx) = OpIndex::Invalid();
            }
        }
        if Block::IsLoop(block) {
            return loop_needs_revisit;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationAnalyzer_BeginBlock_0_Lambda_672 {
    // The backedge doesn't think that {key} is no-alias, but the loop
    // header previously thought it was --> need to revisit.
    pub loop_needs_revisit: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationAnalyzer_BeginBlock_1_Lambda_672 {
    // The backedge doesn't think that {key} is no-alias, but the loop
    // header previously thought it was --> need to revisit.
    pub loop_needs_revisit: *mut bool,
}

impl WasmLoadEliminationAnalyzer_BeginBlock_0_Lambda_672 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey_bool_NoKeyData,
        predecessors: Vector_const_bool,
    ) -> bool {
        all_of_Vector_const_bool(predecessors)
    }
}

impl WasmLoadEliminationAnalyzer_BeginBlock_1_Lambda_672 {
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
pub struct WasmLoadEliminationAnalyzer_BeginBlock_1_Lambda_691 {
    // {key} had a value in the loop header, but the backedge and the forward
    // edge don't agree on its value, which means that the loop invalidated
    // some memory data, and thus needs to be revisited.
    pub loop_needs_revisit: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationAnalyzer_BeginBlock_0_Lambda_691 {
    // {key} had a value in the loop header, but the backedge and the forward
    // edge don't agree on its value, which means that the loop invalidated
    // some memory data, and thus needs to be revisited.
    pub loop_needs_revisit: *mut bool,
}

impl WasmLoadEliminationAnalyzer_BeginBlock_1_Lambda_691 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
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

impl WasmLoadEliminationAnalyzer_BeginBlock_0_Lambda_691 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
        predecessors: Vector_const_OpIndex,
    ) -> OpIndex {
        if all_equal_Vector_const_OpIndex(predecessors) { *predecessors.op_index(0) } else { OpIndex::Invalid() }
    }
}

// We model array length and string canonicalization as fields at negative
// indices.
pub const kArrayLengthFieldIndex: i32 = -1;

pub const kStringPrepareForGetCodeunitIndex: i32 = -2;

pub const kStringAsWtf16Index: i32 = -3;

pub const kAnyConvertExternIndex: i32 = -4;

pub const kAssertNotNullIndex: i32 = -5;

pub const kGetDescIndex: i32 = -6;

// All "load-like" special cases use the same fake size and type. The specific
// values we use don't matter; for accurate alias analysis, the type should
// be "unrelated" to any struct type.
pub const kLoadLikeType: ModuleTypeIndex = ModuleTypeIndex { base: TypeIndex { index: 1000001 } };

pub const kLoadLikeSize: i32 = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryAddress {
    pub base: OpIndex,
    pub offset: i32,
    pub type_index: ModuleTypeIndex,
    pub size: u8,
    pub mutability: bool,
}

impl WasmMemoryAddress {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        self.base.op_eq(other.base)
            && self.offset == other.offset
            && self.type_index.op_eq(other.type_index)
            && self.size == other.size
            && self.mutability == other.mutability
    }
}

#[inline]
pub unsafe fn hash_value(mem: *const WasmMemoryAddress) -> usize {
    fast_hash_combine_OpIndex_i32_81e0(
        &raw const (*mem).base,
        (*mem).offset,
        (*mem).type_index,
        (*mem).size,
        (*mem).mutability,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyData {
    pub mem: WasmMemoryAddress,
    // Pointers to the previous and the next Keys at the same base.
    pub prev_same_base: *mut turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
    pub next_same_base: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
    // Pointers to either the next/previous Keys at the same offset.
    pub prev_same_offset: *mut turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
    pub next_same_offset: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffsetListTraits {
    pub _empty: u8,
}

impl OffsetListTraits {
    #[inline]
    pub unsafe fn prev(
        mut t: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
    ) -> *mut *mut turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6 {
        &raw mut (*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut t)).prev_same_offset
    }

    #[inline]
    pub unsafe fn next(
        mut t: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
    ) -> *mut turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6 {
        &raw mut (*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut t)).next_same_offset
    }

    #[inline]
    pub unsafe fn non_empty(t: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6) -> bool { t.valid() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseListTraits {
    pub _empty: u8,
}

impl BaseListTraits {
    #[inline]
    pub unsafe fn prev(
        mut t: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
    ) -> *mut *mut turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6 {
        &raw mut (*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut t)).prev_same_base
    }

    #[inline]
    pub unsafe fn next(
        mut t: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
    ) -> *mut turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6 {
        &raw mut (*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut t)).next_same_base
    }

    #[inline]
    pub unsafe fn non_empty(t: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6) -> bool { t.valid() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseData {
    // List of every value at this base that has an offset rather than an index.
    pub with_offsets: DoublyThreadedList_2ad2,
}

impl BaseData {
    #[inline]
    pub unsafe fn new() -> Self { Self { with_offsets: DoublyThreadedList_2ad2::new() } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        DoublyThreadedList_2ad2::ctor(&raw mut (*this).with_offsets, &raw mut (*p1).with_offsets);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryContentTable {
    pub base: ChangeTrackingSnapshotTable_cc27,
    pub non_aliasing_objects_: *mut SparseOpIndexSnapshotTable_bool,
    pub replacements_: *mut FixedOpIndexSidetable_OpIndex,
    pub data_: *mut PipelineData,
    pub graph_: *mut Graph,
    pub module_: *const WasmModule,
    // A map containing all of the keys, for fast lookup of a specific
    // MemoryAddress.
    pub all_keys_: ZoneUnorderedMap_4b2b,
    // Map from base OpIndex to keys associated with this base.
    pub base_keys_: ZoneUnorderedMap_OpIndex_BaseData,
    // Map from offsets to keys associated with this offset.
    pub offset_keys_: ZoneUnorderedMap_i32_a6c2,
}

impl WasmMemoryContentTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneUnorderedMap_i32_a6c2::dtor(&raw mut (*this).offset_keys_);
        ZoneUnorderedMap_OpIndex_BaseData::dtor(&raw mut (*this).base_keys_);
        ZoneUnorderedMap_4b2b::dtor(&raw mut (*this).all_keys_);
        ChangeTrackingSnapshotTable_cc27::dtor(this as *mut ChangeTrackingSnapshotTable_cc27);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        data: *mut PipelineData,
        zone: *mut Zone,
        non_aliasing_objects: *mut SparseOpIndexSnapshotTable_bool,
        replacements: *mut FixedOpIndexSidetable_OpIndex,
        graph: *mut Graph,
    ) {
        ChangeTrackingSnapshotTable_cc27::ctor(this as *mut ChangeTrackingSnapshotTable_cc27, zone);
        (*this).non_aliasing_objects_ = non_aliasing_objects;
        (*this).replacements_ = replacements;
        (*this).data_ = data;
        (*this).graph_ = graph;
        (*this).module_ = PipelineData::wasm_module((*this).data_);
        ZoneUnorderedMap_4b2b::ctor(&raw mut (*this).all_keys_, zone, 0);
        ZoneUnorderedMap_OpIndex_BaseData::ctor(&raw mut (*this).base_keys_, zone, 0);
        ZoneUnorderedMap_i32_a6c2::ctor(&raw mut (*this).offset_keys_, zone, 0);
    }

    #[inline]
    pub unsafe fn OnNewKey(this: *mut Self, key: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, value: OpIndex) {
        if value.valid() {
            Self::AddKeyInBaseOffsetMaps(this, key);
        }
    }

    #[inline]
    pub unsafe fn OnValueChange(
        this: *mut Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
        old_value: OpIndex,
        new_value: OpIndex,
    ) {
        if old_value.valid() && !new_value.valid() {
            Self::RemoveKeyFromBaseOffsetMaps(this, key);
        } else if new_value.valid() && !old_value.valid() {
            Self::AddKeyInBaseOffsetMaps(this, key);
        }
    }

    #[inline]
    pub unsafe fn TypesUnrelated(this: *mut Self, type1: ModuleTypeIndex, type2: ModuleTypeIndex) -> bool {
        HeapTypesUnrelated(
            WasmModule::heap_type((*this).module_, type1),
            WasmModule::heap_type((*this).module_, type2),
            (*this).module_,
        )
    }

    #[inline]
    pub unsafe fn Invalidate_OpIndex(this: *mut Self, mut base: OpIndex, offset: i32, type_index: ModuleTypeIndex) {
        // This is like LateLoadElimination's {Invalidate} and {InvalidateAtOffset},
        // but based on Wasm types instead of tracked JS maps.
        base = Self::ResolveBase(this, base);
        if SparseOpIndexSnapshotTable_bool::Get((*this).non_aliasing_objects_, base) {
            // Since {base} is non-aliasing, it's enough to just iterate the values at
            // this base.
            let base_keys =
                unordered_map_OpIndex_BaseData_1ecf::find(&raw mut (*this).base_keys_.base, &raw const base);
            if op_eq___hash_map_iterator_213d_ref(
                base_keys,
                unordered_map_OpIndex_BaseData_1ecf::end(&raw mut (*this).base_keys_.base),
            ) {
                return;
            }
            let mut it = DoublyThreadedList_2ad2::begin(&raw const (*base_keys.op_arrow()).second.with_offsets);
            while !DoublyThreadedList_2ad2_iterator::op_eq(
                &raw mut it,
                DoublyThreadedList_2ad2::end(&raw const (*base_keys.op_arrow()).second.with_offsets),
            ) {
                let mut key = DoublyThreadedList_2ad2_iterator::op_deref(&raw mut it);
                if offset == (*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut key)).mem.offset {
                    it = DoublyThreadedList_2ad2::RemoveAt(
                        &raw mut (*base_keys.op_arrow()).second.with_offsets,
                        &raw mut it,
                    );
                    ChangeTrackingSnapshotTable_cc27::Set(
                        this as *mut ChangeTrackingSnapshotTable_cc27,
                        key,
                        OpIndex::Invalid(),
                    );
                } else {
                    DoublyThreadedList_2ad2_iterator::op_inc(&raw mut it);
                }
            }
            return;
        }
        let offset_keys = unordered_map_i32_a4c7::find(&raw mut (*this).offset_keys_.base, &raw const offset);
        if op_eq___hash_map_iterator_65f4_ref(
            offset_keys,
            unordered_map_i32_a4c7::end(&raw mut (*this).offset_keys_.base),
        ) {
            return;
        }
        let mut it = DoublyThreadedList_49c2::begin(&raw const (*offset_keys.op_arrow()).second);
        while !DoublyThreadedList_49c2_iterator::op_eq(
            &raw mut it,
            DoublyThreadedList_49c2::end(&raw const (*offset_keys.op_arrow()).second),
        ) {
            let mut key = DoublyThreadedList_49c2_iterator::op_deref(&raw mut it);
            let other_base = (*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut key)).mem.base;
            // If {other_base} is guaranteed non-aliasing, it cannot alias with
            // {base}.
            if SparseOpIndexSnapshotTable_bool::Get((*this).non_aliasing_objects_, other_base) {
                DoublyThreadedList_49c2_iterator::op_inc(&raw mut it);
                continue;
            }
            if Self::TypesUnrelated(
                this,
                type_index,
                (*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut key)).mem.type_index,
            ) {
                DoublyThreadedList_49c2_iterator::op_inc(&raw mut it);
                continue;
            }
            it = DoublyThreadedList_49c2::RemoveAt(&raw mut (*offset_keys.op_arrow()).second, &raw mut it);
            ChangeTrackingSnapshotTable_cc27::Set(
                this as *mut ChangeTrackingSnapshotTable_cc27,
                key,
                OpIndex::Invalid(),
            );
        }
    }

    #[inline]
    pub unsafe fn Invalidate(this: *mut Self, set: *const StructSetOp) {
        Self::Invalidate_OpIndex(
            this,
            StructSetOp::object(set).base,
            WasmStruct::FieldOffset((*set).type_, (*set).field_index),
            (*set).type_index,
        );
    }

    #[inline]
    pub unsafe fn Invalidate_StructAtomicRMWOp_ref(this: *mut Self, rmw_op: *const StructAtomicRMWOp) {
        Self::Invalidate_OpIndex(
            this,
            StructAtomicRMWOp::object(rmw_op).base,
            WasmStruct::FieldOffset((*rmw_op).type_, (*rmw_op).field_index),
            (*rmw_op).type_index,
        );
    }

    #[inline]
    pub unsafe fn InvalidateMaybeAliasing_0(this: *mut Self) {
        // We find current active keys through {base_keys_} so that we can bail out
        // for whole buckets non-aliasing buckets (if we had gone through
        // {offset_keys_} instead, then for each key we would've had to check
        // whether it was non-aliasing or not).
        let mut begin_1 = unordered_map_OpIndex_BaseData_1ecf::begin(&raw mut (*this).base_keys_.base);
        let end_1 = unordered_map_OpIndex_BaseData_1ecf::end(&raw mut (*this).base_keys_.base);
        while !op_eq___hash_map_iterator_213d_ref(begin_1, end_1) {
            'next: {
                let base_keys: *mut __Cr_pair_const_OpIndex_BaseData_6c8c3 = begin_1.op_deref();
                let base = (*base_keys).first;
                if SparseOpIndexSnapshotTable_bool::Get((*this).non_aliasing_objects_, base) {
                    break 'next;
                }
                let mut it = DoublyThreadedList_2ad2::begin(&raw const (*base_keys).second.with_offsets);
                while !DoublyThreadedList_2ad2_iterator::op_eq(
                    &raw mut it,
                    DoublyThreadedList_2ad2::end(&raw const (*base_keys).second.with_offsets),
                ) {
                    let mut key = DoublyThreadedList_2ad2_iterator::op_deref(&raw mut it);
                    if (*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut key)).mem.mutability == false
                    {
                        DoublyThreadedList_2ad2_iterator::op_inc(&raw mut it);
                        continue;
                    }
                    // It's important to remove with RemoveAt before Setting the key to
                    // invalid, otherwise OnKeyChange will remove {key} from {base_keys},
                    // which will invalidate {it}.
                    it = DoublyThreadedList_2ad2::RemoveAt(&raw mut (*base_keys).second.with_offsets, &raw mut it);
                    ChangeTrackingSnapshotTable_cc27::Set(
                        this as *mut ChangeTrackingSnapshotTable_cc27,
                        key,
                        OpIndex::Invalid(),
                    );
                }
            }
            __hash_map_iterator_213d::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn InvalidateMutableSharedBase(this: *mut Self) {
        let mut begin_1 = unordered_map_OpIndex_BaseData_1ecf::begin(&raw mut (*this).base_keys_.base);
        let end_1 = unordered_map_OpIndex_BaseData_1ecf::end(&raw mut (*this).base_keys_.base);
        while !op_eq___hash_map_iterator_213d_ref(begin_1, end_1) {
            let base_keys: *mut __Cr_pair_const_OpIndex_BaseData_6c8c3 = begin_1.op_deref();
            let mut it = DoublyThreadedList_2ad2::begin(&raw const (*base_keys).second.with_offsets);
            while !DoublyThreadedList_2ad2_iterator::op_eq(
                &raw mut it,
                DoublyThreadedList_2ad2::end(&raw const (*base_keys).second.with_offsets),
            ) {
                let mut key = DoublyThreadedList_2ad2_iterator::op_deref(&raw mut it);
                if !(*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut key)).mem.mutability
                    || (*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut key))
                        .mem
                        .type_index
                        .op_eq(kLoadLikeType)
                    || !*SharedFlag::to_bool_ref(
                        &raw const (*WasmModule::type_(
                            (*this).module_,
                            (*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut key)).mem.type_index,
                        ))
                        .is_shared,
                    )
                {
                    DoublyThreadedList_2ad2_iterator::op_inc(&raw mut it);
                    continue;
                }
                // It's important to remove with RemoveAt before Setting the key to
                // invalid, otherwise OnKeyChange will remove {key} from {base_keys},
                // which will invalidate {it}.
                it = DoublyThreadedList_2ad2::RemoveAt(&raw mut (*base_keys).second.with_offsets, &raw mut it);
                ChangeTrackingSnapshotTable_cc27::Set(
                    this as *mut ChangeTrackingSnapshotTable_cc27,
                    key,
                    OpIndex::Invalid(),
                );
            }
            __hash_map_iterator_213d::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn Find(this: *mut Self, get: *const StructGetOp) -> OpIndex {
        if StructGetOp::is_get_desc(get) {
            return Self::FindImpl(
                this,
                Self::ResolveBase(this, StructGetOp::object(get).base),
                kGetDescIndex,
                (*get).type_index,
                kTaggedSize as u8,
                false,
                OptionalOpIndex::Nullopt(),
            );
        }
        let offset = WasmStruct::FieldOffset((*get).type_, (*get).field_index);
        let size: u8 = StructType::field((*get).type_, (*get).field_index as u32).base.value_kind_size();
        let mutability = StructTypeBase::mutability((*get).type_ as *const StructTypeBase, (*get).field_index as u32);
        Self::FindImpl(
            this,
            Self::ResolveBase(this, StructGetOp::object(get).base),
            offset,
            (*get).type_index,
            size,
            mutability,
            OptionalOpIndex::Nullopt(),
        )
    }

    #[inline]
    pub unsafe fn HasValueWithIncorrectMutability(this: *mut Self, set: *const StructSetOp) -> bool {
        let offset = WasmStruct::FieldOffset((*set).type_, (*set).field_index);
        let size: u8 = StructType::field((*set).type_, (*set).field_index as u32).base.value_kind_size();
        let mutability = StructTypeBase::mutability((*set).type_ as *const StructTypeBase, (*set).field_index as u32);
        let mem = WasmMemoryAddress {
            base: Self::ResolveBase(this, StructSetOp::object(set).base),
            offset,
            type_index: (*set).type_index,
            size,
            mutability: !mutability,
        };
        !op_eq___hash_map_iterator_9ceb_ref(
            unordered_map_58b8::find(&raw mut (*this).all_keys_.base, &raw const mem),
            unordered_map_58b8::end(&raw mut (*this).all_keys_.base),
        )
    }

    #[inline]
    pub unsafe fn LoadLikeMutability(this: *mut Self, offset_sentinel: i32) -> bool {
        // While strings themselves are immutable, their heap object representation
        // could get rewritten into a ThinString or ExternalString, so we need
        // to consider them mutable (and invalidate such values at calls).
        if offset_sentinel == kStringPrepareForGetCodeunitIndex {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn FindLoadLike(this: *mut Self, op_idx: OpIndex, offset_sentinel: i32) -> OpIndex {
        Self::FindImpl(
            this,
            Self::ResolveBase(this, op_idx),
            offset_sentinel,
            kLoadLikeType,
            kLoadLikeSize as u8,
            Self::LoadLikeMutability(this, offset_sentinel),
            OptionalOpIndex::Nullopt(),
        )
    }

    #[inline]
    pub unsafe fn FindImpl(
        this: *mut Self,
        object: OpIndex,
        offset: i32,
        type_index: ModuleTypeIndex,
        size: u8,
        mutability: bool,
        index: OptionalOpIndex,
    ) -> OpIndex {
        let mem = WasmMemoryAddress { base: object, offset, type_index, size, mutability };
        let key = unordered_map_58b8::find(&raw mut (*this).all_keys_.base, &raw const mem);
        if op_eq___hash_map_iterator_9ceb_ref(key, unordered_map_58b8::end(&raw mut (*this).all_keys_.base)) {
            return OpIndex::Invalid();
        }
        *turboshaft_SnapshotTable_OpIndex_KeyData_219c9::Get(
            this as *const turboshaft_SnapshotTable_OpIndex_KeyData_219c9,
            (*key.op_arrow()).second,
        )
    }

    #[inline]
    pub unsafe fn Insert(this: *mut Self, set: *const StructSetOp) {
        let base = Self::ResolveBase(this, StructSetOp::object(set).base);
        let offset = WasmStruct::FieldOffset((*set).type_, (*set).field_index);
        let size: u8 = StructType::field((*set).type_, (*set).field_index as u32).base.value_kind_size();
        let mutability = StructTypeBase::mutability((*set).type_ as *const StructTypeBase, (*set).field_index as u32);
        Self::Insert_OpIndex(this, base, offset, (*set).type_index, size, mutability, StructSetOp::value(set).base);
    }

    #[inline]
    pub unsafe fn Insert_StructGetOp_ref(this: *mut Self, get: *const StructGetOp, get_idx: OpIndex) {
        if StructGetOp::is_get_desc(get) {
            Self::Insert_OpIndex(
                this,
                Self::ResolveBase(this, StructGetOp::object(get).base),
                kGetDescIndex,
                (*get).type_index,
                kTaggedSize as u8,
                false,
                get_idx,
            );
            return;
        }
        let base = Self::ResolveBase(this, StructGetOp::object(get).base);
        let offset = WasmStruct::FieldOffset((*get).type_, (*get).field_index);
        let size: u8 = StructType::field((*get).type_, (*get).field_index as u32).base.value_kind_size();
        let mutability = StructTypeBase::mutability((*get).type_ as *const StructTypeBase, (*get).field_index as u32);
        Self::Insert_OpIndex(this, base, offset, (*get).type_index, size, mutability, get_idx);
    }

    #[inline]
    pub unsafe fn InsertLoadLike(this: *mut Self, base_idx: OpIndex, offset_sentinel: i32, value_idx: OpIndex) {
        let base = Self::ResolveBase(this, base_idx);
        Self::Insert_OpIndex(
            this,
            base,
            offset_sentinel,
            kLoadLikeType,
            kLoadLikeSize as u8,
            Self::LoadLikeMutability(this, offset_sentinel),
            value_idx,
        );
    }

    #[inline]
    pub unsafe fn Insert_OpIndex(
        this: *mut Self,
        base: OpIndex,
        offset: i32,
        type_index: ModuleTypeIndex,
        size: u8,
        mutability: bool,
        value: OpIndex,
    ) {
        let mem = WasmMemoryAddress { base, offset, type_index, size, mutability };
        let existing_key = unordered_map_58b8::find(&raw mut (*this).all_keys_.base, &raw const mem);
        if !op_eq___hash_map_iterator_9ceb_ref(existing_key, unordered_map_58b8::end(&raw mut (*this).all_keys_.base)) {
            if mutability {
                ChangeTrackingSnapshotTable_cc27::Set(
                    this as *mut ChangeTrackingSnapshotTable_cc27,
                    (*existing_key.op_arrow()).second,
                    value,
                );
            } else {
                ChangeTrackingSnapshotTable_cc27::SetNoNotify(
                    this as *mut ChangeTrackingSnapshotTable_cc27,
                    (*existing_key.op_arrow()).second,
                    value,
                );
            }
            return;
        }
        // Creating a new key.
        let key = ChangeTrackingSnapshotTable_cc27::NewKey(
            this as *mut ChangeTrackingSnapshotTable_cc27,
            KeyData {
                mem,
                prev_same_base: std::ptr::null_mut::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6>(),
                next_same_base: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new(),
                prev_same_offset: std::ptr::null_mut::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6>(),
                next_same_offset: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new(),
            },
            OpIndex::new(),
        );
        unordered_map_58b8::insert(&raw mut (*this).all_keys_.base, &mut pair_df50::new_9bb0(mem, key));
        if mutability {
            ChangeTrackingSnapshotTable_cc27::Set(this as *mut ChangeTrackingSnapshotTable_cc27, key, value);
        } else {
            // Call `SetNoNotify` to avoid calls to `OnNewKey` and `OnValueChanged`.
            ChangeTrackingSnapshotTable_cc27::SetNoNotify(this as *mut ChangeTrackingSnapshotTable_cc27, key, value);
        }
    }

    #[inline]
    pub unsafe fn ResolveBase(this: *mut Self, mut base: OpIndex) -> OpIndex {
        loop {
            if (*FixedOpIndexSidetable_OpIndex::op_index((*this).replacements_, base)).op_ne(OpIndex::Invalid()) {
                base = *FixedOpIndexSidetable_OpIndex::op_index((*this).replacements_, base);
                continue;
            }
            let op: *mut Operation = Graph::Get((*this).graph_, base);
            let check = Operation::TryCast_AssertNotNullOp(op);
            if !check.is_null() {
                base = AssertNotNullOp::object(check).base;
                continue;
            }
            let cast = Operation::TryCast_WasmTypeCastOp(op);
            if !cast.is_null() {
                base = WasmTypeCastOp::object(cast).base;
                continue;
            }
            let annot = Operation::TryCast_WasmTypeAnnotationOp(op);
            if !annot.is_null() {
                base = WasmTypeAnnotationOp::value(annot).base;
                continue;
            }
            break;
        }
        base
    }

    #[inline]
    pub unsafe fn AddKeyInBaseOffsetMaps(this: *mut Self, mut key: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6) {
        // Inserting in {base_keys_}.
        let base = (*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut key)).mem.base;
        let base_keys = unordered_map_OpIndex_BaseData_1ecf::find(&raw mut (*this).base_keys_.base, &raw const base);
        if !op_eq___hash_map_iterator_213d_ref(
            base_keys,
            unordered_map_OpIndex_BaseData_1ecf::end(&raw mut (*this).base_keys_.base),
        ) {
            DoublyThreadedList_2ad2::PushFront(&raw mut (*base_keys.op_arrow()).second.with_offsets, key);
        } else {
            let mut data = BaseData::new();
            DoublyThreadedList_2ad2::PushFront(&raw mut data.with_offsets, key);
            {
                let mut t_1 = rt::room!(__Cr_pair_const_OpIndex_BaseData_6c8c3);
                __Cr_pair_const_OpIndex_BaseData_6c8c3::ctor_OpIndex_ref_BaseData_0(&raw mut t_1, base, &raw mut data);
                unordered_map_OpIndex_BaseData_1ecf::insert(&raw mut (*this).base_keys_.base, &raw mut t_1)
            };
        }
        // Inserting in {offset_keys_}.
        let offset = (*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut key)).mem.offset;
        let offset_keys = unordered_map_i32_a4c7::find(&raw mut (*this).offset_keys_.base, &raw const offset);
        if !op_eq___hash_map_iterator_65f4_ref(
            offset_keys,
            unordered_map_i32_a4c7::end(&raw mut (*this).offset_keys_.base),
        ) {
            DoublyThreadedList_49c2::PushFront(&raw mut (*offset_keys.op_arrow()).second, key);
        } else {
            let mut list = DoublyThreadedList_49c2::new();
            DoublyThreadedList_49c2::PushFront(&raw mut list, key);
            {
                let mut t_2 = rt::room!(pair_const_i32_71f1);
                pair_const_i32_71f1::ctor_i32_ref_a5b8(&raw mut t_2, offset, &raw mut list);
                unordered_map_i32_a4c7::insert(&raw mut (*this).offset_keys_.base, &raw mut t_2)
            };
        }
    }

    #[inline]
    pub unsafe fn RemoveKeyFromBaseOffsetMaps(this: *mut Self, key: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6) {
        // Removing from {base_keys_}.
        DoublyThreadedList_2ad2::Remove(key);
        DoublyThreadedList_49c2::Remove(key);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationAnalyzer {
    pub graph_: *mut Graph,
    pub phase_zone_: *mut Zone,
    pub replacements_: FixedOpIndexSidetable_OpIndex,
    pub non_aliasing_objects_: SparseOpIndexSnapshotTable_bool,
    pub memory_: WasmMemoryContentTable,
    pub block_to_snapshot_mapping_: turboshaft_FixedBlockSidetable_optional_Snapshot_53c55,
    // {predecessor_alias_napshots_}, {predecessor_maps_snapshots_} and
    // {predecessor_memory_snapshots_} are used as temporary vectors when starting
    // to process a block. We store them as members to avoid reallocation.
    pub predecessor_alias_snapshots_: internal_ZoneVector_Snapshot_1d13f,
    pub predecessor_memory_snapshots_: internal_ZoneVector_Snapshot_67270,
    // When figuring out whether a Phi change should cause a loop revisit, we
    // need to temporarily store all loop Phis' previous replacements. This
    // ZoneVector thus stores pairs of {phi index, previous phi replacement}.
    pub phi_replacements_backups_: ZoneVector_pair_OpIndex_OpIndex,
}

impl WasmLoadEliminationAnalyzer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmMemoryContentTable::dtor(&raw mut (*this).memory_);
        SparseOpIndexSnapshotTable_bool::dtor(&raw mut (*this).non_aliasing_objects_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut PipelineData, graph: *mut Graph, phase_zone: *mut Zone) {
        (*this).graph_ = graph;
        (*this).phase_zone_ = phase_zone;
        (*this).replacements_ =
            FixedOpIndexSidetable_OpIndex::new(Graph::op_id_count(graph) as usize, phase_zone, graph);
        SparseOpIndexSnapshotTable_bool::ctor(&raw mut (*this).non_aliasing_objects_, phase_zone);
        WasmMemoryContentTable::ctor(
            &raw mut (*this).memory_,
            data,
            phase_zone,
            &raw mut (*this).non_aliasing_objects_,
            &raw mut (*this).replacements_,
            (*this).graph_,
        );
        (*this).block_to_snapshot_mapping_ =
            turboshaft_FixedBlockSidetable_optional_Snapshot_53c55::new(Graph::block_count(graph) as usize, phase_zone);
        (*this).predecessor_alias_snapshots_ = internal_ZoneVector_Snapshot_1d13f::new(phase_zone);
        (*this).predecessor_memory_snapshots_ = internal_ZoneVector_Snapshot_67270::new(phase_zone);
        (*this).phi_replacements_backups_ = ZoneVector_pair_OpIndex_OpIndex::new(phase_zone);
    }

    #[inline]
    pub unsafe fn Replacement(this: *mut Self, index: OpIndex) -> OpIndex {
        *FixedOpIndexSidetable_OpIndex::op_index(&raw mut (*this).replacements_, index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationAnalyzer_Snapshot {
    pub alias_snapshot: SnapshotTable_bool_Snapshot,
    pub memory_snapshot: turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducer_d4ce {
    pub base: WasmGCTypedOptimizationReducer_50fe,
    pub analyzer_: WasmLoadEliminationAnalyzer,
}

impl WasmLoadEliminationReducer_d4ce {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmGCTypedOptimizationReducer_50fe::ctor(this as *mut WasmGCTypedOptimizationReducer_50fe);
        WasmLoadEliminationAnalyzer::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_a13d::data(Self::Asm(this)),
            Assembler_GraphVisitor_a13d::modifiable_input_graph(Self::Asm(this)),
            Assembler_GraphVisitor_a13d::phase_zone(Self::Asm(this)),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoadEliminationAnalyzer::dtor(&raw mut (*this).analyzer_);
        WasmGCTypedOptimizationReducer_50fe::dtor(this as *mut WasmGCTypedOptimizationReducer_50fe);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_a13d {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_a13d
    }

    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            WasmLoadEliminationAnalyzer::Run(&raw mut (*this).analyzer_);
        }
        WasmGCTypedOptimizationReducer_50fe::Analyze(this as *mut WasmGCTypedOptimizationReducer_50fe);
    }

    #[inline]
    pub unsafe fn ReduceInputGraphArrayLength(this: *mut Self, ig_index: OpIndex, op: *const ArrayLengthOp) -> OpIndex {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor_2eb8::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                    ig_replacement_index,
                    -1,
                );
                return replacement;
            }
        }
        WasmGCTypedOptimizationReducer_50fe::ReduceInputGraphArrayLength(
            this as *mut WasmGCTypedOptimizationReducer_50fe,
            V_Word32::new_OpIndex(ig_index),
            op,
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceInputGraphStringAsWtf16(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringAsWtf16Op,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor_2eb8::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                    ig_replacement_index,
                    -1,
                );
                return replacement;
            }
        }
        UniformReducerAdapter_5133::ReduceInputGraphStringAsWtf16(this as *mut UniformReducerAdapter_5133, ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphStringPrepareForGetCodeUnit(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor_2eb8::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                    ig_replacement_index,
                    -1,
                );
                return replacement;
            }
        }
        UniformReducerAdapter_5133::ReduceInputGraphStringPrepareForGetCodeUnit(
            this as *mut UniformReducerAdapter_5133,
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphAnyConvertExtern(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AnyConvertExternOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor_2eb8::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                    ig_replacement_index,
                    -1,
                );
                return replacement;
            }
        }
        WasmGCTypedOptimizationReducer_50fe::ReduceInputGraphAnyConvertExtern(
            this as *mut WasmGCTypedOptimizationReducer_50fe,
            V_Object::new_OpIndex(ig_index),
            op,
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceInputGraphStructGet(this: *mut Self, ig_index: OpIndex, op: *const StructGetOp) -> OpIndex {
        // Atomic loads are never eliminated (not even on unshared objects).
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() && !StructGetOp::is_atomic(op) {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor_2eb8::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                    ig_replacement_index,
                    -1,
                );
                return replacement;
            }
        }
        WasmGCTypedOptimizationReducer_50fe::ReduceInputGraphStructGet(
            this as *mut WasmGCTypedOptimizationReducer_50fe,
            V_Any::new_OpIndex(ig_index),
            op,
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceInputGraphStructSet(this: *mut Self, ig_index: OpIndex, op: *const StructSetOp) -> OpIndex {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                AssemblerOpInterface_09ac::Unreachable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                );
                return OpIndex::Invalid();
            }
        }
        WasmGCTypedOptimizationReducer_50fe::ReduceInputGraphStructSet(
            this as *mut WasmGCTypedOptimizationReducer_50fe,
            V_None_::new_OpIndex(ig_index),
            op,
        )
        .base
    }
}
