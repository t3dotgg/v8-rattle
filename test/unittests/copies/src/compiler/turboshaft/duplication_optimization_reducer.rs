// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/duplication-optimization-reducer.h

use crate::src::base::template_meta_programming::list::List1;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceDuplicationOptimizationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::index::{Any, ConstOrV, None_, OpIndex, V, Word32};
use crate::src::compiler::turboshaft::operations::{BranchOp, ComparisonOp, OperationT, SelectOp};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::DisableValueNumbering;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerDuplicationOptimizationReducer;
use rt::{Place as _, Ptr, Text as _};

impl DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>> {
    #[inline]
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<AssemblerOpInterfaceDuplicationOptimizationReducer>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        EmitProjectionReducer::<AssemblerOpInterfaceDuplicationOptimizationReducer>::destroy(self);
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch(&self, ig_index: V<None_>, branch: Ptr<BranchOp>) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond = self.asm::<AssemblerDuplicationOptimizationReducer>().input_graph().get(branch.condition().base);
            let mut new_cond = V::<Word32>::new();
            if !self
                .maybe_duplicate_cond::<AssemblerDuplicationOptimizationReducer, List1, DuplicationOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                >>(cond, branch.condition().base, new_cond.p())
            {
                break 'no_change;
            }
            // DCHECK(new_cond.valid());
            rt::base_after!(
                self.asm::<AssemblerDuplicationOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDuplicationOptimizationReducer
            )
            .branch_word32(
                new_cond,
                rt::base_after!(
                    self.asm::<AssemblerDuplicationOptimizationReducer>(),
                    AssemblerData,
                    GraphVisitor<
                        DuplicationOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                        >,
                    >
                )
                .map_to_new_graph(branch.if_true),
                rt::base_after!(
                    self.asm::<AssemblerDuplicationOptimizationReducer>(),
                    AssemblerData,
                    GraphVisitor<
                        DuplicationOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                        >,
                    >
                )
                .map_to_new_graph(branch.if_false),
                branch.hint,
            );
            return V::invalid();
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceDuplicationOptimizationReducer>::reduce_input_graph_branch_2::<
                AssemblerDuplicationOptimizationReducer,
                DuplicationOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                >,
            >(self, ig_index.base, branch),
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_select(&self, ig_index: V<Any>, select: Ptr<SelectOp>) -> V<Any> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond = self.asm::<AssemblerDuplicationOptimizationReducer>().input_graph().get(select.cond().base);
            let mut new_cond = V::<Word32>::new();
            if !self
                .maybe_duplicate_cond::<AssemblerDuplicationOptimizationReducer, List1, DuplicationOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                >>(cond, select.cond().base, new_cond.p())
            {
                break 'no_change;
            }
            // DCHECK(new_cond.valid());
            return rt::base_after!(
                self.asm::<AssemblerDuplicationOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDuplicationOptimizationReducer
            )
            .select(
                ConstOrV::from_v(new_cond),
                rt::base_after!(
                    self.asm::<AssemblerDuplicationOptimizationReducer>(),
                    AssemblerData,
                    GraphVisitor<
                        DuplicationOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                        >,
                    >
                )
                .map_to_new_graph_v::<false, _, AssemblerDuplicationOptimizationReducer>(select.vtrue(), -1),
                rt::base_after!(
                    self.asm::<AssemblerDuplicationOptimizationReducer>(),
                    AssemblerData,
                    GraphVisitor<
                        DuplicationOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                        >,
                    >
                )
                .map_to_new_graph_v::<false, _, AssemblerDuplicationOptimizationReducer>(select.vfalse(), -1),
                select.rep,
                select.hint,
                select.implem,
            );
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceDuplicationOptimizationReducer>::reduce_input_graph_select_6::<
                AssemblerDuplicationOptimizationReducer,
                DuplicationOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                >,
            >(self, ig_index.base, select),
        )
    }

    #[inline]
    pub unsafe fn maybe_sink_comparison(&self, comp: Ptr<ComparisonOp>, input_idx: OpIndex) -> V<Word32> {
        // Only for the first use of the comparison in the output graph (further
        // uses are handled by maybe_duplicate_comparison). We cannot require the
        // comparison to have a single use in the input graph, since its other
        // uses are often dead (for instance, a Phi that is not emitted).
        let output_idx = rt::base_after!(
            self.asm::<AssemblerDuplicationOptimizationReducer>(),
            AssemblerData,
            GraphVisitor<
                DuplicationOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                >,
            >
        )
        .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerDuplicationOptimizationReducer>(input_idx, -1);
        let output_op = self.asm::<AssemblerDuplicationOptimizationReducer>().get(output_idx);
        if !output_op.is::<{ OperationT::<ComparisonOp>::OPCODE as u8 }>() || !output_op.saturated_use_count.is(0) {
            return V::new();
        }
        // Not if the comparison is in the current block: the InstructionSelector
        // can then combine it with the branch.
        let current_block = self.asm::<AssemblerDuplicationOptimizationReducer>().current_block();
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
                .asm::<AssemblerDuplicationOptimizationReducer>()
                .input_graph()
                .get(comp.left::<Any>().base)
                .saturated_use_count
                .is(1)
            && self
                .asm::<AssemblerDuplicationOptimizationReducer>()
                .input_graph()
                .get(comp.right::<Any>().base)
                .saturated_use_count
                .is(1)
        {
            return V::new();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::from_assembler(self.p()));
        rt::base_after!(
            self.asm::<AssemblerDuplicationOptimizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceDuplicationOptimizationReducer
        )
        .comparison(
            rt::base_after!(
                self.asm::<AssemblerDuplicationOptimizationReducer>(),
                AssemblerData,
                GraphVisitor<
                    DuplicationOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                    >,
                >
            )
            .map_to_new_graph_v::<false, _, AssemblerDuplicationOptimizationReducer>(comp.left::<Any>(), -1)
            .base,
            rt::base_after!(
                self.asm::<AssemblerDuplicationOptimizationReducer>(),
                AssemblerData,
                GraphVisitor<
                    DuplicationOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                    >,
                >
            )
            .map_to_new_graph_v::<false, _, AssemblerDuplicationOptimizationReducer>(comp.right::<Any>(), -1)
            .base,
            comp.kind,
            comp.rep,
        )
    }

    #[inline]
    pub unsafe fn maybe_can_duplicate_generic_binop(&self, input_idx: OpIndex, left: OpIndex, right: OpIndex) -> bool {
        if self.asm::<AssemblerDuplicationOptimizationReducer>().input_graph().get(left).saturated_use_count.is(1)
            && self.asm::<AssemblerDuplicationOptimizationReducer>().input_graph().get(right).saturated_use_count.is(1)
        {
            // We don't duplicate binops when all of their inputs are used a single
            // time (this would increase register pressure by keeping 2 values alive
            // instead of 1).
            return false;
        }
        let binop_output_idx = rt::base_after!(
            self.asm::<AssemblerDuplicationOptimizationReducer>(),
            AssemblerData,
            GraphVisitor<
                DuplicationOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                >,
            >
        )
        .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerDuplicationOptimizationReducer>(input_idx, -1);
        if self.asm::<AssemblerDuplicationOptimizationReducer>().get(binop_output_idx).saturated_use_count.is(0) {
            // This is the 1st use of {binop} in the output graph, so there is no need
            // to duplicate it just yet.
            return false;
        }
        true
    }
}
