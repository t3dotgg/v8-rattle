// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-inference-analysis.h

use crate::lib::__algorithm::reverse::__Cr_reverse_T_T_54_e3b37;
use crate::lib::__functional::function::{__Cr_function_8eaa9, __Cr_function_fn_99a6c};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_SnapshotTableKey_Type_NoKeyData};
use crate::lib::__vector::vector::vector_pair_OpIndex_Type;
use crate::lib::string::basic_string;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::{base_VectorOf_T_256_de741, base_Vector_d161b};
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OpIndexIterator, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, OpIndex, V, Word};
use crate::src::compiler::turboshaft::operations::{
    BranchOp, CheckTurboshaftTypeOfOp, ComparisonOp, ConstantOp, FloatBinopOp, GotoOp, Operation, OperationT,
    OverflowCheckedBinopOp, PhiOp, ProjectionOp, WordBinopOp, opcode,
};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, op_eq_MaybeRegisterRepresentation};
use crate::src::compiler::turboshaft::sidetable::{
    GrowingBlockSidetable, GrowingBlockSidetable_optional_Snapshot, GrowingOpIndexSidetable,
    GrowingSidetable_optional_Snapshot_BlockIndex,
};
use crate::src::compiler::turboshaft::snapshot_table::{
    NoChangeCallback, NoKeyData, SnapshotTable, SnapshotTableKey, SnapshotTable_Snapshot,
};
use crate::src::compiler::turboshaft::typer::{Typer, Typer_BranchRefinements, WordOperationTyper};
use crate::src::compiler::turboshaft::types::{FloatType, TupleType, Type, kMinusZero, kNaN, type_kind};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

/// This analysis infers types for all operations. It does so by running a
/// fixpoint analysis on the input graph in order to properly type PhiOps. The
/// analysis visits blocks in order and computes operation types using
/// Turboshaft's Typer. For Goto operations, the analysis checks if this is a
/// back edge (the Goto's target is a loop block with an index less than the
/// index of the current block). If this is the case, the analysis revisits the
/// loop block (this is when ProcessBlock<true> is called). During this revisit,
/// two things are different to the normal processing of a block:
///
/// 1.) PhiOps are handled specially, which means applying proper
/// widening/narrowing mechanics to accelerate termination while still computing
/// somewhat precise types for Phis. 2.) If the type of any of the loop's Phis
/// grows, we reset the index of unprocessed blocks to the block after the loop
/// header, such that the entire loop body is revisited with the new type
/// information.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceAnalysis {
    pub graph_: *const Graph,
    pub types_: GrowingOpIndexSidetable<Type>,
    pub table_: SnapshotTable<Type>,
    pub current_block_: *const Block,
    pub op_to_key_mapping_: GrowingOpIndexSidetable<optional_SnapshotTableKey_Type_NoKeyData>,
    pub block_to_snapshot_mapping_: GrowingBlockSidetable_optional_Snapshot,
    /// {predecessors_} is used during merging, but we use an instance variable for
    /// it, in order to save memory and not reallocate it for each merge.
    pub predecessors_: ZoneVector<SnapshotTable_Snapshot<Type>>,
    pub graph_zone_: *mut Zone,
}

