// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/duplication-optimization-reducer.h

use crate::src::base::template_meta_programming::list::{List1GraphVisitor, List1WasmJSLoweringReducer};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, AssemblerMaglevAssertTypesReducer,
    AssemblerOpInterface, Construct, Destroy, EmitProjectionReducer,
    GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer, GraphEmitterMaglevAssertTypesReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::{
    GraphVisitor,
    GraphVisitorEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{Any, ConstOrVWord32, None_, OpIndex, UntaggedUnionWord32, V, WordWithBits};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::operations::{
    BranchOp, ComparisonOp, Opcode, Operation, OperationT, SelectOp, ShiftOp, WordBinopOp, WordBinopOpKind,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    DisableValueNumbering, ValueNumberingReducerDeadCodeEliminationReducer,
    ValueNumberingReducerMaglevAssertTypesReducer,
};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducerDuplicationOptimizationReducer;

// DuplicationOptimizationReducer introduces duplication where this can be
// beneficial for generated code. It should run late in the pipeline so that the
// duplication isn't optimized away by some other phases (such as GVN).
//
// In particular, it introduces duplication in 2 places:
//
// 1. Branch condition duplication: it tries to ensure that the condition nodes
// of branches are used only once (under some conditions). When it finds a
// branch node whose condition has multiples uses, this condition is duplicated.
//
// Doing this enables the InstructionSelector to generate more efficient code
// for branches. For instance, consider this code:
//
//     c = a + b;
//     if (c == 0) { /* some code */ }
//     if (c == 0) { /* more code */ }
//
// Then the generated code will be something like (using registers "ra" for "a"
// and "rb" for "b", and "rt" a temporary register):
//
//     add ra, rb  ; a + b
//     cmp ra, 0   ; a + b == 0
//     sete rt     ; rt = (a + b == 0)
//     cmp rt, 0   ; rt == 0
//     jz
//     ...
//     cmp rt, 0   ; rt == 0
//     jz
//
// As you can see, TurboFan materialized the == bit into a temporary register.
// However, since the "add" instruction sets the ZF flag (on x64), it can be
// used to determine wether the jump should be taken or not. The code we'd like
// to generate instead if thus:
//
//     add ra, rb
//     jnz
//     ...
//     add ra, rb
//     jnz
//
// However, this requires to generate twice the instruction "add ra, rb". Due to
// how virtual registers are assigned in TurboFan (there is a map from node ID
// to virtual registers), both "add" instructions will use the same virtual
// register as output, which will break SSA.
//
// In order to overcome this issue, BranchConditionDuplicator duplicates branch
// conditions that are used more than once, so that they can be generated right
// before each branch without worrying about breaking SSA.
//
// Similarly, a comparison that is only used by a branch, but that was emitted
// in a previous block, is materialized in a register, since the
// InstructionSelector only combines a comparison with a branch in the same
// block. This typically happens after the BranchEliminationReducer has cloned a
// merge block ending with a branch on a Phi into each of its predecessors
// (clone_block_and_goto): the comparison stays in the predecessor, and the branch
// ends up alone in the cloned block. For instance, `if (a == b && c < d)` is
// built as a branch on a Phi of `c < d` and `0`. When the branch is the first
// use of the comparison, the comparison is re-emitted right before the branch
// (unless this would move it into a loop header, or extend the live ranges of
// its inputs too much); if the original comparison has no other uses, it is
// then not emitted (since both CopyingPhase and InstructionSelector skip unused
// operations).
//
// 2. Load/Store flexible second operand duplication: on Arm64, it tries to
// duplicate the "index" input of Loads/Stores when it's a shift by a constant.
// This allows the Instruction Selector to compute said shift using a flexible
// second operand, which in most cases on recent Arm64 CPUs should be for free.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducer<Next> {
    pub base: Next,
}

