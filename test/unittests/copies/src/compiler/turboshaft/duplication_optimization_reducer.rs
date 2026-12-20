// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/duplication-optimization-reducer.h

use crate::src::base::template_meta_programming::list::list1;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducerDuplicationOptimizationReducer,
    GraphEmitterDuplicationOptimizationReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{Any, ConstOrVWord32, None_, OpIndex, UntaggedUnionWord32, V, WordWithBits};
use crate::src::compiler::turboshaft::operations::{
    BranchOp, ComparisonOp, Operation, OperationT, SelectOp, ShiftOp, WordBinopOp, WordBinopOpKind,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapterDuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::DisableValueNumbering;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerDuplicationOptimizationReducer;

impl DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_index: V<None_>, branch: *const BranchOp) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond = Graph::get(
                AssemblerDuplicationOptimizationReducer::input_graph(Self::asm::<
                    AssemblerDuplicationOptimizationReducer,
                >(this)),
                BranchOp::condition(branch).base,
            );
            let mut new_cond = V::<WordWithBits<32>>::new();
            if !Self::maybe_duplicate_cond(this, cond, BranchOp::condition(branch).base, &raw mut new_cond) {
                break 'no_change;
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitterDuplicationOptimizationReducer>>::branch_word32(&raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDuplicationOptimizationReducer>>, new_cond, GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>::map_to_new_graph(&raw const (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack, (*branch).if_true), GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>::map_to_new_graph(&raw const (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack, (*branch).if_false), (*branch).hint);
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapterDuplicationOptimizationReducer::reduce_input_graph_branch_3::<
            AssemblerDuplicationOptimizationReducer,
            list1,
        >(
            this as *mut UniformReducerAdapterDuplicationOptimizationReducer, ig_index.base, branch
        ))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_select(this: *mut Self, ig_index: V<Any>, select: *const SelectOp) -> V<Any> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond = Graph::get(
                AssemblerDuplicationOptimizationReducer::input_graph(Self::asm::<
                    AssemblerDuplicationOptimizationReducer,
                >(this)),
                SelectOp::cond(select).base,
            );
            let mut new_cond = V::<WordWithBits<32>>::new();
            if !Self::maybe_duplicate_cond(this, cond, SelectOp::cond(select).base, &raw mut new_cond) {
                break 'no_change;
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitterDuplicationOptimizationReducer>>::select::<Any, Any>(&raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDuplicationOptimizationReducer>>, ConstOrVWord32::from_v(new_cond), GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>::map_to_new_graph_v_any(&raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack, SelectOp::vtrue(select), -1), GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>::map_to_new_graph_v_any(&raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack, SelectOp::vfalse(select), -1), (*select).rep, (*select).hint, (*select).implem);
        }
        V::from_op_index(UniformReducerAdapterDuplicationOptimizationReducer::reduce_input_graph_select_4::<
            AssemblerDuplicationOptimizationReducer,
            list1,
        >(
            this as *mut UniformReducerAdapterDuplicationOptimizationReducer, ig_index.base, select
        ))
    }

    #[inline]
    pub unsafe fn maybe_sink_comparison(
        this: *mut Self,
        comp: *const ComparisonOp,
        input_idx: OpIndex,
    ) -> V<WordWithBits<32>> {
        // Only for the first use of the comparison in the output graph (further
        // uses are handled by MaybeDuplicateComparison). We cannot require the
        // comparison to have a single use in the input graph, since its other
        // uses are often dead (for instance, a Phi that is not emitted).
        let output_idx = GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_duplication_optimization_reducer_no_can_be_invalid(&raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack, input_idx, -1);
        let output_op = AssemblerDuplicationOptimizationReducer::get(
            Self::asm::<AssemblerDuplicationOptimizationReducer>(this),
            output_idx,
        );
        if !Operation::is::<{ OperationT::<ComparisonOp>::OPCODE as u8 }>(output_op)
            || !(*output_op).saturated_use_count.is(0)
        {
            return V::new();
        }
        // Not if the comparison is in the current block: the InstructionSelector
        // can then combine it with the branch.
        let current_block = AssemblerDuplicationOptimizationReducer::current_block(Self::asm::<
            AssemblerDuplicationOptimizationReducer,
        >(this)) as *const Block;
        if output_idx.id() >= Block::begin(current_block).id() {
            return V::new();
        }
        // Not into a loop header, where the comparison would be recomputed at each
        // iteration. (At this point, a loop header only has its forward
        // predecessor: its back edge is added later.)
        if Block::is_loop(current_block) {
            return V::new();
        }
        // If the comparison is in the single predecessor of the current block, the
        // live ranges of its inputs are barely extended. Otherwise, as for
        // duplication (see maybe_can_duplicate_generic_binop), not if both inputs are
        // only used by the comparison: this would keep 2 values alive instead of
        // 1, possibly across a loop.
        let predecessor = Block::last_predecessor(current_block) as *const Block;
        let in_predecessor = !predecessor.is_null()
            && Block::neighboring_predecessor(predecessor).is_null()
            && Block::contains(predecessor, output_idx);
        if !in_predecessor
            && (*Graph::get(
                AssemblerDuplicationOptimizationReducer::input_graph(Self::asm::<
                    AssemblerDuplicationOptimizationReducer,
                >(this)),
                ComparisonOp::left::<Any>(comp).base,
            ))
            .saturated_use_count
            .is(1)
            && (*Graph::get(
                AssemblerDuplicationOptimizationReducer::input_graph(Self::asm::<
                    AssemblerDuplicationOptimizationReducer,
                >(this)),
                ComparisonOp::right::<Any>(comp).base,
            ))
            .saturated_use_count
            .is(1)
        {
            return V::new();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::from_assembler(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitterDuplicationOptimizationReducer>>::comparison(&raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDuplicationOptimizationReducer>>, GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>::map_to_new_graph_v_any(&raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack, ComparisonOp::left::<Any>(comp), -1).base, GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>::map_to_new_graph_v_any(&raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack, ComparisonOp::right::<Any>(comp), -1).base, (*comp).kind, (*comp).rep)
    }

    #[inline]
    pub unsafe fn maybe_can_duplicate_generic_binop(
        this: *mut Self,
        input_idx: OpIndex,
        left: OpIndex,
        right: OpIndex,
    ) -> bool {
        if (*Graph::get(
            AssemblerDuplicationOptimizationReducer::input_graph(Self::asm::<AssemblerDuplicationOptimizationReducer>(
                this,
            )),
            left,
        ))
        .saturated_use_count
        .is(1)
            && (*Graph::get(
                AssemblerDuplicationOptimizationReducer::input_graph(Self::asm::<
                    AssemblerDuplicationOptimizationReducer,
                >(this)),
                right,
            ))
            .saturated_use_count
            .is(1)
        {
            // We don't duplicate binops when all of their inputs are used a single
            // time (this would increase register pressure by keeping 2 values alive
            // instead of 1).
            return false;
        }
        let binop_output_idx = GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_duplication_optimization_reducer_no_can_be_invalid(&raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack, input_idx, -1);
        if (*AssemblerDuplicationOptimizationReducer::get(
            Self::asm::<AssemblerDuplicationOptimizationReducer>(this),
            binop_output_idx,
        ))
        .saturated_use_count
        .is(0)
        {
            // This is the 1st use of {binop} in the output graph, so there is no need
            // to duplicate it just yet.
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn maybe_duplicate_word_binop(
        this: *mut Self,
        binop: *const WordBinopOp,
        input_idx: OpIndex,
    ) -> OpIndex {
        if !Self::maybe_can_duplicate_generic_binop(
            this,
            input_idx,
            WordBinopOp::left(binop).base,
            WordBinopOp::right(binop).base,
        ) {
            return OpIndex::invalid();
        }
        match (*binop).kind {
            WordBinopOpKind::SignedDiv
            | WordBinopOpKind::UnsignedDiv
            | WordBinopOpKind::SignedMod
            | WordBinopOpKind::UnsignedMod => {
                // These operations are somewhat expensive, and duplicating them is
                // probably not worth it.
                return OpIndex::invalid();
            }
            _ => {}
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::from_assembler(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitterDuplicationOptimizationReducer>>::word_binop(&raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDuplicationOptimizationReducer>>, GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>::map_to_new_graph_v_word(&raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack, WordBinopOp::left(binop), -1), GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>::map_to_new_graph_v_word(&raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack, WordBinopOp::right(binop), -1), (*binop).kind, (*binop).rep).base
    }

    #[inline]
    pub unsafe fn maybe_duplicate_comparison(
        this: *mut Self,
        comp: *const ComparisonOp,
        input_idx: OpIndex,
    ) -> V<WordWithBits<32>> {
        if !Self::maybe_can_duplicate_generic_binop(
            this,
            input_idx,
            ComparisonOp::left::<Any>(comp).base,
            ComparisonOp::right::<Any>(comp).base,
        ) {
            return V::new();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::from_assembler(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitterDuplicationOptimizationReducer>>::comparison(&raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDuplicationOptimizationReducer>>, GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>::map_to_new_graph_v_any(&raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack, ComparisonOp::left::<Any>(comp), -1).base, GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>::map_to_new_graph_v_any(&raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack, ComparisonOp::right::<Any>(comp), -1).base, (*comp).kind, (*comp).rep)
    }

    #[inline]
    pub unsafe fn maybe_duplicate_shift(this: *mut Self, shift: *const ShiftOp, input_idx: OpIndex) -> OpIndex {
        if !Self::maybe_can_duplicate_generic_binop(
            this,
            input_idx,
            ShiftOp::left::<UntaggedUnionWord32>(shift).base,
            ShiftOp::right(shift).base,
        ) {
            return OpIndex::invalid();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::from_assembler(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitterDuplicationOptimizationReducer>>::shift(&raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDuplicationOptimizationReducer>>, GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>::map_to_new_graph_v_word(&raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack, ShiftOp::left::<UntaggedUnionWord32>(shift), -1), ConstOrVWord32::from_v(GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>::map_to_new_graph_v(&raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack, ShiftOp::right(shift), -1)), (*shift).kind, (*shift).rep).base
    }
}