impl TypeInferenceAnalysis {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <SnapshotTable<Type>>::dtor::<16, 16>(&raw mut (*this).table_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *const Graph, phase_zone: *mut Zone) {
        (*this).graph_ = graph;
        (*this).types_ = {
            rt::local!(t_1, Type);
            GrowingOpIndexSidetable::<Type>::new_usize(
                Graph::op_id_count(graph) as usize,
                {
                    Type::ctor(t_1);
                    t_1
                },
                Graph::graph_zone(graph),
                graph,
            )
        };
        <SnapshotTable<Type>>::ctor(&raw mut (*this).table_, phase_zone);
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).op_to_key_mapping_ =
            GrowingOpIndexSidetable::<optional_SnapshotTableKey_Type_NoKeyData>::new(phase_zone, graph);
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable_optional_Snapshot::new_usize(
            Graph::block_count(graph) as usize,
            __Cr_optional_15d95::<SnapshotTable_Snapshot<Type>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            phase_zone,
        );
        (*this).predecessors_ = ZoneVector::<SnapshotTable_Snapshot<Type>>::new(phase_zone);
        (*this).graph_zone_ = Graph::graph_zone(graph);
    }

    #[inline]
    pub unsafe fn Run(
        ret: *mut GrowingOpIndexSidetable<Type>,
        this: *mut Self,
        block_refinements: *mut GrowingBlockSidetable<vector_pair_OpIndex_Type>,
    ) {
        let mut unprocessed_index: u32 = 0;
        while unprocessed_index < Graph::block_count((*this).graph_) {
            let block_index = BlockIndex::new_u32(unprocessed_index);
            unprocessed_index = unprocessed_index.wrapping_add(1);
            let block = Graph::Get_BlockIndex_const((*this).graph_, block_index);
            Self::ProcessBlock_0(this, block, &raw mut unprocessed_index);
        }
        GrowingOpIndexSidetable::<Type>::ctor(ret, &raw mut (*this).types_);
    }

    #[inline]
    pub unsafe fn ProcessBlock_0(this: *mut Self, block: *const Block, unprocessed_index: *mut u32) {
        // Seal the current block first.
        if !<SnapshotTable<Type>>::IsSealed(&raw mut (*this).table_) {
            // If we process a new block while the previous one is still unsealed, we
            // finalize it.
            let a_1 = <SnapshotTable<Type>>::turboshaft_Seal_94597(&raw mut (*this).table_);
            __Cr_optional_15d95::<SnapshotTable_Snapshot<Type>>::__Cr_op_assign_T_444_1bbeb(
                GrowingSidetable_optional_Snapshot_BlockIndex::detail_op_index_BlockIndex_8a14b(
                    &raw mut (*this).block_to_snapshot_mapping_.base,
                    Block::index((*this).current_block_),
                ),
                a_1,
            );
            (*this).current_block_ = std::ptr::null::<Block>();
        }
        // Collect the snapshots of all predecessors.
        ZoneVector::<SnapshotTable_Snapshot<Type>>::internal_clear_b4641(&raw mut (*this).predecessors_);
        let range_1 = Block::PredecessorsIterable(block);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let pred = begin_1.op_deref();
            let mut pred_snapshot = *GrowingSidetable_optional_Snapshot_BlockIndex::detail_op_index_BlockIndex_8a14b(
                &raw mut (*this).block_to_snapshot_mapping_.base,
                Block::index(pred),
            );
            if pred_snapshot.base.base.base.base.base.__Cr_has_value_const_bef97() {
                ZoneVector::<SnapshotTable_Snapshot<Type>>::internal_push_back_T_8c5cf(
                    &raw mut (*this).predecessors_,
                    __Cr_optional_15d95::<SnapshotTable_Snapshot<Type>>::__Cr_value_f7c19(&raw mut pred_snapshot),
                );
            } else {
                // The only case where we might not have a snapshot for the
                // predecessor is when we visit a loop header for the first time.
            }
            PredecessorIterator::op_inc(&raw mut begin_1);
        }
        __Cr_reverse_T_T_54_e3b37::<SnapshotTable_Snapshot<Type>>(
            ZoneVector::<SnapshotTable_Snapshot<Type>>::begin(&raw mut (*this).predecessors_),
            ZoneVector::<SnapshotTable_Snapshot<Type>>::end(&raw mut (*this).predecessors_),
        );
        // Start a new snapshot for this block by merging information from
        // predecessors.
        let MergeTypes = TypeInferenceAnalysis_ProcessBlock_Lambda::<false> { this_: this };
        <SnapshotTable<Type>>::StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_NoChangeCallba::<false>(
            &raw mut (*this).table_,
            base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<Type>>(&raw mut (*this).predecessors_)
                .to_Vector_const_Snapshot(),
            &raw const MergeTypes,
            &NoChangeCallback { _empty: 0 },
        );
        // Check if the predecessor is a branch that allows us to refine a few
        // types.
        if Block::PredecessorCount(block) == 1 {
            let predecessor = Block::LastPredecessor(block);
            let terminator = Block::turboshaft_LastOperation_Graph_ref_const_7c866(predecessor, (*this).graph_);
            let branch = Operation::turboshaft_TryCast_const_1024_c504d::<
                BranchOp,
                { OperationT::<BranchOp>::turboshaft_opcode_5cf51 },
            >(terminator);
            if !branch.is_null() {
                Self::RefineTypesAfterBranch(this, branch, block, (*branch).if_true as *const Block == block);
            }
        }
        (*this).current_block_ = block;
        let op_range = Graph::OperationIndices((*this).graph_, block);
        let mut it = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const op_range);
        while it.op_ne(iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const op_range)) {
            let index = it.op_deref();
            let op = Graph::Get_const((*this).graph_, index);
            match (*op).opcode {
                opcode::kBranch
                | opcode::kDeoptimize
                | opcode::kDeoptimizeIf
                | opcode::kFrameState
                | opcode::kReturn
                | opcode::kStore
                | opcode::kRetain
                | opcode::kUnreachable
                | opcode::kSwitch
                | opcode::kMakeTuple
                | opcode::kMajorGCForCompilerTesting
                | opcode::kStaticAssert
                | opcode::kDebugBreak
                | opcode::kDebugPrint
                | opcode::kGlobalSet
                | opcode::kWasmIncCoverageCounter
                | opcode::kTrapIf
                | opcode::kWasmTrap
                | opcode::kCheckException => {
                    // These operations do not produce any output that needs to be typed.
                }
                opcode::kCheckTurboshaftTypeOf => {
                    Self::ProcessCheckTurboshaftTypeOf(
                        this,
                        index,
                        Operation::Cast_const::<CheckTurboshaftTypeOfOp>(op),
                    );
                }
                opcode::kComparison => {
                    Self::ProcessComparison(this, index, Operation::Cast_const::<ComparisonOp>(op));
                }
                opcode::kConstant => {
                    Self::ProcessConstant(this, index, Operation::Cast_const::<ConstantOp>(op));
                }
                opcode::kFloatBinop => {
                    Self::ProcessFloatBinop(this, index, Operation::Cast_const::<FloatBinopOp>(op));
                }
                opcode::kOverflowCheckedBinop => {
                    Self::ProcessOverflowCheckedBinop(this, index, Operation::Cast_const::<OverflowCheckedBinopOp>(op));
                }
                opcode::kProjection => {
                    Self::ProcessProjection(this, index, Operation::Cast_const::<ProjectionOp>(op));
                }
                opcode::kWordBinop => {
                    Self::ProcessWordBinop(this, V::<Word>::Cast(index), Operation::Cast_const::<WordBinopOp>(op));
                }
                opcode::kWord32PairBinop | opcode::kAtomicWord32Pair | opcode::kPendingLoopPhi => {
                    // Input graph must not contain these op codes.
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                opcode::kPhi => {
                    Self::ProcessPhi(this, index, Operation::Cast_const::<PhiOp>(op));
                }
                opcode::kGoto => {
                    let gto = Operation::Cast_const::<GotoOp>(op);
                    // Check if this is a backedge.
                    if Block::IsLoop((*gto).destination) {
                        if Block::index((*gto).destination).op_lt(Block::index((*this).current_block_)) {
                            Self::ProcessBlock_1(this, (*gto).destination, unprocessed_index);
                        } else if Block::index((*gto).destination).op_eq(Block::index((*this).current_block_)) {
                            // This is a single block loop. We must only revisit the current
                            // header block if we actually need to, in order to prevent
                            // infinite recursion.
                            Self::ProcessBlock_1(this, (*gto).destination, unprocessed_index);
                        }
                    }
                }
                opcode::kLoadRootRegister => {
                    Self::SetType(
                        this,
                        index,
                        Typer::TypeForRepresentation_Vector_const_RegisterRepresentation(
                            Operation::outputs_rep(op),
                            (*this).graph_zone_,
                        ),
                        false,
                        false,
                    );
                }
                _ => {
                    // TODO(nicohartmann@): Support remaining operations. For now we
                    // compute fallback types.
                    if Operation::outputs_rep(op).size() > 0 {
                        let allow_narrowing = false;
                        let is_fallback_for_unsupported_operation = true;
                        Self::SetType(
                            this,
                            index,
                            Typer::TypeForRepresentation_Vector_const_RegisterRepresentation(
                                Operation::outputs_rep(op),
                                (*this).graph_zone_,
                            ),
                            allow_narrowing,
                            is_fallback_for_unsupported_operation,
                        );
                    }
                }
            }
            Graph_OpIndexIterator::op_inc(&raw mut it);
        }
    }

    #[inline]
    pub unsafe fn ProcessBlock_1(this: *mut Self, block: *const Block, unprocessed_index: *mut u32) {
        // Seal the current block first.
        if !<SnapshotTable<Type>>::IsSealed(&raw mut (*this).table_) {
            // If we process a new block while the previous one is still unsealed, we
            // finalize it.
            let a_1 = <SnapshotTable<Type>>::turboshaft_Seal_94597(&raw mut (*this).table_);
            __Cr_optional_15d95::<SnapshotTable_Snapshot<Type>>::__Cr_op_assign_T_444_1bbeb(
                GrowingSidetable_optional_Snapshot_BlockIndex::detail_op_index_BlockIndex_8a14b(
                    &raw mut (*this).block_to_snapshot_mapping_.base,
                    Block::index((*this).current_block_),
                ),
                a_1,
            );
            (*this).current_block_ = std::ptr::null::<Block>();
        }
        // Collect the snapshots of all predecessors.
        ZoneVector::<SnapshotTable_Snapshot<Type>>::internal_clear_b4641(&raw mut (*this).predecessors_);
        let range_1 = Block::PredecessorsIterable(block);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let pred = begin_1.op_deref();
            let mut pred_snapshot = *GrowingSidetable_optional_Snapshot_BlockIndex::detail_op_index_BlockIndex_8a14b(
                &raw mut (*this).block_to_snapshot_mapping_.base,
                Block::index(pred),
            );
            if pred_snapshot.base.base.base.base.base.__Cr_has_value_const_bef97() {
                ZoneVector::<SnapshotTable_Snapshot<Type>>::internal_push_back_T_8c5cf(
                    &raw mut (*this).predecessors_,
                    __Cr_optional_15d95::<SnapshotTable_Snapshot<Type>>::__Cr_value_f7c19(&raw mut pred_snapshot),
                );
            } else {
                // The only case where we might not have a snapshot for the
                // predecessor is when we visit a loop header for the first time.
            }
            PredecessorIterator::op_inc(&raw mut begin_1);
        }
        __Cr_reverse_T_T_54_e3b37::<SnapshotTable_Snapshot<Type>>(
            ZoneVector::<SnapshotTable_Snapshot<Type>>::begin(&raw mut (*this).predecessors_),
            ZoneVector::<SnapshotTable_Snapshot<Type>>::end(&raw mut (*this).predecessors_),
        );
        // Start a new snapshot for this block by merging information from
        // predecessors.
        let MergeTypes = TypeInferenceAnalysis_ProcessBlock_Lambda::<true> { this_: this };
        <SnapshotTable<Type>>::StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_NoChangeCallba::<true>(
            &raw mut (*this).table_,
            base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<Type>>(&raw mut (*this).predecessors_)
                .to_Vector_const_Snapshot(),
            &raw const MergeTypes,
            &NoChangeCallback { _empty: 0 },
        );
        // Check if the predecessor is a branch that allows us to refine a few
        // types.
        if Block::PredecessorCount(block) == 1 {
            let predecessor = Block::LastPredecessor(block);
            let terminator = Block::turboshaft_LastOperation_Graph_ref_const_7c866(predecessor, (*this).graph_);
            let branch = Operation::turboshaft_TryCast_const_1024_c504d::<
                BranchOp,
                { OperationT::<BranchOp>::turboshaft_opcode_5cf51 },
            >(terminator);
            if !branch.is_null() {
                Self::RefineTypesAfterBranch(this, branch, block, (*branch).if_true as *const Block == block);
            }
        }
        (*this).current_block_ = block;
        let mut loop_needs_revisit = false;
        let op_range = Graph::OperationIndices((*this).graph_, block);
        let mut it = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const op_range);
        while it.op_ne(iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const op_range)) {
            let index = it.op_deref();
            let op = Graph::Get_const((*this).graph_, index);
            match (*op).opcode {
                opcode::kBranch
                | opcode::kDeoptimize
                | opcode::kDeoptimizeIf
                | opcode::kFrameState
                | opcode::kReturn
                | opcode::kStore
                | opcode::kRetain
                | opcode::kUnreachable
                | opcode::kSwitch
                | opcode::kMakeTuple
                | opcode::kMajorGCForCompilerTesting
                | opcode::kStaticAssert
                | opcode::kDebugBreak
                | opcode::kDebugPrint
                | opcode::kGlobalSet
                | opcode::kWasmIncCoverageCounter
                | opcode::kTrapIf
                | opcode::kWasmTrap
                | opcode::kCheckException => {
                    // These operations do not produce any output that needs to be typed.
                }
                opcode::kCheckTurboshaftTypeOf => {
                    Self::ProcessCheckTurboshaftTypeOf(
                        this,
                        index,
                        Operation::Cast_const::<CheckTurboshaftTypeOfOp>(op),
                    );
                }
                opcode::kComparison => {
                    Self::ProcessComparison(this, index, Operation::Cast_const::<ComparisonOp>(op));
                }
                opcode::kConstant => {
                    Self::ProcessConstant(this, index, Operation::Cast_const::<ConstantOp>(op));
                }
                opcode::kFloatBinop => {
                    Self::ProcessFloatBinop(this, index, Operation::Cast_const::<FloatBinopOp>(op));
                }
                opcode::kOverflowCheckedBinop => {
                    Self::ProcessOverflowCheckedBinop(this, index, Operation::Cast_const::<OverflowCheckedBinopOp>(op));
                }
                opcode::kProjection => {
                    Self::ProcessProjection(this, index, Operation::Cast_const::<ProjectionOp>(op));
                }
                opcode::kWordBinop => {
                    Self::ProcessWordBinop(this, V::<Word>::Cast(index), Operation::Cast_const::<WordBinopOp>(op));
                }
                opcode::kWord32PairBinop | opcode::kAtomicWord32Pair | opcode::kPendingLoopPhi => {
                    // Input graph must not contain these op codes.
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                opcode::kPhi => {
                    loop_needs_revisit =
                        Self::ProcessLoopPhi(this, index, Operation::Cast_const::<PhiOp>(op)) || loop_needs_revisit;
                }
                opcode::kGoto => {
                    let gto = Operation::Cast_const::<GotoOp>(op);
                    // Check if this is a backedge.
                    if Block::IsLoop((*gto).destination) {
                        if Block::index((*gto).destination).op_lt(Block::index((*this).current_block_)) {
                            Self::ProcessBlock_1(this, (*gto).destination, unprocessed_index);
                        } else if Block::index((*gto).destination).op_eq(Block::index((*this).current_block_)) {
                            // This is a single block loop. We must only revisit the current
                            // header block if we actually need to, in order to prevent
                            // infinite recursion.
                            if loop_needs_revisit {
                                Self::ProcessBlock_1(this, (*gto).destination, unprocessed_index);
                            }
                        }
                    }
                }
                opcode::kLoadRootRegister => {
                    Self::SetType(
                        this,
                        index,
                        Typer::TypeForRepresentation_Vector_const_RegisterRepresentation(
                            Operation::outputs_rep(op),
                            (*this).graph_zone_,
                        ),
                        false,
                        false,
                    );
                }
                _ => {
                    // TODO(nicohartmann@): Support remaining operations. For now we
                    // compute fallback types.
                    if Operation::outputs_rep(op).size() > 0 {
                        let allow_narrowing = false;
                        let is_fallback_for_unsupported_operation = true;
                        Self::SetType(
                            this,
                            index,
                            Typer::TypeForRepresentation_Vector_const_RegisterRepresentation(
                                Operation::outputs_rep(op),
                                (*this).graph_zone_,
                            ),
                            allow_narrowing,
                            is_fallback_for_unsupported_operation,
                        );
                    }
                }
            }
            Graph_OpIndexIterator::op_inc(&raw mut it);
        }
        if loop_needs_revisit {
            // This is a loop header and the loop body needs to be revisited. Reset
            // {unprocessed_index} to the loop header's successor.
            *unprocessed_index = (*unprocessed_index).min(Block::index(block).id().wrapping_add(1));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceAnalysis_ProcessBlock_Lambda<const REVISIT_LOOP_HEADER: bool> {
    pub this_: *mut TypeInferenceAnalysis,
}

impl<const REVISIT_LOOP_HEADER: bool> TypeInferenceAnalysis_ProcessBlock_Lambda<REVISIT_LOOP_HEADER> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: SnapshotTableKey<Type, NoKeyData>,
        predecessors: base_Vector_d161b<Type>,
    ) -> Type {
        let mut result_type = *predecessors.op_index(0);
        for i in 1..predecessors.size() {
            result_type =
                Type::LeastUpperBound(&raw const result_type, predecessors.op_index(i), (*(*this).this_).graph_zone_);
        }
        result_type
    }
}

