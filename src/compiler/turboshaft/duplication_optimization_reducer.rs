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
    AssemblerOpInterfaceMaglevAssertTypesReducer, EmitProjectionReducer, GraphEmitter, ReduceIfReachableComparison,
    ReduceIfReachableConstant, ReduceIfReachableShift, ReduceIfReachableWordBinop, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::copying_phase::{Asm, GraphVisitor};
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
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
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    Construct_2, ReduceInputGraphSelect, UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::{DisableValueNumbering, ValueNumberingReducer};
use crate::src::compiler::turboshaft::wasm_js_lowering_reducer::WasmJSLoweringReducer;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceDuplicationOptimizationReducer;
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!([Next: Copy] DuplicationOptimizationReducer<Next>, base: Next);

impl<T: Copy, U: Copy>
    DuplicationOptimizationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn construct(&self)
    where
        ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Construct_2,
    {
        InstructionSelectionNormalizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        InstructionSelectionNormalizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::destroy(self);
    }
}

impl<Next: Copy> DuplicationOptimizationReducer<Next> {
    #[inline]
    pub unsafe fn asm<T: Copy>(&self) -> Ptr<T> { self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast() }

    #[inline]
    pub unsafe fn maybe_duplicate_cond<T: Copy, U: Copy, V: Copy>(
        &self,
        cond: Ptr<Operation>,
        input_idx: OpIndex,
        new_cond: Ptr<index::V<Word32>>,
    ) -> bool
    where
        Self: MaybeSinkComparison + MaybeCanDuplicateGenericBinop,
        DisableValueNumbering: New<Next, Self>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
            + ReduceIfReachableWordBinop<Word, index::V<Word>>
            + ReduceIfReachableShift<Word, index::V<Word>>
            + ReduceIfReachableConstant<usize>,
        GraphVisitor<V>: Asm<T>,
    {
        let comp = cond.try_cast::<ComparisonOp, { OperationT::<ComparisonOp>::OPCODE as u8 }>();
        if !comp.is_null() {
            *new_cond.m() = <Self as MaybeSinkComparison>::maybe_sink_comparison(self, comp, input_idx);
            if new_cond.valid() {
                return true;
            }
        }
        if cond.saturated_use_count.is(1) {
            return false;
        }
        match cond.opcode {
            Opcode::Comparison => {
                *new_cond.m() = self.maybe_duplicate_comparison::<T, U, V>((*cond).cast::<ComparisonOp>(), input_idx);
            }
            Opcode::WordBinop => {
                *new_cond.m() = index::V::from_op_index(
                    self.maybe_duplicate_word_binop::<T, U, V>((*cond).cast::<WordBinopOp>(), input_idx),
                );
            }
            Opcode::Shift => {
                *new_cond.m() = index::V::from_op_index(
                    self.maybe_duplicate_shift::<T, U, V>((*cond).cast::<ShiftOp>(), input_idx),
                );
            }
            _ => return false,
        }
        new_cond.valid()
    }