impl<Next: Copy> DuplicationOptimizationReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy>(this: *mut Self)
    where
        Next: Construct<T, (), (), (), (), ()>,
    {
        <Next as Construct<T, (), (), (), (), ()>>::construct(this as *mut Next);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: Destroy,
    {
        <Next as Destroy>::destroy(this as *mut Next);
    }

    #[inline]
    pub unsafe fn asm<T: Copy>(this: *mut Self) -> *mut T {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut T
    }

    #[inline]
    pub unsafe fn maybe_duplicate_cond(
        this: *mut Self,
        cond: *const Operation,
        input_idx: OpIndex,
        new_cond: *mut V<WordWithBits<32>>,
    ) -> bool
    where
        Self: MaybeSinkComparison + MaybeDuplicateComparison + MaybeDuplicateWordBinop + MaybeDuplicateShift,
    {
        let comp = Operation::try_cast::<ComparisonOp, { OperationT::<ComparisonOp>::OPCODE as u8 }>(cond);
        if !comp.is_null() {
            *new_cond = <Self as MaybeSinkComparison>::maybe_sink_comparison(this, comp, input_idx);
            if (*new_cond).base.valid() {
                return true;
            }
        }
        if (*cond).saturated_use_count.is(1) {
            return false;
        }
        match (*cond).opcode {
            Opcode::Comparison => {
                *new_cond = <Self as MaybeDuplicateComparison>::maybe_duplicate_comparison(
                    this,
                    Operation::cast_const::<ComparisonOp>(cond),
                    input_idx,
                );
            }
            Opcode::WordBinop => {
                *new_cond = V::<WordWithBits<32>>::from_op_index(
                    <Self as MaybeDuplicateWordBinop>::maybe_duplicate_word_binop(
                        this,
                        Operation::cast_const::<WordBinopOp>(cond),
                        input_idx,
                    ),
                );
            }
            Opcode::Shift => {
                *new_cond = V::<WordWithBits<32>>::from_op_index(<Self as MaybeDuplicateShift>::maybe_duplicate_shift(
                    this,
                    Operation::cast_const::<ShiftOp>(cond),
                    input_idx,
                ));
            }
            _ => return false,
        }
        (*new_cond).base.valid()
    }
}

pub type DuplicationOptimizationReducerDeadCodeEliminationReducer = DuplicationOptimizationReducer<
    InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducerDeadCodeEliminationReducer>>,
>;

pub type DuplicationOptimizationReducerMaglevAssertTypesReducer = DuplicationOptimizationReducer<
    InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducerMaglevAssertTypesReducer>>,
>;

impl<Next: Copy, T: Copy> Construct<T, (), (), (), (), ()> for DuplicationOptimizationReducer<Next>
where
    Next: Construct<T, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { DuplicationOptimizationReducer::<Next>::construct::<T>(this) }
}

impl<Next: Copy> Destroy for DuplicationOptimizationReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { DuplicationOptimizationReducer::<Next>::destroy(this) }
}