impl TypeInferenceAnalysis {
    #[inline]
    pub unsafe fn ProcessCheckTurboshaftTypeOf(this: *mut Self, index: OpIndex, check: *const CheckTurboshaftTypeOfOp) {
        let input_type = Self::GetType(this, CheckTurboshaftTypeOfOp::input(check));
        if !Type::IsSubtypeOf(&raw const input_type, &raw const (*check).type_) {
            if (*check).successful {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    V8_Fatal(
                        c"Checking type %s of operation %d:%s failed after it passed in a previous phase".as_ptr(),
                        rt::va!(
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                Type::ToString(t_1.p(), &raw const (*check).type_);
                                t_1.live()
                            }),
                            CheckTurboshaftTypeOfOp::input(check).id(),
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                Operation::ToString(
                                    t_2.p(),
                                    Graph::Get_const((*this).graph_, CheckTurboshaftTypeOfOp::input(check)),
                                );
                                t_2.live()
                            })
                        ),
                    )
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ProcessComparison(this: *mut Self, index: OpIndex, comparison: *const ComparisonOp) {
        let left_type = Self::GetType(this, ComparisonOp::left::<Any>(comparison).base);
        let right_type = Self::GetType(this, ComparisonOp::right::<Any>(comparison).base);
        let result_type = Typer::TypeComparison(
            &raw const left_type,
            &raw const right_type,
            (*comparison).rep,
            (*comparison).kind,
            (*this).graph_zone_,
        );
        Self::SetType(this, index, result_type, false, false);
    }

    #[inline]
    pub unsafe fn ProcessConstant(this: *mut Self, index: OpIndex, constant: *const ConstantOp) {
        // TODO(nicohartmann): Hole and Undefined NaNs should have special types.
        // For now we track them as NaNs, but we don't optimize float constants that
        // contain NaNs.
        let type_ = Typer::TypeConstant((*constant).kind, (*constant).storage);
        Self::SetType(this, index, type_, false, false);
    }

    #[inline]
    pub unsafe fn ProcessFloatBinop(this: *mut Self, index: OpIndex, binop: *const FloatBinopOp) {
        let left_type = Self::GetType(this, FloatBinopOp::left(binop).base);
        let right_type = Self::GetType(this, FloatBinopOp::right(binop).base);
        let result_type =
            Typer::TypeFloatBinop(left_type, right_type, (*binop).kind, (*binop).rep, (*this).graph_zone_);
        Self::SetType(this, index, result_type, false, false);
    }

    #[inline]
    pub unsafe fn ProcessLoopPhi(this: *mut Self, index: OpIndex, phi: *const PhiOp) -> bool {
        let old_type = Self::GetTypeAtDefinition(this, index);
        let mut new_type = Self::ComputeTypeForPhi(this, phi);
        if Type::IsInvalid(&raw const old_type) {
            Self::SetType(this, index, new_type, false, false);
            return true;
        }
        // If the new type is smaller, we narrow it without revisiting the loop.
        if Type::IsSubtypeOf(&raw const new_type, &raw const old_type) {
            let allow_narrowing = true;
            Self::SetType(this, index, new_type, allow_narrowing, false);
            return false;
        }
        // Otherwise, the new type is larger and we widen and revisit the loop.
        if !Type::IsNone(&raw const old_type) {
            new_type = Self::Widen(this, &raw const old_type, &raw const new_type);
        }
        Self::SetType(this, index, new_type, false, false);
        true
    }

    #[inline]
    pub unsafe fn ProcessOverflowCheckedBinop(this: *mut Self, index: OpIndex, binop: *const OverflowCheckedBinopOp) {
        let left_type = Self::GetType(this, OverflowCheckedBinopOp::left(binop).base);
        let right_type = Self::GetType(this, OverflowCheckedBinopOp::right(binop).base);
        let result_type = Typer::TypeOverflowCheckedBinop(
            &raw const left_type,
            &raw const right_type,
            (*binop).kind,
            (*binop).rep,
            (*this).graph_zone_,
        );
        Self::SetType(this, index, result_type, false, false);
    }

    #[inline]
    pub unsafe fn ProcessPhi(this: *mut Self, index: OpIndex, phi: *const PhiOp) {
        let result_type = Self::ComputeTypeForPhi(this, phi);
        Self::SetType(this, index, result_type, false, false);
    }

    #[inline]
    pub unsafe fn ProcessProjection(this: *mut Self, index: OpIndex, projection: *const ProjectionOp) {
        let input_type = Self::GetType(this, ProjectionOp::input(projection).base);
        rt::local!(result_type, Type);
        Type::ctor(result_type);
        if Type::IsNone(&raw const input_type) {
            *result_type = Type::None_();
        } else if Type::IsTuple(&raw const input_type) {
            let tuple = Type::AsTuple(&raw const input_type);
            *result_type = *TupleType::element(tuple, (*projection).index as i32);
        } else {
            *result_type = Typer::TypeForRepresentation((*projection).rep);
        }
        Self::SetType(this, index, *result_type, false, false);
    }

    #[inline]
    pub unsafe fn ProcessWordBinop(this: *mut Self, index: V<Word>, binop: *const WordBinopOp) {
        let left_type = Self::GetType(this, WordBinopOp::left_Word(binop).base);
        let right_type = Self::GetType(this, WordBinopOp::right_Word(binop).base);
        let result_type = Typer::TypeWordBinop(left_type, right_type, (*binop).kind, (*binop).rep, (*this).graph_zone_);
        Self::SetType(this, index.base, result_type, false, false);
    }

    #[inline]
    pub unsafe fn ComputeTypeForPhi(this: *mut Self, phi: *const PhiOp) -> Type {
        // Word64 values are truncated to word32 implicitly, we need to handle this
        // here.
        let MaybeTruncate = TypeInferenceAnalysis_ComputeTypeForPhi_Lambda { phi, this_: this };
        let mut result_type = TypeInferenceAnalysis_ComputeTypeForPhi_Lambda::call(
            &raw const MaybeTruncate,
            Self::GetTypeOrDefault(
                this,
                *OperationT::<PhiOp>::turboshaft_inputs_const_1f6ad(phi as *const OperationT<PhiOp>).op_index(0),
                &Type::None_(),
            ),
        );
        let mut i: usize = 1;
        while i < OperationT::<PhiOp>::turboshaft_inputs_const_1f6ad(phi as *const OperationT<PhiOp>).size() {
            let input_type = TypeInferenceAnalysis_ComputeTypeForPhi_Lambda::call(
                &raw const MaybeTruncate,
                Self::GetTypeOrDefault(
                    this,
                    *OperationT::<PhiOp>::turboshaft_inputs_const_1f6ad(phi as *const OperationT<PhiOp>).op_index(i),
                    &Type::None_(),
                ),
            );
            result_type = Type::LeastUpperBound(&raw const result_type, &raw const input_type, (*this).graph_zone_);
            i = i.wrapping_add(1);
        }
        result_type
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceAnalysis_ComputeTypeForPhi_Lambda {
    pub phi: *const PhiOp,
    pub this_: *mut TypeInferenceAnalysis,
}

impl TypeInferenceAnalysis_ComputeTypeForPhi_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, t: Type) -> Type {
        if Type::IsNone(&raw const t) {
            return t;
        }
        if op_eq_MaybeRegisterRepresentation((*(*this).phi).rep.base, RegisterRepresentation::Word32().base) {
            return Typer::TruncateWord32Input(&raw const t, true, (*(*this).this_).graph_zone_).base;
        }
        t
    }
}

