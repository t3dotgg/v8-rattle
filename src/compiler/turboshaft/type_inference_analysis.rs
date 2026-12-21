// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-inference-analysis.h

use crate::lib::algorithm::reverse;
use crate::lib::functional::{__policy_storage, function_2, function_5};
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::string::string;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::vector::{Vector, vector_of};
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, OpIndex, V, Word};
use crate::src::compiler::turboshaft::operations::{
    BranchOp, CheckTurboshaftTypeOfOp, ComparisonOp, ConstantOp, FloatBinopOp, GotoOp, Opcode, OperationT,
    OverflowCheckedBinopOp, PhiOp, ProjectionOp, WordBinopOp,
};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, eq};
use crate::src::compiler::turboshaft::sidetable::{GrowingBlockSidetable, GrowingOpIndexSidetable};
use crate::src::compiler::turboshaft::snapshot_table::{
    NoChangeCallback, NoKeyData, SnapshotTable, SnapshotTableKey, SnapshotTableSnapshot,
};
use crate::src::compiler::turboshaft::typer::{BranchRefinements, Typer, WordOperationTyper};
use crate::src::compiler::turboshaft::types::{Float32Type, Float64Type, FloatTypeSpecial, Type, TypeKind};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

#[cfg(not(feature = "libv8.so"))]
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
    pub graph: Ptr<Graph>,
    pub types: GrowingOpIndexSidetable<Type>,
    pub table: SnapshotTable<Type>,
    pub current_block: Ptr<Block>,
    pub op_to_key_mapping: GrowingOpIndexSidetable<optional_3<SnapshotTableKey<Type, NoKeyData>>>,
    pub block_to_snapshot_mapping: GrowingBlockSidetable<optional_3<SnapshotTableSnapshot<Type>>>,
    /// {predecessors} is used during merging, but we use an instance variable for
    /// it, in order to save memory and not reallocate it for each merge.
    pub predecessors: ZoneVector<SnapshotTableSnapshot<Type>>,
    pub graph_zone: Ptr<Zone>,
}

impl TypeInferenceAnalysis {
    #[inline]
    pub unsafe fn destroy(&self) { self.table.destroy::<16, 16>(); }

