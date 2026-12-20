// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-inference-analysis.h

use crate::experimental::redline::commands::minimize_command::Call;
use crate::experimental::redline::fast::scope;
use crate::lib::algorithm::reverse;
use crate::lib::functional::{function_114, function_3};
use crate::lib::optional::{NULLOPT, OptionalTypeSnapshotTableKey, optional};
use crate::lib::string::basic_string;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::vector::{ConstVector, vector_of};
use crate::src::compiler::turboshaft::graph::{Block, Graph, OpIndexIterator, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, OpIndex, UntaggedUnionWord32, V};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::Call_2;
use crate::src::compiler::turboshaft::operations::{
    BranchOp, CheckTurboshaftTypeOfOp, ComparisonOp, ConstantOp, FloatBinopOp, GotoOp, Opcode, Operation, OperationT,
    OverflowCheckedBinopOp, PhiOp, ProjectionOp, WordBinopOp,
};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, eq};
use crate::src::compiler::turboshaft::sidetable::{
    GrowingBlockSidetableSnapshotTableSnapshot, GrowingOpIndexSidetable, GrowingSidetableSnapshotTableSnapshot,
};
use crate::src::compiler::turboshaft::snapshot_table::{
    NoChangeCallback, NoKeyData, SnapshotTable, SnapshotTableKey, SnapshotTableSnapshot,
};
use crate::src::compiler::turboshaft::typer::{BranchRefinements, Typer, WordOperationTyper};
use crate::src::compiler::turboshaft::types::{FloatType, FloatTypeSpecial, TupleType, Type, TypeKind};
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
    pub graph: *const Graph,
    pub types: GrowingOpIndexSidetable<Type>,
    pub table: SnapshotTable<Type>,
    pub current_block: *const Block,
    pub op_to_key_mapping: GrowingOpIndexSidetable<OptionalTypeSnapshotTableKey>,
    pub block_to_snapshot_mapping: GrowingBlockSidetableSnapshotTableSnapshot,
    /// {predecessors} is used during merging, but we use an instance variable for
    /// it, in order to save memory and not reallocate it for each merge.
    pub predecessors: ZoneVector<SnapshotTableSnapshot<Type>>,
    pub graph_zone: *mut Zone,
}