impl TypeInferenceAnalysis {
    #[inline]
    pub unsafe fn RefineTypesAfterBranch(
        this: *mut Self,
        branch: *const BranchOp,
        mut new_block: *const Block,
        mut then_branch: bool,
    ) {
        rt::local!(refinements, Typer_BranchRefinements);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*mut OpIndex, Type>);
            rt::temp!(t_2, __Cr_function_fn_99a6c);
            __Cr_function_8eaa9::<*mut OpIndex, Type>::__Cr_ctor_Lambda_void_Lambda_647_57425(
                t_1.p(),
                TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_414 { this_: this },
            );
            Typer_BranchRefinements::ctor(refinements, t_1.live(), {
                __Cr_function_fn_99a6c::__Cr_ctor_Lambda_void_Lambda_647_8c8b8(
                    t_2.p(),
                    TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415 {
                        this_: this,
                        new_block: &raw mut new_block,
                        then_branch: &raw mut then_branch,
                    },
                );
                t_2.live()
            });
        }
        let _refinements = rt::guard(refinements);
        // Inspect branch condition.
        let condition = Graph::Get_const((*this).graph_, BranchOp::condition(branch).base);
        Typer_BranchRefinements::RefineTypes(refinements, condition, then_branch, (*this).graph_zone_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_414 {
    pub this_: *mut TypeInferenceAnalysis,
}

impl TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_414 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: OpIndex) -> Type {
        TypeInferenceAnalysis::GetType((*this).this_, index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415 {
    pub this_: *mut TypeInferenceAnalysis,
    pub new_block: *mut *const Block,
    pub then_branch: *mut bool,
}

impl TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: OpIndex, refined_type: *const Type) {
        TypeInferenceAnalysis::RefineOperationType(
            (*this).this_,
            *(*this).new_block,
            index,
            refined_type,
            if *(*this).then_branch { b'T' as i8 } else { b'F' as i8 },
        );
    }
}