    #[inline]
    pub unsafe fn construct(&self, graph: Ptr<Graph>, phase_zone: Ptr<Zone>) {
        self.m().graph = graph;
        self.m().types = {
            rt::local!(t, Type);
            GrowingOpIndexSidetable::<Type>::with_size(
                graph.op_id_count() as usize,
                {
                    t.construct();
                    t
                },
                graph.graph_zone(),
                graph,
            )
        };
        self.table.construct(phase_zone);
        self.m().current_block = Ptr::null();
        self.m().op_to_key_mapping =
            GrowingOpIndexSidetable::<optional_3<SnapshotTableKey<Type, NoKeyData>>>::new(phase_zone, graph);
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            graph.block_count() as usize,
            optional_3::<SnapshotTableSnapshot<Type>>::from_nullopt_t(NULLOPT),
            phase_zone,
        );
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<Type>>::new(phase_zone);
        self.m().graph_zone = graph.graph_zone();
    }

    #[inline]
    pub unsafe fn run(&self, ret: Ptr<GrowingOpIndexSidetable<Type>>) {
        let mut unprocessed_index: u32 = 0;
        while unprocessed_index < self.graph.block_count() {
            let block_index = BlockIndex::with_id(unprocessed_index);
            unprocessed_index = unprocessed_index.wrapping_add(1);
            let block = self.graph.get_block_index(block_index);
            self.process_block_no_revisit_loop_header(block, unprocessed_index.p());
        }
        ret.construct_move(self.types.p());
    }

    #[inline]
    pub unsafe fn process_block_no_revisit_loop_header(&self, block: Ptr<Block>, unprocessed_index: Ptr<u32>) {
        // DCHECK_IMPLIES(revisit_loop_header, block.is_loop());
        // Seal the current block first.
        // DCHECK_NULL(current_block);
        if !self.table.is_sealed() {
            // If we process a new block while the previous one is still unsealed, we
            // finalize it.
            // DCHECK_NOT_NULL(current_block);
            // DCHECK(current_block->index().valid());
            let a = self.table.seal();
            self.block_to_snapshot_mapping.index(self.current_block.index()).assign_value(a);
            self.m().current_block = Ptr::null();
        }
        // Collect the snapshots of all predecessors.
        self.predecessors.clear();
        let range = block.predecessors_iterable();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let pred_snapshot = *self.block_to_snapshot_mapping.index(pred.index());
            if pred_snapshot.base.base.base.base.base.has_value() {
                self.predecessors.push_back_copy(pred_snapshot.value_mut());
            } else {
                // The only case where we might not have a snapshot for the
                // predecessor is when we visit a loop header for the first time.
                // DCHECK(block.is_loop() && pred == block.last_predecessor() && !revisit_loop_header);
            }
            begin.inc();
        }
        reverse(self.predecessors.begin_mut(), self.predecessors.end_mut());
        // Start a new snapshot for this block by merging information from
        // predecessors.
        {
            let merge_types = move |_: SnapshotTableKey<Type, NoKeyData>, predecessors: Vector<Type>| -> Type {
                // DCHECK_GT(predecessors.size(), 0);
                let mut result_type = *predecessors.index(0);
                for i in 1..predecessors.size() {
                    result_type = Type::least_upper_bound(result_type.p(), predecessors.index(i), self.graph_zone);
                }
                result_type
            };
            self.table.start_new_snapshot_closure_no_change_callback(
                vector_of(self.predecessors.p()).to_vector(),
                merge_types,
                Ptr::to(&mut NoChangeCallback { _empty: 0 }),
            );
        }
        // Check if the predecessor is a branch that allows us to refine a few
        // types.
        // DCHECK_IMPLIES(revisit_loop_header, block.predecessor_count() == 2);
        if block.predecessor_count() == 1 {
            let predecessor = block.last_predecessor();
            let terminator = predecessor.last_operation(self.graph);
            let branch = terminator.try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>();
            if !branch.is_null() {
                // DCHECK(branch->if_true == &block || branch->if_false == &block);
                self.refine_types_after_branch(branch, block, branch.if_true == block);
            }
        }
        self.m().current_block = block;
        let op_range = self.graph.operation_indices(block);
        let it = op_range.begin();
        while it.ne(op_range.end()) {
            let index = it.deref();
            let op = self.graph.get(index);
            match op.opcode {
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
                    // DCHECK_EQ(0, op.outputs_rep().size());
                }
                Opcode::CheckTurboshaftTypeOf => {
                    self.process_check_turboshaft_type_of(index, (*op).cast::<CheckTurboshaftTypeOfOp>());
                }
                Opcode::Comparison => {
                    self.process_comparison(index, (*op).cast::<ComparisonOp>());
                }
                Opcode::Constant => {
                    self.process_constant(index, (*op).cast::<ConstantOp>());
                }
                Opcode::FloatBinop => {
                    self.process_float_binop(index, (*op).cast::<FloatBinopOp>());
                }
                Opcode::OverflowCheckedBinop => {
                    self.process_overflow_checked_binop(index, (*op).cast::<OverflowCheckedBinopOp>());
                }
                Opcode::Projection => {
                    self.process_projection(index, (*op).cast::<ProjectionOp>());
                }
                Opcode::WordBinop => {
                    self.process_word_binop(V::cast_op_index(index), (*op).cast::<WordBinopOp>());
                }
                Opcode::Word32PairBinop | Opcode::AtomicWord32Pair | Opcode::PendingLoopPhi => {
                    // Input graph must not contain these op codes.
                    unreachable!();
                }
                Opcode::Phi => {
                    self.process_phi(index, (*op).cast::<PhiOp>());
                }
                Opcode::Goto => {
                    let gto = (*op).cast::<GotoOp>();
                    // Check if this is a backedge.
                    if gto.destination.is_loop() {
                        if gto.destination.index().lt(self.current_block.index()) {
                            self.process_block_revisit_loop_header(gto.destination, unprocessed_index);
                        } else if gto.destination.index().eq(self.current_block.index()) {
                            // This is a single block loop. We must only revisit the current
                            // header block if we actually need to, in order to prevent
                            // infinite recursion.
                            self.process_block_revisit_loop_header(gto.destination, unprocessed_index);
                        }
                    }
                }
                Opcode::LoadRootRegister => {
                    self.set_type(
                        index,
                        Typer::type_for_representation_vector(op.outputs_rep(), self.graph_zone),
                        false,
                        false,
                    );
                }
                _ => {
                    // TODO(nicohartmann@): Support remaining operations. For now we
                    // compute fallback types.
                    if op.outputs_rep().size() > 0 {
                        let allow_narrowing = false;
                        let is_fallback_for_unsupported_operation = true;
                        self.set_type(
                            index,
                            Typer::type_for_representation_vector(op.outputs_rep(), self.graph_zone),
                            allow_narrowing,
                            is_fallback_for_unsupported_operation,
                        );
                    }
                }
            }
            it.inc();
        }
    }

    #[inline]
    pub unsafe fn process_block_revisit_loop_header(&self, block: Ptr<Block>, unprocessed_index: Ptr<u32>) {
        // DCHECK_IMPLIES(revisit_loop_header, block.is_loop());
        // Seal the current block first.
        // DCHECK_NULL(current_block);
        if !self.table.is_sealed() {
            // If we process a new block while the previous one is still unsealed, we
            // finalize it.
            // DCHECK_NOT_NULL(current_block);
            // DCHECK(current_block->index().valid());
            let a = self.table.seal();
            self.block_to_snapshot_mapping.index(self.current_block.index()).assign_value(a);
            self.m().current_block = Ptr::null();
        }
        // Collect the snapshots of all predecessors.
        self.predecessors.clear();
        let range = block.predecessors_iterable();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let pred_snapshot = *self.block_to_snapshot_mapping.index(pred.index());
            if pred_snapshot.base.base.base.base.base.has_value() {
                self.predecessors.push_back_copy(pred_snapshot.value_mut());
            } else {
                // The only case where we might not have a snapshot for the
                // predecessor is when we visit a loop header for the first time.
                // DCHECK(block.is_loop() && pred == block.last_predecessor() && !revisit_loop_header);
            }
            begin.inc();
        }
        reverse(self.predecessors.begin_mut(), self.predecessors.end_mut());
        // Start a new snapshot for this block by merging information from
        // predecessors.
        {
            let merge_types = move |_: SnapshotTableKey<Type, NoKeyData>, predecessors: Vector<Type>| -> Type {
                // DCHECK_GT(predecessors.size(), 0);
                let mut result_type = *predecessors.index(0);
                for i in 1..predecessors.size() {
                    result_type = Type::least_upper_bound(result_type.p(), predecessors.index(i), self.graph_zone);
                }
                result_type
            };
            self.table.start_new_snapshot_closure_no_change_callback(
                vector_of(self.predecessors.p()).to_vector(),
                merge_types,
                Ptr::to(&mut NoChangeCallback { _empty: 0 }),
            );
        }
        // Check if the predecessor is a branch that allows us to refine a few
        // types.
        // DCHECK_IMPLIES(revisit_loop_header, block.predecessor_count() == 2);
        if block.predecessor_count() == 1 {
            let predecessor = block.last_predecessor();
            let terminator = predecessor.last_operation(self.graph);
            let branch = terminator.try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>();
            if !branch.is_null() {
                // DCHECK(branch->if_true == &block || branch->if_false == &block);
                self.refine_types_after_branch(branch, block, branch.if_true == block);
            }
        }
        self.m().current_block = block;
        let mut loop_needs_revisit = false;
        let op_range = self.graph.operation_indices(block);
        let it = op_range.begin();
        while it.ne(op_range.end()) {
            let index = it.deref();
            let op = self.graph.get(index);
            match op.opcode {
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
                    // DCHECK_EQ(0, op.outputs_rep().size());
                }
                Opcode::CheckTurboshaftTypeOf => {
                    self.process_check_turboshaft_type_of(index, (*op).cast::<CheckTurboshaftTypeOfOp>());
                }
                Opcode::Comparison => {
                    self.process_comparison(index, (*op).cast::<ComparisonOp>());
                }
                Opcode::Constant => {
                    self.process_constant(index, (*op).cast::<ConstantOp>());
                }
                Opcode::FloatBinop => {
                    self.process_float_binop(index, (*op).cast::<FloatBinopOp>());
                }
                Opcode::OverflowCheckedBinop => {
                    self.process_overflow_checked_binop(index, (*op).cast::<OverflowCheckedBinopOp>());
                }
                Opcode::Projection => {
                    self.process_projection(index, (*op).cast::<ProjectionOp>());
                }
                Opcode::WordBinop => {
                    self.process_word_binop(V::cast_op_index(index), (*op).cast::<WordBinopOp>());
                }
                Opcode::Word32PairBinop | Opcode::AtomicWord32Pair | Opcode::PendingLoopPhi => {
                    // Input graph must not contain these op codes.
                    unreachable!();
                }
                Opcode::Phi => {
                    loop_needs_revisit = self.process_loop_phi(index, (*op).cast::<PhiOp>()) || loop_needs_revisit;
                }
                Opcode::Goto => {
                    let gto = (*op).cast::<GotoOp>();
                    // Check if this is a backedge.
                    if gto.destination.is_loop() {
                        if gto.destination.index().lt(self.current_block.index()) {
                            self.process_block_revisit_loop_header(gto.destination, unprocessed_index);
                        } else if gto.destination.index().eq(self.current_block.index()) {
                            // This is a single block loop. We must only revisit the current
                            // header block if we actually need to, in order to prevent
                            // infinite recursion.
                            if loop_needs_revisit {
                                self.process_block_revisit_loop_header(gto.destination, unprocessed_index);
                            }
                        }
                    }
                }
                Opcode::LoadRootRegister => {
                    self.set_type(
                        index,
                        Typer::type_for_representation_vector(op.outputs_rep(), self.graph_zone),
                        false,
                        false,
                    );
                }
                _ => {
                    // TODO(nicohartmann@): Support remaining operations. For now we
                    // compute fallback types.
                    if op.outputs_rep().size() > 0 {
                        let allow_narrowing = false;
                        let is_fallback_for_unsupported_operation = true;
                        self.set_type(
                            index,
                            Typer::type_for_representation_vector(op.outputs_rep(), self.graph_zone),
                            allow_narrowing,
                            is_fallback_for_unsupported_operation,
                        );
                    }
                }
            }
            it.inc();
        }
        if loop_needs_revisit {
            // This is a loop header and the loop body needs to be revisited. Reset
            // {unprocessed_index} to the loop header's successor.
            *unprocessed_index.m() = (*unprocessed_index).min(block.index().id().wrapping_add(1));
        }
    }

    #[inline]
    pub unsafe fn process_check_turboshaft_type_of(&self, index: OpIndex, check: Ptr<CheckTurboshaftTypeOfOp>) {
        let input_type = self.get_type(check.input());
        if !input_type.is_subtype_of(check.type_.p()) {
            if check.successful {
                {
                    rt::temp!(t, string);
                    check.type_.to_string(t.p());
                    let a = t.live().c_str();
                    let a_2 = check.input().id();
                    rt::temp!(t_2, string);
                    self.graph.get(check.input()).to_string(t_2.p());
                    v8_fatal(
                        c"Checking type %s of operation %d:%s failed after it passed in a previous phase".p(),
                        rt::va!(a, a_2, t_2.live().c_str()),
                    )
                }
            }
        }
    }

    #[inline]
    pub unsafe fn process_comparison(&self, index: OpIndex, comparison: Ptr<ComparisonOp>) {
        let left_type = self.get_type(comparison.left::<Any>().base);
        let right_type = self.get_type(comparison.right::<Any>().base);
        let result_type =
            Typer::type_comparison(left_type.p(), right_type.p(), comparison.rep, comparison.kind, self.graph_zone);
        self.set_type(index, result_type, false, false);
    }

    #[inline]
    pub unsafe fn process_constant(&self, index: OpIndex, constant: Ptr<ConstantOp>) {
        // TODO(nicohartmann): Hole and Undefined NaNs should have special types.
        // For now we track them as NaNs, but we don't optimize float constants that
        // contain NaNs.
        let type_ = Typer::type_constant(constant.kind, constant.storage);
        self.set_type(index, type_, false, false);
    }

    #[inline]
    pub unsafe fn process_float_binop(&self, index: OpIndex, binop: Ptr<FloatBinopOp>) {
        let left_type = self.get_type(binop.left().base);
        let right_type = self.get_type(binop.right().base);
        let result_type = Typer::type_float_binop(left_type, right_type, binop.kind, binop.rep, self.graph_zone);
        self.set_type(index, result_type, false, false);
    }

    #[inline]
    pub unsafe fn process_loop_phi(&self, index: OpIndex, phi: Ptr<PhiOp>) -> bool {
        let old_type = self.get_type_at_definition(index);
        let mut new_type = self.compute_type_for_phi(phi);
        if old_type.is_invalid() {
            self.set_type(index, new_type, false, false);
            return true;
        }
        // If the new type is smaller, we narrow it without revisiting the loop.
        if new_type.is_subtype_of(old_type.p()) {
            let allow_narrowing = true;
            self.set_type(index, new_type, allow_narrowing, false);
            return false;
        }
        // Otherwise, the new type is larger and we widen and revisit the loop.
        if !old_type.is_none() {
            new_type = self.widen(old_type.p(), new_type.p());
        }
        self.set_type(index, new_type, false, false);
        true
    }

    #[inline]
    pub unsafe fn process_overflow_checked_binop(&self, index: OpIndex, binop: Ptr<OverflowCheckedBinopOp>) {
        let left_type = self.get_type(binop.left().base);
        let right_type = self.get_type(binop.right().base);
        let result_type =
            Typer::type_overflow_checked_binop(left_type.p(), right_type.p(), binop.kind, binop.rep, self.graph_zone);
        self.set_type(index, result_type, false, false);
    }

    #[inline]
    pub unsafe fn process_phi(&self, index: OpIndex, phi: Ptr<PhiOp>) {
        let result_type = self.compute_type_for_phi(phi);
        self.set_type(index, result_type, false, false);
    }

    #[inline]
    pub unsafe fn process_projection(&self, index: OpIndex, projection: Ptr<ProjectionOp>) {
        let input_type = self.get_type(projection.input().base);
        rt::local!(result_type = Type::construct());
        if input_type.is_none() {
            *result_type.m() = Type::none();
        } else if input_type.is_tuple() {
            let tuple = input_type.as_tuple();
            rt::dcheck!((projection.index as i32) < tuple.size());
            *result_type.m() = *tuple.element(projection.index as i32);
            rt::dcheck!(result_type.is_subtype_of(Ptr::to(&mut Typer::type_for_representation(projection.rep))));
        } else {
            *result_type.m() = Typer::type_for_representation(projection.rep);
        }
        self.set_type(index, *result_type, false, false);
    }

    #[inline]
    pub unsafe fn process_word_binop(&self, index: V<Word>, binop: Ptr<WordBinopOp>) {
        let left_type = self.get_type(binop.left().base);
        let right_type = self.get_type(binop.right().base);
        let result_type = Typer::type_word_binop(left_type, right_type, binop.kind, binop.rep, self.graph_zone);
        self.set_type(index.base, result_type, false, false);
    }

    #[inline]
    pub unsafe fn compute_type_for_phi(&self, phi: Ptr<PhiOp>) -> Type {
        // Word64 values are truncated to word32 implicitly, we need to handle this
        // here.
        let maybe_truncate = move |t: Type| -> Type {
            if t.is_none() {
                return t;
            }
            if eq(phi.rep.base, RegisterRepresentation::word32().base) {
                return Typer::truncate_word32_input(t.p(), true, self.graph_zone).base;
            }
            t
        };
        let mut result_type: Type =
            maybe_truncate(self.get_type_or_default(*phi.inputs_phi_op().index(0), Ptr::to(&mut Type::none())));
        let mut i: usize = 1;
        while i < phi.inputs_phi_op().size() {
            let input_type: Type =
                maybe_truncate(self.get_type_or_default(*phi.inputs_phi_op().index(i), Ptr::to(&mut Type::none())));
            result_type = Type::least_upper_bound(result_type.p(), input_type.p(), self.graph_zone);
            i += 1;
        }
        result_type
    }

    #[inline]
    pub unsafe fn refine_types_after_branch(&self, branch: Ptr<BranchOp>, new_block: Ptr<Block>, then_branch: bool) {
        rt::object!(
            refinements = BranchRefinements::construct(
                Ptr::to(
                    &mut rt::scoped::<function_2<*mut OpIndex, Type>>(rt::function!(
                        move |index: *mut OpIndex| -> Type {
                            let index = *index;
                            self.get_type(index)
                        }
                    ))
                    .0
                ),
                Ptr::to(
                    &mut rt::scoped::<function_5<*const __policy_storage, *mut OpIndex, *const Type>>(rt::function!(
                        move |index: *mut OpIndex, refined_type: Ptr<Type>| {
                            let index = *index;
                            self.refine_operation_type(
                                new_block,
                                index,
                                refined_type,
                                if then_branch { b'T' as i8 } else { b'F' as i8 },
                            );
                        }
                    ))
                    .0
                )
            )
        );
        // Inspect branch condition.
        let condition = self.graph.get(branch.condition().base);
        refinements.refine_types(condition, then_branch, self.graph_zone);
    }

    #[inline]
    pub unsafe fn refine_operation_type(
        &self,
        new_block: Ptr<Block>,
        op: OpIndex,
        type_: Ptr<Type>,
        case_for_tracing: i8,
    ) {
        rt::dcheck!(op.valid());
        rt::dcheck!(!type_.is_invalid());
        let key_opt = *self.op_to_key_mapping.index_mut(op);
        // DCHECK(key_opt.has_value());
        self.table.set(*key_opt.deref_mut_2(), *type_);
        // TODO(nicohartmann@): One could push the refined type deeper into the
        // operations.
    }

    #[inline]
    pub unsafe fn set_type(
        &self,
        index: OpIndex,
        result_type: Type,
        allow_narrowing: bool,
        is_fallback_for_unsupported_operation: bool,
    ) {
        rt::dcheck!(!result_type.is_invalid());
        let key_opt = *self.op_to_key_mapping.index_mut(index);
        if key_opt.to_bool() {
            self.table.set(*key_opt.deref_mut_2(), result_type);
            *self.types.index_mut(index).m() = result_type;
        } else {
            let key = self.table.new_key_2::<16>(Type::none());
            self.op_to_key_mapping.index_mut(index).assign_value_3(key);
            self.table.set(key, result_type);
            *self.types.index_mut(index).m() = result_type;
        }
        if is_fallback_for_unsupported_operation {
            // TODO(nicohartmann@): Remove the fallback case once all operations are
            // supported.
        }
    }

    #[inline]
    pub unsafe fn get_type_or_invalid(&self, index: OpIndex) -> Type {
        let key = *self.op_to_key_mapping.index_mut(index);
        if key.to_bool() {
            return *self.table.get(*key.deref_mut_2());
        }
        Type::invalid()
    }

    #[inline]
    pub unsafe fn get_type_or_default(&self, index: OpIndex, default_type: Ptr<Type>) -> Type {
        let t = self.get_type_or_invalid(index);
        if t.is_invalid() {
            return *default_type;
        }
        t
    }

    #[inline]
    pub unsafe fn get_type(&self, index: OpIndex) -> Type {
        let t = self.get_type_or_invalid(index);
        if t.is_invalid() {
            // TODO(nicohartmann@): This is a fallback mechanism as long as not all
            // operations are properly typed. Remove this once typing is complete.
            let op = self.graph.get(index);
            return Typer::type_for_representation_vector(op.outputs_rep(), self.graph_zone);
        }
        t
    }

    #[inline]
    pub unsafe fn get_type_at_definition(&self, index: OpIndex) -> Type { *self.types.index(index) }

    #[inline]
    pub unsafe fn widen(&self, old_type: Ptr<Type>, new_type: Ptr<Type>) -> Type {
        if new_type.is_any() {
            return *new_type;
        }
        // We might have to relax this eventually and widen different types.
        rt::dcheck!(old_type.kind() == new_type.kind());
        match old_type.kind() {
            TypeKind::Word32 => {
                // TODO(nicohartmann@): Reevaluate whether exponential widening is
                // better here.
                //
                // return WordOperationTyper<32>::widen_exponential(old_type.as_word32(),
                // new_type.as_word32(), graph_zone);
                WordOperationTyper::<32>::widen_maximal(old_type.as_word32(), new_type.as_word32(), self.graph_zone)
                    .base
            }
            TypeKind::Word64 => {
                // TODO(nicohartmann@): Reevaluate whether exponential widening is
                // better here.
                //
                // return WordOperationTyper<64>::widen_exponential(old_type.as_word64(),
                // new_type.as_word64(), graph_zone);
                WordOperationTyper::<64>::widen_maximal(old_type.as_word64(), new_type.as_word64(), self.graph_zone)
                    .base
            }
            TypeKind::Float32 => {
                // TODO(nicohartmann@): Implement proper widening.
                Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base
            }
            TypeKind::Float64 => {
                // TODO(nicohartmann@): Implement proper widening.
                Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base
            }
            _ => {
                // TODO(nicohartmann@): Handle remaining cases.
                unreachable!()
            }
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/type_inference_analysis.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
