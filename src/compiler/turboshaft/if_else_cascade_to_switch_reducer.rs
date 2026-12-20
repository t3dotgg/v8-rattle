// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/if-else-cascade-to-switch-reducer.h

use crate::lib::__algorithm::adjacent_find::adjacent_find_Case_ptr_Lambda;
use crate::lib::__algorithm::stable_sort::stable_sort_Case_ptr_Lambda;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_d7631};
use crate::src::base::vector::base_VectorOf_T_256_5c07f;
use crate::src::common::globals::{BranchHint, branch_hint};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, Assembler_GraphVisitor_83cf, GraphEmitter_048c, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OpIndexIterator, Graph_OperationIterator};
use crate::src::compiler::turboshaft::index::{Any, None_, OpIndex, V, WordWithBits};
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::LateEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryOptimizationReducer_7f5c;
use crate::src::compiler::turboshaft::operations::{
    BranchOp, ComparisonOp, ConstantOp, OpEffects, Operation, OperationT, SwitchOp_Case, turboshaft_mask_4d841,
    turboshaft_mask_dc9b0, turboshaft_value_85f4c, turboshaft_value_fdfc2,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_490a;
use crate::src::copies::base::iterator::{IterateWithoutLast_9368, IterateWithoutLast_iterator_range_OpIndexIterator};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfElseCascadeToSwitchReducer_84c6 {
    pub base: LateEscapeAnalysisReducer<MemoryOptimizationReducer_7f5c>,
}

impl IfElseCascadeToSwitchReducer_84c6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LateEscapeAnalysisReducer::<MemoryOptimizationReducer_7f5c>::turboshaft_ctor_ffc30(
            this as *mut LateEscapeAnalysisReducer<MemoryOptimizationReducer_7f5c>,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateEscapeAnalysisReducer::<MemoryOptimizationReducer_7f5c>::turboshaft_dtor_63a6a(
            this as *mut LateEscapeAnalysisReducer<MemoryOptimizationReducer_7f5c>,
        );
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_83cf {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut Assembler_GraphVisitor_83cf
    }

    #[inline]
    pub unsafe fn ReduceInputGraphBranch(this: *mut Self, input_index: OpIndex, branch: *const BranchOp) -> OpIndex {
        let mut current_if_true = std::ptr::null_mut::<Block>();
        let mut current_if_false = std::ptr::null_mut::<Block>();
        let mut current_branch_hint: BranchHint = 0;
        let mut value: u32 = 0;
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            rt::local!(cases, base_SmallVector_fb147<SwitchOp_Case, 16>);
            <base_SmallVector_fb147<SwitchOp_Case, 16>>::ctor::<{ base_kInlineSize_d7631 }>(cases);
            let _cases = rt::guard(cases);
            rt::local!(false_blocks, base_SmallVector_fb147<*const Block, 16>);
            <base_SmallVector_fb147<*const Block, 16>>::ctor::<{ base_kInlineSize_d7631 }>(false_blocks);
            let _false_blocks = rt::guard(false_blocks);
            let mut current_branch = branch;
            let mut next_hint = branch_hint::kNone;
            let mut switch_var = OpIndex::Invalid();
            loop {
                // If we encounter a condition that is not equality, we can't turn it
                // into a switch case.
                let cond = Graph::Get_const(
                    Assembler_GraphVisitor_83cf::input_graph(Self::Asm(this)),
                    BranchOp::condition(current_branch).base,
                );
                if !Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ComparisonOp>::turboshaft_opcode_3c93f }>(
                    cond,
                ) {
                    // 'if(x==0)' may be optimized to 'if(x)', we should take this into
                    // consideration.

                    // The "false" destination will be inlined before the switch is emitted,
                    // so it should only contain pure operations.
                    if !Self::ContainsOnlyPureOps(
                        (*current_branch).if_true,
                        Assembler_GraphVisitor_83cf::input_graph(Self::Asm(this)),
                    ) {
                        break;
                    }
                    let current_var = BranchOp::condition(current_branch).base;
                    if !switch_var.valid() {
                        switch_var = current_var;
                    } else if switch_var.op_ne(current_var) {
                        break;
                    }
                    value = 0;
                    // The true/false of 'if(x)' is reversed from 'if(x==0)'
                    current_if_true = (*current_branch).if_false;
                    current_if_false = (*current_branch).if_true;
                    let mut hint = (*current_branch).hint;
                    current_branch_hint = if hint == branch_hint::kNone {
                        branch_hint::kNone
                    } else if hint == branch_hint::kTrue {
                        branch_hint::kFalse
                    } else {
                        branch_hint::kTrue
                    };
                } else {
                    let equal = Operation::turboshaft_TryCast_const_1024_ea395::<
                        ComparisonOp,
                        { turboshaft_mask_4d841 },
                        { turboshaft_value_85f4c },
                    >(cond);
                    if equal.is_null() {
                        break;
                    }
                    // MachineOptimizationReducer should normalize equality to put constants
                    // right.
                    let right_op = Graph::Get_const(
                        Assembler_GraphVisitor_83cf::input_graph(Self::Asm(this)),
                        ComparisonOp::right::<Any>(equal).base,
                    );
                    if !Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_dc9b0 }, { turboshaft_value_fdfc2 }>(
                        right_op,
                    ) {
                        break;
                    }
                    // The "false" destination will be inlined before the switch is emitted,
                    // so it should only contain pure operations.
                    if !Self::ContainsOnlyPureOps(
                        (*current_branch).if_false,
                        Assembler_GraphVisitor_83cf::input_graph(Self::Asm(this)),
                    ) {
                        break;
                    }
                    let const_op = Operation::Cast_const::<ConstantOp>(right_op);
                    value = ConstantOp::word32(const_op);
                    // If we encounter equal to a different value, we can't introduce
                    // a switch.
                    let current_var = ComparisonOp::left::<Any>(equal).base;
                    if !switch_var.valid() {
                        switch_var = current_var;
                    } else if switch_var.op_ne(current_var) {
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
                if <base_SmallVector_fb147<SwitchOp_Case, 16>>::size(cases) == 0 {
                    // The 1st case gets its original hint.
                    hint = current_branch_hint;
                } else if current_branch_hint == branch_hint::kFalse {
                    // For other cases, if the branch has a kFalse hint, we do use it,
                    // regardless of `next_hint`.
                    hint = branch_hint::kNone;
                }
                if current_branch_hint == branch_hint::kTrue {
                    // This branch is likely true, which means that all subsequent cases are
                    // unlikely.
                    next_hint = branch_hint::kFalse;
                }
                // The current_if_true block becomes the corresponding switch case block.
                <base_SmallVector_fb147<SwitchOp_Case, 16>>::emplace_back_u32_ref_Block_ptr_BranchHint_ref(
                    cases,
                    &raw mut value,
                    &mut GraphVisitor::<Self>::MapToNewGraph(
                        &raw const (*Self::Asm(this)).base_GraphVisitor_32bb,
                        current_if_true,
                    ),
                    &raw mut hint,
                );
                // All pure ops from the if_false block should be executed before
                // the switch, except the last Branch operation (which we drop).
                <base_SmallVector_fb147<*const Block, 16>>::base_push_back_T_935c9(false_blocks, current_if_false);
                // If we encounter a if_false block that doesn't end with a Branch,
                // this means we've reached the end of the cascade.
                let maybe_branch = Block::turboshaft_LastOperation_Graph_ref_const_7c866(
                    current_if_false,
                    Assembler_GraphVisitor_83cf::input_graph(Self::Asm(this)),
                );
                if !Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<BranchOp>::turboshaft_opcode_5cf51 }>(
                    maybe_branch,
                ) {
                    break;
                }
                // Iterate to the next if_false block in the cascade.
                current_branch = Operation::Cast_const::<BranchOp>(maybe_branch);
            }
            // Probably better to keep short if-else cascades as they are.
            if <base_SmallVector_fb147<SwitchOp_Case, 16>>::size(cases) <= 2 {
                break 'no_change;
            }
            let _cmp = CmpEQImpl_usize_usize(
                <base_SmallVector_fb147<SwitchOp_Case, 16>>::size(cases),
                <base_SmallVector_fb147<*const Block, 16>>::size(false_blocks),
            );
            rt::check!(_cmp, V8_Fatal, c"cases.size() == false_blocks.size()");
            // Sorting the cases because it will help figure out if there is a duplicate
            // case (in which case we bailout, since this is not well handled by the
            // code generator).
            // Note that this isn't wasted work: there is a good chance that the
            // instruction selector will emit a binary search for this switch, which
            // will require the cases to be sorted.
            stable_sort_Case_ptr_Lambda(
                <base_SmallVector_fb147<SwitchOp_Case, 16>>::begin(cases),
                <base_SmallVector_fb147<SwitchOp_Case, 16>>::end(cases),
                IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253 { _empty: 0 },
            );
            let it = adjacent_find_Case_ptr_Lambda(
                <base_SmallVector_fb147<SwitchOp_Case, 16>>::begin(cases),
                <base_SmallVector_fb147<SwitchOp_Case, 16>>::end(cases),
                IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_256 { _empty: 0 },
            );
            if it != <base_SmallVector_fb147<SwitchOp_Case, 16>>::end(cases) {
                break 'no_change;
            }
            return Self::EmitSwitch(this, switch_var, cases, false_blocks, current_if_false, next_hint).base;
        }
        UniformReducerAdapter::<ValueNumberingReducer_490a>::turboshaft_ReduceInputGraphBranch_OpIndex_BranchOp_ref_b3793(this as *mut UniformReducerAdapter<ValueNumberingReducer_490a>, input_index, branch)
    }

    #[inline]
    pub unsafe fn ContainsOnlyPureOps(block: *const Block, graph: *const Graph) -> bool {
        let range_1 = IterateWithoutLast_9368(&Graph::operations_const(graph, block));
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            // We are moving the block content to before the switch, effectively
            // moving it before the previously existing branches.
            if !OpEffects::hoistable_before_a_branch(&Operation::Effects(op)) {
                return false;
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        true
    }

    /// Visits and emits {input_block} right now (ie, in the current block)
    /// until the one before the last operation is reached.
    #[inline]
    pub unsafe fn InlineAllOperationsWithoutLast(this: *mut Self, input_block: *const Block) {
        let mut all_ops =
            Graph::OperationIndices(Assembler_GraphVisitor_83cf::input_graph(Self::Asm(this)), input_block);
        let range_1 = IterateWithoutLast_iterator_range_OpIndexIterator(&raw mut all_ops);
        let mut begin_1 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = begin_1.op_deref();
            GraphVisitor::<Self>::turboshaft_InlineOp_OpIndex_Block_ptr_a34b8(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb,
                op,
                input_block,
            );
            Graph_OpIndexIterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn EmitSwitch(
        this: *mut Self,
        switch_var: OpIndex,
        cases: *mut base_SmallVector_fb147<SwitchOp_Case, 16>,
        false_blocks: *mut base_SmallVector_fb147<*const Block, 16>,
        current_if_false: *mut Block,
        next_hint: BranchHint,
    ) -> V<None_> {
        // We're skipping the last false block, as it becomes the default block.
        let mut i: usize = 0;
        while i < <base_SmallVector_fb147<*const Block, 16>>::size(false_blocks).wrapping_sub(1) {
            let block = *<base_SmallVector_fb147<*const Block, 16>>::op_index(false_blocks, i);
            Self::InlineAllOperationsWithoutLast(this, block);
            i += 1;
        }
        // The last current_if_true block that ends the cascade becomes the default
        // case.
        let default_block = current_if_false;
        AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_Switch_V_Word32_Vector_Case_Block_ptr_BranchHint_3c56c(&raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, V::<WordWithBits<32>>::new_OpIndex(GraphVisitor::<Self>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_5d529(&raw mut (*Self::Asm(this)).base_GraphVisitor_32bb, switch_var, -1)), Zone::internal_CloneVector_T_149_dd0fb::<SwitchOp_Case>(Graph::graph_zone(Assembler_GraphVisitor_83cf::output_graph(Self::Asm(this))), base_VectorOf_T_256_5c07f::<SwitchOp_Case, 16>(cases)), GraphVisitor::<Self>::MapToNewGraph(&raw const (*Self::Asm(this)).base_GraphVisitor_32bb, default_block), next_hint);
        V::<None_>::new_OpIndex(OpIndex::Invalid())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253 {
    pub _empty: u8,
}

impl IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253 {
    #[inline]
    pub unsafe fn call(this: *const Self, a: SwitchOp_Case, b: SwitchOp_Case) -> bool { a.value < b.value }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_256 {
    pub _empty: u8,
}

impl IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_256 {
    #[inline]
    pub unsafe fn call(this: *const Self, a: SwitchOp_Case, b: SwitchOp_Case) -> bool { a.value == b.value }
}