impl TypeInferenceAnalysis {
    #[inline]
    pub unsafe fn RefineOperationType(
        this: *mut Self,
        new_block: *const Block,
        op: OpIndex,
        type_: *const Type,
        case_for_tracing: i8,
    ) {
        let mut key_opt =
            *GrowingOpIndexSidetable::<optional_SnapshotTableKey_Type_NoKeyData>::turboshaft_op_index_OpIndex_645f7(
                &raw mut (*this).op_to_key_mapping_,
                op,
            );
        <SnapshotTable<Type>>::Set_SnapshotTableKey_Type_NoKeyData(
            &raw mut (*this).table_,
            *optional_SnapshotTableKey_Type_NoKeyData::__Cr_op_deref_67575(&raw mut key_opt),
            *type_,
        );
        // TODO(nicohartmann@): One could push the refined type deeper into the
        // operations.
    }

    #[inline]
    pub unsafe fn SetType(
        this: *mut Self,
        index: OpIndex,
        result_type: Type,
        allow_narrowing: bool,
        is_fallback_for_unsupported_operation: bool,
    ) {
        let mut key_opt =
            *GrowingOpIndexSidetable::<optional_SnapshotTableKey_Type_NoKeyData>::turboshaft_op_index_OpIndex_645f7(
                &raw mut (*this).op_to_key_mapping_,
                index,
            );
        if key_opt.__Cr_to_bool_const_b2e93() {
            <SnapshotTable<Type>>::Set_SnapshotTableKey_Type_NoKeyData(
                &raw mut (*this).table_,
                *optional_SnapshotTableKey_Type_NoKeyData::__Cr_op_deref_67575(&raw mut key_opt),
                result_type,
            );
            *GrowingOpIndexSidetable::<Type>::turboshaft_op_index_OpIndex_dd375(&raw mut (*this).types_, index) =
                result_type;
        } else {
            let key = <SnapshotTable<Type>>::turboshaft_NewKey_T_88b99::<16>(&raw mut (*this).table_, Type::None_());
            optional_SnapshotTableKey_Type_NoKeyData::__Cr_op_assign_T_444_1bbeb(
                GrowingOpIndexSidetable::<optional_SnapshotTableKey_Type_NoKeyData>::turboshaft_op_index_OpIndex_645f7(
                    &raw mut (*this).op_to_key_mapping_,
                    index,
                ),
                key,
            );
            <SnapshotTable<Type>>::Set_SnapshotTableKey_Type_NoKeyData(&raw mut (*this).table_, key, result_type);
            *GrowingOpIndexSidetable::<Type>::turboshaft_op_index_OpIndex_dd375(&raw mut (*this).types_, index) =
                result_type;
        }
        if is_fallback_for_unsupported_operation {
            // TODO(nicohartmann@): Remove the fallback case once all operations are
            // supported.
        }
    }

