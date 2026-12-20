// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/duplication-optimization-reducer.h

use crate::src::base::template_meta_programming::list::{List1GraphVisitor, List1WasmJSLoweringReducer};
use crate::src::compiler::turboshaft::index;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, AssemblerMaglevAssertTypesReducer,
    AssemblerOpInterface, AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer,
    AssemblerOpInterfaceMaglevAssertTypesReducer, CurrentBlock, EmitProjectionReducer, GraphEmitter, InputGraph,
    ReduceIfReachableComparison, ReduceIfReachableShift, ReduceIfReachableWordBinop, ReducerBase, Resolve, StackBottom,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer;
use crate::src::compiler::turboshaft::index::{Any, ConstOrV, None_, OpIndex, V, Word, Word32};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::operations::{
    BranchOp, ComparisonOp, Opcode, Operation, OperationT, SelectOp, ShiftOp, WordBinopOp, WordBinopOpKind,
};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{ReduceInputGraphSelect, UniformReducerAdapter};
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::{DisableValueNumbering, ValueNumberingReducer};
use crate::src::compiler::turboshaft::wasm_js_lowering_reducer::WasmJSLoweringReducer;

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
        Next: Construct<T, (), (), (), (), (), (), (), (), ()>,
    {
        <Next as Construct<T, (), (), (), (), (), (), (), (), ()>>::construct(this as *mut Next);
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn maybe_duplicate_cond<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        cond: *const Operation,
        input_idx: OpIndex,
        new_cond: *mut index::V<Word32>,
    ) -> bool
    where
        U: Get + CurrentBlock + InputGraph,
        DisableValueNumbering: New<Next, Self>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
            + ReduceIfReachableWordBinop<Word, index::V<Word>>
            + ReduceIfReachableShift<Word, index::V<Word>>
            + Resolve<Word32, u32>,
    {
        let comp = Operation::try_cast::<ComparisonOp, { OperationT::<ComparisonOp>::OPCODE as u8 }>(cond);
        if !comp.is_null() {
            *new_cond = Self::maybe_sink_comparison::<T, U, V>(this, comp, input_idx);
            if (*new_cond).base.valid() {
                return true;
            }
        }
        if (*cond).saturated_use_count.is(1) {
            return false;
        }
        match (*cond).opcode {
            Opcode::Comparison => {
                *new_cond =
                    Self::maybe_duplicate_comparison::<U, T, V>(this, Operation::cast::<ComparisonOp>(cond), input_idx);
            }
            Opcode::WordBinop => {
                *new_cond = index::V::<Word32>::from_op_index(Self::maybe_duplicate_word_binop::<U, T, V>(
                    this,
                    Operation::cast::<WordBinopOp>(cond),
                    input_idx,
                ));
            }
            Opcode::Shift => {
                *new_cond = index::V::<Word32>::from_op_index(Self::maybe_duplicate_shift::<U, T, V>(
                    this,
                    Operation::cast::<ShiftOp>(cond),
                    input_idx,
                ));
            }
            _ => return false,
        }
        (*new_cond).base.valid()
    }

    #[inline]
    pub unsafe fn maybe_sink_comparison<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        comp: *const ComparisonOp,
        input_idx: OpIndex,
    ) -> index::V<Word32>
    where
        U: Get + CurrentBlock + InputGraph,
        DisableValueNumbering: New<Next, Self>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
            ReduceIfReachableComparison<OpIndex, RegisterRepresentation>,
    {
        // Only for the first use of the comparison in the output graph (further
        // uses are handled by maybe_duplicate_comparison). We cannot require the
        // comparison to have a single use in the input graph, since its other
        // uses are often dead (for instance, a Phi that is not emitted).
        let output_idx = GraphVisitor::<T>::map_to_new_graph_op_index_op_index::<U>(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
            input_idx,
            -1,
        );
        let output_op = <U as Get>::get(Self::asm::<U>(this), output_idx);
        if !Operation::is::<{ OperationT::<ComparisonOp>::OPCODE as u8 }>(output_op)
            || !(*output_op).saturated_use_count.is(0)
        {
            return index::V::new();
        }
        // Not if the comparison is in the current block: the InstructionSelector
        // can then combine it with the branch.
        let current_block = <U as CurrentBlock>::current_block(Self::asm::<U>(this)) as *const Block;
        if output_idx.id() >= Block::begin(current_block).id() {
            return index::V::new();
        }
        // Not into a loop header, where the comparison would be recomputed at each
        // iteration. (At this point, a loop header only has its forward
        // predecessor: its back edge is added later.)
        if Block::is_loop(current_block) {
            return index::V::new();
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
            && (*Graph::get(<U as InputGraph>::input_graph(Self::asm::<U>(this)), ComparisonOp::left::<Any>(comp).base))
                .saturated_use_count
                .is(1)
            && (*Graph::get(
                <U as InputGraph>::input_graph(Self::asm::<U>(this)),
                ComparisonOp::right::<Any>(comp).base,
            ))
            .saturated_use_count
            .is(1)
        {
            return index::V::new();
        }
        let _disable_gvn = rt::scoped(<DisableValueNumbering as New<Next, Self>>::new(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::comparison(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
            GraphVisitor::<T>::map_to_new_graph_v::<Any, false, U>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                ComparisonOp::left::<Any>(comp),
                -1,
            )
            .base,
            GraphVisitor::<T>::map_to_new_graph_v::<Any, false, U>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                ComparisonOp::right::<Any>(comp),
                -1,
            )
            .base,
            (*comp).kind,
            (*comp).rep,
        )
    }

    #[inline]
    pub unsafe fn maybe_can_duplicate_generic_binop<T: Copy, U: Copy>(
        this: *mut Self,
        input_idx: OpIndex,
        left: OpIndex,
        right: OpIndex,
    ) -> bool
    where
        T: InputGraph + Get,
    {
        if (*Graph::get(<T as InputGraph>::input_graph(Self::asm::<T>(this)), left)).saturated_use_count.is(1)
            && (*Graph::get(<T as InputGraph>::input_graph(Self::asm::<T>(this)), right)).saturated_use_count.is(1)
        {
            // We don't duplicate binops when all of their inputs are used a single
            // time (this would increase register pressure by keeping 2 values alive
            // instead of 1).
            return false;
        }
        let binop_output_idx = GraphVisitor::<U>::map_to_new_graph_op_index_op_index::<T>(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
            input_idx,
            -1,
        );
        if (*<T as Get>::get(Self::asm::<T>(this), binop_output_idx)).saturated_use_count.is(0) {
            // This is the 1st use of {binop} in the output graph, so there is no need
            // to duplicate it just yet.
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn maybe_duplicate_word_binop<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        binop: *const WordBinopOp,
        input_idx: OpIndex,
    ) -> OpIndex
    where
        T: InputGraph + Get,
        DisableValueNumbering: New<Next, Self>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, V>>>>:
            ReduceIfReachableWordBinop<Word, index::V<Word>>,
    {
        if !Self::maybe_can_duplicate_generic_binop::<T, U>(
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
        let _disable_gvn = rt::scoped(<DisableValueNumbering as New<Next, Self>>::new(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, V>>>>::word_binop(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
            GraphVisitor::<U>::map_to_new_graph_v::<Word, false, T>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                WordBinopOp::left(binop),
                -1,
            ),
            GraphVisitor::<U>::map_to_new_graph_v::<Word, false, T>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                WordBinopOp::right(binop),
                -1,
            ),
            (*binop).kind,
            (*binop).rep,
        )
        .base
    }

    #[inline]
    pub unsafe fn maybe_duplicate_comparison<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        comp: *const ComparisonOp,
        input_idx: OpIndex,
    ) -> index::V<Word32>
    where
        T: InputGraph + Get,
        DisableValueNumbering: New<Next, Self>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, V>>>>:
            ReduceIfReachableComparison<OpIndex, RegisterRepresentation>,
    {
        if !Self::maybe_can_duplicate_generic_binop::<T, U>(
            this,
            input_idx,
            ComparisonOp::left::<Any>(comp).base,
            ComparisonOp::right::<Any>(comp).base,
        ) {
            return index::V::new();
        }
        let _disable_gvn = rt::scoped(<DisableValueNumbering as New<Next, Self>>::new(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, V>>>>::comparison(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
            GraphVisitor::<U>::map_to_new_graph_v::<Any, false, T>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                ComparisonOp::left::<Any>(comp),
                -1,
            )
            .base,
            GraphVisitor::<U>::map_to_new_graph_v::<Any, false, T>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                ComparisonOp::right::<Any>(comp),
                -1,
            )
            .base,
            (*comp).kind,
            (*comp).rep,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn maybe_duplicate_shift<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        shift: *const ShiftOp,
        input_idx: OpIndex,
    ) -> OpIndex
    where
        T: InputGraph + Get,
        DisableValueNumbering: New<Next, Self>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, V>>>>:
            ReduceIfReachableShift<Word, index::V<Word>> + Resolve<Word32, u32>,
    {
        if !Self::maybe_can_duplicate_generic_binop::<T, U>(
            this,
            input_idx,
            ShiftOp::left::<Word>(shift).base,
            ShiftOp::right(shift).base,
        ) {
            return OpIndex::invalid();
        }
        let _disable_gvn = rt::scoped(<DisableValueNumbering as New<Next, Self>>::new(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, V>>>>::shift(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
            GraphVisitor::<U>::map_to_new_graph_v::<Word, false, T>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                ShiftOp::left::<Word>(shift),
                -1,
            ),
            ConstOrV::<Word32, u32>::from_v(GraphVisitor::<U>::map_to_new_graph_v::<Word32, false, T>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                ShiftOp::right(shift),
                -1,
            )),
            (*shift).kind,
            (*shift).rep,
        )
        .base
    }
}

impl<Next: Copy, T: Copy> Construct<T, (), (), (), (), (), (), (), (), ()> for DuplicationOptimizationReducer<Next>
where
    Next: Construct<T, (), (), (), (), (), (), (), (), ()>,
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

#[cfg(not(feature = "libv8.so"))]
impl
    DuplicationOptimizationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
        >,
    >
{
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
            let mut new_cond = V::<Word32>::new();
            if !Self::maybe_duplicate_cond::<
                DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                List1GraphVisitor,
            >(this, cond, BranchOp::condition(branch).base, &raw mut new_cond)
            {
                break 'no_change;
            }
            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::branch_word32_4::<GrowableStacksReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), new_cond, GraphVisitor::<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>::map_to_new_graph((Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this) as *const u8).add(size_of::<AssemblerData>()) as *const GraphVisitor<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>, (*branch).if_true), GraphVisitor::<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>::map_to_new_graph((Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this) as *const u8).add(size_of::<AssemblerData>()) as *const GraphVisitor<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>, (*branch).if_false), (*branch).hint);
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >::reduce_input_graph_branch_op_index_2::<
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            List1GraphVisitor,
            DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
            StackCheckLoweringReducer<GrowableStacksReducer>,
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
            ig_index.base,
            branch,
        ))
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
            let mut new_cond = V::<Word32>::new();
            if !Self::maybe_duplicate_cond::<
                DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                List1GraphVisitor,
            >(this, cond, SelectOp::cond(select).base, &raw mut new_cond)
            {
                break 'no_change;
            }
            return AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::select_any::<GrowableStacksReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), ConstOrV::<Word32, u32>::from_v(new_cond), GraphVisitor::<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>::map_to_new_graph_v::<Any, false, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), SelectOp::vtrue(select), -1), GraphVisitor::<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>::map_to_new_graph_v::<Any, false, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), SelectOp::vfalse(select), -1), (*select).rep, (*select).hint, (*select).implem);
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >::reduce_input_graph_select_op_index_2::<
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            List1GraphVisitor,
            DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
            StackCheckLoweringReducer<GrowableStacksReducer>,
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>,
                >,
            >,
            GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>,
                >,
            >,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
            ig_index.base,
            select,
        ))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl
    DuplicationOptimizationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
        >,
    >
{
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
            let mut new_cond = V::<Word32>::new();
            if !Self::maybe_duplicate_cond::<
                MaglevAssertTypesReducer,
                AssemblerMaglevAssertTypesReducer,
                List1WasmJSLoweringReducer,
            >(this, cond, BranchOp::condition(branch).base, &raw mut new_cond)
            {
                break 'no_change;
            }
            AssemblerOpInterfaceMaglevAssertTypesReducer::branch_word32_4::<
                StoreStoreEliminationReducer<WasmJSLoweringReducer>,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                new_cond,
                GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph(
                    (Self::asm::<AssemblerMaglevAssertTypesReducer>(this) as *const u8).add(size_of::<AssemblerData>())
                        as *const GraphVisitor<MaglevAssertTypesReducer>,
                    (*branch).if_true,
                ),
                GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph(
                    (Self::asm::<AssemblerMaglevAssertTypesReducer>(this) as *const u8).add(size_of::<AssemblerData>())
                        as *const GraphVisitor<MaglevAssertTypesReducer>,
                    (*branch).if_false,
                ),
                (*branch).hint,
            );
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_input_graph_branch_op_index_2::<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer, MaglevAssertTypesReducer, StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>, ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>, AssemblerMaglevAssertTypesReducer>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, ig_index.base, branch))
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
            let mut new_cond = V::<Word32>::new();
            if !Self::maybe_duplicate_cond::<
                MaglevAssertTypesReducer,
                AssemblerMaglevAssertTypesReducer,
                List1WasmJSLoweringReducer,
            >(this, cond, SelectOp::cond(select).base, &raw mut new_cond)
            {
                break 'no_change;
            }
            return AssemblerOpInterfaceMaglevAssertTypesReducer::select_any::<
                StoreStoreEliminationReducer<WasmJSLoweringReducer>,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                ConstOrV::<Word32, u32>::from_v(new_cond),
                GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph_v::<
                    Any,
                    false,
                    AssemblerMaglevAssertTypesReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                    SelectOp::vtrue(select),
                    -1,
                ),
                GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph_v::<
                    Any,
                    false,
                    AssemblerMaglevAssertTypesReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                    SelectOp::vfalse(select),
                    -1,
                ),
                (*select).rep,
                (*select).hint,
                (*select).implem,
            );
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_input_graph_select_op_index_2::<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer, MaglevAssertTypesReducer, StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>, ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, AssemblerMaglevAssertTypesReducer, GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>>>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, ig_index.base, select))
    }
}

rt::forward!(DuplicationOptimizationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>>>> as ReduceInputGraphSelect: reduce_input_graph_select(this: *mut Self, ig_index: V<Any>, select: *const SelectOp) -> V<Any> = DuplicationOptimizationReducer::<InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>>>>::reduce_input_graph_select);
rt::forward!(DuplicationOptimizationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>>> as ReduceInputGraphSelect: reduce_input_graph_select(this: *mut Self, ig_index: V<Any>, select: *const SelectOp) -> V<Any> = DuplicationOptimizationReducer::<InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>>>::reduce_input_graph_select);

pub trait Get: Sized {
    unsafe fn get(this: *const Self, op_idx: OpIndex) -> *const Operation;
}

pub trait New<T, Reducer>: Sized {
    unsafe fn new(reducer: *mut Reducer) -> DisableValueNumbering;
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/duplication_optimization_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
