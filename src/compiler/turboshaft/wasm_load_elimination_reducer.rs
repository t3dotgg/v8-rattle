// Copyright 2023 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-load-elimination-reducer.cc, src/compiler/turboshaft/wasm-load-elimination-reducer.h

use crate::lib::__hash_table::{__hash_iterator, __hash_node_63f1};
use crate::lib::__optional::optional::{
    __Cr___optional_storage_base_Snapshot_ee4aa, __Cr_optional_15d95, optional_SnapshotTableKey_bool_NoKeyData,
};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair, pair_const_i32_71f1};
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_95895, __hash_map_iterator, unordered_map_58b8, unordered_map_OpIndex_BaseData_1ecf,
    unordered_map_i32_a4c7,
};
use crate::opaque::SharedFlagTag;
use crate::src::base::container_utils::{all_equal_Vector_const_OpIndex, all_of_Vector_const_bool};
use crate::src::base::doubly_threaded_list::{DoublyThreadedList, DoublyThreadedList_iterator};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_VectorOf_T_256_de741, base_Vector_d161b};
use crate::src::common::globals::kTaggedSize;
use crate::src::compiler::turboshaft::analyzer_iterator::AnalyzerIterator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, Assembler_GraphVisitor_a13d, GraphEmitter_9dfd, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::fast_hash::fast_hash_combine_OpIndex_i32_81e0;
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OpIndexIterator, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{Any, None_, OpIndex, OptionalOpIndex, V, WordWithBits};
use crate::src::compiler::turboshaft::loop_finder::LoopFinder;
use crate::src::compiler::turboshaft::operations::{
    AnyConvertExternOp, ArrayAtomicRMWOp, ArrayGetOp, ArrayLengthOp, ArraySetOp, AssertNotNullOp, CallOp, GlobalSetOp,
    GotoOp, LoadOp, Operation, OperationT, PhiOp, ShouldSkipOperation, StoreOp, StringAsWtf16Op,
    StringPrepareForGetCodeUnitOp, StructAtomicRMWOp, StructGetOp, StructSetOp, WasmAllocateArrayOp,
    WasmAllocateStructOp, WasmTypeAnnotationOp, WasmTypeCastOp, WordBinopOp, opcode,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, turboshaft_pipeline_kind};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::{
    FixedBlockSidetable, FixedOpIndexSidetable, detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d,
};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable_cc27, NoChangeCallback, NoKeyData, SnapshotTable, SnapshotTableKey,
    SnapshotTable_Snapshot, turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
    turboshaft_SnapshotTable_OpIndex_KeyData_219c9,
};
use crate::src::compiler::turboshaft::snapshot_table_opindex::SparseOpIndexSnapshotTable;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_5133;
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::WasmGCTypedOptimizationReducer_50fe;
use crate::src::flags::flags::v8_flags;
use crate::src::objects::objects::Object;
use crate::src::wasm::struct_types::{StructType, StructTypeBase};
use crate::src::wasm::value_type::{ModuleTypeIndex, TypeIndex};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_objects::WasmStruct;
use crate::src::wasm::wasm_subtyping::HeapTypesUnrelated;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneUnorderedMap_4b2b, ZoneUnorderedMap_OpIndex_BaseData, ZoneUnorderedMap_i32_a6c2, ZoneVector,
    ZoneVector_pair_OpIndex_OpIndex, internal_ZoneVector_Snapshot_67270,
};

