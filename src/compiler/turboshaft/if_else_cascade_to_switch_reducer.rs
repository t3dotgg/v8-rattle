// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/if-else-cascade-to-switch-reducer.h

use crate::experimental::redline::core_::tunable::Call;
use crate::lib::algorithm::stable_sort;
use crate::src::base::iterator::{iterate_without_last, iterate_without_last_t, iterator_range};
use crate::src::base::logging::check_eq_3;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::vector_of;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerIfElseCascadeToSwitchReducer, AssemblerOpInterface, Construct, Destroy,
    GraphEmitterIfElseCascadeToSwitchReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::{Block, Graph, OpIndexIterator, OperationIterator};
use crate::src::compiler::turboshaft::index::{Any, None_, OpIndex, V, WordWithBits};
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::LateEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryOptimizationReducerStackBottom;
use crate::src::compiler::turboshaft::operations::{
    BranchOp, ComparisonOp, ConstantOp, OP_MASK_T_MASK_1095216660735, OP_MASK_T_MASK_281470681743615,
    OP_MASK_T_VALUE_75, OP_MASK_T_VALUE_82, OpEffects, Operation, OperationT, SwitchOpCase,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerIfElseCascadeToSwitchReducer;
use crate::src::copies::lib::algorithm::adjacent_find;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfElseCascadeToSwitchReducer {
    pub base: LateEscapeAnalysisReducer<MemoryOptimizationReducerStackBottom>,
}

impl IfElseCascadeToSwitchReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LateEscapeAnalysisReducer::<MemoryOptimizationReducerStackBottom>::construct::<
            AssemblerIfElseCascadeToSwitchReducer,
            AssemblerIfElseCascadeToSwitchReducer,
        >(this as *mut LateEscapeAnalysisReducer<MemoryOptimizationReducerStackBottom>);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LateEscapeAnalysisReducer::<MemoryOptimizationReducerStackBottom>::destroy(
            this as *mut LateEscapeAnalysisReducer<MemoryOptimizationReducerStackBottom>,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerIfElseCascadeToSwitchReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerIfElseCascadeToSwitchReducer
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, input_index: OpIndex, branch: *const BranchOp) -> OpIndex {
        let mut current_if_true = std::ptr::null_mut::<Block>();
        let mut current_if_false = std::ptr::null_mut::<Block>();
        let mut current_branch_hint = BranchHint::None;
        let mut value: u32 = 0;
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            rt::object!(SmallVector<SwitchOpCase, 16>, cases = <SmallVector<SwitchOpCase, 16>>::construct());
            rt::object!(SmallVector<*const Block, 16>, false_blocks = <SmallVector<*const Block, 16>>::construct());
            let mut current_branch = branch;
            let mut next_hint = BranchHint::None;
            let mut switch_var = OpIndex::invalid();
            loop {
                // If we encounter a condition that is not equality, we can't turn it
                // into a switch case.
                let cond = Graph::get(
                    AssemblerIfElseCascadeToSwitchReducer::input_graph(Self::asm(this)),
                    BranchOp::condition(current_branch).base,
                );
                if !Operation::is::<{ OperationT::<ComparisonOp>::OPCODE as u8 }>(cond) {
                    // 'if(x==0)' may be optimized to 'if(x)', we should take this into
                    // consideration.

                    // The "false" destination will be inlined before the switch is emitted,
                    // so it should only contain pure operations.
                    if !Self::contains_only_pure_ops(
                        (*current_branch).if_true,
                        AssemblerIfElseCascadeToSwitchReducer::input_graph(Self::asm(this)),
                    ) {
                        break;
                    }
                    let current_var = BranchOp::condition(current_branch).base;
                    if !switch_var.valid() {
                        switch_var = current_var;
                    } else if switch_var.ne(current_var) {
                        break;
                    }
                    value = 0;
                    // The true/false of 'if(x)' is reversed from 'if(x==0)'
                    current_if_true = (*current_branch).if_false;
                    current_if_false = (*current_branch).if_true;
                    let mut hint = (*current_branch).hint;
                    current_branch_hint = if matches!(hint, BranchHint::None) {
                        BranchHint::None
                    } else if matches!(hint, BranchHint::True) {
                        BranchHint::False
                    } else {
                        BranchHint::True
                    };
                } else {
                    let equal = Operation::try_cast_op_mask_t::<
                        ComparisonOp,
                        { OP_MASK_T_MASK_281470681743615 },
                        { OP_MASK_T_VALUE_75 },
                    >(cond);
                    if equal.is_null() {
                        break;
                    }
                    // MachineOptimizationReducer should normalize equality to put constants
                    // right.
                    let right_op = Graph::get(
                        AssemblerIfElseCascadeToSwitchReducer::input_graph(Self::asm(this)),
                        ComparisonOp::right::<Any>(equal).base,
                    );
                    if !Operation::is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OP_MASK_T_VALUE_82 }>(right_op) {
                        break;
                    }
                    // The "false" destination will be inlined before the switch is emitted,
                    // so it should only contain pure operations.
                    if !Self::contains_only_pure_ops(
                        (*current_branch).if_false,
                        AssemblerIfElseCascadeToSwitchReducer::input_graph(Self::asm(this)),
                    ) {
                        break;
                    }
                    let const_op = Operation::cast_const::<ConstantOp>(right_op);
                    value = ConstantOp::word32(const_op);
                    // If we encounter equal to a different value, we can't introduce
                    // a switch.
                    let current_var = ComparisonOp::left::<Any>(equal).base;
                    if !switch_var.valid() {
                        switch_var = current_var;
                    } else if switch_var.ne(current_var) {
                        break;
                    }
                    current_if_true = (*current_branch).if_true;
                    current_if_false = (*current_branch).if_false;
                    current_branch_hint = (*current_branch).hint;
                }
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
                let mut hint = next_hint;
                if <SmallVector<SwitchOpCase, 16>>::size(cases) == 0 {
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
                <SmallVector<SwitchOpCase, 16>>::emplace_back_2::<u32, *mut Block, BranchHint, *mut u32, *mut BranchHint>(
                    cases,
                    &raw mut value,
                    &mut GraphVisitor::<Self>::map_to_new_graph(
                        &raw const (*Self::asm(this)).base_reducer_stack,
                        current_if_true,
                    ),
                    &raw mut hint,
                );
                // All pure ops from the if_false block should be executed before
                // the switch, except the last Branch operation (which we drop).
                <SmallVector<*const Block, 16>>::push_back(false_blocks, current_if_false);
                // If we encounter a if_false block that doesn't end with a Branch,
                // this means we've reached the end of the cascade.
                let maybe_branch = Block::last_operation(
                    current_if_false,
                    AssemblerIfElseCascadeToSwitchReducer::input_graph(Self::asm(this)),
                );
                if !Operation::is::<{ OperationT::<BranchOp>::OPCODE as u8 }>(maybe_branch) {
                    break;
                }
                // Iterate to the next if_false block in the cascade.
                current_branch = Operation::cast_const::<BranchOp>(maybe_branch);
            }
            // Probably better to keep short if-else cascades as they are.
            if <SmallVector<SwitchOpCase, 16>>::size(cases) <= 2 {
                break 'no_change;
            }
            check_eq_3!(
                <SmallVector<SwitchOpCase, 16>>::size(cases),
                <SmallVector<*const Block, 16>>::size(false_blocks),
                c"cases.size() == false_blocks.size()"
            );
            // Sorting the cases because it will help figure out if there is a duplicate
            // case (in which case we bailout, since this is not well handled by the
            // code generator).
            // Note that this isn't wasted work: there is a good chance that the
            // instruction selector will emit a binary search for this switch, which
            // will require the cases to be sorted.
            stable_sort::<*mut SwitchOpCase, IfElseCascadeToSwitchReducerReduceInputGraphBranchClosure, 128>(
                <SmallVector<SwitchOpCase, 16>>::begin(cases),
                <SmallVector<SwitchOpCase, 16>>::end(cases),
                IfElseCascadeToSwitchReducerReduceInputGraphBranchClosure { _empty: 0 },
            );
            let it = adjacent_find(
                <SmallVector<SwitchOpCase, 16>>::begin(cases),
                <SmallVector<SwitchOpCase, 16>>::end(cases),
                IfElseCascadeToSwitchReducerReduceInputGraphBranchClosure_2 { _empty: 0 },
            );
            if it != <SmallVector<SwitchOpCase, 16>>::end(cases) {
                break 'no_change;
            }
            return Self::emit_switch(this, switch_var, cases, false_blocks, current_if_false, next_hint).base;
        }
        UniformReducerAdapter::<ValueNumberingReducerIfElseCascadeToSwitchReducer>::reduce_input_graph_branch(
            this as *mut UniformReducerAdapter<ValueNumberingReducerIfElseCascadeToSwitchReducer>,
            input_index,
            branch,
        )
    }

    #[inline]
    pub unsafe fn contains_only_pure_ops(block: *const Block, graph: *const Graph) -> bool {
        let range = iterate_without_last_t::<OperationIterator<*const Graph>>(&Graph::operations_const(graph, block));
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            // We are moving the block content to before the switch, effectively
            // moving it before the previously existing branches.
            if !OpEffects::hoistable_before_a_branch(&Operation::effects(op)) {
                return false;
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        true
    }

    /// Visits and emits {input_block} right now (ie, in the current block)
    /// until the one before the last operation is reached.
    #[inline]
    pub unsafe fn inline_all_operations_without_last(this: *mut Self, input_block: *const Block) {
        let mut all_ops =
            Graph::operation_indices(AssemblerIfElseCascadeToSwitchReducer::input_graph(Self::asm(this)), input_block);
        let range = iterate_without_last::<OpIndexIterator>(&raw mut all_ops);
        let mut begin = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
        let end = iterator_range::<OpIndexIterator>::end_2(&raw const range);
        while begin.ne(end) {
            let op = begin.deref();
            GraphVisitor::<Self>::inline_op::<AssemblerIfElseCascadeToSwitchReducer>(
                &raw mut (*Self::asm(this)).base_reducer_stack,
                op,
                input_block,
            );
            OpIndexIterator::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn emit_switch(
        this: *mut Self,
        switch_var: OpIndex,
        cases: *mut SmallVector<SwitchOpCase, 16>,
        false_blocks: *mut SmallVector<*const Block, 16>,
        current_if_false: *mut Block,
        next_hint: BranchHint,
    ) -> V<None_> {
        // We're skipping the last false block, as it becomes the default block.
        let mut i: usize = 0;
        while i < <SmallVector<*const Block, 16>>::size(false_blocks).wrapping_sub(1) {
            let block = *<SmallVector<*const Block, 16>>::index(false_blocks, i);
            Self::inline_all_operations_without_last(this, block);
            i += 1;
        }
        // The last current_if_true block that ends the cascade becomes the default
        // case.
        let default_block = current_if_false;
        AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::switch(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, V::<WordWithBits<32>>::from_op_index(GraphVisitor::<Self>::map_to_new_graph_op_index_op_index_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_memory_optimization_reducer_late_escape_analysis_reducer_if_else_cascade_to_switch_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, switch_var, -1)), Zone::clone_vector::<SwitchOpCase>(Graph::graph_zone(AssemblerIfElseCascadeToSwitchReducer::output_graph(Self::asm(this))), vector_of::<SmallVector<SwitchOpCase, 16>, SwitchOpCase>(cases)), GraphVisitor::<Self>::map_to_new_graph(&raw const (*Self::asm(this)).base_reducer_stack, default_block), next_hint);
        V::from_op_index(OpIndex::invalid())
    }
}

impl Construct<(), (), (), (), (), ()> for IfElseCascadeToSwitchReducer {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { IfElseCascadeToSwitchReducer::construct(this) }
}

impl Destroy for IfElseCascadeToSwitchReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { IfElseCascadeToSwitchReducer::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfElseCascadeToSwitchReducerReduceInputGraphBranchClosure {
    pub _empty: u8,
}

impl IfElseCascadeToSwitchReducerReduceInputGraphBranchClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: SwitchOpCase, b: SwitchOpCase) -> bool { a.value < b.value }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfElseCascadeToSwitchReducerReduceInputGraphBranchClosure_2 {
    pub _empty: u8,
}

impl IfElseCascadeToSwitchReducerReduceInputGraphBranchClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, a: SwitchOpCase, b: SwitchOpCase) -> bool { a.value == b.value }
}

impl Call<SwitchOpCase, SwitchOpCase, bool> for IfElseCascadeToSwitchReducerReduceInputGraphBranchClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: SwitchOpCase, b: SwitchOpCase) -> bool {
        IfElseCascadeToSwitchReducerReduceInputGraphBranchClosure::call(this, a, b)
    }
}

impl Call<SwitchOpCase, SwitchOpCase, bool> for IfElseCascadeToSwitchReducerReduceInputGraphBranchClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: SwitchOpCase, b: SwitchOpCase) -> bool {
        IfElseCascadeToSwitchReducerReduceInputGraphBranchClosure_2::call(this, a, b)
    }
}