impl TypeInferenceAnalysis {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <SnapshotTable<Type>>::destroy::<16, 16>(&raw mut (*this).table); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, graph: *const Graph, phase_zone: *mut Zone) {
        (*this).graph = graph;
        (*this).types = {
            rt::local!(t, Type);
            GrowingOpIndexSidetable::<Type>::with_size(
                Graph::op_id_count(graph) as usize,
                {
                    Type::construct(t);
                    t
                },
                Graph::graph_zone(graph),
                graph,
            )
        };
        <SnapshotTable<Type>>::construct(&raw mut (*this).table, phase_zone);
        (*this).current_block = std::ptr::null::<Block>();
        (*this).op_to_key_mapping = GrowingOpIndexSidetable::<OptionalTypeSnapshotTableKey>::new(phase_zone, graph);
        (*this).block_to_snapshot_mapping = GrowingBlockSidetableSnapshotTableSnapshot::with_size(
            Graph::block_count(graph) as usize,
            optional::<SnapshotTableSnapshot<Type>>::from_nullopt_t(NULLOPT),
            phase_zone,
        );
        (*this).predecessors = ZoneVector::<SnapshotTableSnapshot<Type>>::new(phase_zone);
        (*this).graph_zone = Graph::graph_zone(graph);
    }

    #[inline]
    pub unsafe fn run(ret: *mut GrowingOpIndexSidetable<Type>, this: *mut Self) {
        let mut unprocessed_index: u32 = 0;
        while unprocessed_index < Graph::block_count((*this).graph) {
            let block_index = BlockIndex::with_id(unprocessed_index);
            unprocessed_index = unprocessed_index.wrapping_add(1);
            let block = Graph::get_block_index_const((*this).graph, block_index);
            Self::process_block_no_revisit_loop_header(this, block, &raw mut unprocessed_index);
        }
        GrowingOpIndexSidetable::<Type>::construct_move(ret, &raw mut (*this).types);
    }

    #[inline]
    pub unsafe fn process_block_no_revisit_loop_header(
        this: *mut Self,
        block: *const Block,
        unprocessed_index: *mut u32,
    ) {
        // Seal the current block first.
        if !<SnapshotTable<Type>>::is_sealed(&raw mut (*this).table) {
            // If we process a new block while the previous one is still unsealed, we
            // finalize it.
            let a = <SnapshotTable<Type>>::seal(&raw mut (*this).table);
            optional::<SnapshotTableSnapshot<Type>>::assign_v(
                GrowingSidetableSnapshotTableSnapshot::index(
                    &raw mut (*this).block_to_snapshot_mapping.base,
                    Block::index((*this).current_block),
                ),
                a,
            );
            (*this).current_block = std::ptr::null::<Block>();
        }
        // Collect the snapshots of all predecessors.
        ZoneVector::<SnapshotTableSnapshot<Type>>::clear(&raw mut (*this).predecessors);
        let range = Block::predecessors_iterable(block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetableSnapshotTableSnapshot::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            if pred_snapshot.base.base.base.base.base.has_value() {
                ZoneVector::<SnapshotTableSnapshot<Type>>::push_back(
                    &raw mut (*this).predecessors,
                    optional::<SnapshotTableSnapshot<Type>>::value_mut(&raw mut pred_snapshot),
                );
            } else {
                // The only case where we might not have a snapshot for the
                // predecessor is when we visit a loop header for the first time.
            }
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<Type>, 0>(
            ZoneVector::<SnapshotTableSnapshot<Type>>::begin(&raw mut (*this).predecessors),
            ZoneVector::<SnapshotTableSnapshot<Type>>::end(&raw mut (*this).predecessors),
        );
        // Start a new snapshot for this block by merging information from
        // predecessors.
        let merge_types = ProcessBlockClosure::<false> { this_: this };
        <SnapshotTable<Type>>::start_new_snapshot_with_change_callback::<
            ProcessBlockClosure<false>,
            NoChangeCallback,
            (),
        >(
            &raw mut (*this).table,
            vector_of::<ZoneVector<SnapshotTableSnapshot<Type>>, SnapshotTableSnapshot<Type>>(
                &raw mut (*this).predecessors,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_types,
            &NoChangeCallback { _empty: 0 },
        );
        // Check if the predecessor is a branch that allows us to refine a few
        // types.
        if Block::predecessor_count(block) == 1 {
            let predecessor = Block::last_predecessor(block);
            let terminator = Block::last_operation(predecessor, (*this).graph);
            let branch = Operation::try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>(terminator);
            if !branch.is_null() {
                Self::refine_types_after_branch(this, branch, block, (*branch).if_true as *const Block == block);
            }
        }
        (*this).current_block = block;
        let op_range = Graph::operation_indices((*this).graph, block);
        let mut it = iterator_range::<OpIndexIterator>::begin_2(&raw const op_range);
        while it.ne(iterator_range::<OpIndexIterator>::end_2(&raw const op_range)) {
            let index = it.deref();
            let op = Graph::get((*this).graph, index);
            match (*op).opcode {
                Opcode::Branch
                | Opcode::Deoptimize
                | Opcode::DeoptimizeIf
                | Opcode::FrameState
                | Opcode::Return
                | Opcode::Store
                | Opcode::Retain
                | Opcode::Unreachable
                | Opcode::Switch
                | Opcode::MakeTuple
                | Opcode::MajorGCForCompilerTesting
                | Opcode::StaticAssert
                | Opcode::DebugBreak
                | Opcode::DebugPrint
                | Opcode::GlobalSet
                | Opcode::WasmIncCoverageCounter
                | Opcode::TrapIf
                | Opcode::WasmTrap
                | Opcode::CheckException => {
                    // These operations do not produce any output that needs to be typed.
                }
                Opcode::CheckTurboshaftTypeOf => {
                    Self::process_check_turboshaft_type_of(
                        this,
                        index,
                        Operation::cast_const::<CheckTurboshaftTypeOfOp>(op),
                    );
                }
                Opcode::Comparison => {
                    Self::process_comparison(this, index, Operation::cast_const::<ComparisonOp>(op));
                }
                Opcode::Constant => {
                    Self::process_constant(this, index, Operation::cast_const::<ConstantOp>(op));
                }
                Opcode::FloatBinop => {
                    Self::process_float_binop(this, index, Operation::cast_const::<FloatBinopOp>(op));
                }
                Opcode::OverflowCheckedBinop => {
                    Self::process_overflow_checked_binop(
                        this,
                        index,
                        Operation::cast_const::<OverflowCheckedBinopOp>(op),
                    );
                }
                Opcode::Projection => {
                    Self::process_projection(this, index, Operation::cast_const::<ProjectionOp>(op));
                }
                Opcode::WordBinop => {
                    Self::process_word_binop(
                        this,
                        V::<UntaggedUnionWord32>::cast_op_index(index),
                        Operation::cast_const::<WordBinopOp>(op),
                    );
                }
                Opcode::Word32PairBinop | Opcode::AtomicWord32Pair | Opcode::PendingLoopPhi => {
                    // Input graph must not contain these op codes.
                    unreachable!();
                }
                Opcode::Phi => {
                    Self::process_phi(this, index, Operation::cast_const::<PhiOp>(op));
                }
                Opcode::Goto => {
                    let gto = Operation::cast_const::<GotoOp>(op);
                    // Check if this is a backedge.
                    if Block::is_loop((*gto).destination) {
                        if Block::index((*gto).destination).lt(Block::index((*this).current_block)) {
                            Self::process_block_revisit_loop_header(this, (*gto).destination, unprocessed_index);
                        } else if Block::index((*gto).destination).eq(Block::index((*this).current_block)) {
                            // This is a single block loop. We must only revisit the current
                            // header block if we actually need to, in order to prevent
                            // infinite recursion.
                            Self::process_block_revisit_loop_header(this, (*gto).destination, unprocessed_index);
                        }
                    }
                }
                Opcode::LoadRootRegister => {
                    Self::set_type(
                        this,
                        index,
                        Typer::type_for_representation_vector(Operation::outputs_rep(op), (*this).graph_zone),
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
                        Self::set_type(
                            this,
                            index,
                            Typer::type_for_representation_vector(Operation::outputs_rep(op), (*this).graph_zone),
                            allow_narrowing,
                            is_fallback_for_unsupported_operation,
                        );
                    }
                }
            }
            OpIndexIterator::inc(&raw mut it);
        }
    }

    #[inline]
    pub unsafe fn process_block_revisit_loop_header(this: *mut Self, block: *const Block, unprocessed_index: *mut u32) {
        // Seal the current block first.
        if !<SnapshotTable<Type>>::is_sealed(&raw mut (*this).table) {
            // If we process a new block while the previous one is still unsealed, we
            // finalize it.
            let a = <SnapshotTable<Type>>::seal(&raw mut (*this).table);
            optional::<SnapshotTableSnapshot<Type>>::assign_v(
                GrowingSidetableSnapshotTableSnapshot::index(
                    &raw mut (*this).block_to_snapshot_mapping.base,
                    Block::index((*this).current_block),
                ),
                a,
            );
            (*this).current_block = std::ptr::null::<Block>();
        }
        // Collect the snapshots of all predecessors.
        ZoneVector::<SnapshotTableSnapshot<Type>>::clear(&raw mut (*this).predecessors);
        let range = Block::predecessors_iterable(block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetableSnapshotTableSnapshot::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            if pred_snapshot.base.base.base.base.base.has_value() {
                ZoneVector::<SnapshotTableSnapshot<Type>>::push_back(
                    &raw mut (*this).predecessors,
                    optional::<SnapshotTableSnapshot<Type>>::value_mut(&raw mut pred_snapshot),
                );
            } else {
                // The only case where we might not have a snapshot for the
                // predecessor is when we visit a loop header for the first time.
            }
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<Type>, 0>(
            ZoneVector::<SnapshotTableSnapshot<Type>>::begin(&raw mut (*this).predecessors),
            ZoneVector::<SnapshotTableSnapshot<Type>>::end(&raw mut (*this).predecessors),
        );
        // Start a new snapshot for this block by merging information from
        // predecessors.
        let merge_types = ProcessBlockClosure::<true> { this_: this };
        <SnapshotTable<Type>>::start_new_snapshot_with_change_callback::<ProcessBlockClosure<true>, NoChangeCallback, ()>(
            &raw mut (*this).table,
            vector_of::<ZoneVector<SnapshotTableSnapshot<Type>>, SnapshotTableSnapshot<Type>>(
                &raw mut (*this).predecessors,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_types,
            &NoChangeCallback { _empty: 0 },
        );
        // Check if the predecessor is a branch that allows us to refine a few
        // types.
        if Block::predecessor_count(block) == 1 {
            let predecessor = Block::last_predecessor(block);
            let terminator = Block::last_operation(predecessor, (*this).graph);
            let branch = Operation::try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>(terminator);
            if !branch.is_null() {
                Self::refine_types_after_branch(this, branch, block, (*branch).if_true as *const Block == block);
            }
        }
        (*this).current_block = block;
        let mut loop_needs_revisit = false;
        let op_range = Graph::operation_indices((*this).graph, block);
        let mut it = iterator_range::<OpIndexIterator>::begin_2(&raw const op_range);
        while it.ne(iterator_range::<OpIndexIterator>::end_2(&raw const op_range)) {
            let index = it.deref();
            let op = Graph::get((*this).graph, index);
            match (*op).opcode {
                Opcode::Branch
                | Opcode::Deoptimize
                | Opcode::DeoptimizeIf
                | Opcode::FrameState
                | Opcode::Return
                | Opcode::Store
                | Opcode::Retain
                | Opcode::Unreachable
                | Opcode::Switch
                | Opcode::MakeTuple
                | Opcode::MajorGCForCompilerTesting
                | Opcode::StaticAssert
                | Opcode::DebugBreak
                | Opcode::DebugPrint
                | Opcode::GlobalSet
                | Opcode::WasmIncCoverageCounter
                | Opcode::TrapIf
                | Opcode::WasmTrap
                | Opcode::CheckException => {
                    // These operations do not produce any output that needs to be typed.
                }
                Opcode::CheckTurboshaftTypeOf => {
                    Self::process_check_turboshaft_type_of(
                        this,
                        index,
                        Operation::cast_const::<CheckTurboshaftTypeOfOp>(op),
                    );
                }
                Opcode::Comparison => {
                    Self::process_comparison(this, index, Operation::cast_const::<ComparisonOp>(op));
                }
                Opcode::Constant => {
                    Self::process_constant(this, index, Operation::cast_const::<ConstantOp>(op));
                }
                Opcode::FloatBinop => {
                    Self::process_float_binop(this, index, Operation::cast_const::<FloatBinopOp>(op));
                }
                Opcode::OverflowCheckedBinop => {
                    Self::process_overflow_checked_binop(
                        this,
                        index,
                        Operation::cast_const::<OverflowCheckedBinopOp>(op),
                    );
                }
                Opcode::Projection => {
                    Self::process_projection(this, index, Operation::cast_const::<ProjectionOp>(op));
                }
                Opcode::WordBinop => {
                    Self::process_word_binop(
                        this,
                        V::<UntaggedUnionWord32>::cast_op_index(index),
                        Operation::cast_const::<WordBinopOp>(op),
                    );
                }
                Opcode::Word32PairBinop | Opcode::AtomicWord32Pair | Opcode::PendingLoopPhi => {
                    // Input graph must not contain these op codes.
                    unreachable!();
                }
                Opcode::Phi => {
                    loop_needs_revisit =
                        Self::process_loop_phi(this, index, Operation::cast_const::<PhiOp>(op)) || loop_needs_revisit;
                }
                Opcode::Goto => {
                    let gto = Operation::cast_const::<GotoOp>(op);
                    // Check if this is a backedge.
                    if Block::is_loop((*gto).destination) {
                        if Block::index((*gto).destination).lt(Block::index((*this).current_block)) {
                            Self::process_block_revisit_loop_header(this, (*gto).destination, unprocessed_index);
                        } else if Block::index((*gto).destination).eq(Block::index((*this).current_block)) {
                            // This is a single block loop. We must only revisit the current
                            // header block if we actually need to, in order to prevent
                            // infinite recursion.
                            if loop_needs_revisit {
                                Self::process_block_revisit_loop_header(this, (*gto).destination, unprocessed_index);
                            }
                        }
                    }
                }
                Opcode::LoadRootRegister => {
                    Self::set_type(
                        this,
                        index,
                        Typer::type_for_representation_vector(Operation::outputs_rep(op), (*this).graph_zone),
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
                        Self::set_type(
                            this,
                            index,
                            Typer::type_for_representation_vector(Operation::outputs_rep(op), (*this).graph_zone),
                            allow_narrowing,
                            is_fallback_for_unsupported_operation,
                        );
                    }
                }
            }
            OpIndexIterator::inc(&raw mut it);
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
pub struct ProcessBlockClosure<const REVISIT_LOOP_HEADER: bool> {
    pub this_: *mut TypeInferenceAnalysis,
}

impl<const REVISIT_LOOP_HEADER: bool> ProcessBlockClosure<REVISIT_LOOP_HEADER> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: SnapshotTableKey<Type, NoKeyData>,
        predecessors: ConstVector<Type>,
    ) -> Type {
        let mut result_type = *predecessors.index(0);
        for i in 1..predecessors.size() {
            result_type =
                Type::least_upper_bound(&raw const result_type, predecessors.index(i), (*(*this).this_).graph_zone);
        }
        result_type
    }
}

impl TypeInferenceAnalysis {
    #[inline]
    pub unsafe fn process_check_turboshaft_type_of(
        this: *mut Self,
        index: OpIndex,
        check: *const CheckTurboshaftTypeOfOp,
    ) {
        let input_type = Self::get_type(this, CheckTurboshaftTypeOfOp::input(check));
        if !Type::is_subtype_of(&raw const input_type, &raw const (*check).type_) {
            if (*check).successful {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    v8_fatal(
                        c"Checking type %s of operation %d:%s failed after it passed in a previous phase".as_ptr(),
                        rt::va!(
                            <basic_string<i8>>::c_str({
                                Type::to_string(t.p(), &raw const (*check).type_);
                                t.live()
                            }),
                            CheckTurboshaftTypeOfOp::input(check).id(),
                            <basic_string<i8>>::c_str({
                                Operation::to_string(
                                    t_2.p(),
                                    Graph::get((*this).graph, CheckTurboshaftTypeOfOp::input(check)),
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
    pub unsafe fn process_comparison(this: *mut Self, index: OpIndex, comparison: *const ComparisonOp) {
        let left_type = Self::get_type(this, ComparisonOp::left::<Any>(comparison).base);
        let right_type = Self::get_type(this, ComparisonOp::right::<Any>(comparison).base);
        let result_type = Typer::type_comparison(
            &raw const left_type,
            &raw const right_type,
            (*comparison).rep,
            (*comparison).kind,
            (*this).graph_zone,
        );
        Self::set_type(this, index, result_type, false, false);
    }

    #[inline]
    pub unsafe fn process_constant(this: *mut Self, index: OpIndex, constant: *const ConstantOp) {
        // TODO(nicohartmann): Hole and Undefined NaNs should have special types.
        // For now we track them as NaNs, but we don't optimize float constants that
        // contain NaNs.
        let type_ = Typer::type_constant((*constant).kind, (*constant).storage);
        Self::set_type(this, index, type_, false, false);
    }

    #[inline]
    pub unsafe fn process_float_binop(this: *mut Self, index: OpIndex, binop: *const FloatBinopOp) {
        let left_type = Self::get_type(this, FloatBinopOp::left(binop).base);
        let right_type = Self::get_type(this, FloatBinopOp::right(binop).base);
        let result_type =
            Typer::type_float_binop(left_type, right_type, (*binop).kind, (*binop).rep, (*this).graph_zone);
        Self::set_type(this, index, result_type, false, false);
    }

    #[inline]
    pub unsafe fn process_loop_phi(this: *mut Self, index: OpIndex, phi: *const PhiOp) -> bool {
        let old_type = Self::get_type_at_definition(this, index);
        let mut new_type = Self::compute_type_for_phi(this, phi);
        if Type::is_invalid(&raw const old_type) {
            Self::set_type(this, index, new_type, false, false);
            return true;
        }
        // If the new type is smaller, we narrow it without revisiting the loop.
        if Type::is_subtype_of(&raw const new_type, &raw const old_type) {
            let allow_narrowing = true;
            Self::set_type(this, index, new_type, allow_narrowing, false);
            return false;
        }
        // Otherwise, the new type is larger and we widen and revisit the loop.
        if !Type::is_none(&raw const old_type) {
            new_type = Self::widen(this, &raw const old_type, &raw const new_type);
        }
        Self::set_type(this, index, new_type, false, false);
        true
    }

    #[inline]
    pub unsafe fn process_overflow_checked_binop(
        this: *mut Self,
        index: OpIndex,
        binop: *const OverflowCheckedBinopOp,
    ) {
        let left_type = Self::get_type(this, OverflowCheckedBinopOp::left(binop).base);
        let right_type = Self::get_type(this, OverflowCheckedBinopOp::right(binop).base);
        let result_type = Typer::type_overflow_checked_binop(
            &raw const left_type,
            &raw const right_type,
            (*binop).kind,
            (*binop).rep,
            (*this).graph_zone,
        );
        Self::set_type(this, index, result_type, false, false);
    }

    #[inline]
    pub unsafe fn process_phi(this: *mut Self, index: OpIndex, phi: *const PhiOp) {
        let result_type = Self::compute_type_for_phi(this, phi);
        Self::set_type(this, index, result_type, false, false);
    }

    #[inline]
    pub unsafe fn process_projection(this: *mut Self, index: OpIndex, projection: *const ProjectionOp) {
        let input_type = Self::get_type(this, ProjectionOp::input(projection).base);
        rt::local!(result_type = Type::construct());
        if Type::is_none(&raw const input_type) {
            *result_type = Type::none();
        } else if Type::is_tuple(&raw const input_type) {
            let tuple = Type::as_tuple(&raw const input_type);
            *result_type = *TupleType::element(tuple, (*projection).index as i32);
        } else {
            *result_type = Typer::type_for_representation((*projection).rep);
        }
        Self::set_type(this, index, *result_type, false, false);
    }

    #[inline]
    pub unsafe fn process_word_binop(this: *mut Self, index: V<UntaggedUnionWord32>, binop: *const WordBinopOp) {
        let left_type = Self::get_type(this, WordBinopOp::left(binop).base);
        let right_type = Self::get_type(this, WordBinopOp::right(binop).base);
        let result_type =
            Typer::type_word_binop(left_type, right_type, (*binop).kind, (*binop).rep, (*this).graph_zone);
        Self::set_type(this, index.base, result_type, false, false);
    }

    #[inline]
    pub unsafe fn compute_type_for_phi(this: *mut Self, phi: *const PhiOp) -> Type {
        // Word64 values are truncated to word32 implicitly, we need to handle this
        // here.
        let maybe_truncate = ComputeTypeForPhiClosure { phi, this_: this };
        let mut result_type = ComputeTypeForPhiClosure::call(
            &raw const maybe_truncate,
            Self::get_type_or_default(
                this,
                *OperationT::<PhiOp>::inputs_const(phi as *const OperationT<PhiOp>).index(0),
                &Type::none(),
            ),
        );
        let mut i: usize = 1;
        while i < OperationT::<PhiOp>::inputs_const(phi as *const OperationT<PhiOp>).size() {
            let input_type = ComputeTypeForPhiClosure::call(
                &raw const maybe_truncate,
                Self::get_type_or_default(
                    this,
                    *OperationT::<PhiOp>::inputs_const(phi as *const OperationT<PhiOp>).index(i),
                    &Type::none(),
                ),
            );
            result_type = Type::least_upper_bound(&raw const result_type, &raw const input_type, (*this).graph_zone);
            i += 1;
        }
        result_type
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComputeTypeForPhiClosure {
    pub phi: *const PhiOp,
    pub this_: *mut TypeInferenceAnalysis,
}

impl ComputeTypeForPhiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, t: Type) -> Type {
        if Type::is_none(&raw const t) {
            return t;
        }
        if eq((*(*this).phi).rep.base, RegisterRepresentation::word32().base) {
            return Typer::truncate_word32_input(&raw const t, true, (*(*this).this_).graph_zone).base;
        }
        t
    }
}

impl TypeInferenceAnalysis {
    #[inline]
    pub unsafe fn refine_types_after_branch(
        this: *mut Self,
        branch: *const BranchOp,
        mut new_block: *const Block,
        mut then_branch: bool,
    ) {
        rt::local!(refinements, BranchRefinements);
        {
            rt::temp!(t, function_3<*mut OpIndex, Type>);
            rt::temp!(t_2, function_114);
            function_3::<*mut OpIndex, Type>::construct_2::<TypeInferenceAnalysisRefineTypesAfterBranchClosure_2>(
                t.p(),
                TypeInferenceAnalysisRefineTypesAfterBranchClosure_2 { this_: this },
            );
            BranchRefinements::construct(refinements, t.live(), {
                function_114::construct::<TypeInferenceAnalysisRefineTypesAfterBranchClosure>(
                    t_2.p(),
                    TypeInferenceAnalysisRefineTypesAfterBranchClosure {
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
        let condition = Graph::get((*this).graph, BranchOp::condition(branch).base);
        BranchRefinements::refine_types(refinements, condition, then_branch, (*this).graph_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceAnalysisRefineTypesAfterBranchClosure_2 {
    pub this_: *mut TypeInferenceAnalysis,
}

impl TypeInferenceAnalysisRefineTypesAfterBranchClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: OpIndex) -> Type {
        TypeInferenceAnalysis::get_type((*this).this_, index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceAnalysisRefineTypesAfterBranchClosure {
    pub this_: *mut TypeInferenceAnalysis,
    pub new_block: *mut *const Block,
    pub then_branch: *mut bool,
}

impl TypeInferenceAnalysisRefineTypesAfterBranchClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: OpIndex, refined_type: *const Type) {
        TypeInferenceAnalysis::refine_operation_type(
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
    pub unsafe fn refine_operation_type(
        this: *mut Self,
        new_block: *const Block,
        op: OpIndex,
        type_: *const Type,
        case_for_tracing: i8,
    ) {
        let mut key_opt =
            *GrowingOpIndexSidetable::<OptionalTypeSnapshotTableKey>::index(&raw mut (*this).op_to_key_mapping, op);
        <SnapshotTable<Type>>::set_type(
            &raw mut (*this).table,
            *OptionalTypeSnapshotTableKey::deref_mut(&raw mut key_opt),
            *type_,
        );
        // TODO(nicohartmann@): One could push the refined type deeper into the
        // operations.
    }

    #[inline]
    pub unsafe fn set_type(
        this: *mut Self,
        index: OpIndex,
        result_type: Type,
        allow_narrowing: bool,
        is_fallback_for_unsupported_operation: bool,
    ) {
        let mut key_opt =
            *GrowingOpIndexSidetable::<OptionalTypeSnapshotTableKey>::index(&raw mut (*this).op_to_key_mapping, index);
        if key_opt.to_bool() {
            <SnapshotTable<Type>>::set_type(
                &raw mut (*this).table,
                *OptionalTypeSnapshotTableKey::deref_mut(&raw mut key_opt),
                result_type,
            );
            *GrowingOpIndexSidetable::<Type>::index(&raw mut (*this).types, index) = result_type;
        } else {
            let key = <SnapshotTable<Type>>::new_key_2::<16>(&raw mut (*this).table, Type::none());
            OptionalTypeSnapshotTableKey::assign_v(
                GrowingOpIndexSidetable::<OptionalTypeSnapshotTableKey>::index(
                    &raw mut (*this).op_to_key_mapping,
                    index,
                ),
                key,
            );
            <SnapshotTable<Type>>::set_type(&raw mut (*this).table, key, result_type);
            *GrowingOpIndexSidetable::<Type>::index(&raw mut (*this).types, index) = result_type;
        }
        if is_fallback_for_unsupported_operation {
            // TODO(nicohartmann@): Remove the fallback case once all operations are
            // supported.
        }
    }

    #[inline]
    pub unsafe fn get_type_or_invalid(this: *mut Self, index: OpIndex) -> Type {
        let mut key =
            *GrowingOpIndexSidetable::<OptionalTypeSnapshotTableKey>::index(&raw mut (*this).op_to_key_mapping, index);
        if key.to_bool() {
            return *<SnapshotTable<Type>>::get(
                &raw const (*this).table,
                *OptionalTypeSnapshotTableKey::deref_mut(&raw mut key),
            );
        }
        Type::invalid()
    }

    #[inline]
    pub unsafe fn get_type_or_default(this: *mut Self, index: OpIndex, default_type: *const Type) -> Type {
        let t = Self::get_type_or_invalid(this, index);
        if Type::is_invalid(&raw const t) {
            return *default_type;
        }
        t
    }

    #[inline]
    pub unsafe fn get_type(this: *mut Self, index: OpIndex) -> Type {
        let t = Self::get_type_or_invalid(this, index);
        if Type::is_invalid(&raw const t) {
            // TODO(nicohartmann@): This is a fallback mechanism as long as not all
            // operations are properly typed. Remove this once typing is complete.
            let op = Graph::get((*this).graph, index);
            return Typer::type_for_representation_vector(Operation::outputs_rep(op), (*this).graph_zone);
        }
        t
    }

    #[inline]
    pub unsafe fn get_type_at_definition(this: *const Self, index: OpIndex) -> Type {
        *GrowingOpIndexSidetable::<Type>::index_const(&raw const (*this).types, index)
    }

    #[inline]
    pub unsafe fn widen(this: *mut Self, old_type: *const Type, new_type: *const Type) -> Type {
        if Type::is_any(new_type) {
            return *new_type;
        }
        // We might have to relax this eventually and widen different types.
        match Type::kind(old_type) {
            TypeKind::Word32 => {
                // TODO(nicohartmann@): Reevaluate whether exponential widening is
                // better here.
                //
                // return WordOperationTyper<32>::widen_exponential(old_type.as_word32(),
                // new_type.as_word32(), graph_zone);
                WordOperationTyper::<32>::widen_maximal(
                    Type::as_word32(old_type),
                    Type::as_word32(new_type),
                    (*this).graph_zone,
                )
                .base
            }
            TypeKind::Word64 => {
                // TODO(nicohartmann@): Reevaluate whether exponential widening is
                // better here.
                //
                // return WordOperationTyper<64>::widen_exponential(old_type.as_word64(),
                // new_type.as_word64(), graph_zone);
                WordOperationTyper::<64>::widen_maximal(
                    Type::as_word64(old_type),
                    Type::as_word64(new_type),
                    (*this).graph_zone,
                )
                .base
            }
            TypeKind::Float32 => {
                // TODO(nicohartmann@): Implement proper widening.
                FloatType::<32>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base
            }
            TypeKind::Float64 => {
                // TODO(nicohartmann@): Implement proper widening.
                FloatType::<64>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base
            }
            _ => {
                // TODO(nicohartmann@): Handle remaining cases.
                unreachable!()
            }
        }
    }
}

impl<const REVISIT_LOOP_HEADER: bool> Call_2<Type, ()> for ProcessBlockClosure<REVISIT_LOOP_HEADER> {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: SnapshotTableKey<Type, NoKeyData>, predecessors: ConstVector<Type>) -> Type {
        ProcessBlockClosure::<REVISIT_LOOP_HEADER>::call(this, p1, predecessors)
    }
}

impl Call<OpIndex, Type, 0, (), 0> for TypeInferenceAnalysisRefineTypesAfterBranchClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: OpIndex) -> Type {
        TypeInferenceAnalysisRefineTypesAfterBranchClosure_2::call(this, index)
    }
}

impl scope::Call<OpIndex, *const Type> for TypeInferenceAnalysisRefineTypesAfterBranchClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: OpIndex, refined_type: *const Type) {
        TypeInferenceAnalysisRefineTypesAfterBranchClosure::call(this, index, refined_type)
    }
}
