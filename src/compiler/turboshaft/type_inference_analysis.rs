// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-inference-analysis.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::{Vector_const_Type, base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_8445e};
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OpIndexIterator, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, V_Word};
use crate::src::compiler::turboshaft::operations::{
    BranchOp, CheckTurboshaftTypeOfOp, ComparisonOp, ConstantOp, FloatBinopOp, GotoOp, Operation, OperationT_PhiOp,
    OverflowCheckedBinopOp, PhiOp, ProjectionOp, WordBinopOp, opcode,
};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, op_eq_MaybeRegisterRepresentation};
use crate::src::compiler::turboshaft::sidetable::{
    GrowingBlockSidetable_vector_pair_OpIndex_Type, GrowingOpIndexSidetable_Type, GrowingOpIndexSidetable_fb2c,
    detail_GrowingSidetable_optional_Snapshot_BlockIndex_13ce1,
    turboshaft_GrowingBlockSidetable_optional_Snapshot_e1137,
};
use crate::src::compiler::turboshaft::snapshot_table::{
    NoChangeCallback, SnapshotTableKey_Type_NoKeyData, SnapshotTable_Type,
};
use crate::src::compiler::turboshaft::typer::{
    Typer, Typer_BranchRefinements, WordOperationTyper_32, WordOperationTyper_64,
};
use crate::src::compiler::turboshaft::types::{Float32Type, Float64Type, TupleType, Type, type_kind};
use crate::src::copies::base::iterator::iterator_range_OpIndexIterator;
use crate::src::copies::lib::__algorithm::reverse::__Cr_reverse_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_54_14771;
use crate::src::copies::lib::__functional::function::{__Cr_function_fn_99a6c, __Cr_function_fn_ab5d5};
use crate::src::copies::lib::__optional::optional::{
    __Cr_optional_Snapshot_bb3db, optional_SnapshotTableKey_Type_NoKeyData,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::internal_ZoneVector_Snapshot_59d5b;

// This analysis infers types for all operations. It does so by running a
// fixpoint analysis on the input graph in order to properly type PhiOps. The
// analysis visits blocks in order and computes operation types using
// Turboshaft's Typer. For Goto operations, the analysis checks if this is a
// back edge (the Goto's target is a loop block with an index less than the
// index of the current block). If this is the case, the analysis revisits the
// loop block (this is when ProcessBlock<true> is called). During this revisit,
// two things are different to the normal processing of a block:
//
// 1.) PhiOps are handled specially, which means applying proper
// widening/narrowing mechanics to accelerate termination while still computing
// somewhat precise types for Phis. 2.) If the type of any of the loop's Phis
// grows, we reset the index of unprocessed blocks to the block after the loop
// header, such that the entire loop body is revisited with the new type
// information.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceAnalysis {
    pub graph_: *const Graph,
    pub types_: GrowingOpIndexSidetable_Type,
    pub table_: SnapshotTable_Type,
    pub current_block_: *const Block,
    pub op_to_key_mapping_: GrowingOpIndexSidetable_fb2c,
    pub block_to_snapshot_mapping_: turboshaft_GrowingBlockSidetable_optional_Snapshot_e1137,
    // {predecessors_} is used during merging, but we use an instance variable for
    // it, in order to save memory and not reallocate it for each merge.
    pub predecessors_: internal_ZoneVector_Snapshot_59d5b,
    pub graph_zone_: *mut Zone,
}