impl WasmLoadEliminationAnalyzer {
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
                            *detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d::op_index_BlockIndex(
                                &raw mut (*this).block_to_snapshot_mapping_.base,
                                Block::index(loop_1st_pred),
                            );
                        <SnapshotTable<bool>>::StartNewSnapshot(
                            &raw mut (*this).non_aliasing_objects_.base,
                            (*__Cr_optional_15d95::<WasmLoadEliminationAnalyzer_Snapshot>::__Cr_op_arrow_35013(
                                &raw mut pred_snapshots,
                            ))
                            .alias_snapshot,
                            &NoChangeCallback { _empty: 0 },
                        );
                        ChangeTrackingSnapshotTable_cc27::turboshaft_StartNewSnapshot_Snapshot_7af27(
                            &raw mut (*this).memory_.base,
                            (*__Cr_optional_15d95::<WasmLoadEliminationAnalyzer_Snapshot>::__Cr_op_arrow_35013(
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
                    opcode::kStructGet => {
                        Self::ProcessStructGet(this, op_idx, Operation::Cast::<StructGetOp>(op));
                    }
                    opcode::kStructSet => {
                        Self::ProcessStructSet(this, op_idx, Operation::Cast::<StructSetOp>(op));
                    }
                    opcode::kStructAtomicRMW => {
                        Self::ProcessStructAtomicRMW(this, op_idx, Operation::Cast::<StructAtomicRMWOp>(op));
                    }
                    opcode::kArrayAtomicRMW => {
                        Self::ProcessArrayAtomicRMW(this, op_idx, Operation::Cast::<ArrayAtomicRMWOp>(op));
                    }
                    opcode::kArrayLength => {
                        Self::ProcessArrayLength(this, op_idx, Operation::Cast::<ArrayLengthOp>(op));
                    }
                    opcode::kWasmAllocateArray => {
                        Self::ProcessWasmAllocateArray(this, op_idx, Operation::Cast::<WasmAllocateArrayOp>(op));
                    }
                    opcode::kWasmAllocateStruct => {
                        Self::ProcessWasmAllocateStruct(this, op_idx, Operation::Cast::<WasmAllocateStructOp>(op));
                    }
                    opcode::kStringAsWtf16 => {
                        Self::ProcessStringAsWtf16(this, op_idx, Operation::Cast::<StringAsWtf16Op>(op));
                    }
                    opcode::kStringPrepareForGetCodeUnit => {
                        Self::ProcessStringPrepareForGetCodeUnit(
                            this,
                            op_idx,
                            Operation::Cast::<StringPrepareForGetCodeUnitOp>(op),
                        );
                    }
                    opcode::kAnyConvertExtern => {
                        Self::ProcessAnyConvertExtern(this, op_idx, Operation::Cast::<AnyConvertExternOp>(op));
                    }
                    opcode::kAssertNotNull => {
                        // TODO(14108): We'll probably want to handle WasmTypeCast as
                        // a "load-like" instruction too, to eliminate repeated casts.
                        Self::ProcessAssertNotNull(this, op_idx, Operation::Cast::<AssertNotNullOp>(op));
                    }
                    opcode::kCall => {
                        // Invalidate state (+ maybe invalidate aliases).
                        Self::ProcessCall(this, op_idx, Operation::Cast::<CallOp>(op));
                    }
                    opcode::kPhi => {
                        // Invalidate aliases.
                        Self::ProcessPhi(this, op_idx, Operation::Cast::<PhiOp>(op));
                    }
                    opcode::kLoad => {
                        Self::ProcessLoad(this, op_idx, Operation::Cast::<LoadOp>(op));
                    }
                    opcode::kStore => {
                        Self::ProcessStore(this, op_idx, Operation::Cast::<StoreOp>(op));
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
                        Self::InvalidateIfAlias(this, GlobalSetOp::value(Operation::Cast::<GlobalSetOp>(op)).base);
                    }
                    // These should never operate on GC objects.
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
                        Self::DcheckWordBinop(this, op_idx, Operation::Cast::<WordBinopOp>(op));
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
                    | opcode::kWasmTypeCast => {
                        // We explicitly break for these opcodes so that we don't call
                        // InvalidateAllNonAliasingInputs on their inputs, since they don't
                        // really create aliases. (and also, they don't write so it's
                        // fine to break)
                    }
                    opcode::kDeoptimize | opcode::kReturn | opcode::kTailCall | opcode::kUnreachable => {
                        // We explicitly break for these opcodes so that we don't call
                        // InvalidateAllNonAliasingInputs on their inputs, since they are block
                        // terminators without successors, meaning that it's not useful for the
                        // rest of the analysis to invalidate anything here.
                    }
                    opcode::kArrayGet => {
                        Self::ProcessArrayGet(this, op_idx, Operation::Cast::<ArrayGetOp>(op));
                    }
                    opcode::kArraySet => {
                        Self::ProcessArraySet(this, op_idx, Operation::Cast::<ArraySetOp>(op));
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

/// Returns true if replacing a load with a RegisterRepresentation
/// {expected_reg_rep} and size {in_memory_size} with an
/// operation with RegisterRepresentation {actual} is valid. For instance,
/// replacing an operation that returns a Float64 by one that returns a Word64 is
/// not valid. Similarly, replacing a Tagged with an untagged value is probably
/// not valid because of the GC.
pub unsafe fn RepIsCompatible(
    actual: RegisterRepresentation,
    expected_reg_repr: RegisterRepresentation,
    in_memory_size: u8,
) -> bool {
    if in_memory_size != MemoryRepresentation::FromRegisterRepresentation(actual, true).SizeInBytes() {
        // The replacement was truncated when being stored or should be truncated
        // (or sign-extended) during the load. Since we don't have enough
        // truncations operators in Turboshaft (eg, we don't have Int32 to Int8
        // truncation), we just prevent load elimination in this case.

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
            let replacement = Graph::Get((*this).graph_, existing) as *const Operation;
            if StructGetOp::is_get_desc(get)
                || RepIsCompatible(
                    *Operation::outputs_rep(replacement).op_index(0),
                    *StructGetOp::outputs_rep(get).op_index(0),
                    StructType::field((*get).type_, (*get).field_index as u32).base.value_kind_size(),
                )
            {
                *FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, op_idx) = existing;
                return;
            }
        }
        *FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, op_idx) = OpIndex::Invalid();
        WasmMemoryContentTable::Insert_StructGetOp_ref(&raw mut (*this).memory_, get, op_idx);
    }

    pub unsafe fn ProcessStructSet(this: *mut Self, op_idx: OpIndex, set: *const StructSetOp) {
        if WasmMemoryContentTable::HasValueWithIncorrectMutability(&raw mut (*this).memory_, set) {
            // This struct.set is unreachable. We don't have a good way to annotate
            // it as such, so we use "replace with itself" as a sentinel.
            // TODO(jkummerow): Check how often this case is triggered in practice.
            *FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, op_idx) = op_idx;
            return;
        }
        // It is invalid to move a seqcst operation backwards past a seqcst store.
        // Therefore we would have to erase at least all seqcst loads in the state
        // here. We currently do not have an efficient way to do that. As a strict
        // solution we erase all mutable shared-base state (including for release
        // stores).
        if (*set).memory_order.base.base.base.base.base.__Cr_has_value_const_bef97() {
            WasmMemoryContentTable::InvalidateMutableSharedBase(&raw mut (*this).memory_);
        }
        WasmMemoryContentTable::Invalidate(&raw mut (*this).memory_, set);
        // For now we do not load-eliminate loads with atomic-store values.
        // TODO(manoskouk): Can we improve this?
        if !(*set).memory_order.base.base.base.base.base.__Cr_has_value_const_bef97() {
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
        if (*op).memory_order.base.base.base.base.base.__Cr_has_value_const_bef97() {
            // Despite this being unrelated to struct operations, we have to invalidate
            // the state because array atomic operations could be used to sync
            // among threads.
            WasmMemoryContentTable::InvalidateMutableSharedBase(&raw mut (*this).memory_);
        }
    }

    pub unsafe fn ProcessArraySet(this: *mut Self, op_idx: OpIndex, op: *const ArraySetOp) {
        if (*op).memory_order.base.base.base.base.base.__Cr_has_value_const_bef97() {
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
            *FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, op_idx) = existing;
            return;
        }
        *FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, op_idx) = OpIndex::Invalid();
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
        SparseOpIndexSnapshotTable::<bool>::Set(&raw mut (*this).non_aliasing_objects_, op_idx, true);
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
        SparseOpIndexSnapshotTable::<bool>::Set(&raw mut (*this).non_aliasing_objects_, op_idx, true);
    }