    #[inline]
    pub unsafe fn maybe_duplicate_word_binop<T: Copy, U: Copy, V: Copy>(
        &self,
        binop: Ptr<WordBinopOp>,
        input_idx: OpIndex,
    ) -> OpIndex
    where
        Self: MaybeCanDuplicateGenericBinop,
        DisableValueNumbering: New<Next, Self>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            ReduceIfReachableWordBinop<Word, index::V<Word>>,
        GraphVisitor<V>: Asm<T>,
    {
        if !<Self as MaybeCanDuplicateGenericBinop>::maybe_can_duplicate_generic_binop(
            self,
            input_idx,
            binop.left().base,
            binop.right().base,
        ) {
            return OpIndex::invalid();
        }
        match binop.kind {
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
        let _disable_gvn = rt::scoped(<DisableValueNumbering as New<Next, Self>>::new(self.p()));
        rt::base_after!(
            self.asm::<T>(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .word_binop(
            rt::base_after!(self.asm::<T>(), AssemblerData, GraphVisitor<V>)
                .map_to_new_graph_v::<false, _, T>(binop.left(), -1),
            rt::base_after!(self.asm::<T>(), AssemblerData, GraphVisitor<V>)
                .map_to_new_graph_v::<false, _, T>(binop.right(), -1),
            binop.kind,
            binop.rep,
        )
        .base
    }

    #[inline]
    pub unsafe fn maybe_duplicate_comparison<T: Copy, U: Copy, V: Copy>(
        &self,
        comp: Ptr<ComparisonOp>,
        input_idx: OpIndex,
    ) -> index::V<Word32>
    where
        Self: MaybeCanDuplicateGenericBinop,
        DisableValueNumbering: New<Next, Self>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            ReduceIfReachableComparison<OpIndex, RegisterRepresentation>,
        GraphVisitor<V>: Asm<T>,
    {
        if !<Self as MaybeCanDuplicateGenericBinop>::maybe_can_duplicate_generic_binop(
            self,
            input_idx,
            comp.left::<Any>().base,
            comp.right::<Any>().base,
        ) {
            return index::V::new();
        }
        let _disable_gvn = rt::scoped(<DisableValueNumbering as New<Next, Self>>::new(self.p()));
        rt::base_after!(
            self.asm::<T>(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .comparison(
            rt::base_after!(self.asm::<T>(), AssemblerData, GraphVisitor<V>)
                .map_to_new_graph_v::<false, _, T>(comp.left::<Any>(), -1)
                .base,
            rt::base_after!(self.asm::<T>(), AssemblerData, GraphVisitor<V>)
                .map_to_new_graph_v::<false, _, T>(comp.right::<Any>(), -1)
                .base,
            comp.kind,
            comp.rep,
        )
    }

    #[inline]
    pub unsafe fn maybe_duplicate_shift<T: Copy, U: Copy, V: Copy>(
        &self,
        shift: Ptr<ShiftOp>,
        input_idx: OpIndex,
    ) -> OpIndex
    where
        Self: MaybeCanDuplicateGenericBinop,
        DisableValueNumbering: New<Next, Self>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            ReduceIfReachableShift<Word, index::V<Word>> + ReduceIfReachableConstant<usize>,
        GraphVisitor<V>: Asm<T>,
    {
        if !<Self as MaybeCanDuplicateGenericBinop>::maybe_can_duplicate_generic_binop(
            self,
            input_idx,
            shift.left::<Word>().base,
            shift.right().base,
        ) {
            return OpIndex::invalid();
        }
        let _disable_gvn = rt::scoped(<DisableValueNumbering as New<Next, Self>>::new(self.p()));
        rt::base_after!(
            self.asm::<T>(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .shift(
            rt::base_after!(self.asm::<T>(), AssemblerData, GraphVisitor<V>)
                .map_to_new_graph_v::<false, _, T>(shift.left::<Word>(), -1),
            ConstOrV::from_v(
                rt::base_after!(self.asm::<T>(), AssemblerData, GraphVisitor<V>)
                    .map_to_new_graph_v::<false, _, T>(shift.right(), -1),
            ),
            shift.kind,
            shift.rep,
        )
        .base
    }
}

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
    pub unsafe fn reduce_input_graph_branch(&self, ig_index: V<None_>, branch: Ptr<BranchOp>) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond = self
                .asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>()
                .input_graph()
                .get(branch.condition().base);
            let mut new_cond = V::<Word32>::new();
            if !self.maybe_duplicate_cond::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor, DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>(cond, branch.condition().base, new_cond.p()) {
                break 'no_change;
            }
            // DCHECK(new_cond.valid());
            rt::base_after!(
                self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
            )
            .branch_word32(
                new_cond,
                rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    GraphVisitor<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>
                )
                .map_to_new_graph(branch.if_true),
                rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    GraphVisitor<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>
                )
                .map_to_new_graph(branch.if_false),
                branch.hint,
            );
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >::reduce_input_graph_branch_branch_op_2::<
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            List1GraphVisitor,
            DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
            StackCheckLoweringReducer<GrowableStacksReducer>,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            List1GraphVisitor,
        >(self, ig_index.base, branch))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_select(&self, ig_index: V<Any>, select: Ptr<SelectOp>) -> V<Any> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond = self
                .asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>()
                .input_graph()
                .get(select.cond().base);
            let mut new_cond = V::<Word32>::new();
            if !self.maybe_duplicate_cond::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor, DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>(cond, select.cond().base, new_cond.p()) {
                break 'no_change;
            }
            // DCHECK(new_cond.valid());
            return rt::base_after!(
                self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
            )
            .select(
                ConstOrV::from_v(new_cond),
                rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    GraphVisitor<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>
                )
                .map_to_new_graph_v::<false, _, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                    select.vtrue(),
                    -1,
                ),
                rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    GraphVisitor<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>
                )
                .map_to_new_graph_v::<false, _, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                    select.vfalse(),
                    -1,
                ),
                select.rep,
                select.hint,
                select.implem,
            );
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >::reduce_input_graph_select_3::<
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            List1GraphVisitor,
            DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
            StackCheckLoweringReducer<GrowableStacksReducer>,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            List1GraphVisitor,
        >(self, ig_index.base, select))
    }

    #[inline]
    pub unsafe fn maybe_sink_comparison(&self, comp: Ptr<ComparisonOp>, input_idx: OpIndex) -> V<Word32> {
        // Only for the first use of the comparison in the output graph (further
        // uses are handled by maybe_duplicate_comparison). We cannot require the
        // comparison to have a single use in the input graph, since its other
        // uses are often dead (for instance, a Phi that is not emitted).
        let output_idx = rt::base_after!(self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(), AssemblerData, GraphVisitor<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(input_idx, -1);
        let output_op = self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().get(output_idx);
        if !output_op.is::<{ OperationT::<ComparisonOp>::OPCODE as u8 }>() || !output_op.saturated_use_count.is(0) {
            return V::new();
        }
        // Not if the comparison is in the current block: the InstructionSelector
        // can then combine it with the branch.
        let current_block = self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().current_block();
        if output_idx.id() >= current_block.begin().id() {
            return V::new();
        }
        // Not into a loop header, where the comparison would be recomputed at each
        // iteration. (At this point, a loop header only has its forward
        // predecessor: its back edge is added later.)
        if current_block.is_loop() {
            return V::new();
        }
        // If the comparison is in the single predecessor of the current block, the
        // live ranges of its inputs are barely extended. Otherwise, as for
        // duplication (see MaybeCanDuplicateGenericBinop), not if both inputs are
        // only used by the comparison: this would keep 2 values alive instead of
        // 1, possibly across a loop.
        let predecessor = current_block.last_predecessor();
        let in_predecessor = !predecessor.is_null()
            && predecessor.neighboring_predecessor().is_null()
            && predecessor.contains(output_idx);
        if !in_predecessor
            && self
                .asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>()
                .input_graph()
                .get(comp.left::<Any>().base)
                .saturated_use_count
                .is(1)
            && self
                .asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>()
                .input_graph()
                .get(comp.right::<Any>().base)
                .saturated_use_count
                .is(1)
        {
            return V::new();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::new(self.p()));
        rt::base_after!(
            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
            AssemblerData,
            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
        )
        .comparison(
            rt::base_after!(
                self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                AssemblerData,
                GraphVisitor<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>
            )
            .map_to_new_graph_v::<false, _, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                comp.left::<Any>(),
                -1,
            )
            .base,
            rt::base_after!(
                self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                AssemblerData,
                GraphVisitor<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>
            )
            .map_to_new_graph_v::<false, _, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                comp.right::<Any>(),
                -1,
            )
            .base,
            comp.kind,
            comp.rep,
        )
    }

    #[inline]
    pub unsafe fn maybe_can_duplicate_generic_binop(&self, input_idx: OpIndex, left: OpIndex, right: OpIndex) -> bool {
        if self
            .asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>()
            .input_graph()
            .get(left)
            .saturated_use_count
            .is(1)
            && self
                .asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>()
                .input_graph()
                .get(right)
                .saturated_use_count
                .is(1)
        {
            // We don't duplicate binops when all of their inputs are used a single
            // time (this would increase register pressure by keeping 2 values alive
            // instead of 1).
            return false;
        }
        let binop_output_idx = rt::base_after!(self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(), AssemblerData, GraphVisitor<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(input_idx, -1);
        if self
            .asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>()
            .get(binop_output_idx)
            .saturated_use_count
            .is(0)
        {
            // This is the 1st use of {binop} in the output graph, so there is no need
            // to duplicate it just yet.
            return false;
        }
        true
    }
}