    #[inline]
    pub unsafe fn GetTypeOrInvalid(this: *mut Self, index: OpIndex) -> Type {
        let mut key =
            *GrowingOpIndexSidetable::<optional_SnapshotTableKey_Type_NoKeyData>::turboshaft_op_index_OpIndex_645f7(
                &raw mut (*this).op_to_key_mapping_,
                index,
            );
        if key.__Cr_to_bool_const_b2e93() {
            return *<SnapshotTable<Type>>::turboshaft_Get_T_const_c099d(
                &raw const (*this).table_,
                *optional_SnapshotTableKey_Type_NoKeyData::__Cr_op_deref_67575(&raw mut key),
            );
        }
        Type::Invalid()
    }

    #[inline]
    pub unsafe fn GetTypeOrDefault(this: *mut Self, index: OpIndex, default_type: *const Type) -> Type {
        let t = Self::GetTypeOrInvalid(this, index);
        if Type::IsInvalid(&raw const t) {
            return *default_type;
        }
        t
    }

    #[inline]
    pub unsafe fn GetType(this: *mut Self, index: OpIndex) -> Type {
        let t = Self::GetTypeOrInvalid(this, index);
        if Type::IsInvalid(&raw const t) {
            // TODO(nicohartmann@): This is a fallback mechanism as long as not all
            // operations are properly typed. Remove this once typing is complete.
            let op = Graph::Get_const((*this).graph_, index);
            return Typer::TypeForRepresentation_Vector_const_RegisterRepresentation(
                Operation::outputs_rep(op),
                (*this).graph_zone_,
            );
        }
        t
    }

