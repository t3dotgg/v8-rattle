// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/if-else-cascade-to-switch-reducer.h

use crate::lib::algorithm::stable_sort;
use crate::src::base::iterator::iterate_without_last;
use crate::src::base::logging::check_eq;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::template_meta_programming::list::List1_2;
use crate::src::base::vector::vector_of;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerIfElseCascadeToSwitchReducer, AssemblerOpInterfaceIfElseCascadeToSwitchReducer,
    EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{Any, None_, OpIndex, V};
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::LateEscapeAnalysisReducerGraphEmitter;
use crate::src::compiler::turboshaft::operations::{
    BranchOp, ComparisonOp, ConstantOp, OP_MASK_T_MASK_1095216660735, OP_MASK_T_MASK_281470681743615,
    OP_MASK_T_VALUE_76, OP_MASK_T_VALUE_83, OperationT, SwitchOpCase,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::copies::base::iterator::iterate_without_last_op_index_iterator;
use crate::src::copies::lib::algorithm::adjacent_find;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfElseCascadeToSwitchReducer {
    pub base: LateEscapeAnalysisReducerGraphEmitter,
}

rt::derives!(IfElseCascadeToSwitchReducer, base: LateEscapeAnalysisReducerGraphEmitter);

impl IfElseCascadeToSwitchReducer {
    #[inline]
    pub unsafe fn construct(&self) { LateEscapeAnalysisReducerGraphEmitter::construct(self); }

    #[inline]
    pub unsafe fn destroy(&self) { LateEscapeAnalysisReducerGraphEmitter::destroy(self); }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerIfElseCascadeToSwitchReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch(&self, input_index: OpIndex, branch: Ptr<BranchOp>) -> OpIndex {
        let mut current_if_true = Ptr::<Block>::null();
        let mut current_if_false = Ptr::<Block>::null();
        let mut current_branch_hint = BranchHint::None;
        let mut value: u32 = 0;
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            rt::object!(SmallVector<SwitchOpCase, 16>, cases = <SmallVector<SwitchOpCase, 16>>::construct());
            rt::object!(SmallVector<Ptr<Block>, 16>, false_blocks = <SmallVector<Ptr<Block>, 16>>::construct());
            let mut current_branch = branch;
            let mut next_hint = BranchHint::None;
            let mut switch_var = OpIndex::invalid();
            loop {
                // If we encounter a condition that is not equality, we can't turn it
                // into a switch case.
                let cond = self.asm().input_graph().get(current_branch.condition().base);
                if !cond.is::<{ OperationT::<ComparisonOp>::OPCODE as u8 }>() {
                    // 'if(x==0)' may be optimized to 'if(x)', we should take this into
                    // consideration.

                    // The "false" destination will be inlined before the switch is emitted,
                    // so it should only contain pure operations.
                    if !Self::contains_only_pure_ops(current_branch.if_true, self.asm().input_graph()) {
                        break;
                    }
                    let current_var = current_branch.condition().base;
                    if !switch_var.valid() {
                        switch_var = current_var;
                    } else if switch_var.ne(current_var) {
                        break;
                    }
                    value = 0;
                    // The true/false of 'if(x)' is reversed from 'if(x==0)'
                    current_if_true = current_branch.if_false;
                    current_if_false = current_branch.if_true;
                    let mut hint = current_branch.hint;
                    current_branch_hint = if matches!(hint, BranchHint::None) {
                        BranchHint::None
                    } else if matches!(hint, BranchHint::True) {
                        BranchHint::False
                    } else {
                        BranchHint::True
                    };
                } else {
                    let equal = cond
                        .try_cast_op_mask_t::<ComparisonOp, { OP_MASK_T_MASK_281470681743615 }, { OP_MASK_T_VALUE_76 }>(
                        );
                    if equal.is_null() {
                        break;
                    }
                    // MachineOptimizationReducer should normalize equality to put constants
                    // right.
                    let right_op = self.asm().input_graph().get(equal.right::<Any>().base);
                    if !right_op.is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OP_MASK_T_VALUE_83 }>() {
                        break;
                    }
                    // The "false" destination will be inlined before the switch is emitted,
                    // so it should only contain pure operations.
                    if !Self::contains_only_pure_ops(current_branch.if_false, self.asm().input_graph()) {
                        break;
                    }
                    let const_op = (*right_op).cast::<ConstantOp>();
                    value = const_op.word32();
                    // If we encounter equal to a different value, we can't introduce
                    // a switch.
                    let current_var = equal.left::<Any>().base;
                    if !switch_var.valid() {
                        switch_var = current_var;
                    } else if switch_var.ne(current_var) {
                        break;
                    }
                    current_if_true = current_branch.if_true;
                    current_if_false = current_branch.if_false;
                    current_branch_hint = current_branch.hint;
                }
                // DCHECK(current_if_true && current_if_false);
                // We can't just use `current_branch->hint` for every case. Consider:
                //
                //     if (a) { }
                //     else if (b) { }
                //     else if (likely(c)) { }
                //     else if (d) { }
                //     else { }
                //
                // The fact that `c` is Likely doesn't tell anything about the likelyness
                // of `a` and `b` compared to `c`, which means that `c` shouldn't have the
                // Likely hint in the switch. However, since `c` is likely here, it means
                // that `d` and "default" are both unlikely, even in the switch.
                //
                // So, for the 1st case, we use `current_branch->hint`.
                // Then, when we encounter a Likely hint, we mark all of the subsequent
                // cases are Unlikely, but don't mark the current one as Likely. This is
                // done with the `next_hint` variable, which is initially kNone, but
                // because kFalse when we encounter a Likely branch.
                // We never set `next_hint` as kTrue as it would only apply to subsequent
                // cases and not to already-emitted cases. The only case that could thus
                // have a kTrue annotation is the 1st one.
                // DCHECK_NE(next_hint, BranchHint::kTrue);
                let mut hint = next_hint;
                if cases.size() == 0 {
                    // The 1st case gets its original hint.
                    hint = current_branch_hint;
                } else if matches!(current_branch_hint, BranchHint::False) {
                    // For other cases, if the branch has a kFalse hint, we do use it,
                    // regardless of `next_hint`.
                    hint = BranchHint::None;
                }
                if matches!(current_branch_hint, BranchHint::True) {
                    // This branch is likely true, which means that all subsequent cases are
                    // unlikely.
                    next_hint = BranchHint::False;
                }
                // The current_if_true block becomes the corresponding switch case block.
                cases.emplace_back_2::<Ptr<u32>, _, Ptr<BranchHint>, _, _>(
                    value.p(),
                    Ptr::to(
                        &mut rt::base_after!(self.asm(), AssemblerData, GraphVisitor<Self>)
                            .map_to_new_graph(current_if_true),
                    ),
                    hint.p(),
                );
                // All pure ops from the if_false block should be executed before
                // the switch, except the last Branch operation (which we drop).
                false_blocks.push_back(current_if_false);
                // If we encounter a if_false block that doesn't end with a Branch,
                // this means we've reached the end of the cascade.
                let maybe_branch = current_if_false.last_operation(self.asm().input_graph());
                if !maybe_branch.is::<{ OperationT::<BranchOp>::OPCODE as u8 }>() {
                    break;
                }
                // Iterate to the next if_false block in the cascade.
                current_branch = (*maybe_branch).cast::<BranchOp>();
            }
            // Probably better to keep short if-else cascades as they are.
            if cases.size() <= 2 {
                break 'no_change;
            }
            check_eq!(cases.size(), false_blocks.size(), c"cases.size() == false_blocks.size()");
            // Sorting the cases because it will help figure out if there is a duplicate
            // case (in which case we bailout, since this is not well handled by the
            // code generator).
            // Note that this isn't wasted work: there is a good chance that the
            // instruction selector will emit a binary search for this switch, which
            // will require the cases to be sorted.
            stable_sort::<_, _, 128>(cases.begin_mut(), cases.end_mut(), ReduceInputGraphBranchClosure { _empty: 0 });
            let it = adjacent_find(cases.begin_mut(), cases.end_mut(), |a: SwitchOpCase, b: SwitchOpCase| {
                a.value == b.value
            });
            if it != cases.end_mut() {
                break 'no_change;
            }
            return self.emit_switch(switch_var, cases, false_blocks, current_if_false, next_hint).base;
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::reduce_input_graph_branch::<AssemblerIfElseCascadeToSwitchReducer, List1_2, Self, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>>(self, input_index, branch)
    }

    #[inline]
    pub unsafe fn contains_only_pure_ops(block: Ptr<Block>, graph: Ptr<Graph>) -> bool {
        let range = iterate_without_last(Ptr::to(&mut graph.operations(block)));
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let op = begin.deref_const();
            // We are moving the block content to before the switch, effectively
            // moving it before the previously existing branches.
            if !op.effects().hoistable_before_a_branch() {
                return false;
            }
            begin.inc();
        }
        true
    }

    /// Visits and emits {input_block} right now (ie, in the current block)
    /// until the one before the last operation is reached.
    #[inline]
    pub unsafe fn inline_all_operations_without_last(&self, input_block: Ptr<Block>) {
        let mut all_ops = self.asm().input_graph().operation_indices(input_block);
        let range = iterate_without_last_op_index_iterator(all_ops.p());
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let op = begin.deref();
            rt::base_after!(self.asm(), AssemblerData, GraphVisitor<Self>).inline_op(op, input_block);
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn emit_switch(
        &self,
        switch_var: OpIndex,
        cases: Ptr<SmallVector<SwitchOpCase, 16>>,
        false_blocks: Ptr<SmallVector<Ptr<Block>, 16>>,
        current_if_false: Ptr<Block>,
        next_hint: BranchHint,
    ) -> V<None_> {
        // We're skipping the last false block, as it becomes the default block.
        let mut i: usize = 0;
        while i < false_blocks.size().wrapping_sub(1) {
            let block = *false_blocks.index_mut(i);
            self.inline_all_operations_without_last(block);
            i += 1;
        }
        // The last current_if_true block that ends the cascade becomes the default
        // case.
        let default_block = current_if_false;
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer).switch(
            V::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, GraphVisitor<Self>)
                    .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerIfElseCascadeToSwitchReducer>(
                        switch_var, -1,
                    ),
            ),
            self.asm().output_graph().graph_zone().clone_vector(vector_of::<
                _,
                SwitchOpCase,
                SmallVector<SwitchOpCase, 16>,
            >(cases)),
            rt::base_after!(self.asm(), AssemblerData, GraphVisitor<Self>).map_to_new_graph(default_block),
            next_hint,
        );
        V::from_op_index(OpIndex::invalid())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceInputGraphBranchClosure {
    pub _empty: u8,
}

impl ReduceInputGraphBranchClosure {
    #[inline]
    pub unsafe fn call(&self, a: SwitchOpCase, b: SwitchOpCase) -> bool { a.value < b.value }
}