impl DuplicationOptimizationReducerDeadCodeEliminationReducer {
    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_index: V<None_>, branch: *const BranchOp) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond = Graph::get(
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::input_graph(Self::asm::<
                    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                >(this)),
                BranchOp::condition(branch).base,
            );
            let mut new_cond = V::<WordWithBits<32>>::new();
            if !Self::maybe_duplicate_cond(this, cond, BranchOp::condition(branch).base, &raw mut new_cond) {
                break 'no_change;
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::branch_word32(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, new_cond, GraphVisitorEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer::map_to_new_graph(&raw const (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack, (*branch).if_true), GraphVisitorEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer::map_to_new_graph(&raw const (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack, (*branch).if_false), (*branch).hint);
            return V::invalid();
        }
        V::from_op_index(
            UniformReducerAdapter::<ValueNumberingReducerDeadCodeEliminationReducer>::reduce_input_graph_branch(
                this as *mut UniformReducerAdapter<ValueNumberingReducerDeadCodeEliminationReducer>,
                ig_index.base,
                branch,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_select(this: *mut Self, ig_index: V<Any>, select: *const SelectOp) -> V<Any> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond = Graph::get(
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::input_graph(Self::asm::<
                    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                >(this)),
                SelectOp::cond(select).base,
            );
            let mut new_cond = V::<WordWithBits<32>>::new();
            if !Self::maybe_duplicate_cond(this, cond, SelectOp::cond(select).base, &raw mut new_cond) {
                break 'no_change;
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::select_any(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, ConstOrVWord32::from_v(new_cond), GraphVisitorEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer::map_to_new_graph_v_any(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack, SelectOp::vtrue(select), -1), GraphVisitorEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer::map_to_new_graph_v_any(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack, SelectOp::vfalse(select), -1), (*select).rep, (*select).hint, (*select).implem);
        }
        V::from_op_index(
            UniformReducerAdapter::<ValueNumberingReducerDeadCodeEliminationReducer>::reduce_input_graph_select(
                this as *mut UniformReducerAdapter<ValueNumberingReducerDeadCodeEliminationReducer>,
                ig_index.base,
                select,
            ),
        )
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
        let output_idx = GraphVisitorEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer::map_to_new_graph_op_index_op_index(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack, input_idx, -1);
        let output_op = AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::get(
            Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this),
            output_idx,
        );
        if !Operation::is::<{ OperationT::<ComparisonOp>::OPCODE as u8 }>(output_op)
            || !(*output_op).saturated_use_count.is(0)
        {
            return V::new();
        }
        // Not if the comparison is in the current block: the InstructionSelector
        // can then combine it with the branch.
        let current_block = AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::current_block(Self::asm::<
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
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
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::input_graph(Self::asm::<
                    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                >(this)),
                ComparisonOp::left::<Any>(comp).base,
            ))
            .saturated_use_count
            .is(1)
            && (*Graph::get(
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::input_graph(Self::asm::<
                    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                >(this)),
                ComparisonOp::right::<Any>(comp).base,
            ))
            .saturated_use_count
            .is(1)
        {
            return V::new();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::new::<
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            List1GraphVisitor,
        >(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::comparison(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, GraphVisitorEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer::map_to_new_graph_v_any(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack, ComparisonOp::left::<Any>(comp), -1).base, GraphVisitorEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer::map_to_new_graph_v_any(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack, ComparisonOp::right::<Any>(comp), -1).base, (*comp).kind, (*comp).rep)
    }

    #[inline]
    pub unsafe fn maybe_can_duplicate_generic_binop(
        this: *mut Self,
        input_idx: OpIndex,
        left: OpIndex,
        right: OpIndex,
    ) -> bool {
        if (*Graph::get(
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::input_graph(Self::asm::<
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            >(this)),
            left,
        ))
        .saturated_use_count
        .is(1)
            && (*Graph::get(
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::input_graph(Self::asm::<
                    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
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
        let binop_output_idx = GraphVisitorEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer::map_to_new_graph_op_index_op_index(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack, input_idx, -1);
        if (*AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::get(
            Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this),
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
        let _disable_gvn = rt::scoped(DisableValueNumbering::new::<
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            List1GraphVisitor,
        >(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::word_binop(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, GraphVisitorEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer::map_to_new_graph_v_word(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack, WordBinopOp::left(binop), -1), GraphVisitorEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer::map_to_new_graph_v_word(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack, WordBinopOp::right(binop), -1), (*binop).kind, (*binop).rep).base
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
        let _disable_gvn = rt::scoped(DisableValueNumbering::new::<
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            List1GraphVisitor,
        >(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::comparison(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, GraphVisitorEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer::map_to_new_graph_v_any(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack, ComparisonOp::left::<Any>(comp), -1).base, GraphVisitorEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer::map_to_new_graph_v_any(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack, ComparisonOp::right::<Any>(comp), -1).base, (*comp).kind, (*comp).rep)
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
        let _disable_gvn = rt::scoped(DisableValueNumbering::new::<
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            List1GraphVisitor,
        >(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::shift_dead_code_elimination_reducer(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, GraphVisitorEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer::map_to_new_graph_v_word(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack, ShiftOp::left::<UntaggedUnionWord32>(shift), -1), ConstOrVWord32::from_v(GraphVisitorEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer::map_to_new_graph_v(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack, ShiftOp::right(shift), -1)), (*shift).kind, (*shift).rep).base
    }
}

impl DuplicationOptimizationReducerMaglevAssertTypesReducer {
    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_index: V<None_>, branch: *const BranchOp) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond = Graph::get(
                AssemblerMaglevAssertTypesReducer::input_graph(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                BranchOp::condition(branch).base,
            );
            let mut new_cond = V::<WordWithBits<32>>::new();
            if !Self::maybe_duplicate_cond(this, cond, BranchOp::condition(branch).base, &raw mut new_cond) {
                break 'no_change;
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::branch_word32(
                &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                new_cond,
                GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph(
                    &raw const (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack,
                    (*branch).if_true,
                ),
                GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph(
                    &raw const (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack,
                    (*branch).if_false,
                ),
                (*branch).hint,
            );
            return V::invalid();
        }
        V::from_op_index(
            UniformReducerAdapter::<ValueNumberingReducerMaglevAssertTypesReducer>::reduce_input_graph_branch(
                this as *mut UniformReducerAdapter<ValueNumberingReducerMaglevAssertTypesReducer>,
                ig_index.base,
                branch,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_select(this: *mut Self, ig_index: V<Any>, select: *const SelectOp) -> V<Any> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond = Graph::get(
                AssemblerMaglevAssertTypesReducer::input_graph(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                SelectOp::cond(select).base,
            );
            let mut new_cond = V::<WordWithBits<32>>::new();
            if !Self::maybe_duplicate_cond(this, cond, SelectOp::cond(select).base, &raw mut new_cond) {
                break 'no_change;
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::select::<Any, Any>(
                &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                ConstOrVWord32::from_v(new_cond),
                GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph_v_any(
                    &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack,
                    SelectOp::vtrue(select),
                    -1,
                ),
                GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph_v_any(
                    &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack,
                    SelectOp::vfalse(select),
                    -1,
                ),
                (*select).rep,
                (*select).hint,
                (*select).implem,
            );
        }
        V::from_op_index(
            UniformReducerAdapter::<ValueNumberingReducerMaglevAssertTypesReducer>::reduce_input_graph_select(
                this as *mut UniformReducerAdapter<ValueNumberingReducerMaglevAssertTypesReducer>,
                ig_index.base,
                select,
            ),
        )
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
        let output_idx = GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph_op_index_op_index_duplication_optimization_reducer_no_can_be_invalid(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack, input_idx, -1);
        let output_op =
            AssemblerMaglevAssertTypesReducer::get(Self::asm::<AssemblerMaglevAssertTypesReducer>(this), output_idx);
        if !Operation::is::<{ OperationT::<ComparisonOp>::OPCODE as u8 }>(output_op)
            || !(*output_op).saturated_use_count.is(0)
        {
            return V::new();
        }
        // Not if the comparison is in the current block: the InstructionSelector
        // can then combine it with the branch.
        let current_block = AssemblerMaglevAssertTypesReducer::current_block(Self::asm::<
            AssemblerMaglevAssertTypesReducer,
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
                AssemblerMaglevAssertTypesReducer::input_graph(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                ComparisonOp::left::<Any>(comp).base,
            ))
            .saturated_use_count
            .is(1)
            && (*Graph::get(
                AssemblerMaglevAssertTypesReducer::input_graph(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                ComparisonOp::right::<Any>(comp).base,
            ))
            .saturated_use_count
            .is(1)
        {
            return V::new();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::new::<
            AssemblerMaglevAssertTypesReducer,
            List1WasmJSLoweringReducer,
        >(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::comparison(
            &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
            GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph_v_any(
                &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack,
                ComparisonOp::left::<Any>(comp),
                -1,
            )
            .base,
            GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph_v_any(
                &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack,
                ComparisonOp::right::<Any>(comp),
                -1,
            )
            .base,
            (*comp).kind,
            (*comp).rep,
        )
    }

    #[inline]
    pub unsafe fn maybe_can_duplicate_generic_binop(
        this: *mut Self,
        input_idx: OpIndex,
        left: OpIndex,
        right: OpIndex,
    ) -> bool {
        if (*Graph::get(
            AssemblerMaglevAssertTypesReducer::input_graph(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
            left,
        ))
        .saturated_use_count
        .is(1)
            && (*Graph::get(
                AssemblerMaglevAssertTypesReducer::input_graph(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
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
        let binop_output_idx = GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph_op_index_op_index_duplication_optimization_reducer_no_can_be_invalid(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack, input_idx, -1);
        if (*AssemblerMaglevAssertTypesReducer::get(
            Self::asm::<AssemblerMaglevAssertTypesReducer>(this),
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
        let _disable_gvn = rt::scoped(DisableValueNumbering::new::<
            AssemblerMaglevAssertTypesReducer,
            List1WasmJSLoweringReducer,
        >(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::word_binop(
            &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
            GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph_v_word(
                &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack,
                WordBinopOp::left(binop),
                -1,
            ),
            GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph_v_word(
                &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack,
                WordBinopOp::right(binop),
                -1,
            ),
            (*binop).kind,
            (*binop).rep,
        )
        .base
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
        let _disable_gvn = rt::scoped(DisableValueNumbering::new::<
            AssemblerMaglevAssertTypesReducer,
            List1WasmJSLoweringReducer,
        >(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::comparison(
            &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
            GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph_v_any(
                &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack,
                ComparisonOp::left::<Any>(comp),
                -1,
            )
            .base,
            GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph_v_any(
                &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack,
                ComparisonOp::right::<Any>(comp),
                -1,
            )
            .base,
            (*comp).kind,
            (*comp).rep,
        )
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
        let _disable_gvn = rt::scoped(DisableValueNumbering::new::<
            AssemblerMaglevAssertTypesReducer,
            List1WasmJSLoweringReducer,
        >(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::shift(
            &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
            GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph_v_word(
                &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack,
                ShiftOp::left::<UntaggedUnionWord32>(shift),
                -1,
            ),
            ConstOrVWord32::from_v(GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph_v(
                &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack,
                ShiftOp::right(shift),
                -1,
            )),
            (*shift).kind,
            (*shift).rep,
        )
        .base
    }
}

pub trait ReduceInputGraphSelect: Sized {
    unsafe fn reduce_input_graph_select(this: *mut Self, ig_index: V<Any>, select: *const SelectOp) -> V<Any>;
}

impl ReduceInputGraphSelect for DuplicationOptimizationReducerDeadCodeEliminationReducer {
    #[inline(always)]
    unsafe fn reduce_input_graph_select(this: *mut Self, ig_index: V<Any>, select: *const SelectOp) -> V<Any> {
        DuplicationOptimizationReducerDeadCodeEliminationReducer::reduce_input_graph_select(this, ig_index, select)
    }
}

impl ReduceInputGraphSelect for DuplicationOptimizationReducerMaglevAssertTypesReducer {
    #[inline(always)]
    unsafe fn reduce_input_graph_select(this: *mut Self, ig_index: V<Any>, select: *const SelectOp) -> V<Any> {
        DuplicationOptimizationReducerMaglevAssertTypesReducer::reduce_input_graph_select(this, ig_index, select)
    }
}

pub trait MaybeSinkComparison: Sized {
    unsafe fn maybe_sink_comparison(
        this: *mut Self,
        comp: *const ComparisonOp,
        input_idx: OpIndex,
    ) -> V<WordWithBits<32>>;
}

#[cfg(feature = "unittests")]
impl MaybeSinkComparison for DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer> {
    #[inline(always)]
    unsafe fn maybe_sink_comparison(
        this: *mut Self,
        comp: *const ComparisonOp,
        input_idx: OpIndex,
    ) -> V<WordWithBits<32>> {
        DuplicationOptimizationReducer::<EmitProjectionReducerDuplicationOptimizationReducer>::maybe_sink_comparison(
            this, comp, input_idx,
        )
    }
}

impl MaybeSinkComparison for DuplicationOptimizationReducerDeadCodeEliminationReducer {
    #[inline(always)]
    unsafe fn maybe_sink_comparison(
        this: *mut Self,
        comp: *const ComparisonOp,
        input_idx: OpIndex,
    ) -> V<WordWithBits<32>> {
        DuplicationOptimizationReducerDeadCodeEliminationReducer::maybe_sink_comparison(this, comp, input_idx)
    }
}

impl MaybeSinkComparison for DuplicationOptimizationReducerMaglevAssertTypesReducer {
    #[inline(always)]
    unsafe fn maybe_sink_comparison(
        this: *mut Self,
        comp: *const ComparisonOp,
        input_idx: OpIndex,
    ) -> V<WordWithBits<32>> {
        DuplicationOptimizationReducerMaglevAssertTypesReducer::maybe_sink_comparison(this, comp, input_idx)
    }
}

pub trait MaybeDuplicateWordBinop: Sized {
    unsafe fn maybe_duplicate_word_binop(this: *mut Self, binop: *const WordBinopOp, input_idx: OpIndex) -> OpIndex;
}

#[cfg(feature = "unittests")]
impl MaybeDuplicateWordBinop for DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer> {
    #[inline(always)]
    unsafe fn maybe_duplicate_word_binop(this: *mut Self, binop: *const WordBinopOp, input_idx: OpIndex) -> OpIndex {
        DuplicationOptimizationReducer::<EmitProjectionReducerDuplicationOptimizationReducer>::maybe_duplicate_word_binop(this, binop, input_idx)
    }
}

impl MaybeDuplicateWordBinop for DuplicationOptimizationReducerDeadCodeEliminationReducer {
    #[inline(always)]
    unsafe fn maybe_duplicate_word_binop(this: *mut Self, binop: *const WordBinopOp, input_idx: OpIndex) -> OpIndex {
        DuplicationOptimizationReducerDeadCodeEliminationReducer::maybe_duplicate_word_binop(this, binop, input_idx)
    }
}

impl MaybeDuplicateWordBinop for DuplicationOptimizationReducerMaglevAssertTypesReducer {
    #[inline(always)]
    unsafe fn maybe_duplicate_word_binop(this: *mut Self, binop: *const WordBinopOp, input_idx: OpIndex) -> OpIndex {
        DuplicationOptimizationReducerMaglevAssertTypesReducer::maybe_duplicate_word_binop(this, binop, input_idx)
    }
}

pub trait MaybeDuplicateComparison: Sized {
    unsafe fn maybe_duplicate_comparison(
        this: *mut Self,
        comp: *const ComparisonOp,
        input_idx: OpIndex,
    ) -> V<WordWithBits<32>>;
}

#[cfg(feature = "unittests")]
impl MaybeDuplicateComparison for DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer> {
    #[inline(always)]
    unsafe fn maybe_duplicate_comparison(
        this: *mut Self,
        comp: *const ComparisonOp,
        input_idx: OpIndex,
    ) -> V<WordWithBits<32>> {
        DuplicationOptimizationReducer::<EmitProjectionReducerDuplicationOptimizationReducer>::maybe_duplicate_comparison(this, comp, input_idx)
    }
}

impl MaybeDuplicateComparison for DuplicationOptimizationReducerDeadCodeEliminationReducer {
    #[inline(always)]
    unsafe fn maybe_duplicate_comparison(
        this: *mut Self,
        comp: *const ComparisonOp,
        input_idx: OpIndex,
    ) -> V<WordWithBits<32>> {
        DuplicationOptimizationReducerDeadCodeEliminationReducer::maybe_duplicate_comparison(this, comp, input_idx)
    }
}

impl MaybeDuplicateComparison for DuplicationOptimizationReducerMaglevAssertTypesReducer {
    #[inline(always)]
    unsafe fn maybe_duplicate_comparison(
        this: *mut Self,
        comp: *const ComparisonOp,
        input_idx: OpIndex,
    ) -> V<WordWithBits<32>> {
        DuplicationOptimizationReducerMaglevAssertTypesReducer::maybe_duplicate_comparison(this, comp, input_idx)
    }
}

pub trait MaybeDuplicateShift: Sized {
    unsafe fn maybe_duplicate_shift(this: *mut Self, shift: *const ShiftOp, input_idx: OpIndex) -> OpIndex;
}

#[cfg(feature = "unittests")]
impl MaybeDuplicateShift for DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer> {
    #[inline(always)]
    unsafe fn maybe_duplicate_shift(this: *mut Self, shift: *const ShiftOp, input_idx: OpIndex) -> OpIndex {
        DuplicationOptimizationReducer::<EmitProjectionReducerDuplicationOptimizationReducer>::maybe_duplicate_shift(
            this, shift, input_idx,
        )
    }
}

impl MaybeDuplicateShift for DuplicationOptimizationReducerDeadCodeEliminationReducer {
    #[inline(always)]
    unsafe fn maybe_duplicate_shift(this: *mut Self, shift: *const ShiftOp, input_idx: OpIndex) -> OpIndex {
        DuplicationOptimizationReducerDeadCodeEliminationReducer::maybe_duplicate_shift(this, shift, input_idx)
    }
}

impl MaybeDuplicateShift for DuplicationOptimizationReducerMaglevAssertTypesReducer {
    #[inline(always)]
    unsafe fn maybe_duplicate_shift(this: *mut Self, shift: *const ShiftOp, input_idx: OpIndex) -> OpIndex {
        DuplicationOptimizationReducerMaglevAssertTypesReducer::maybe_duplicate_shift(this, shift, input_idx)
    }
}