    #[inline]
    pub unsafe fn GetTypeAtDefinition(this: *const Self, index: OpIndex) -> Type {
        *GrowingOpIndexSidetable::<Type>::turboshaft_op_index_OpIndex_const_d5513(&raw const (*this).types_, index)
    }

    #[inline]
    pub unsafe fn Widen(this: *mut Self, old_type: *const Type, new_type: *const Type) -> Type {
        if Type::IsAny(new_type) {
            return *new_type;
        }
        // We might have to relax this eventually and widen different types.
        match Type::kind(old_type) {
            type_kind::kWord32 => {
                // TODO(nicohartmann@): Reevaluate whether exponential widening is
                // better here.
                //
                // return WordOperationTyper<32>::WidenExponential(old_type.AsWord32(),
                // new_type.AsWord32(), graph_zone_);
                WordOperationTyper::<32>::WidenMaximal(
                    Type::AsWord32(old_type),
                    Type::AsWord32(new_type),
                    (*this).graph_zone_,
                )
                .base
            }
            type_kind::kWord64 => {
                // TODO(nicohartmann@): Reevaluate whether exponential widening is
                // better here.
                //
                // return WordOperationTyper<64>::WidenExponential(old_type.AsWord64(),
                // new_type.AsWord64(), graph_zone_);
                WordOperationTyper::<64>::WidenMaximal_Word64Type_ref(
                    Type::AsWord64(old_type),
                    Type::AsWord64(new_type),
                    (*this).graph_zone_,
                )
                .base
            }
            type_kind::kFloat32 => {
                // TODO(nicohartmann@): Implement proper widening.
                FloatType::<32>::turboshaft_Any_u32_8dcbf(kNaN | kMinusZero).base
            }
            type_kind::kFloat64 => {
                // TODO(nicohartmann@): Implement proper widening.
                FloatType::<64>::turboshaft_Any_u32_09bcf(kNaN | kMinusZero).base
            }
            _ => {
                // TODO(nicohartmann@): Handle remaining cases.
                rt::fatal!(V8_Fatal, c"unreachable code")
            }
        }
    }
}