impl
    DuplicationOptimizationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_branch(&self, ig_index: V<None_>, branch: Ptr<BranchOp>) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond = self.asm::<AssemblerMaglevAssertTypesReducer>().input_graph().get(branch.condition().base);
            let mut new_cond = V::<Word32>::new();
            if !self.maybe_duplicate_cond::<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer, MaglevAssertTypesReducer>(cond, branch.condition().base, new_cond.p()) {
                break 'no_change;
            }
            // DCHECK(new_cond.valid());
            rt::base_after!(
                self.asm::<AssemblerMaglevAssertTypesReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMaglevAssertTypesReducer
            )
            .branch_word32(
                new_cond,
                rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    GraphVisitor<MaglevAssertTypesReducer>
                )
                .map_to_new_graph(branch.if_true),
                rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    GraphVisitor<MaglevAssertTypesReducer>
                )
                .map_to_new_graph(branch.if_false),
                branch.hint,
            );
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_input_graph_branch_branch_op_2::<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer, MaglevAssertTypesReducer, StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>, AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>(self, ig_index.base, branch))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_select(&self, ig_index: V<Any>, select: Ptr<SelectOp>) -> V<Any> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond = self.asm::<AssemblerMaglevAssertTypesReducer>().input_graph().get(select.cond().base);
            let mut new_cond = V::<Word32>::new();
            if !self.maybe_duplicate_cond::<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer, MaglevAssertTypesReducer>(cond, select.cond().base, new_cond.p()) {
                break 'no_change;
            }
            // DCHECK(new_cond.valid());
            return rt::base_after!(
                self.asm::<AssemblerMaglevAssertTypesReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMaglevAssertTypesReducer
            )
            .select(
                ConstOrV::from_v(new_cond),
                rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    GraphVisitor<MaglevAssertTypesReducer>
                )
                .map_to_new_graph_v::<false, _, AssemblerMaglevAssertTypesReducer>(select.vtrue(), -1),
                rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    GraphVisitor<MaglevAssertTypesReducer>
                )
                .map_to_new_graph_v::<false, _, AssemblerMaglevAssertTypesReducer>(select.vfalse(), -1),
                select.rep,
                select.hint,
                select.implem,
            );
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_input_graph_select_3::<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer, MaglevAssertTypesReducer, StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>, AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>(self, ig_index.base, select))
    }

    #[inline]
    pub unsafe fn maybe_sink_comparison(&self, comp: Ptr<ComparisonOp>, input_idx: OpIndex) -> V<Word32> {
        // Only for the first use of the comparison in the output graph (further
        // uses are handled by maybe_duplicate_comparison). We cannot require the
        // comparison to have a single use in the input graph, since its other
        // uses are often dead (for instance, a Phi that is not emitted).
        let output_idx = rt::base_after!(
            self.asm::<AssemblerMaglevAssertTypesReducer>(),
            AssemblerData,
            GraphVisitor<MaglevAssertTypesReducer>
        )
        .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerMaglevAssertTypesReducer>(input_idx, -1);
        let output_op = self.asm::<AssemblerMaglevAssertTypesReducer>().get(output_idx);
        if !output_op.is::<{ OperationT::<ComparisonOp>::OPCODE as u8 }>() || !output_op.saturated_use_count.is(0) {
            return V::new();
        }
        // Not if the comparison is in the current block: the InstructionSelector
        // can then combine it with the branch.
        let current_block = self.asm::<AssemblerMaglevAssertTypesReducer>().current_block();
        if output_idx.id() >= current_block.begin().id() {
            return V::new();
        }
        // Not into a loop header, where the comparison would be recomputed at each
        // iteration. (At this point, a loop header only has its forward
        // predecessor: its back edge is added later.)
        if current_block.is_loop() {
            return V::new();
        }
        // If the comparison is in the single predecessor of the current block, the
        // live ranges of its inputs are barely extended. Otherwise, as for
        // duplication (see MaybeCanDuplicateGenericBinop), not if both inputs are
        // only used by the comparison: this would keep 2 values alive instead of
        // 1, possibly across a loop.
        let predecessor = current_block.last_predecessor();
        let in_predecessor = !predecessor.is_null()
            && predecessor.neighboring_predecessor().is_null()
            && predecessor.contains(output_idx);
        if !in_predecessor
            && self
                .asm::<AssemblerMaglevAssertTypesReducer>()
                .input_graph()
                .get(comp.left::<Any>().base)
                .saturated_use_count
                .is(1)
            && self
                .asm::<AssemblerMaglevAssertTypesReducer>()
                .input_graph()
                .get(comp.right::<Any>().base)
                .saturated_use_count
                .is(1)
        {
            return V::new();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::new(self.p()));
        rt::base_after!(
            self.asm::<AssemblerMaglevAssertTypesReducer>(),
            AssemblerData,
            AssemblerOpInterfaceMaglevAssertTypesReducer
        )
        .comparison(
            rt::base_after!(
                self.asm::<AssemblerMaglevAssertTypesReducer>(),
                AssemblerData,
                GraphVisitor<MaglevAssertTypesReducer>
            )
            .map_to_new_graph_v::<false, _, AssemblerMaglevAssertTypesReducer>(comp.left::<Any>(), -1)
            .base,
            rt::base_after!(
                self.asm::<AssemblerMaglevAssertTypesReducer>(),
                AssemblerData,
                GraphVisitor<MaglevAssertTypesReducer>
            )
            .map_to_new_graph_v::<false, _, AssemblerMaglevAssertTypesReducer>(comp.right::<Any>(), -1)
            .base,
            comp.kind,
            comp.rep,
        )
    }

    #[inline]
    pub unsafe fn maybe_can_duplicate_generic_binop(&self, input_idx: OpIndex, left: OpIndex, right: OpIndex) -> bool {
        if self.asm::<AssemblerMaglevAssertTypesReducer>().input_graph().get(left).saturated_use_count.is(1)
            && self.asm::<AssemblerMaglevAssertTypesReducer>().input_graph().get(right).saturated_use_count.is(1)
        {
            // We don't duplicate binops when all of their inputs are used a single
            // time (this would increase register pressure by keeping 2 values alive
            // instead of 1).
            return false;
        }
        let binop_output_idx = rt::base_after!(
            self.asm::<AssemblerMaglevAssertTypesReducer>(),
            AssemblerData,
            GraphVisitor<MaglevAssertTypesReducer>
        )
        .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerMaglevAssertTypesReducer>(input_idx, -1);
        if self.asm::<AssemblerMaglevAssertTypesReducer>().get(binop_output_idx).saturated_use_count.is(0) {
            // This is the 1st use of {binop} in the output graph, so there is no need
            // to duplicate it just yet.
            return false;
        }
        true
    }
}

