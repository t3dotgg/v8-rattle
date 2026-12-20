// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/duplication-optimization-reducer.h

use crate::src::base::template_meta_programming::list::{list1_GraphVisitor_7bc6, tmp_list1_032b1};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, Assembler_GraphVisitor_46d9, Assembler_GraphVisitor_81c9,
    EmitProjectionReducer, GraphEmitter, GraphEmitter_002e, GraphEmitter_2ebf, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::copying_phase::{GraphVisitor, GraphVisitor_0735};
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{Any, ConstOrV_Word32_u32, None_, OpIndex, V, Word, WordWithBits};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer_48ed;
use crate::src::compiler::turboshaft::operations::{
    BranchOp, ComparisonOp, Operation, OperationT, SelectOp, ShiftOp, WordBinopOp, opcode, word_binop_op_kind,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    DisableValueNumbering, ValueNumberingReducer, ValueNumberingReducer_584f, ValueNumberingReducer_5f26,
};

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
// (CloneBlockAndGoto): the comparison stays in the predecessor, and the branch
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

pub type DuplicationOptimizationReducer_926a = DuplicationOptimizationReducer<
    InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer_584f>>,
>;

impl DuplicationOptimizationReducer_926a {
    #[inline]
    pub unsafe fn turboshaft_ctor_b3d66(this: *mut Self) {
        InstructionSelectionNormalizationReducer::<EmitProjectionReducer<ValueNumberingReducer_584f>>::turboshaft_ctor_0d76e(this as *mut InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer_584f>>);
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphBranch_V_None__BranchOp_ref_276cc(
        this: *mut Self,
        ig_index: V<None_>,
        branch: *const BranchOp,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let cond = Graph::Get_const(
                Assembler_GraphVisitor_81c9::input_graph(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
                BranchOp::condition(branch).base,
            );
            let mut new_cond = V::<WordWithBits<32>>::new();
            if !Self::turboshaft_MaybeDuplicateCond_Operation_ref_OpIndex_V_Word32_ptr_82913(
                this,
                cond,
                BranchOp::condition(branch).base,
                &raw mut new_cond,
            ) {
                break 'no_change;
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_1e780(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, new_cond, GraphVisitor_0735::MapToNewGraph(&raw const (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735, (*branch).if_true), GraphVisitor_0735::MapToNewGraph(&raw const (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735, (*branch).if_false), (*branch).hint);
            return V::<None_>::Invalid();
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_584f>::turboshaft_ReduceInputGraphBranch_OpIndex_BranchOp_ref_2dc4b(this as *mut UniformReducerAdapter<ValueNumberingReducer_584f>, ig_index.base, branch))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphSelect_V_Any_SelectOp_ref_68478(
        this: *mut Self,
        ig_index: V<Any>,
        select: *const SelectOp,
    ) -> V<Any> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let cond = Graph::Get_const(
                Assembler_GraphVisitor_81c9::input_graph(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
                SelectOp::cond(select).base,
            );
            let mut new_cond = V::<WordWithBits<32>>::new();
            if !Self::turboshaft_MaybeDuplicateCond_Operation_ref_OpIndex_V_Word32_ptr_82913(
                this,
                cond,
                SelectOp::cond(select).base,
                &raw mut new_cond,
            ) {
                break 'no_change;
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_Select_Any_Any_ConstOrV_Word32_u32_V_Any_V_Any_RegisterReprese_326fa(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(new_cond), GraphVisitor_0735::turboshaft_MapToNewGraph_T_i32_263_0e7b5::<Any>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735, SelectOp::vtrue(select), -1), GraphVisitor_0735::turboshaft_MapToNewGraph_T_i32_263_0e7b5::<Any>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735, SelectOp::vfalse(select), -1), (*select).rep, (*select).hint, (*select).implem);
        }
        V::<Any>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_584f>::turboshaft_ReduceInputGraphSelect_OpIndex_SelectOp_ref_6f244(this as *mut UniformReducerAdapter<ValueNumberingReducer_584f>, ig_index.base, select))
    }

    #[inline]
    pub unsafe fn turboshaft_MaybeDuplicateCond_Operation_ref_OpIndex_V_Word32_ptr_82913(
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
            *new_cond = Self::turboshaft_MaybeSinkComparison_ComparisonOp_ref_OpIndex_4201e(this, comp, input_idx);
            if (*new_cond).base.valid() {
                return true;
            }
        }
        if (*cond).saturated_use_count.Is(1) {
            return false;
        }
        match (*cond).opcode {
            opcode::kComparison => {
                *new_cond = Self::turboshaft_MaybeDuplicateComparison_ComparisonOp_ref_OpIndex_290a9(
                    this,
                    Operation::Cast_const::<ComparisonOp>(cond),
                    input_idx,
                );
            }
            opcode::kWordBinop => {
                *new_cond = V::<WordWithBits<32>>::new_OpIndex(
                    Self::turboshaft_MaybeDuplicateWordBinop_WordBinopOp_ref_OpIndex_05fce(
                        this,
                        Operation::Cast_const::<WordBinopOp>(cond),
                        input_idx,
                    ),
                );
            }
            opcode::kShift => {
                *new_cond =
                    V::<WordWithBits<32>>::new_OpIndex(Self::turboshaft_MaybeDuplicateShift_ShiftOp_ref_OpIndex_af196(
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
    pub unsafe fn turboshaft_MaybeSinkComparison_ComparisonOp_ref_OpIndex_4201e(
        this: *mut Self,
        comp: *const ComparisonOp,
        input_idx: OpIndex,
    ) -> V<WordWithBits<32>> {
        // Only for the first use of the comparison in the output graph (further
        // uses are handled by MaybeDuplicateComparison). We cannot require the
        // comparison to have a single use in the input graph, since its other
        // uses are often dead (for instance, a Phi that is not emitted).
        let output_idx = GraphVisitor_0735::turboshaft_MapToNewGraph_0_OpIndex_i32_237_bc69a(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735,
            input_idx,
            -1,
        );
        let output_op = Assembler_GraphVisitor_81c9::Get(Self::Asm::<Assembler_GraphVisitor_81c9>(this), output_idx);
        if !Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ComparisonOp>::turboshaft_opcode_3c93f }>(
            output_op,
        ) || !(*output_op).saturated_use_count.Is(0)
        {
            return V::<WordWithBits<32>>::new();
        }
        // Not if the comparison is in the current block: the InstructionSelector
        // can then combine it with the branch.
        let current_block =
            Assembler_GraphVisitor_81c9::current_block(Self::Asm::<Assembler_GraphVisitor_81c9>(this)) as *const Block;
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
                Assembler_GraphVisitor_81c9::input_graph(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
                ComparisonOp::left::<Any>(comp).base,
            ))
            .saturated_use_count
            .Is(1)
            && (*Graph::Get_const(
                Assembler_GraphVisitor_81c9::input_graph(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
                ComparisonOp::right::<Any>(comp).base,
            ))
            .saturated_use_count
            .Is(1)
        {
            return V::<WordWithBits<32>>::new();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::new::<Assembler_GraphVisitor_81c9, tmp_list1_032b1>(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_d5399(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, GraphVisitor_0735::turboshaft_MapToNewGraph_T_i32_263_0e7b5::<Any>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735, ComparisonOp::left::<Any>(comp), -1).base, GraphVisitor_0735::turboshaft_MapToNewGraph_T_i32_263_0e7b5::<Any>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735, ComparisonOp::right::<Any>(comp), -1).base, (*comp).kind, (*comp).rep)
    }

    #[inline]
    pub unsafe fn turboshaft_MaybeCanDuplicateGenericBinop_OpIndex_OpIndex_OpIndex_35b6a(
        this: *mut Self,
        input_idx: OpIndex,
        left: OpIndex,
        right: OpIndex,
    ) -> bool {
        if (*Graph::Get_const(
            Assembler_GraphVisitor_81c9::input_graph(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
            left,
        ))
        .saturated_use_count
        .Is(1)
            && (*Graph::Get_const(
                Assembler_GraphVisitor_81c9::input_graph(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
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
        let binop_output_idx = GraphVisitor_0735::turboshaft_MapToNewGraph_0_OpIndex_i32_237_bc69a(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735,
            input_idx,
            -1,
        );
        if (*Assembler_GraphVisitor_81c9::Get(Self::Asm::<Assembler_GraphVisitor_81c9>(this), binop_output_idx))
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
    pub unsafe fn turboshaft_MaybeDuplicateWordBinop_WordBinopOp_ref_OpIndex_05fce(
        this: *mut Self,
        binop: *const WordBinopOp,
        input_idx: OpIndex,
    ) -> OpIndex {
        if !Self::turboshaft_MaybeCanDuplicateGenericBinop_OpIndex_OpIndex_OpIndex_35b6a(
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
        let _disable_gvn = rt::scoped(DisableValueNumbering::new::<Assembler_GraphVisitor_81c9, tmp_list1_032b1>(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_c6c06(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, GraphVisitor_0735::turboshaft_MapToNewGraph_T_i32_263_0e7b5::<Word>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735, WordBinopOp::left_Word(binop), -1), GraphVisitor_0735::turboshaft_MapToNewGraph_T_i32_263_0e7b5::<Word>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735, WordBinopOp::right_Word(binop), -1), (*binop).kind, (*binop).rep).base
    }

    #[inline]
    pub unsafe fn turboshaft_MaybeDuplicateComparison_ComparisonOp_ref_OpIndex_290a9(
        this: *mut Self,
        comp: *const ComparisonOp,
        input_idx: OpIndex,
    ) -> V<WordWithBits<32>> {
        if !Self::turboshaft_MaybeCanDuplicateGenericBinop_OpIndex_OpIndex_OpIndex_35b6a(
            this,
            input_idx,
            ComparisonOp::left::<Any>(comp).base,
            ComparisonOp::right::<Any>(comp).base,
        ) {
            return V::<WordWithBits<32>>::new();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::new::<Assembler_GraphVisitor_81c9, tmp_list1_032b1>(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_d5399(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, GraphVisitor_0735::turboshaft_MapToNewGraph_T_i32_263_0e7b5::<Any>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735, ComparisonOp::left::<Any>(comp), -1).base, GraphVisitor_0735::turboshaft_MapToNewGraph_T_i32_263_0e7b5::<Any>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735, ComparisonOp::right::<Any>(comp), -1).base, (*comp).kind, (*comp).rep)
    }

    #[inline]
    pub unsafe fn turboshaft_MaybeDuplicateShift_ShiftOp_ref_OpIndex_af196(
        this: *mut Self,
        shift: *const ShiftOp,
        input_idx: OpIndex,
    ) -> OpIndex {
        if !Self::turboshaft_MaybeCanDuplicateGenericBinop_OpIndex_OpIndex_OpIndex_35b6a(
            this,
            input_idx,
            ShiftOp::left::<Word>(shift).base,
            ShiftOp::right(shift).base,
        ) {
            return OpIndex::Invalid();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::new::<Assembler_GraphVisitor_81c9, tmp_list1_032b1>(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_65bd7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, GraphVisitor_0735::turboshaft_MapToNewGraph_T_i32_263_0e7b5::<Word>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735, ShiftOp::left::<Word>(shift), -1), ConstOrV_Word32_u32::new_Word32(GraphVisitor_0735::turboshaft_MapToNewGraph_T_i32_263_0e7b5::<WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735, ShiftOp::right(shift), -1)), (*shift).kind, (*shift).rep).base
    }
}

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
    pub unsafe fn turboshaft_dtor_fd7c5(this: *mut Self) {
        InstructionSelectionNormalizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::turboshaft_dtor_506fb(
            this as *mut InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        );
    }
}

pub type DuplicationOptimizationReducer_4b8e = DuplicationOptimizationReducer<
    InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer_5f26>>,
>;

impl DuplicationOptimizationReducer_4b8e {
    #[inline]
    pub unsafe fn turboshaft_ctor_07601(this: *mut Self) {
        InstructionSelectionNormalizationReducer::<EmitProjectionReducer<ValueNumberingReducer_5f26>>::turboshaft_ctor_043b0(this as *mut InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer_5f26>>);
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphBranch_V_None__BranchOp_ref_544c4(
        this: *mut Self,
        ig_index: V<None_>,
        branch: *const BranchOp,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let cond = Graph::Get_const(
                Assembler_GraphVisitor_46d9::input_graph(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
                BranchOp::condition(branch).base,
            );
            let mut new_cond = V::<WordWithBits<32>>::new();
            if !Self::turboshaft_MaybeDuplicateCond_Operation_ref_OpIndex_V_Word32_ptr_66d72(
                this,
                cond,
                BranchOp::condition(branch).base,
                &raw mut new_cond,
            ) {
                break 'no_change;
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_ec87a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, new_cond, GraphVisitor::<MaglevAssertTypesReducer_48ed>::MapToNewGraph(&raw const (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752, (*branch).if_true), GraphVisitor::<MaglevAssertTypesReducer_48ed>::MapToNewGraph(&raw const (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752, (*branch).if_false), (*branch).hint);
            return V::<None_>::Invalid();
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_5f26>::turboshaft_ReduceInputGraphBranch_OpIndex_BranchOp_ref_6870f(this as *mut UniformReducerAdapter<ValueNumberingReducer_5f26>, ig_index.base, branch))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphSelect_V_Any_SelectOp_ref_04948(
        this: *mut Self,
        ig_index: V<Any>,
        select: *const SelectOp,
    ) -> V<Any> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let cond = Graph::Get_const(
                Assembler_GraphVisitor_46d9::input_graph(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
                SelectOp::cond(select).base,
            );
            let mut new_cond = V::<WordWithBits<32>>::new();
            if !Self::turboshaft_MaybeDuplicateCond_Operation_ref_OpIndex_V_Word32_ptr_66d72(
                this,
                cond,
                SelectOp::cond(select).base,
                &raw mut new_cond,
            ) {
                break 'no_change;
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Select_Any_Any_ConstOrV_Word32_u32_V_Any_V_Any_RegisterReprese_07df8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(new_cond), GraphVisitor::<MaglevAssertTypesReducer_48ed>::turboshaft_MapToNewGraph_T_i32_263_7e5cd::<Any>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752, SelectOp::vtrue(select), -1), GraphVisitor::<MaglevAssertTypesReducer_48ed>::turboshaft_MapToNewGraph_T_i32_263_7e5cd::<Any>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752, SelectOp::vfalse(select), -1), (*select).rep, (*select).hint, (*select).implem);
        }
        V::<Any>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_5f26>::turboshaft_ReduceInputGraphSelect_OpIndex_SelectOp_ref_c26f1(this as *mut UniformReducerAdapter<ValueNumberingReducer_5f26>, ig_index.base, select))
    }

    #[inline]
    pub unsafe fn turboshaft_MaybeDuplicateCond_Operation_ref_OpIndex_V_Word32_ptr_66d72(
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
            *new_cond = Self::turboshaft_MaybeSinkComparison_ComparisonOp_ref_OpIndex_76183(this, comp, input_idx);
            if (*new_cond).base.valid() {
                return true;
            }
        }
        if (*cond).saturated_use_count.Is(1) {
            return false;
        }
        match (*cond).opcode {
            opcode::kComparison => {
                *new_cond = Self::turboshaft_MaybeDuplicateComparison_ComparisonOp_ref_OpIndex_0a8bc(
                    this,
                    Operation::Cast_const::<ComparisonOp>(cond),
                    input_idx,
                );
            }
            opcode::kWordBinop => {
                *new_cond = V::<WordWithBits<32>>::new_OpIndex(
                    Self::turboshaft_MaybeDuplicateWordBinop_WordBinopOp_ref_OpIndex_3e032(
                        this,
                        Operation::Cast_const::<WordBinopOp>(cond),
                        input_idx,
                    ),
                );
            }
            opcode::kShift => {
                *new_cond =
                    V::<WordWithBits<32>>::new_OpIndex(Self::turboshaft_MaybeDuplicateShift_ShiftOp_ref_OpIndex_4e4ad(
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
    pub unsafe fn turboshaft_MaybeSinkComparison_ComparisonOp_ref_OpIndex_76183(
        this: *mut Self,
        comp: *const ComparisonOp,
        input_idx: OpIndex,
    ) -> V<WordWithBits<32>> {
        // Only for the first use of the comparison in the output graph (further
        // uses are handled by MaybeDuplicateComparison). We cannot require the
        // comparison to have a single use in the input graph, since its other
        // uses are often dead (for instance, a Phi that is not emitted).
        let output_idx =
            GraphVisitor::<MaglevAssertTypesReducer_48ed>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_df0b1(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752,
                input_idx,
                -1,
            );
        let output_op = Assembler_GraphVisitor_46d9::Get(Self::Asm::<Assembler_GraphVisitor_46d9>(this), output_idx);
        if !Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ComparisonOp>::turboshaft_opcode_3c93f }>(
            output_op,
        ) || !(*output_op).saturated_use_count.Is(0)
        {
            return V::<WordWithBits<32>>::new();
        }
        // Not if the comparison is in the current block: the InstructionSelector
        // can then combine it with the branch.
        let current_block =
            Assembler_GraphVisitor_46d9::current_block(Self::Asm::<Assembler_GraphVisitor_46d9>(this)) as *const Block;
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
                Assembler_GraphVisitor_46d9::input_graph(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
                ComparisonOp::left::<Any>(comp).base,
            ))
            .saturated_use_count
            .Is(1)
            && (*Graph::Get_const(
                Assembler_GraphVisitor_46d9::input_graph(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
                ComparisonOp::right::<Any>(comp).base,
            ))
            .saturated_use_count
            .Is(1)
        {
            return V::<WordWithBits<32>>::new();
        }
        let _disable_gvn =
            rt::scoped(DisableValueNumbering::new::<Assembler_GraphVisitor_46d9, list1_GraphVisitor_7bc6>(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_a06bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, GraphVisitor::<MaglevAssertTypesReducer_48ed>::turboshaft_MapToNewGraph_T_i32_263_7e5cd::<Any>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752, ComparisonOp::left::<Any>(comp), -1).base, GraphVisitor::<MaglevAssertTypesReducer_48ed>::turboshaft_MapToNewGraph_T_i32_263_7e5cd::<Any>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752, ComparisonOp::right::<Any>(comp), -1).base, (*comp).kind, (*comp).rep)
    }

    #[inline]
    pub unsafe fn turboshaft_MaybeCanDuplicateGenericBinop_OpIndex_OpIndex_OpIndex_d0ef2(
        this: *mut Self,
        input_idx: OpIndex,
        left: OpIndex,
        right: OpIndex,
    ) -> bool {
        if (*Graph::Get_const(
            Assembler_GraphVisitor_46d9::input_graph(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
            left,
        ))
        .saturated_use_count
        .Is(1)
            && (*Graph::Get_const(
                Assembler_GraphVisitor_46d9::input_graph(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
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
        let binop_output_idx =
            GraphVisitor::<MaglevAssertTypesReducer_48ed>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_df0b1(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752,
                input_idx,
                -1,
            );
        if (*Assembler_GraphVisitor_46d9::Get(Self::Asm::<Assembler_GraphVisitor_46d9>(this), binop_output_idx))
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
    pub unsafe fn turboshaft_MaybeDuplicateWordBinop_WordBinopOp_ref_OpIndex_3e032(
        this: *mut Self,
        binop: *const WordBinopOp,
        input_idx: OpIndex,
    ) -> OpIndex {
        if !Self::turboshaft_MaybeCanDuplicateGenericBinop_OpIndex_OpIndex_OpIndex_d0ef2(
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
        let _disable_gvn =
            rt::scoped(DisableValueNumbering::new::<Assembler_GraphVisitor_46d9, list1_GraphVisitor_7bc6>(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_1cffd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, GraphVisitor::<MaglevAssertTypesReducer_48ed>::turboshaft_MapToNewGraph_T_i32_263_7e5cd::<Word>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752, WordBinopOp::left_Word(binop), -1), GraphVisitor::<MaglevAssertTypesReducer_48ed>::turboshaft_MapToNewGraph_T_i32_263_7e5cd::<Word>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752, WordBinopOp::right_Word(binop), -1), (*binop).kind, (*binop).rep).base
    }

    #[inline]
    pub unsafe fn turboshaft_MaybeDuplicateComparison_ComparisonOp_ref_OpIndex_0a8bc(
        this: *mut Self,
        comp: *const ComparisonOp,
        input_idx: OpIndex,
    ) -> V<WordWithBits<32>> {
        if !Self::turboshaft_MaybeCanDuplicateGenericBinop_OpIndex_OpIndex_OpIndex_d0ef2(
            this,
            input_idx,
            ComparisonOp::left::<Any>(comp).base,
            ComparisonOp::right::<Any>(comp).base,
        ) {
            return V::<WordWithBits<32>>::new();
        }
        let _disable_gvn =
            rt::scoped(DisableValueNumbering::new::<Assembler_GraphVisitor_46d9, list1_GraphVisitor_7bc6>(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_a06bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, GraphVisitor::<MaglevAssertTypesReducer_48ed>::turboshaft_MapToNewGraph_T_i32_263_7e5cd::<Any>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752, ComparisonOp::left::<Any>(comp), -1).base, GraphVisitor::<MaglevAssertTypesReducer_48ed>::turboshaft_MapToNewGraph_T_i32_263_7e5cd::<Any>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752, ComparisonOp::right::<Any>(comp), -1).base, (*comp).kind, (*comp).rep)
    }

    #[inline]
    pub unsafe fn turboshaft_MaybeDuplicateShift_ShiftOp_ref_OpIndex_4e4ad(
        this: *mut Self,
        shift: *const ShiftOp,
        input_idx: OpIndex,
    ) -> OpIndex {
        if !Self::turboshaft_MaybeCanDuplicateGenericBinop_OpIndex_OpIndex_OpIndex_d0ef2(
            this,
            input_idx,
            ShiftOp::left::<Word>(shift).base,
            ShiftOp::right(shift).base,
        ) {
            return OpIndex::Invalid();
        }
        let _disable_gvn =
            rt::scoped(DisableValueNumbering::new::<Assembler_GraphVisitor_46d9, list1_GraphVisitor_7bc6>(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_587f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, GraphVisitor::<MaglevAssertTypesReducer_48ed>::turboshaft_MapToNewGraph_T_i32_263_7e5cd::<Word>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752, ShiftOp::left::<Word>(shift), -1), ConstOrV_Word32_u32::new_Word32(GraphVisitor::<MaglevAssertTypesReducer_48ed>::turboshaft_MapToNewGraph_T_i32_263_7e5cd::<WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752, ShiftOp::right(shift), -1)), (*shift).kind, (*shift).rep).base
    }
}

impl<Next: Copy> DuplicationOptimizationReducer<Next> {
    #[inline]
    pub unsafe fn Asm<T: Copy>(this: *mut Self) -> *mut T {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut T
    }
}
