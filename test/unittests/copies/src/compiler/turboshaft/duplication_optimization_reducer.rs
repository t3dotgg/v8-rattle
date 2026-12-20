// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/duplication-optimization-reducer.h

use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducer_1d92, GraphEmitter_a94d, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{Any, ConstOrV_Word32_u32, None_, OpIndex, V, Word, WordWithBits};
use crate::src::compiler::turboshaft::operations::{
    BranchOp, ComparisonOp, Operation, OperationT, SelectOp, ShiftOp, WordBinopOp, opcode, word_binop_op_kind,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_ef05;
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::turboshaft::value_numbering_reducer::DisableValueNumbering;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_GraphVisitor_7f3a;

impl DuplicationOptimizationReducer<EmitProjectionReducer_1d92> {
    #[inline]
    pub unsafe fn turboshaft_ctor_43a3a(this: *mut Self) {
        EmitProjectionReducer_1d92::turboshaft_ctor_04887(this as *mut EmitProjectionReducer_1d92);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_28e50(this: *mut Self) {
        EmitProjectionReducer_1d92::turboshaft_dtor_1f635(this as *mut EmitProjectionReducer_1d92);
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphBranch_V_None__BranchOp_ref_386ea(
        this: *mut Self,
        ig_index: V<None_>,
        branch: *const BranchOp,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let cond = Graph::Get_const(
                Assembler_GraphVisitor_7f3a::input_graph(Self::Asm::<Assembler_GraphVisitor_7f3a>(this)),
                BranchOp::condition(branch).base,
            );
            let mut new_cond = V::<WordWithBits<32>>::new();
            if !Self::turboshaft_MaybeDuplicateCond_Operation_ref_OpIndex_V_Word32_ptr_4de3f(
                this,
                cond,
                BranchOp::condition(branch).base,
                &raw mut new_cond,
            ) {
                break 'no_change;
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitter_a94d>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_b9a2e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609.base.base.base.base.base.base.base, new_cond, GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::MapToNewGraph(&raw const (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609, (*branch).if_true), GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::MapToNewGraph(&raw const (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609, (*branch).if_false), (*branch).hint);
            return V::<None_>::Invalid();
        }
        V::<None_>::new_OpIndex(
            UniformReducerAdapter_ef05::turboshaft_ReduceInputGraphBranch_OpIndex_BranchOp_ref_05c98(
                this as *mut UniformReducerAdapter_ef05,
                ig_index.base,
                branch,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphSelect_V_Any_SelectOp_ref_8365c(
        this: *mut Self,
        ig_index: V<Any>,
        select: *const SelectOp,
    ) -> V<Any> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let cond = Graph::Get_const(
                Assembler_GraphVisitor_7f3a::input_graph(Self::Asm::<Assembler_GraphVisitor_7f3a>(this)),
                SelectOp::cond(select).base,
            );
            let mut new_cond = V::<WordWithBits<32>>::new();
            if !Self::turboshaft_MaybeDuplicateCond_Operation_ref_OpIndex_V_Word32_ptr_4de3f(
                this,
                cond,
                SelectOp::cond(select).base,
                &raw mut new_cond,
            ) {
                break 'no_change;
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_a94d>>::turboshaft_Select_Any_Any_ConstOrV_Word32_u32_V_Any_V_Any_RegisterReprese_89f09(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(new_cond), GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::turboshaft_MapToNewGraph_T_i32_263_5f8ff::<Any>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609, SelectOp::vtrue(select), -1), GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::turboshaft_MapToNewGraph_T_i32_263_5f8ff::<Any>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609, SelectOp::vfalse(select), -1), (*select).rep, (*select).hint, (*select).implem);
        }
        V::<Any>::new_OpIndex(UniformReducerAdapter_ef05::turboshaft_ReduceInputGraphSelect_OpIndex_SelectOp_ref_0bda5(
            this as *mut UniformReducerAdapter_ef05,
            ig_index.base,
            select,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_MaybeDuplicateCond_Operation_ref_OpIndex_V_Word32_ptr_4de3f(
        this: *mut Self,
        cond: *const Operation,
        input_idx: OpIndex,
        new_cond: *mut V<WordWithBits<32>>,
    ) -> bool {
        let comp = Operation::turboshaft_TryCast_const_1024_c504d::<
            ComparisonOp,
            { OperationT::<ComparisonOp>::turboshaft_opcode_3c93f },
        >(cond);
        if !comp.is_null() {
            *new_cond = Self::turboshaft_MaybeSinkComparison_ComparisonOp_ref_OpIndex_9c0f1(this, comp, input_idx);
            if (*new_cond).base.valid() {
                return true;
            }
        }
        if (*cond).saturated_use_count.Is(1) {
            return false;
        }
        match (*cond).opcode {
            opcode::kComparison => {
                *new_cond = Self::turboshaft_MaybeDuplicateComparison_ComparisonOp_ref_OpIndex_faf4a(
                    this,
                    Operation::Cast_const::<ComparisonOp>(cond),
                    input_idx,
                );
            }
            opcode::kWordBinop => {
                *new_cond = V::<WordWithBits<32>>::new_OpIndex(
                    Self::turboshaft_MaybeDuplicateWordBinop_WordBinopOp_ref_OpIndex_d5c41(
                        this,
                        Operation::Cast_const::<WordBinopOp>(cond),
                        input_idx,
                    ),
                );
            }
            opcode::kShift => {
                *new_cond =
                    V::<WordWithBits<32>>::new_OpIndex(Self::turboshaft_MaybeDuplicateShift_ShiftOp_ref_OpIndex_a1d1c(
                        this,
                        Operation::Cast_const::<ShiftOp>(cond),
                        input_idx,
                    ));
            }
            _ => return false,
        }
        (*new_cond).base.valid()
    }

    #[inline]
    pub unsafe fn turboshaft_MaybeSinkComparison_ComparisonOp_ref_OpIndex_9c0f1(
        this: *mut Self,
        comp: *const ComparisonOp,
        input_idx: OpIndex,
    ) -> V<WordWithBits<32>> {
        // Only for the first use of the comparison in the output graph (further
        // uses are handled by MaybeDuplicateComparison). We cannot require the
        // comparison to have a single use in the input graph, since its other
        // uses are often dead (for instance, a Phi that is not emitted).
        let output_idx = GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_413dd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609, input_idx, -1);
        let output_op = Assembler_GraphVisitor_7f3a::Get(Self::Asm::<Assembler_GraphVisitor_7f3a>(this), output_idx);
        if !Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ComparisonOp>::turboshaft_opcode_3c93f }>(
            output_op,
        ) || !(*output_op).saturated_use_count.Is(0)
        {
            return V::<WordWithBits<32>>::new();
        }
        // Not if the comparison is in the current block: the InstructionSelector
        // can then combine it with the branch.
        let current_block =
            Assembler_GraphVisitor_7f3a::current_block(Self::Asm::<Assembler_GraphVisitor_7f3a>(this)) as *const Block;
        if output_idx.id() >= Block::begin(current_block).id() {
            return V::<WordWithBits<32>>::new();
        }
        // Not into a loop header, where the comparison would be recomputed at each
        // iteration. (At this point, a loop header only has its forward
        // predecessor: its back edge is added later.)
        if Block::IsLoop(current_block) {
            return V::<WordWithBits<32>>::new();
        }
        // If the comparison is in the single predecessor of the current block, the
        // live ranges of its inputs are barely extended. Otherwise, as for
        // duplication (see MaybeCanDuplicateGenericBinop), not if both inputs are
        // only used by the comparison: this would keep 2 values alive instead of
        // 1, possibly across a loop.
        let predecessor = Block::LastPredecessor(current_block) as *const Block;
        let in_predecessor = !predecessor.is_null()
            && Block::NeighboringPredecessor(predecessor).is_null()
            && Block::Contains(predecessor, output_idx);
        if !in_predecessor
            && (*Graph::Get_const(
                Assembler_GraphVisitor_7f3a::input_graph(Self::Asm::<Assembler_GraphVisitor_7f3a>(this)),
                ComparisonOp::left::<Any>(comp).base,
            ))
            .saturated_use_count
            .Is(1)
            && (*Graph::Get_const(
                Assembler_GraphVisitor_7f3a::input_graph(Self::Asm::<Assembler_GraphVisitor_7f3a>(this)),
                ComparisonOp::right::<Any>(comp).base,
            ))
            .saturated_use_count
            .Is(1)
        {
            return V::<WordWithBits<32>>::new();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::new_1d3c(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_a94d>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_64a9d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609.base.base.base.base.base.base.base, GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::turboshaft_MapToNewGraph_T_i32_263_5f8ff::<Any>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609, ComparisonOp::left::<Any>(comp), -1).base, GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::turboshaft_MapToNewGraph_T_i32_263_5f8ff::<Any>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609, ComparisonOp::right::<Any>(comp), -1).base, (*comp).kind, (*comp).rep)
    }

    #[inline]
    pub unsafe fn turboshaft_MaybeCanDuplicateGenericBinop_OpIndex_OpIndex_OpIndex_4e3ba(
        this: *mut Self,
        input_idx: OpIndex,
        left: OpIndex,
        right: OpIndex,
    ) -> bool {
        if (*Graph::Get_const(
            Assembler_GraphVisitor_7f3a::input_graph(Self::Asm::<Assembler_GraphVisitor_7f3a>(this)),
            left,
        ))
        .saturated_use_count
        .Is(1)
            && (*Graph::Get_const(
                Assembler_GraphVisitor_7f3a::input_graph(Self::Asm::<Assembler_GraphVisitor_7f3a>(this)),
                right,
            ))
            .saturated_use_count
            .Is(1)
        {
            // We don't duplicate binops when all of their inputs are used a single
            // time (this would increase register pressure by keeping 2 values alive
            // instead of 1).
            return false;
        }
        let binop_output_idx = GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_413dd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609, input_idx, -1);
        if (*Assembler_GraphVisitor_7f3a::Get(Self::Asm::<Assembler_GraphVisitor_7f3a>(this), binop_output_idx))
            .saturated_use_count
            .Is(0)
        {
            // This is the 1st use of {binop} in the output graph, so there is no need
            // to duplicate it just yet.
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn turboshaft_MaybeDuplicateWordBinop_WordBinopOp_ref_OpIndex_d5c41(
        this: *mut Self,
        binop: *const WordBinopOp,
        input_idx: OpIndex,
    ) -> OpIndex {
        if !Self::turboshaft_MaybeCanDuplicateGenericBinop_OpIndex_OpIndex_OpIndex_4e3ba(
            this,
            input_idx,
            WordBinopOp::left_Word(binop).base,
            WordBinopOp::right_Word(binop).base,
        ) {
            return OpIndex::Invalid();
        }
        match (*binop).kind {
            word_binop_op_kind::kSignedDiv
            | word_binop_op_kind::kUnsignedDiv
            | word_binop_op_kind::kSignedMod
            | word_binop_op_kind::kUnsignedMod => {
                // These operations are somewhat expensive, and duplicating them is
                // probably not worth it.
                return OpIndex::Invalid();
            }
            _ => {}
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::new_1d3c(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_a94d>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_55fcd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609.base.base.base.base.base.base.base, GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::turboshaft_MapToNewGraph_T_i32_263_5f8ff::<Word>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609, WordBinopOp::left_Word(binop), -1), GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::turboshaft_MapToNewGraph_T_i32_263_5f8ff::<Word>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609, WordBinopOp::right_Word(binop), -1), (*binop).kind, (*binop).rep).base
    }

    #[inline]
    pub unsafe fn turboshaft_MaybeDuplicateComparison_ComparisonOp_ref_OpIndex_faf4a(
        this: *mut Self,
        comp: *const ComparisonOp,
        input_idx: OpIndex,
    ) -> V<WordWithBits<32>> {
        if !Self::turboshaft_MaybeCanDuplicateGenericBinop_OpIndex_OpIndex_OpIndex_4e3ba(
            this,
            input_idx,
            ComparisonOp::left::<Any>(comp).base,
            ComparisonOp::right::<Any>(comp).base,
        ) {
            return V::<WordWithBits<32>>::new();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::new_1d3c(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_a94d>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_64a9d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609.base.base.base.base.base.base.base, GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::turboshaft_MapToNewGraph_T_i32_263_5f8ff::<Any>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609, ComparisonOp::left::<Any>(comp), -1).base, GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::turboshaft_MapToNewGraph_T_i32_263_5f8ff::<Any>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609, ComparisonOp::right::<Any>(comp), -1).base, (*comp).kind, (*comp).rep)
    }

    #[inline]
    pub unsafe fn turboshaft_MaybeDuplicateShift_ShiftOp_ref_OpIndex_a1d1c(
        this: *mut Self,
        shift: *const ShiftOp,
        input_idx: OpIndex,
    ) -> OpIndex {
        if !Self::turboshaft_MaybeCanDuplicateGenericBinop_OpIndex_OpIndex_OpIndex_4e3ba(
            this,
            input_idx,
            ShiftOp::left::<Word>(shift).base,
            ShiftOp::right(shift).base,
        ) {
            return OpIndex::Invalid();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::new_1d3c(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_a94d>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_e6b16(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609.base.base.base.base.base.base.base, GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::turboshaft_MapToNewGraph_T_i32_263_5f8ff::<Word>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609, ShiftOp::left::<Word>(shift), -1), ConstOrV_Word32_u32::new_Word32(GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::turboshaft_MapToNewGraph_T_i32_263_5f8ff::<WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609, ShiftOp::right(shift), -1)), (*shift).kind, (*shift).rep).base
    }
}
