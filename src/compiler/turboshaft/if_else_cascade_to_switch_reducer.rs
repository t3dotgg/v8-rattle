// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/if-else-cascade-to-switch-reducer.h

use crate::lib::__algorithm::adjacent_find::adjacent_find_Case_ptr_Lambda;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::small_vector::{SmallVector_Case_16, SmallVector_const_Block_ptr_16};
use crate::src::base::vector::VectorOf_SmallVector_Case_16_ref;
use crate::src::common::globals::{BranchHint, branch_hint};
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface_bed2, Assembler_GraphVisitor_83cf};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor_32bb;
use crate::src::compiler::turboshaft::graph::{
    Block, Graph, Graph_OpIndexIterator, Graph_OperationIterator_const_Operation_const_Graph,
};
use crate::src::compiler::turboshaft::index::{OpIndex, V_None_, V_Word32};
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::LateEscapeAnalysisReducer_3718;
use crate::src::compiler::turboshaft::operations::{
    BranchOp, ComparisonOp, ConstantOp, OpEffects, Operation, SwitchOp_Case,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_da37;
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::copies::base::iterator::{
    IterateWithoutLast_9368, IterateWithoutLast_iterator_range_OpIndexIterator, iterator_range_OpIndexIterator,
    iterator_range_b68d,
};
use crate::src::copies::lib::__algorithm::stable_sort::stable_sort_Case_ptr_Lambda;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfElseCascadeToSwitchReducer_84c6 {
    pub base: LateEscapeAnalysisReducer_3718,
}

impl IfElseCascadeToSwitchReducer_84c6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LateEscapeAnalysisReducer_3718::ctor(this as *mut LateEscapeAnalysisReducer_3718);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateEscapeAnalysisReducer_3718::dtor(this as *mut LateEscapeAnalysisReducer_3718);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_83cf {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_83cf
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
            rt::local!(cases, SmallVector_Case_16);
            SmallVector_Case_16::ctor(cases);
            let _cases = rt::guard(cases);
            rt::local!(false_blocks, SmallVector_const_Block_ptr_16);
            SmallVector_const_Block_ptr_16::ctor(false_blocks);
            let _false_blocks = rt::guard(false_blocks);
            let mut current_branch = branch;
            let mut next_hint: BranchHint = branch_hint::kNone;
            let mut switch_var = OpIndex::Invalid();
            loop {
                // If we encounter a condition that is not equality, we can't turn it
                // into a switch case.
                let cond: *const Operation = Graph::Get_const(
                    Assembler_GraphVisitor_83cf::input_graph(Self::Asm(this)),
                    BranchOp::condition(current_branch).base,
                );
                if !Operation::Is_ComparisonOp(cond) {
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
                    let equal = Operation::TryCast_be1c(cond);
                    if equal.is_null() {
                        break;
                    }
                    // MachineOptimizationReducer should normalize equality to put constants
                    // right.
                    let right_op: *const Operation = Graph::Get_const(
                        Assembler_GraphVisitor_83cf::input_graph(Self::Asm(this)),
                        ComparisonOp::right_Any(equal).base,
                    );
                    if !Operation::Is_3d40(right_op) {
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
                    let const_op: *const ConstantOp = Operation::Cast_ConstantOp_const(right_op);
                    value = ConstantOp::word32(const_op);
                    // If we encounter equal to a different value, we can't introduce
                    // a switch.
                    let current_var = ComparisonOp::left_Any(equal).base;
                    if !switch_var.valid() {
                        switch_var = current_var;
                    } else if switch_var.op_ne(current_var) {
                        break;
                    }
                    current_if_true = (*current_branch).if_true;
                    current_if_false = (*current_branch).if_false;
                    current_branch_hint = (*current_branch).hint;
                }
                let mut hint = next_hint;
                if SmallVector_Case_16::size(cases) == 0 {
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
                SmallVector_Case_16::emplace_back_u32_ref_Block_ptr_BranchHint_ref(
                    cases,
                    &raw mut value,
                    &mut GraphVisitor_32bb::MapToNewGraph(
                        &raw const (*Self::Asm(this)).base_GraphVisitor_32bb,
                        current_if_true,
                    ),
                    &raw mut hint,
                );
                // All pure ops from the if_false block should be executed before
                // the switch, except the last Branch operation (which we drop).
                SmallVector_const_Block_ptr_16::push_back(false_blocks, current_if_false);
                // If we encounter a if_false block that doesn't end with a Branch,
                // this means we've reached the end of the cascade.
                let maybe_branch: *const Operation = Block::turboshaft_LastOperation_Graph_ref_const_7c866(
                    current_if_false,
                    Assembler_GraphVisitor_83cf::input_graph(Self::Asm(this)),
                );
                if !Operation::Is_BranchOp(maybe_branch) {
                    break;
                }
                // Iterate to the next if_false block in the cascade.
                current_branch = Operation::Cast_BranchOp_const(maybe_branch);
            }
            // Probably better to keep short if-else cascades as they are.
            if SmallVector_Case_16::size(cases) <= 2 {
                break 'no_change;
            }
            let _cmp = CmpEQImpl_usize_usize(
                SmallVector_Case_16::size(cases),
                SmallVector_const_Block_ptr_16::size(false_blocks),
            );
            rt::check!(_cmp, V8_Fatal, c"cases.size() == false_blocks.size()");
            // Sorting the cases because it will help figure out if there is a duplicate
            // case (in which case we bailout, since this is not well handled by the
            // code generator).
            // Note that this isn't wasted work: there is a good chance that the
            // instruction selector will emit a binary search for this switch, which
            // will require the cases to be sorted.
            stable_sort_Case_ptr_Lambda(
                SmallVector_Case_16::begin(cases),
                SmallVector_Case_16::end(cases),
                IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253 { _empty: 0 },
            );
            let it = adjacent_find_Case_ptr_Lambda(
                SmallVector_Case_16::begin(cases),
                SmallVector_Case_16::end(cases),
                IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_256 { _empty: 0 },
            );
            if it != SmallVector_Case_16::end(cases) {
                break 'no_change;
            }
            return Self::EmitSwitch(this, switch_var, cases, false_blocks, current_if_false, next_hint).base;
        }
        UniformReducerAdapter_da37::ReduceInputGraphBranch(this as *mut UniformReducerAdapter_da37, input_index, branch)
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

impl IfElseCascadeToSwitchReducer_84c6 {
    #[inline]
    pub unsafe fn ContainsOnlyPureOps(block: *const Block, graph: *const Graph) -> bool {
        let range_1 = IterateWithoutLast_9368(&Graph::operations_const(graph, block));
        let mut begin_1 = iterator_range_b68d::begin(&raw const range_1);
        let end_1 = iterator_range_b68d::end(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op: *const Operation = Graph_OperationIterator_const_Operation_const_Graph::op_deref(&raw mut begin_1);
            // We are moving the block content to before the switch, effectively
            // moving it before the previously existing branches.
            if !OpEffects::hoistable_before_a_branch(&Operation::Effects(op)) {
                return false;
            }
            Graph_OperationIterator_const_Operation_const_Graph::op_inc(&raw mut begin_1);
        }
        true
    }

    // Visits and emits {input_block} right now (ie, in the current block)
    // until the one before the last operation is reached.
    #[inline]
    pub unsafe fn InlineAllOperationsWithoutLast(this: *mut Self, input_block: *const Block) {
        let mut all_ops =
            Graph::OperationIndices(Assembler_GraphVisitor_83cf::input_graph(Self::Asm(this)), input_block);
        let range_1 = IterateWithoutLast_iterator_range_OpIndexIterator(&raw mut all_ops);
        let mut begin_1 = iterator_range_OpIndexIterator::begin(&raw const range_1);
        let end_1 = iterator_range_OpIndexIterator::end(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op: OpIndex = begin_1.op_deref();
            GraphVisitor_32bb::InlineOp(&raw mut (*Self::Asm(this)).base_GraphVisitor_32bb, op, input_block);
            Graph_OpIndexIterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn EmitSwitch(
        this: *mut Self,
        switch_var: OpIndex,
        cases: *mut SmallVector_Case_16,
        false_blocks: *mut SmallVector_const_Block_ptr_16,
        current_if_false: *mut Block,
        next_hint: BranchHint,
    ) -> V_None_ {
        // We're skipping the last false block, as it becomes the default block.
        let mut i: usize = 0;
        while i < SmallVector_const_Block_ptr_16::size(false_blocks).wrapping_sub(1) {
            let block = *SmallVector_const_Block_ptr_16::op_index(false_blocks, i);
            Self::InlineAllOperationsWithoutLast(this, block);
            i = i.wrapping_add(1);
        }
        // The last current_if_true block that ends the cascade becomes the default
        // case.
        let default_block = current_if_false;
        AssemblerOpInterface_bed2::Switch(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base,
            V_Word32::new_OpIndex(GraphVisitor_32bb::MapToNewGraph_0(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb,
                switch_var,
                -1,
            )),
            Zone::CloneVector_Case_Case_array(
                Graph::graph_zone(Assembler_GraphVisitor_83cf::output_graph(Self::Asm(this))),
                VectorOf_SmallVector_Case_16_ref(cases),
            ),
            GraphVisitor_32bb::MapToNewGraph(&raw const (*Self::Asm(this)).base_GraphVisitor_32bb, default_block),
            next_hint,
        );
        V_None_::new_OpIndex(OpIndex::Invalid())
    }
}