rt::forward!(DuplicationOptimizationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>>>> as ReduceInputGraphSelect: reduce_input_graph_select(&self, ig_index: V<Any>, select: Ptr<SelectOp>) -> V<Any> = Self::reduce_input_graph_select);
rt::forward!(DuplicationOptimizationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>>> as ReduceInputGraphSelect: reduce_input_graph_select(&self, ig_index: V<Any>, select: Ptr<SelectOp>) -> V<Any> = Self::reduce_input_graph_select);

pub trait MaybeSinkComparison: Sized {
    unsafe fn maybe_sink_comparison(&self, comp: Ptr<ComparisonOp>, input_idx: OpIndex) -> V<Word32>;
}

#[cfg(feature = "unittests")]
rt::forward!(DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>> as MaybeSinkComparison: maybe_sink_comparison(&self, comp: Ptr<ComparisonOp>, input_idx: OpIndex) -> V<Word32> = Self::maybe_sink_comparison);
rt::forward!(DuplicationOptimizationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>>>> as MaybeSinkComparison: maybe_sink_comparison(&self, comp: Ptr<ComparisonOp>, input_idx: OpIndex) -> V<Word32> = Self::maybe_sink_comparison);
rt::forward!(DuplicationOptimizationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>>> as MaybeSinkComparison: maybe_sink_comparison(&self, comp: Ptr<ComparisonOp>, input_idx: OpIndex) -> V<Word32> = Self::maybe_sink_comparison);
#[cfg(feature = "unittests")]
rt::forward!(DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>> as MaybeCanDuplicateGenericBinop: maybe_can_duplicate_generic_binop(&self, input_idx: OpIndex, left: OpIndex, right: OpIndex) -> bool = Self::maybe_can_duplicate_generic_binop);
rt::forward!(DuplicationOptimizationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>>>> as MaybeCanDuplicateGenericBinop: maybe_can_duplicate_generic_binop(&self, input_idx: OpIndex, left: OpIndex, right: OpIndex) -> bool = Self::maybe_can_duplicate_generic_binop);
rt::forward!(DuplicationOptimizationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>>> as MaybeCanDuplicateGenericBinop: maybe_can_duplicate_generic_binop(&self, input_idx: OpIndex, left: OpIndex, right: OpIndex) -> bool = Self::maybe_can_duplicate_generic_binop);

pub trait MaybeCanDuplicateGenericBinop: Sized {
    unsafe fn maybe_can_duplicate_generic_binop(&self, input_idx: OpIndex, left: OpIndex, right: OpIndex) -> bool;
}

pub trait New<T, Reducer>: Sized {
    unsafe fn new(reducer: Ptr<Reducer>) -> DisableValueNumbering;
}