impl TypeInferenceAnalysis {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SnapshotTable_Type::dtor(&raw mut (*this).table_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *const Graph, phase_zone: *mut Zone) {
        (*this).graph_ = graph;
        (*this).types_ = {
            let mut t_1 = rt::room!(Type);
            GrowingOpIndexSidetable_Type::new_usize(
                Graph::op_id_count(graph) as usize,
                {
                    Type::ctor(&raw mut t_1);
                    &raw mut t_1
                },
                Graph::graph_zone(graph),
                graph,
            )
        };
        SnapshotTable_Type::ctor(&raw mut (*this).table_, phase_zone);
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).op_to_key_mapping_ = GrowingOpIndexSidetable_fb2c::new(phase_zone, graph);
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_e1137::new(
            Graph::block_count(graph) as usize,
            __Cr_optional_Snapshot_bb3db::new_nullopt_t(nullopt),
            phase_zone,
        );
        (*this).predecessors_ = internal_ZoneVector_Snapshot_59d5b::new(phase_zone);
        (*this).graph_zone_ = Graph::graph_zone(graph);
    }

    #[inline]
    pub unsafe fn Run(
        ret: *mut GrowingOpIndexSidetable_Type,
        this: *mut Self,
        block_refinements: *mut GrowingBlockSidetable_vector_pair_OpIndex_Type,
    ) {
        let mut unprocessed_index: u32 = 0;
        while unprocessed_index < Graph::block_count((*this).graph_) {
            let block_index = BlockIndex::new_u32(unprocessed_index);
            unprocessed_index = unprocessed_index.wrapping_add(1);
            let block: *const Block = Graph::Get_BlockIndex_const((*this).graph_, block_index);
            Self::ProcessBlock_0(this, block, &raw mut unprocessed_index);
        }
        GrowingOpIndexSidetable_Type::ctor(ret, &raw mut (*this).types_);
    }

    #[inline]
    pub unsafe fn ProcessBlock_0(this: *mut Self, block: *const Block, unprocessed_index: *mut u32) {
        // Seal the current block first.
        if !SnapshotTable_Type::IsSealed(&raw mut (*this).table_) {
            let a_1 = SnapshotTable_Type::Seal(&raw mut (*this).table_);
            __Cr_optional_Snapshot_bb3db::op_assign_Snapshot_0(
                detail_GrowingSidetable_optional_Snapshot_BlockIndex_13ce1::op_index(
                    &raw mut (*this).block_to_snapshot_mapping_.base,
                    Block::index((*this).current_block_),
                ),
                a_1,
            );
            (*this).current_block_ = std::ptr::null::<Block>();
        }
        // Collect the snapshots of all predecessors.
        internal_ZoneVector_Snapshot_59d5b::clear(&raw mut (*this).predecessors_);
        let range_1 = Block::PredecessorsIterable(block);
        let mut begin_1: PredecessorIterator = range_1.begin();
        let end_1: PredecessorIterator = range_1.end();
        while begin_1.op_ne(end_1) {
            let pred: *const Block = begin_1.op_deref();
            let mut pred_snapshot = *detail_GrowingSidetable_optional_Snapshot_BlockIndex_13ce1::op_index(
                &raw mut (*this).block_to_snapshot_mapping_.base,
                Block::index(pred),
            );
            if pred_snapshot.base.base.base.base.base.has_value() {
                internal_ZoneVector_Snapshot_59d5b::push_back(
                    &raw mut (*this).predecessors_,
                    __Cr_optional_Snapshot_bb3db::value(&raw mut pred_snapshot),
                );
            }
            PredecessorIterator::op_inc(&raw mut begin_1);
        }
        __Cr_reverse_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_54_14771(
            internal_ZoneVector_Snapshot_59d5b::begin(&raw mut (*this).predecessors_),
            internal_ZoneVector_Snapshot_59d5b::end(&raw mut (*this).predecessors_),
        );
        // Start a new snapshot for this block by merging information from
        // predecessors.
        let MergeTypes = TypeInferenceAnalysis_ProcessBlock_0_Lambda { this_: this };
        SnapshotTable_Type::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_10a02(&raw mut (*this).table_, base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_8445e(&raw mut (*this).predecessors_).to_Vector_const_Snapshot_Snapshot(), &raw const MergeTypes, &NoChangeCallback { _empty: 0 });
        if Block::PredecessorCount(block) == 1 {
            let predecessor = Block::LastPredecessor(block);
            let terminator: *const Operation =
                Block::turboshaft_LastOperation_Graph_ref_const_7c866(predecessor, (*this).graph_);
            let branch = Operation::TryCast_BranchOp_const(terminator);
            if !branch.is_null() {
                Self::RefineTypesAfterBranch(this, branch, block, (*branch).if_true as *const Block == block);
            }
        }
        (*this).current_block_ = block;
        let op_range = Graph::OperationIndices((*this).graph_, block);
        let mut it = iterator_range_OpIndexIterator::begin(&raw const op_range);
        while it.op_ne(iterator_range_OpIndexIterator::end(&raw const op_range)) {
            let index: OpIndex = it.op_deref();
            let op: *const Operation = Graph::Get_const((*this).graph_, index);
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
                | opcode::kCheckException => {}
                opcode::kCheckTurboshaftTypeOf => {
                    Self::ProcessCheckTurboshaftTypeOf(this, index, Operation::Cast_CheckTurboshaftTypeOfOp_const(op));
                }
                opcode::kComparison => {
                    Self::ProcessComparison(this, index, Operation::Cast_ComparisonOp_const(op));
                }
                opcode::kConstant => {
                    Self::ProcessConstant(this, index, Operation::Cast_ConstantOp_const(op));
                }
                opcode::kFloatBinop => {
                    Self::ProcessFloatBinop(this, index, Operation::Cast_FloatBinopOp_const(op));
                }
                opcode::kOverflowCheckedBinop => {
                    Self::ProcessOverflowCheckedBinop(this, index, Operation::Cast_OverflowCheckedBinopOp_const(op));
                }
                opcode::kProjection => {
                    Self::ProcessProjection(this, index, Operation::Cast_ProjectionOp_const(op));
                }
                opcode::kWordBinop => {
                    Self::ProcessWordBinop(this, V_Word::Cast(index), Operation::Cast_WordBinopOp_const(op));
                }
                opcode::kWord32PairBinop | opcode::kAtomicWord32Pair | opcode::kPendingLoopPhi => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                opcode::kPhi => {
                    Self::ProcessPhi(this, index, Operation::Cast_PhiOp_const(op));
                }
                opcode::kGoto => {
                    let gto: *const GotoOp = Operation::Cast_GotoOp_const(op);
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
                        let allow_narrowing: bool = false;
                        let is_fallback_for_unsupported_operation: bool = true;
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
        if !SnapshotTable_Type::IsSealed(&raw mut (*this).table_) {
            let a_1 = SnapshotTable_Type::Seal(&raw mut (*this).table_);
            __Cr_optional_Snapshot_bb3db::op_assign_Snapshot_0(
                detail_GrowingSidetable_optional_Snapshot_BlockIndex_13ce1::op_index(
                    &raw mut (*this).block_to_snapshot_mapping_.base,
                    Block::index((*this).current_block_),
                ),
                a_1,
            );
            (*this).current_block_ = std::ptr::null::<Block>();
        }
        // Collect the snapshots of all predecessors.
        internal_ZoneVector_Snapshot_59d5b::clear(&raw mut (*this).predecessors_);
        let range_1 = Block::PredecessorsIterable(block);
        let mut begin_1: PredecessorIterator = range_1.begin();
        let end_1: PredecessorIterator = range_1.end();
        while begin_1.op_ne(end_1) {
            let pred: *const Block = begin_1.op_deref();
            let mut pred_snapshot = *detail_GrowingSidetable_optional_Snapshot_BlockIndex_13ce1::op_index(
                &raw mut (*this).block_to_snapshot_mapping_.base,
                Block::index(pred),
            );
            if pred_snapshot.base.base.base.base.base.has_value() {
                internal_ZoneVector_Snapshot_59d5b::push_back(
                    &raw mut (*this).predecessors_,
                    __Cr_optional_Snapshot_bb3db::value(&raw mut pred_snapshot),
                );
            }
            PredecessorIterator::op_inc(&raw mut begin_1);
        }
        __Cr_reverse_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_54_14771(
            internal_ZoneVector_Snapshot_59d5b::begin(&raw mut (*this).predecessors_),
            internal_ZoneVector_Snapshot_59d5b::end(&raw mut (*this).predecessors_),
        );
        // Start a new snapshot for this block by merging information from
        // predecessors.
        let MergeTypes = TypeInferenceAnalysis_ProcessBlock_1_Lambda { this_: this };
        SnapshotTable_Type::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_91c06(&raw mut (*this).table_, base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_8445e(&raw mut (*this).predecessors_).to_Vector_const_Snapshot_Snapshot(), &raw const MergeTypes, &NoChangeCallback { _empty: 0 });
        if Block::PredecessorCount(block) == 1 {
            let predecessor = Block::LastPredecessor(block);
            let terminator: *const Operation =
                Block::turboshaft_LastOperation_Graph_ref_const_7c866(predecessor, (*this).graph_);
            let branch = Operation::TryCast_BranchOp_const(terminator);
            if !branch.is_null() {
                Self::RefineTypesAfterBranch(this, branch, block, (*branch).if_true as *const Block == block);
            }
        }
        (*this).current_block_ = block;
        let mut loop_needs_revisit: bool = false;
        let op_range = Graph::OperationIndices((*this).graph_, block);
        let mut it = iterator_range_OpIndexIterator::begin(&raw const op_range);
        while it.op_ne(iterator_range_OpIndexIterator::end(&raw const op_range)) {
            let index: OpIndex = it.op_deref();
            let op: *const Operation = Graph::Get_const((*this).graph_, index);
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
                | opcode::kCheckException => {}
                opcode::kCheckTurboshaftTypeOf => {
                    Self::ProcessCheckTurboshaftTypeOf(this, index, Operation::Cast_CheckTurboshaftTypeOfOp_const(op));
                }
                opcode::kComparison => {
                    Self::ProcessComparison(this, index, Operation::Cast_ComparisonOp_const(op));
                }
                opcode::kConstant => {
                    Self::ProcessConstant(this, index, Operation::Cast_ConstantOp_const(op));
                }
                opcode::kFloatBinop => {
                    Self::ProcessFloatBinop(this, index, Operation::Cast_FloatBinopOp_const(op));
                }
                opcode::kOverflowCheckedBinop => {
                    Self::ProcessOverflowCheckedBinop(this, index, Operation::Cast_OverflowCheckedBinopOp_const(op));
                }
                opcode::kProjection => {
                    Self::ProcessProjection(this, index, Operation::Cast_ProjectionOp_const(op));
                }
                opcode::kWordBinop => {
                    Self::ProcessWordBinop(this, V_Word::Cast(index), Operation::Cast_WordBinopOp_const(op));
                }
                opcode::kWord32PairBinop | opcode::kAtomicWord32Pair | opcode::kPendingLoopPhi => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                opcode::kPhi => {
                    loop_needs_revisit =
                        Self::ProcessLoopPhi(this, index, Operation::Cast_PhiOp_const(op)) || loop_needs_revisit;
                }
                opcode::kGoto => {
                    let gto: *const GotoOp = Operation::Cast_GotoOp_const(op);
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
                        let allow_narrowing: bool = false;
                        let is_fallback_for_unsupported_operation: bool = true;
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
pub struct TypeInferenceAnalysis_ProcessBlock_0_Lambda {
    pub this_: *mut TypeInferenceAnalysis,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceAnalysis_ProcessBlock_1_Lambda {
    pub this_: *mut TypeInferenceAnalysis,
}

impl TypeInferenceAnalysis_ProcessBlock_0_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: SnapshotTableKey_Type_NoKeyData,
        predecessors: Vector_const_Type,
    ) -> Type {
        let mut result_type = *predecessors.op_index(0);
        for i in 1..predecessors.size() {
            result_type =
                Type::LeastUpperBound(&raw const result_type, predecessors.op_index(i), (*(*this).this_).graph_zone_);
        }
        result_type
    }
}

impl TypeInferenceAnalysis_ProcessBlock_1_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: SnapshotTableKey_Type_NoKeyData,
        predecessors: Vector_const_Type,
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
                    rt::temp!(t_1, string);
                    rt::temp!(t_2, string);
                    V8_Fatal(
                        c"Checking type %s of operation %d:%s failed after it passed in a previous phase".as_ptr(),
                        rt::va!(
                            string::c_str({
                                Type::ToString(t_1.p(), &raw const (*check).type_);
                                t_1.live()
                            }),
                            CheckTurboshaftTypeOfOp::input(check).id(),
                            string::c_str({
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
        let left_type = Self::GetType(this, ComparisonOp::left_Any(comparison).base);
        let right_type = Self::GetType(this, ComparisonOp::right_Any(comparison).base);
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
            let allow_narrowing: bool = true;
            Self::SetType(this, index, new_type, allow_narrowing, false);
            return false;
        }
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
        let mut result_type = rt::room!(Type);
        Type::ctor(&raw mut result_type);
        if Type::IsNone(&raw const input_type) {
            result_type = Type::None_();
        } else if Type::IsTuple(&raw const input_type) {
            let tuple: *const TupleType = Type::AsTuple(&raw const input_type);
            result_type = *TupleType::element(tuple, (*projection).index as i32);
        } else {
            result_type = Typer::TypeForRepresentation((*projection).rep);
        }
        Self::SetType(this, index, result_type, false, false);
    }

    #[inline]
    pub unsafe fn ProcessWordBinop(this: *mut Self, index: V_Word, binop: *const WordBinopOp) {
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
                *OperationT_PhiOp::inputs_const(phi as *const OperationT_PhiOp).op_index(0),
                &Type::None_(),
            ),
        );
        let mut i: usize = 1;
        while i < OperationT_PhiOp::inputs_const(phi as *const OperationT_PhiOp).size() {
            let input_type = TypeInferenceAnalysis_ComputeTypeForPhi_Lambda::call(
                &raw const MaybeTruncate,
                Self::GetTypeOrDefault(
                    this,
                    *OperationT_PhiOp::inputs_const(phi as *const OperationT_PhiOp).op_index(i),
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
        rt::large!(refinements, Typer_BranchRefinements);
        {
            rt::large_temp!(t_1, __Cr_function_fn_ab5d5);
            rt::large_temp!(t_2, __Cr_function_fn_99a6c);
            __Cr_function_fn_ab5d5::__Cr_ctor_Lambda_void_Lambda_647_57425(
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
        let condition: *const Operation = Graph::Get_const((*this).graph_, BranchOp::condition(branch).base);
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
        let mut key_opt = *GrowingOpIndexSidetable_fb2c::op_index(&raw mut (*this).op_to_key_mapping_, op);
        SnapshotTable_Type::Set(
            &raw mut (*this).table_,
            *optional_SnapshotTableKey_Type_NoKeyData::op_deref(&raw mut key_opt),
            *type_,
        );
    }

    #[inline]
    pub unsafe fn SetType(
        this: *mut Self,
        index: OpIndex,
        result_type: Type,
        allow_narrowing: bool,
        is_fallback_for_unsupported_operation: bool,
    ) {
        let mut key_opt = *GrowingOpIndexSidetable_fb2c::op_index(&raw mut (*this).op_to_key_mapping_, index);
        if key_opt.to_bool() {
            SnapshotTable_Type::Set(
                &raw mut (*this).table_,
                *optional_SnapshotTableKey_Type_NoKeyData::op_deref(&raw mut key_opt),
                result_type,
            );
            *GrowingOpIndexSidetable_Type::op_index(&raw mut (*this).types_, index) = result_type;
        } else {
            let key = SnapshotTable_Type::NewKey(&raw mut (*this).table_, Type::None_());
            optional_SnapshotTableKey_Type_NoKeyData::op_assign_748a(
                GrowingOpIndexSidetable_fb2c::op_index(&raw mut (*this).op_to_key_mapping_, index),
                key,
            );
            SnapshotTable_Type::Set(&raw mut (*this).table_, key, result_type);
            *GrowingOpIndexSidetable_Type::op_index(&raw mut (*this).types_, index) = result_type;
        }
        if !is_fallback_for_unsupported_operation {}
    }

    #[inline]
    pub unsafe fn GetTypeOrInvalid(this: *mut Self, index: OpIndex) -> Type {
        let mut key = *GrowingOpIndexSidetable_fb2c::op_index(&raw mut (*this).op_to_key_mapping_, index);
        if key.to_bool() {
            return *SnapshotTable_Type::Get(
                &raw const (*this).table_,
                *optional_SnapshotTableKey_Type_NoKeyData::op_deref(&raw mut key),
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
            let op: *const Operation = Graph::Get_const((*this).graph_, index);
            return Typer::TypeForRepresentation_Vector_const_RegisterRepresentation(
                Operation::outputs_rep(op),
                (*this).graph_zone_,
            );
        }
        t
    }

    #[inline]
    pub unsafe fn GetTypeAtDefinition(this: *const Self, index: OpIndex) -> Type {
        *GrowingOpIndexSidetable_Type::op_index_const(&raw const (*this).types_, index)
    }

    #[inline]
    pub unsafe fn Widen(this: *mut Self, old_type: *const Type, new_type: *const Type) -> Type {
        if Type::IsAny(new_type) {
            return *new_type;
        }
        match Type::kind(old_type) {
            type_kind::kWord32 => {
                // TODO(nicohartmann@): Reevaluate whether exponential widening is
                // better here.
                //
                // return WordOperationTyper<32>::WidenExponential(old_type.AsWord32(),
                // new_type.AsWord32(), graph_zone_);
                WordOperationTyper_32::WidenMaximal(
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
                WordOperationTyper_64::WidenMaximal(
                    Type::AsWord64(old_type),
                    Type::AsWord64(new_type),
                    (*this).graph_zone_,
                )
                .base
            }
            type_kind::kFloat32 => {
                // TODO(nicohartmann@): Implement proper widening.
                Float32Type::Any(Float32Type::kNaN | Float32Type::kMinusZero).base
            }
            type_kind::kFloat64 => {
                // TODO(nicohartmann@): Implement proper widening.
                Float64Type::Any(Float64Type::kNaN | Float64Type::kMinusZero).base
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}