    pub unsafe fn ProcessStringAsWtf16(this: *mut Self, op_idx: OpIndex, op: *const StringAsWtf16Op) {
        let existing = WasmMemoryContentTable::FindLoadLike(
            &raw mut (*this).memory_,
            StringAsWtf16Op::string(op).base,
            WasmLoadEliminationAnalyzer_ProcessStringAsWtf16_offset,
        );
        if existing.valid() {
            *FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, op_idx) = existing;
            return;
        }
        *FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, op_idx) = OpIndex::Invalid();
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
            *FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, op_idx) = existing;
            return;
        }
        *FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, op_idx) = OpIndex::Invalid();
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
            *FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, op_idx) = existing;
            return;
        }
        *FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, op_idx) = OpIndex::Invalid();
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
            *FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, op_idx) = existing;
            return;
        }
        *FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, op_idx) = OpIndex::Invalid();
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
    /// Since we only loosely keep track of what can or can't alias, we assume that
    /// anything that was guaranteed to not alias with anything (because it's in
    /// {non_aliasing_objects_}) can alias with anything when coming back from the
    /// call if it was an argument of the call.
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
        let mut key =
            SparseOpIndexSnapshotTable::<bool>::TryGetKeyFor(&raw const (*this).non_aliasing_objects_, op_idx);
        if key.base.base.base.base.base.__Cr_has_value_const_bef97()
            && *<SnapshotTable<bool>>::turboshaft_Get_T_const_c099d(
                &raw const (*this).non_aliasing_objects_.base,
                *optional_SnapshotTableKey_bool_NoKeyData::__Cr_op_deref_67575(&raw mut key),
            )
        {
            // A known non-aliasing object was passed as input to an operation that
            // could create aliases (such as a Call or Store), so we have to consider
            // going forward that this object could actually have aliases.
            <SnapshotTable<bool>>::Set_SnapshotTableKey_bool_NoKeyData(
                &raw mut (*this).non_aliasing_objects_.base,
                *optional_SnapshotTableKey_bool_NoKeyData::__Cr_op_deref_67575(&raw mut key),
                false,
            );
        }
    }

    /// The only time an Allocate should flow into a WordBinop is for Smi checks
    /// (which, by the way, should be removed by MachineOptimizationReducer (since
    /// Allocate never returns a Smi), but there is no guarantee that this happens
    /// before load elimination). So, there is no need to invalidate non-aliases, and
    /// we just DCHECK in this function that indeed, nothing else than a Smi check
    /// happens on non-aliasing objects.
    pub unsafe fn DcheckWordBinop(this: *mut Self, op_idx: OpIndex, binop: *const WordBinopOp) {}

    pub unsafe fn MaybeReplacePhi(this: *mut Self, phi: *const PhiOp) -> OpIndex {
        let inputs = OperationT::<PhiOp>::turboshaft_inputs_const_1f6ad(phi as *const OperationT<PhiOp>);
        // This copies some of the functionality of {RequiredOptimizationReducer}:
        // Phis whose inputs are all the same value can be replaced by that value.
        // We need to have this logic here because interleaving it with other cases
        // of load elimination can unlock further optimizations: simplifying Phis
        // can allow elimination of more loads, which can then allow simplification
        // of even more Phis.
        let mut same_inputs = true;
        let first = WasmMemoryContentTable::ResolveBase(&raw mut (*this).memory_, *inputs.front());
        let range_1 = inputs.SubVectorFrom(1);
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
        *FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, op_idx) =
            Self::MaybeReplacePhi(this, phi);
    }

    pub unsafe fn FinishBlock(this: *mut Self, block: *const Block) {
        let a_1 = WasmLoadEliminationAnalyzer_Snapshot {
            alias_snapshot: <SnapshotTable<bool>>::turboshaft_Seal_94597(&raw mut (*this).non_aliasing_objects_.base),
            memory_snapshot: turboshaft_SnapshotTable_OpIndex_KeyData_219c9::turboshaft_Seal_6d017(
                &raw mut (*this).memory_.base.base,
            ),
        };
        __Cr_optional_15d95::<WasmLoadEliminationAnalyzer_Snapshot>::__Cr_op_assign_T_444_c0b3f(
            detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d::op_index_BlockIndex(
                &raw mut (*this).block_to_snapshot_mapping_.base,
                Block::index(block),
            ),
            a_1,
        );
    }

    /// Seals the current snapshot, but discards it. This is used when considering
    /// whether a loop should be revisited or not: we recompute the loop header's
    /// snapshots, and then revisit the loop if the snapshots contain
    /// modifications. If the snapshots are unchanged, we discard them and don't
    /// revisit the loop.
    pub unsafe fn SealAndDiscard(this: *mut Self) {
        <SnapshotTable<bool>>::turboshaft_Seal_94597(&raw mut (*this).non_aliasing_objects_.base);
        turboshaft_SnapshotTable_OpIndex_KeyData_219c9::turboshaft_Seal_6d017(&raw mut (*this).memory_.base.base);
    }

    pub unsafe fn StoreLoopSnapshotInForwardPredecessor(this: *mut Self, loop_header: *const Block) {
        let non_aliasing_snapshot =
            <SnapshotTable<bool>>::turboshaft_Seal_94597(&raw mut (*this).non_aliasing_objects_.base);
        let memory_snapshot =
            turboshaft_SnapshotTable_OpIndex_KeyData_219c9::turboshaft_Seal_6d017(&raw mut (*this).memory_.base.base);
        __Cr_optional_15d95::<WasmLoadEliminationAnalyzer_Snapshot>::__Cr_op_assign_T_444_c0b3f(
            detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d::op_index_BlockIndex(
                &raw mut (*this).block_to_snapshot_mapping_.base,
                Block::index(Block::NeighboringPredecessor(Block::LastPredecessor(loop_header))),
            ),
            WasmLoadEliminationAnalyzer_Snapshot { alias_snapshot: non_aliasing_snapshot, memory_snapshot },
        );
        <SnapshotTable<bool>>::StartNewSnapshot(
            &raw mut (*this).non_aliasing_objects_.base,
            non_aliasing_snapshot,
            &NoChangeCallback { _empty: 0 },
        );
        ChangeTrackingSnapshotTable_cc27::turboshaft_StartNewSnapshot_Snapshot_7af27(
            &raw mut (*this).memory_.base,
            memory_snapshot,
        );
    }

    /// Returns true if the loop's backedge already has snapshot data (meaning that
    /// it was already visited).
    pub unsafe fn BackedgeHasSnapshot(this: *const Self, loop_header: *const Block) -> bool {
        __Cr___optional_storage_base_Snapshot_ee4aa::__Cr_has_value_const_8f61d(
            detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d::op_index_BlockIndex_const(
                &raw const (*this).block_to_snapshot_mapping_.base,
                Block::index(Block::LastPredecessor(loop_header)),
            ) as *const __Cr___optional_storage_base_Snapshot_ee4aa,
        )
    }

    /// BeginBlock initializes the various SnapshotTables for {block}, and returns
    /// true if {block} is a loop that should be revisited.
    pub unsafe fn BeginBlock_0(this: *mut Self, block: *const Block) -> bool {
        // Collect the snapshots of all predecessors.
        ZoneVector::<SnapshotTable_Snapshot<bool>>::internal_clear_b4641(&raw mut (*this).predecessor_alias_snapshots_);
        internal_ZoneVector_Snapshot_67270::internal_clear_b4641(&raw mut (*this).predecessor_memory_snapshots_);
        let range_1 = Block::PredecessorsIterable(block);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let p = begin_1.op_deref();
                let mut pred_snapshots = *detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d::op_index_BlockIndex(
                    &raw mut (*this).block_to_snapshot_mapping_.base,
                    Block::index(p),
                );
                // When we visit the loop for the first time, the loop header hasn't
                // been visited yet, so we ignore it.
                if !__Cr___optional_storage_base_Snapshot_ee4aa::__Cr_has_value_const_8f61d(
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
                    &raw const (*__Cr_optional_15d95::<WasmLoadEliminationAnalyzer_Snapshot>::__Cr_op_arrow_35013(
                        &raw mut pred_snapshots,
                    ))
                    .alias_snapshot,
                );
                internal_ZoneVector_Snapshot_67270::internal_push_back_T_8c5cf(
                    &raw mut (*this).predecessor_memory_snapshots_,
                    &raw const (*__Cr_optional_15d95::<WasmLoadEliminationAnalyzer_Snapshot>::__Cr_op_arrow_35013(
                        &raw mut pred_snapshots,
                    ))
                    .memory_snapshot,
                );
            }
            PredecessorIterator::op_inc(&raw mut begin_1);
        }
        // Note that predecessors are in reverse order, which means that the backedge
        // is at offset 0.
        let mut loop_needs_revisit = false;
        // Start a new snapshot for this block by merging information from
        // predecessors.
        let merge_aliases = WasmLoadEliminationAnalyzer_BeginBlock_Lambda_672::<false> {
            loop_needs_revisit: &raw mut loop_needs_revisit,
        };
        <SnapshotTable<bool>>::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_00471(&raw mut (*this).non_aliasing_objects_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<bool>>(&raw mut (*this).predecessor_alias_snapshots_).to_Vector_const_Snapshot(), &raw const merge_aliases, &NoChangeCallback { _empty: 0 });
        // Merging for {memory_} means setting values to Invalid unless all
        // predecessors have the same value.
        // TODO(dmercadier): we could insert of Phis during the pass to merge existing
        // information. This is a bit hard, because we are currently in an analyzer
        // rather than a reducer. Still, we could "prepare" the insertion now and then
        // really insert them during the Reduce phase of the CopyingPhase.
        let merge_memory = WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691::<false> {
            loop_needs_revisit: &raw mut loop_needs_revisit,
        };
        ChangeTrackingSnapshotTable_cc27::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_bbd89(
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
        internal_ZoneVector_Snapshot_67270::internal_clear_b4641(&raw mut (*this).predecessor_memory_snapshots_);
        let range_1 = Block::PredecessorsIterable(block);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let p = begin_1.op_deref();
                let mut pred_snapshots = *detail_FixedSidetable_optional_Snapshot_BlockIndex_39e4d::op_index_BlockIndex(
                    &raw mut (*this).block_to_snapshot_mapping_.base,
                    Block::index(p),
                );
                // When we visit the loop for the first time, the loop header hasn't
                // been visited yet, so we ignore it.
                if !__Cr___optional_storage_base_Snapshot_ee4aa::__Cr_has_value_const_8f61d(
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
                    &raw const (*__Cr_optional_15d95::<WasmLoadEliminationAnalyzer_Snapshot>::__Cr_op_arrow_35013(
                        &raw mut pred_snapshots,
                    ))
                    .alias_snapshot,
                );
                internal_ZoneVector_Snapshot_67270::internal_push_back_T_8c5cf(
                    &raw mut (*this).predecessor_memory_snapshots_,
                    &raw const (*__Cr_optional_15d95::<WasmLoadEliminationAnalyzer_Snapshot>::__Cr_op_arrow_35013(
                        &raw mut pred_snapshots,
                    ))
                    .memory_snapshot,
                );
            }
            PredecessorIterator::op_inc(&raw mut begin_1);
        }
        // Note that predecessors are in reverse order, which means that the backedge
        // is at offset 0.
        let mut loop_needs_revisit = false;
        // Start a new snapshot for this block by merging information from
        // predecessors.
        let merge_aliases = WasmLoadEliminationAnalyzer_BeginBlock_Lambda_672::<true> {
            loop_needs_revisit: &raw mut loop_needs_revisit,
        };
        <SnapshotTable<bool>>::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_b851f(&raw mut (*this).non_aliasing_objects_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<bool>>(&raw mut (*this).predecessor_alias_snapshots_).to_Vector_const_Snapshot(), &raw const merge_aliases, &NoChangeCallback { _empty: 0 });
        // Merging for {memory_} means setting values to Invalid unless all
        // predecessors have the same value.
        // TODO(dmercadier): we could insert of Phis during the pass to merge existing
        // information. This is a bit hard, because we are currently in an analyzer
        // rather than a reducer. Still, we could "prepare" the insertion now and then
        // really insert them during the Reduce phase of the CopyingPhase.
        let merge_memory = WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691::<true> {
            loop_needs_revisit: &raw mut loop_needs_revisit,
        };
        ChangeTrackingSnapshotTable_cc27::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_d8db4(
            &raw mut (*this).memory_.base,
            base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, KeyData>>(
                &raw mut (*this).predecessor_memory_snapshots_,
            )
            .to_Vector_const_Snapshot(),
            &raw const merge_memory,
        );
        ZoneVector_pair_OpIndex_OpIndex::internal_clear_b4641(&raw mut (*this).phi_replacements_backups_);
        // Back up and clear all existing loop Phi replacements. Clearing is
        // necessary because loop Phis can depend on each other, and are
        // conceptually processed in parallel.
        let range_2 = Graph::OperationIndices((*this).graph_, block);
        let mut begin_2 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_2);
        let end_2 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_2);
        while begin_2.op_ne(end_2) {
            let op_idx = begin_2.op_deref();
            if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(
                Graph::Get((*this).graph_, op_idx),
            ) && (*FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, op_idx)).valid()
            {
                ZoneVector_pair_OpIndex_OpIndex::internal_push_back_T_687cb(
                    &raw mut (*this).phi_replacements_backups_,
                    &mut pair::<OpIndex, OpIndex>::__Cr_new_T_T_155_a811d(
                        op_idx,
                        *FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, op_idx),
                    ),
                );
                *FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, op_idx) =
                    OpIndex::Invalid();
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
            let phi_idx = __Cr_get_T_610_8d36b::<OpIndex, OpIndex>(&raw mut parts);
            let backup = __Cr_get_T_610_04e97::<OpIndex, OpIndex>(&raw mut parts);
            let phi = Operation::Cast::<PhiOp>(Graph::Get((*this).graph_, *phi_idx)) as *const PhiOp;
            let new_replacement = Self::MaybeReplacePhi(this, phi);
            *FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, *phi_idx) = new_replacement;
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
                let phi_idx = __Cr_get_T_610_8d36b::<OpIndex, OpIndex>(&raw mut parts_2);
                let backup = __Cr_get_T_610_04e97::<OpIndex, OpIndex>(&raw mut parts_2);
                *FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, *phi_idx) = *backup;
            }
        } else {
            // Otherwise, clear the {replacements_} (cf explanation above).
            for at_5 in rt::each(
                ZoneVector_pair_OpIndex_OpIndex::begin(&raw mut (*this).phi_replacements_backups_),
                ZoneVector_pair_OpIndex_OpIndex::end(&raw mut (*this).phi_replacements_backups_),
            ) {
                let mut parts_3 = *at_5;
                let phi_idx = __Cr_get_T_610_8d36b::<OpIndex, OpIndex>(&raw mut parts_3);
                *FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, *phi_idx) =
                    OpIndex::Invalid();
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
pub struct WasmLoadEliminationAnalyzer_BeginBlock_Lambda_672<const FOR_LOOP_REVISIT: bool> {
    /// The backedge doesn't think that {key} is no-alias, but the loop
    /// header previously thought it was --> need to revisit.
    pub loop_needs_revisit: *mut bool,
}

impl WasmLoadEliminationAnalyzer_BeginBlock_Lambda_672<false> {
    #[inline]
    pub unsafe fn turboshaft_call_SnapshotTableKey_bool_NoKeyData_Vector_const_bo_2ebd8(
        this: *const Self,
        key: SnapshotTableKey<bool, NoKeyData>,
        predecessors: base_Vector_d161b<bool>,
    ) -> bool {
        all_of_Vector_const_bool(predecessors)
    }
}

impl WasmLoadEliminationAnalyzer_BeginBlock_Lambda_672<true> {
    #[inline]
    pub unsafe fn turboshaft_call_SnapshotTableKey_bool_NoKeyData_Vector_const_bo_f2069(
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
pub struct WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691<const FOR_LOOP_REVISIT: bool> {
    /// {key} had a value in the loop header, but the backedge and the forward
    /// edge don't agree on its value, which means that the loop invalidated
    /// some memory data, and thus needs to be revisited.
    pub loop_needs_revisit: *mut bool,
}

impl WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691<true> {
    #[inline]
    pub unsafe fn turboshaft_call_SnapshotTableKey_OpIndex_KeyData_Vector_const_O_bacdc(
        this: *const Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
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

impl WasmLoadEliminationAnalyzer_BeginBlock_Lambda_691<false> {
    #[inline]
    pub unsafe fn turboshaft_call_SnapshotTableKey_OpIndex_KeyData_Vector_const_O_313e6(
        this: *const Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
        predecessors: base_Vector_d161b<OpIndex>,
    ) -> OpIndex {
        if all_equal_Vector_const_OpIndex(predecessors) { *predecessors.op_index(0) } else { OpIndex::Invalid() }
    }
}

// WLE is short for Wasm Load Elimination.
// We need the namespace because we reuse class names below that also exist
// in the LateLoadEliminationReducer, and in the same namespace that'd be
// an ODR violation, i.e. Undefined Behavior.
// TODO(jkummerow): Refactor the two Load Elimination implementations to
// reuse commonalities.

/// We model array length and string canonicalization as fields at negative
/// indices.
pub const kArrayLengthFieldIndex: i32 = -1;

pub const kStringPrepareForGetCodeunitIndex: i32 = -2;

pub const kStringAsWtf16Index: i32 = -3;

pub const kAnyConvertExternIndex: i32 = -4;

pub const kAssertNotNullIndex: i32 = -5;

pub const kGetDescIndex: i32 = -6;

/// All "load-like" special cases use the same fake size and type. The specific
/// values we use don't matter; for accurate alias analysis, the type should
/// be "unrelated" to any struct type.
pub const kLoadLikeType: ModuleTypeIndex = ModuleTypeIndex { base: TypeIndex { index: 1000001 } };

/// Chosen by fair dice roll.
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
    /// Pointers to the previous and the next Keys at the same base.
    pub prev_same_base: *mut turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
    pub next_same_base: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
    /// Pointers to either the next/previous Keys at the same offset.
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
    /// List of every value at this base that has an offset rather than an index.
    pub with_offsets: DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>,
}

impl BaseData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            with_offsets:
                DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::base_new_8aee1(
                ),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::ctor(
            &raw mut (*this).with_offsets,
            &raw mut (*p1).with_offsets,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryContentTable {
    pub base: ChangeTrackingSnapshotTable_cc27,
    pub non_aliasing_objects_: *mut SparseOpIndexSnapshotTable<bool>,
    pub replacements_: *mut FixedOpIndexSidetable<OpIndex>,
    pub data_: *mut PipelineData,
    pub graph_: *mut Graph,
    pub module_: *const WasmModule,
    // TODO(dmercadier): consider using a faster datastructure than
    // ZoneUnorderedMap for {all_keys_}, {base_keys_} and {offset_keys_}.
    /// A map containing all of the keys, for fast lookup of a specific
    /// MemoryAddress.
    pub all_keys_: ZoneUnorderedMap_4b2b,
    /// Map from base OpIndex to keys associated with this base.
    pub base_keys_: ZoneUnorderedMap_OpIndex_BaseData,
    /// Map from offsets to keys associated with this offset.
    pub offset_keys_: ZoneUnorderedMap_i32_a6c2,
}

impl WasmMemoryContentTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneUnorderedMap_i32_a6c2::internal_dtor_01029(&raw mut (*this).offset_keys_);
        ZoneUnorderedMap_OpIndex_BaseData::internal_dtor_01029(&raw mut (*this).base_keys_);
        ZoneUnorderedMap_4b2b::internal_dtor_01029(&raw mut (*this).all_keys_);
        ChangeTrackingSnapshotTable_cc27::dtor::<8, 8>(this as *mut ChangeTrackingSnapshotTable_cc27);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        data: *mut PipelineData,
        zone: *mut Zone,
        non_aliasing_objects: *mut SparseOpIndexSnapshotTable<bool>,
        replacements: *mut FixedOpIndexSidetable<OpIndex>,
        graph: *mut Graph,
    ) {
        ChangeTrackingSnapshotTable_cc27::ctor(this as *mut ChangeTrackingSnapshotTable_cc27, zone);
        (*this).non_aliasing_objects_ = non_aliasing_objects;
        (*this).replacements_ = replacements;
        (*this).data_ = data;
        (*this).graph_ = graph;
        (*this).module_ = PipelineData::wasm_module((*this).data_);
        ZoneUnorderedMap_4b2b::ctor_Zone_ptr(&raw mut (*this).all_keys_, zone, 0);
        ZoneUnorderedMap_OpIndex_BaseData::ctor_Zone_ptr(&raw mut (*this).base_keys_, zone, 0);
        ZoneUnorderedMap_i32_a6c2::ctor_Zone_ptr(&raw mut (*this).offset_keys_, zone, 0);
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
        if SparseOpIndexSnapshotTable::<bool>::turboshaft_Get_OpIndex_const_c69bd((*this).non_aliasing_objects_, base) {
            // Since {base} is non-aliasing, it's enough to just iterate the values at
            // this base.
            let base_keys = unordered_map_OpIndex_BaseData_1ecf::__Cr_find_OpIndex_ref_a1faf(
                &raw mut (*this).base_keys_.base,
                &raw const base,
            );
            if __Cr_op_eq_T_T_95895::<OpIndex, BaseData>(
                base_keys,
                unordered_map_OpIndex_BaseData_1ecf::end(&raw mut (*this).base_keys_.base),
            ) {
                return;
            }
            let mut it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::begin(
                &raw const (*base_keys.op_arrow()).second.with_offsets,
            );
            while !DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::base_op_eq_end_iterator_cdbd8(&raw mut it, DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::end(&raw const (*base_keys.op_arrow()).second.with_offsets)) {
                let mut key = DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::op_deref(&raw mut it);
                if offset == (*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut key)).mem.offset {
                    it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::base_RemoveAt_iterator_ref_77f37(&raw mut (*base_keys.op_arrow()).second.with_offsets, &raw mut it);
                    ChangeTrackingSnapshotTable_cc27::turboshaft_Set_SnapshotTableKey_OpIndex_KeyData_OpIndex_99638(this as *mut ChangeTrackingSnapshotTable_cc27, key, OpIndex::Invalid());
                } else {
                    DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::base_op_inc_b2a6e(&raw mut it);
                }
            }
            return;
        }
        let offset_keys =
            unordered_map_i32_a4c7::__Cr_find_i32_ref_c280b(&raw mut (*this).offset_keys_.base, &raw const offset);
        if __Cr_op_eq_T_T_95895::<
            i32,
            DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, OffsetListTraits>,
        >(offset_keys, unordered_map_i32_a4c7::end(&raw mut (*this).offset_keys_.base))
        {
            return;
        }
        let mut it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, OffsetListTraits>::begin(
            &raw const (*offset_keys.op_arrow()).second,
        );
        while !DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, OffsetListTraits>::base_op_eq_end_iterator_ab6e2(&raw mut it, DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, OffsetListTraits>::end(&raw const (*offset_keys.op_arrow()).second)) {
            let mut key = DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, OffsetListTraits>::op_deref(&raw mut it);
            let other_base = (*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut key)).mem.base;
            // If {other_base} is guaranteed non-aliasing, it cannot alias with
            // {base}.
            if SparseOpIndexSnapshotTable::<bool>::turboshaft_Get_OpIndex_const_c69bd((*this).non_aliasing_objects_, other_base) {
                DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, OffsetListTraits>::base_op_inc_4b671(&raw mut it);
                continue;
            }
            if Self::TypesUnrelated(this, type_index, (*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut key)).mem.type_index) {
                DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, OffsetListTraits>::base_op_inc_4b671(&raw mut it);
                continue;
            }
            it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, OffsetListTraits>::base_RemoveAt_iterator_ref_cbad5(&raw mut (*offset_keys.op_arrow()).second, &raw mut it);
            ChangeTrackingSnapshotTable_cc27::turboshaft_Set_SnapshotTableKey_OpIndex_KeyData_OpIndex_99638(this as *mut ChangeTrackingSnapshotTable_cc27, key, OpIndex::Invalid());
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
        while !__Cr_op_eq_T_T_95895::<OpIndex, BaseData>(begin_1, end_1) {
            'next: {
                let base_keys = begin_1.op_deref();
                let base = (*base_keys).first;
                if SparseOpIndexSnapshotTable::<bool>::turboshaft_Get_OpIndex_const_c69bd(
                    (*this).non_aliasing_objects_,
                    base,
                ) {
                    break 'next;
                }
                let mut it =
                    DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::begin(
                        &raw const (*base_keys).second.with_offsets,
                    );
                while !DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::base_op_eq_end_iterator_cdbd8(&raw mut it, DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::end(&raw const (*base_keys).second.with_offsets)) {
                    let mut key = DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::op_deref(&raw mut it);
                    if (*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut key)).mem.mutability == false {
                        DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::base_op_inc_b2a6e(&raw mut it);
                        continue;
                    }
                    // It's important to remove with RemoveAt before Setting the key to
                    // invalid, otherwise OnKeyChange will remove {key} from {base_keys},
                    // which will invalidate {it}.
                    it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::base_RemoveAt_iterator_ref_77f37(&raw mut (*base_keys).second.with_offsets, &raw mut it);
                    ChangeTrackingSnapshotTable_cc27::turboshaft_Set_SnapshotTableKey_OpIndex_KeyData_OpIndex_99638(this as *mut ChangeTrackingSnapshotTable_cc27, key, OpIndex::Invalid());
                }
            }
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_63f1>>::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn InvalidateMutableSharedBase(this: *mut Self) {
        let mut begin_1 = unordered_map_OpIndex_BaseData_1ecf::begin(&raw mut (*this).base_keys_.base);
        let end_1 = unordered_map_OpIndex_BaseData_1ecf::end(&raw mut (*this).base_keys_.base);
        while !__Cr_op_eq_T_T_95895::<OpIndex, BaseData>(begin_1, end_1) {
            let base_keys = begin_1.op_deref();
            let mut it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::begin(
                &raw const (*base_keys).second.with_offsets,
            );
            while !DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::base_op_eq_end_iterator_cdbd8(&raw mut it, DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::end(&raw const (*base_keys).second.with_offsets)) {
                let mut key = DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::op_deref(&raw mut it);
                // As long as we do not have indirect strings in shared space,
                // shared string shape cannot change and it is safe to keep
                // kStringPrepareForGetCodeunitIndex (which is the only mutable
                // loadlike type).
                if !(*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut key)).mem.mutability || (*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut key)).mem.type_index.op_eq(kLoadLikeType) || !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*WasmModule::type_((*this).module_, (*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut key)).mem.type_index)).is_shared) {
                    DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::base_op_inc_b2a6e(&raw mut it);
                    continue;
                }
                // It's important to remove with RemoveAt before Setting the key to
                // invalid, otherwise OnKeyChange will remove {key} from {base_keys},
                // which will invalidate {it}.
                it = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::base_RemoveAt_iterator_ref_77f37(&raw mut (*base_keys).second.with_offsets, &raw mut it);
                ChangeTrackingSnapshotTable_cc27::turboshaft_Set_SnapshotTableKey_OpIndex_KeyData_OpIndex_99638(this as *mut ChangeTrackingSnapshotTable_cc27, key, OpIndex::Invalid());
            }
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_63f1>>::op_inc(&raw mut begin_1);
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
        let size = StructType::field((*get).type_, (*get).field_index as u32).base.value_kind_size();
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
        let size = StructType::field((*set).type_, (*set).field_index as u32).base.value_kind_size();
        let mutability = StructTypeBase::mutability((*set).type_ as *const StructTypeBase, (*set).field_index as u32);
        let mem = WasmMemoryAddress {
            base: Self::ResolveBase(this, StructSetOp::object(set).base),
            offset,
            type_index: (*set).type_index,
            size,
            mutability: !mutability,
        };
        !__Cr_op_eq_T_T_95895::<WasmMemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6>(
            unordered_map_58b8::find_WasmMemoryAddress_ref(&raw mut (*this).all_keys_.base, &raw const mem),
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
        let key = unordered_map_58b8::find_WasmMemoryAddress_ref(&raw mut (*this).all_keys_.base, &raw const mem);
        if __Cr_op_eq_T_T_95895::<WasmMemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6>(
            key,
            unordered_map_58b8::end(&raw mut (*this).all_keys_.base),
        ) {
            return OpIndex::Invalid();
        }
        *turboshaft_SnapshotTable_OpIndex_KeyData_219c9::turboshaft_Get_T_const_6e83d(
            this as *const turboshaft_SnapshotTable_OpIndex_KeyData_219c9,
            (*key.op_arrow()).second,
        )
    }

    #[inline]
    pub unsafe fn Insert(this: *mut Self, set: *const StructSetOp) {
        let base = Self::ResolveBase(this, StructSetOp::object(set).base);
        let offset = WasmStruct::FieldOffset((*set).type_, (*set).field_index);
        let size = StructType::field((*set).type_, (*set).field_index as u32).base.value_kind_size();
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
        let size = StructType::field((*get).type_, (*get).field_index as u32).base.value_kind_size();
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
        let existing_key =
            unordered_map_58b8::find_WasmMemoryAddress_ref(&raw mut (*this).all_keys_.base, &raw const mem);
        if !__Cr_op_eq_T_T_95895::<WasmMemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6>(
            existing_key,
            unordered_map_58b8::end(&raw mut (*this).all_keys_.base),
        ) {
            if mutability {
                ChangeTrackingSnapshotTable_cc27::turboshaft_Set_SnapshotTableKey_OpIndex_KeyData_OpIndex_99638(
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
        let key = ChangeTrackingSnapshotTable_cc27::turboshaft_NewKey_KeyData_OpIndex_5ca9f(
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
        unordered_map_58b8::insert_pair_df50_ref(
            &raw mut (*this).all_keys_.base,
            &mut pair::<WasmMemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6>::__Cr_new_T_T_155_a811d(
                mem, key,
            ),
        );
        if mutability {
            ChangeTrackingSnapshotTable_cc27::turboshaft_Set_SnapshotTableKey_OpIndex_KeyData_OpIndex_99638(
                this as *mut ChangeTrackingSnapshotTable_cc27,
                key,
                value,
            );
        } else {
            // Call `SetNoNotify` to avoid calls to `OnNewKey` and `OnValueChanged`.
            ChangeTrackingSnapshotTable_cc27::SetNoNotify(this as *mut ChangeTrackingSnapshotTable_cc27, key, value);
        }
    }

    #[inline]
    pub unsafe fn ResolveBase(this: *mut Self, mut base: OpIndex) -> OpIndex {
        loop {
            if (*FixedOpIndexSidetable::<OpIndex>::op_index((*this).replacements_, base)).op_ne(OpIndex::Invalid()) {
                base = *FixedOpIndexSidetable::<OpIndex>::op_index((*this).replacements_, base);
                continue;
            }
            let op = Graph::Get((*this).graph_, base);
            let check = Operation::turboshaft_TryCast_1029_2b969::<
                AssertNotNullOp,
                { OperationT::<AssertNotNullOp>::turboshaft_opcode_29378 },
            >(op);
            if !check.is_null() {
                base = AssertNotNullOp::object(check).base;
                continue;
            }
            let cast = Operation::turboshaft_TryCast_1029_2b969::<
                WasmTypeCastOp,
                { OperationT::<WasmTypeCastOp>::turboshaft_opcode_ffc30 },
            >(op);
            if !cast.is_null() {
                base = WasmTypeCastOp::object(cast).base;
                continue;
            }
            let annot = Operation::turboshaft_TryCast_1029_2b969::<
                WasmTypeAnnotationOp,
                { OperationT::<WasmTypeAnnotationOp>::turboshaft_opcode_5a80a },
            >(op);
            if !annot.is_null() {
                base = WasmTypeAnnotationOp::value(annot).base;
                continue;
            }
            // Terminate if nothing happened.
            break;
        }
        base
    }

    #[inline]
    pub unsafe fn AddKeyInBaseOffsetMaps(this: *mut Self, mut key: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6) {
        // Inserting in {base_keys_}.
        let base = (*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut key)).mem.base;
        let base_keys = unordered_map_OpIndex_BaseData_1ecf::__Cr_find_OpIndex_ref_a1faf(
            &raw mut (*this).base_keys_.base,
            &raw const base,
        );
        if !__Cr_op_eq_T_T_95895::<OpIndex, BaseData>(
            base_keys,
            unordered_map_OpIndex_BaseData_1ecf::end(&raw mut (*this).base_keys_.base),
        ) {
            DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::base_PushFront_SnapshotTableKey_OpIndex_KeyData_9ad45(&raw mut (*base_keys.op_arrow()).second.with_offsets, key);
        } else {
            let mut data = BaseData::new();
            DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::base_PushFront_SnapshotTableKey_OpIndex_KeyData_9ad45(&raw mut data.with_offsets, key);
            {
                rt::local!(t_1, pair<OpIndex, BaseData>);
                pair::<OpIndex, BaseData>::ctor_OpIndex_ref_BaseData_0(t_1, base, &raw mut data);
                unordered_map_OpIndex_BaseData_1ecf::insert_pair_const_OpIndex_BaseData_ref(
                    &raw mut (*this).base_keys_.base,
                    t_1,
                );
            }
        }
        // Inserting in {offset_keys_}.
        let offset = (*turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::data(&raw mut key)).mem.offset;
        let offset_keys =
            unordered_map_i32_a4c7::__Cr_find_i32_ref_c280b(&raw mut (*this).offset_keys_.base, &raw const offset);
        if !__Cr_op_eq_T_T_95895::<
            i32,
            DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, OffsetListTraits>,
        >(offset_keys, unordered_map_i32_a4c7::end(&raw mut (*this).offset_keys_.base))
        {
            DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, OffsetListTraits>::base_PushFront_SnapshotTableKey_OpIndex_KeyData_cc7e8(&raw mut (*offset_keys.op_arrow()).second, key);
        } else {
            let mut list = DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, OffsetListTraits>::base_new_8aee1();
            DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, OffsetListTraits>::base_PushFront_SnapshotTableKey_OpIndex_KeyData_cc7e8(&raw mut list, key);
            {
                rt::local!(t_2, pair_const_i32_71f1);
                pair_const_i32_71f1::ctor_i32_ref_a5b8(t_2, offset, &raw mut list);
                unordered_map_i32_a4c7::insert_pair_const_i32_71f1_ref(&raw mut (*this).offset_keys_.base, t_2);
            }
        }
    }

    #[inline]
    pub unsafe fn RemoveKeyFromBaseOffsetMaps(this: *mut Self, key: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6) {
        // Removing from {base_keys_}.
        DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, BaseListTraits>::base_Remove_SnapshotTableKey_OpIndex_KeyData_48d0b(key);
        DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, OffsetListTraits>::base_Remove_SnapshotTableKey_OpIndex_KeyData_894e8(key);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationAnalyzer {
    pub graph_: *mut Graph,
    pub phase_zone_: *mut Zone,
    pub replacements_: FixedOpIndexSidetable<OpIndex>,
    pub non_aliasing_objects_: SparseOpIndexSnapshotTable<bool>,
    pub memory_: WasmMemoryContentTable,
    pub block_to_snapshot_mapping_: FixedBlockSidetable<__Cr_optional_15d95<WasmLoadEliminationAnalyzer_Snapshot>>,
    /// {predecessor_alias_napshots_}, {predecessor_maps_snapshots_} and
    /// {predecessor_memory_snapshots_} are used as temporary vectors when starting
    /// to process a block. We store them as members to avoid reallocation.
    pub predecessor_alias_snapshots_: ZoneVector<SnapshotTable_Snapshot<bool>>,
    pub predecessor_memory_snapshots_: internal_ZoneVector_Snapshot_67270,
    /// When figuring out whether a Phi change should cause a loop revisit, we
    /// need to temporarily store all loop Phis' previous replacements. This
    /// ZoneVector thus stores pairs of {phi index, previous phi replacement}.
    pub phi_replacements_backups_: ZoneVector_pair_OpIndex_OpIndex,
}

impl WasmLoadEliminationAnalyzer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmMemoryContentTable::dtor(&raw mut (*this).memory_);
        SparseOpIndexSnapshotTable::<bool>::turboshaft_dtor_bebe3(&raw mut (*this).non_aliasing_objects_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut PipelineData, graph: *mut Graph, phase_zone: *mut Zone) {
        (*this).graph_ = graph;
        (*this).phase_zone_ = phase_zone;
        (*this).replacements_ = FixedOpIndexSidetable::<OpIndex>::turboshaft_new_usize_Zone_ptr_Graph_ptr_28f35(
            Graph::op_id_count(graph) as usize,
            phase_zone,
            graph,
        );
        SparseOpIndexSnapshotTable::<bool>::turboshaft_ctor_Zone_ptr_671d6(
            &raw mut (*this).non_aliasing_objects_,
            phase_zone,
        );
        WasmMemoryContentTable::ctor(
            &raw mut (*this).memory_,
            data,
            phase_zone,
            &raw mut (*this).non_aliasing_objects_,
            &raw mut (*this).replacements_,
            (*this).graph_,
        );
        (*this).block_to_snapshot_mapping_ = FixedBlockSidetable::<
            __Cr_optional_15d95<WasmLoadEliminationAnalyzer_Snapshot>,
        >::turboshaft_new_usize_Zone_ptr_b5543(
            Graph::block_count(graph) as usize, phase_zone
        );
        (*this).predecessor_alias_snapshots_ = ZoneVector::<SnapshotTable_Snapshot<bool>>::new(phase_zone);
        (*this).predecessor_memory_snapshots_ = internal_ZoneVector_Snapshot_67270::new(phase_zone);
        (*this).phi_replacements_backups_ = ZoneVector_pair_OpIndex_OpIndex::new(phase_zone);
    }

    #[inline]
    pub unsafe fn Replacement(this: *mut Self, index: OpIndex) -> OpIndex {
        *FixedOpIndexSidetable::<OpIndex>::op_index(&raw mut (*this).replacements_, index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationAnalyzer_Snapshot {
    pub alias_snapshot: SnapshotTable_Snapshot<bool>,
    pub memory_snapshot: SnapshotTable_Snapshot<OpIndex, KeyData>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationReducer<Next> {
    pub base: Next,
    pub analyzer_: WasmLoadEliminationAnalyzer,
}

impl WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe> {
    #[inline]
    pub unsafe fn turboshaft_ctor_35b3b(this: *mut Self) {
        WasmGCTypedOptimizationReducer_50fe::ctor(this as *mut WasmGCTypedOptimizationReducer_50fe);
        WasmLoadEliminationAnalyzer::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_a13d::data(Self::Asm::<Assembler_GraphVisitor_a13d>(this)),
            Assembler_GraphVisitor_a13d::modifiable_input_graph(Self::Asm::<Assembler_GraphVisitor_a13d>(this)),
            Assembler_GraphVisitor_a13d::phase_zone(Self::Asm::<Assembler_GraphVisitor_a13d>(this)),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_0b799(this: *mut Self) {
        WasmLoadEliminationAnalyzer::dtor(&raw mut (*this).analyzer_);
        WasmGCTypedOptimizationReducer_50fe::dtor(this as *mut WasmGCTypedOptimizationReducer_50fe);
    }

    #[inline]
    pub unsafe fn turboshaft_Analyze_2868d(this: *mut Self) {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            WasmLoadEliminationAnalyzer::Run(&raw mut (*this).analyzer_);
        }
        WasmGCTypedOptimizationReducer_50fe::Analyze(this as *mut WasmGCTypedOptimizationReducer_50fe);
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphArrayLength_OpIndex_ArrayLengthOp_ref_21656(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayLengthOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_95d2a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_a13d>(this)).base_GraphVisitor_2eb8, ig_replacement_index, -1);
                return replacement;
            }
        }
        WasmGCTypedOptimizationReducer_50fe::ReduceInputGraphArrayLength(
            this as *mut WasmGCTypedOptimizationReducer_50fe,
            V::<WordWithBits<32>>::new_OpIndex(ig_index),
            op,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphStringAsWtf16_OpIndex_StringAsWtf16Op_ref_dd0ed(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringAsWtf16Op,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_95d2a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_a13d>(this)).base_GraphVisitor_2eb8, ig_replacement_index, -1);
                return replacement;
            }
        }
        UniformReducerAdapter_5133::turboshaft_ReduceInputGraphStringAsWtf16_OpIndex_StringAsWtf16Op_ref_79090(
            this as *mut UniformReducerAdapter_5133,
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphStringPrepareForGetCodeUnit_OpIndex_StringPrepareForGetCodeUnitOp_ref_5136b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_95d2a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_a13d>(this)).base_GraphVisitor_2eb8, ig_replacement_index, -1);
                return replacement;
            }
        }
        UniformReducerAdapter_5133::turboshaft_ReduceInputGraphStringPrepareForGetCodeUnit_OpIndex_StringPrepareForGetCodeUnitOp_ref_ca2b9(this as *mut UniformReducerAdapter_5133, ig_index, op)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphAnyConvertExtern_OpIndex_AnyConvertExternOp_ref_69ee6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AnyConvertExternOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_95d2a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_a13d>(this)).base_GraphVisitor_2eb8, ig_replacement_index, -1);
                return replacement;
            }
        }
        WasmGCTypedOptimizationReducer_50fe::ReduceInputGraphAnyConvertExtern(
            this as *mut WasmGCTypedOptimizationReducer_50fe,
            V::<Object>::new_OpIndex(ig_index),
            op,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphStructGet_OpIndex_StructGetOp_ref_51e55(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructGetOp,
    ) -> OpIndex {
        // Atomic loads are never eliminated (not even on unshared objects).
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() && !StructGetOp::is_atomic(op) {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                let replacement = GraphVisitor::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_95d2a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_a13d>(this)).base_GraphVisitor_2eb8, ig_replacement_index, -1);
                return replacement;
            }
        }
        WasmGCTypedOptimizationReducer_50fe::ReduceInputGraphStructGet(
            this as *mut WasmGCTypedOptimizationReducer_50fe,
            V::<Any>::new_OpIndex(ig_index),
            op,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphStructSet_OpIndex_StructSetOp_ref_d23e8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructSetOp,
    ) -> OpIndex {
        if (*v8_flags.p()).turboshaft_wasm_load_elimination.to_bool() {
            let ig_replacement_index = WasmLoadEliminationAnalyzer::Replacement(&raw mut (*this).analyzer_, ig_index);
            if ig_replacement_index.valid() {
                // For struct.set, "replace with itself" is a sentinel for
                // "unreachable", and those are the only replacements we schedule for
                // this operation.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_9dfd>>::turboshaft_Unreachable_d6d21(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_a13d>(this))
                        .base_GraphVisitor_2eb8
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            }
        }
        WasmGCTypedOptimizationReducer_50fe::ReduceInputGraphStructSet(
            this as *mut WasmGCTypedOptimizationReducer_50fe,
            V::<None_>::new_OpIndex(ig_index),
            op,
        )
        .base
    }
}

impl<Next: Copy> WasmLoadEliminationReducer<Next> {
    #[inline]
    pub unsafe fn Asm<T: Copy>(this: *mut Self) -> *mut T { (this as *mut u8).sub(32) as *mut T }
}
