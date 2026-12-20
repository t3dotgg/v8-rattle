// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/duplication-optimization-reducer.h

use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_13d8, AssemblerOpInterface_7df2, Assembler_GraphVisitor_46d9, Assembler_GraphVisitor_81c9,
};
use crate::src::compiler::turboshaft::copying_phase::{GraphVisitor_0735, GraphVisitor_d752};
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{ConstOrV_Word32_u32, OpIndex, V_Any, V_None_, V_Word32};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::{
    InstructionSelectionNormalizationReducer_1369, InstructionSelectionNormalizationReducer_1ec5,
};
use crate::src::compiler::turboshaft::operations::{
    BranchOp, ComparisonOp, Operation, SelectOp, ShiftOp, WordBinopOp, opcode, word_binop_op_kind,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{UniformReducerAdapter_7866, UniformReducerAdapter_7eb0};
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::turboshaft::value_numbering_reducer::DisableValueNumbering;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducer_926a {
    pub base: InstructionSelectionNormalizationReducer_1369,
}

impl DuplicationOptimizationReducer_926a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InstructionSelectionNormalizationReducer_1369::ctor(this as *mut InstructionSelectionNormalizationReducer_1369);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InstructionSelectionNormalizationReducer_1369::dtor(this as *mut InstructionSelectionNormalizationReducer_1369);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducer_4b8e {
    pub base: InstructionSelectionNormalizationReducer_1ec5,
}

impl DuplicationOptimizationReducer_4b8e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InstructionSelectionNormalizationReducer_1ec5::ctor(this as *mut InstructionSelectionNormalizationReducer_1ec5);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InstructionSelectionNormalizationReducer_1ec5::dtor(this as *mut InstructionSelectionNormalizationReducer_1ec5);
    }
}

impl DuplicationOptimizationReducer_926a {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_81c9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_81c9
    }
}

impl DuplicationOptimizationReducer_4b8e {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_46d9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_46d9
    }
}

impl DuplicationOptimizationReducer_926a {
    #[inline]
    pub unsafe fn ReduceInputGraphBranch(this: *mut Self, ig_index: V_None_, branch: *const BranchOp) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let cond: *const Operation = Graph::Get_const(
                Assembler_GraphVisitor_81c9::input_graph(Self::Asm(this)),
                BranchOp::condition(branch).base,
            );
            let mut new_cond = V_Word32::new();
            if !Self::MaybeDuplicateCond(this, cond, BranchOp::condition(branch).base, &raw mut new_cond) {
                break 'no_change;
            }
            AssemblerOpInterface_13d8::Branch_V_Word32(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_0735
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                new_cond,
                GraphVisitor_0735::MapToNewGraph(
                    &raw const (*Self::Asm(this)).base_GraphVisitor_0735,
                    (*branch).if_true,
                ),
                GraphVisitor_0735::MapToNewGraph(
                    &raw const (*Self::Asm(this)).base_GraphVisitor_0735,
                    (*branch).if_false,
                ),
                (*branch).hint,
            );
            return V_None_::Invalid();
        }
        V_None_::new_OpIndex(UniformReducerAdapter_7866::ReduceInputGraphBranch(
            this as *mut UniformReducerAdapter_7866,
            ig_index.base,
            branch,
        ))
    }
}

impl DuplicationOptimizationReducer_4b8e {
    #[inline]
    pub unsafe fn ReduceInputGraphBranch(this: *mut Self, ig_index: V_None_, branch: *const BranchOp) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let cond: *const Operation = Graph::Get_const(
                Assembler_GraphVisitor_46d9::input_graph(Self::Asm(this)),
                BranchOp::condition(branch).base,
            );
            let mut new_cond = V_Word32::new();
            if !Self::MaybeDuplicateCond(this, cond, BranchOp::condition(branch).base, &raw mut new_cond) {
                break 'no_change;
            }
            AssemblerOpInterface_7df2::Branch_V_Word32(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_d752
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                new_cond,
                GraphVisitor_d752::MapToNewGraph(
                    &raw const (*Self::Asm(this)).base_GraphVisitor_d752,
                    (*branch).if_true,
                ),
                GraphVisitor_d752::MapToNewGraph(
                    &raw const (*Self::Asm(this)).base_GraphVisitor_d752,
                    (*branch).if_false,
                ),
                (*branch).hint,
            );
            return V_None_::Invalid();
        }
        V_None_::new_OpIndex(UniformReducerAdapter_7eb0::ReduceInputGraphBranch(
            this as *mut UniformReducerAdapter_7eb0,
            ig_index.base,
            branch,
        ))
    }
}

impl DuplicationOptimizationReducer_926a {
    #[inline]
    pub unsafe fn ReduceInputGraphSelect(this: *mut Self, ig_index: V_Any, select: *const SelectOp) -> V_Any {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let cond: *const Operation = Graph::Get_const(
                Assembler_GraphVisitor_81c9::input_graph(Self::Asm(this)),
                SelectOp::cond(select).base,
            );
            let mut new_cond = V_Word32::new();
            if !Self::MaybeDuplicateCond(this, cond, SelectOp::cond(select).base, &raw mut new_cond) {
                break 'no_change;
            }
            return AssemblerOpInterface_13d8::Select_Any_Any(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_0735
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(new_cond),
                GraphVisitor_0735::MapToNewGraph_0_Any(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_0735,
                    SelectOp::vtrue(select),
                    -1,
                ),
                GraphVisitor_0735::MapToNewGraph_0_Any(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_0735,
                    SelectOp::vfalse(select),
                    -1,
                ),
                (*select).rep,
                (*select).hint,
                (*select).implem,
            );
        }
        V_Any::new_OpIndex(UniformReducerAdapter_7866::ReduceInputGraphSelect(
            this as *mut UniformReducerAdapter_7866,
            ig_index.base,
            select,
        ))
    }
}

impl DuplicationOptimizationReducer_4b8e {
    #[inline]
    pub unsafe fn ReduceInputGraphSelect(this: *mut Self, ig_index: V_Any, select: *const SelectOp) -> V_Any {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let cond: *const Operation = Graph::Get_const(
                Assembler_GraphVisitor_46d9::input_graph(Self::Asm(this)),
                SelectOp::cond(select).base,
            );
            let mut new_cond = V_Word32::new();
            if !Self::MaybeDuplicateCond(this, cond, SelectOp::cond(select).base, &raw mut new_cond) {
                break 'no_change;
            }
            return AssemblerOpInterface_7df2::Select_Any_Any(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_d752
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(new_cond),
                GraphVisitor_d752::MapToNewGraph_0_Any(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_d752,
                    SelectOp::vtrue(select),
                    -1,
                ),
                GraphVisitor_d752::MapToNewGraph_0_Any(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_d752,
                    SelectOp::vfalse(select),
                    -1,
                ),
                (*select).rep,
                (*select).hint,
                (*select).implem,
            );
        }
        V_Any::new_OpIndex(UniformReducerAdapter_7eb0::ReduceInputGraphSelect(
            this as *mut UniformReducerAdapter_7eb0,
            ig_index.base,
            select,
        ))
    }
}

impl DuplicationOptimizationReducer_926a {
    #[inline]
    pub unsafe fn MaybeDuplicateCond(
        this: *mut Self,
        cond: *const Operation,
        input_idx: OpIndex,
        new_cond: *mut V_Word32,
    ) -> bool {
        let comp = Operation::TryCast_ComparisonOp(cond);
        if !comp.is_null() {
            *new_cond = Self::MaybeSinkComparison(this, comp, input_idx);
            if (*new_cond).base.valid() {
                return true;
            }
        }
        if (*cond).saturated_use_count.Is(1) {
            return false;
        }
        match (*cond).opcode {
            opcode::kComparison => {
                *new_cond = Self::MaybeDuplicateComparison(this, Operation::Cast_ComparisonOp_const(cond), input_idx);
            }
            opcode::kWordBinop => {
                *new_cond = V_Word32::new_OpIndex(Self::MaybeDuplicateWordBinop(
                    this,
                    Operation::Cast_WordBinopOp_const(cond),
                    input_idx,
                ));
            }
            opcode::kShift => {
                *new_cond = V_Word32::new_OpIndex(Self::MaybeDuplicateShift(
                    this,
                    Operation::Cast_ShiftOp_const(cond),
                    input_idx,
                ));
            }
            _ => return false,
        }
        (*new_cond).base.valid()
    }
}

impl DuplicationOptimizationReducer_4b8e {
    #[inline]
    pub unsafe fn MaybeDuplicateCond(
        this: *mut Self,
        cond: *const Operation,
        input_idx: OpIndex,
        new_cond: *mut V_Word32,
    ) -> bool {
        let comp = Operation::TryCast_ComparisonOp(cond);
        if !comp.is_null() {
            *new_cond = Self::MaybeSinkComparison(this, comp, input_idx);
            if (*new_cond).base.valid() {
                return true;
            }
        }
        if (*cond).saturated_use_count.Is(1) {
            return false;
        }
        match (*cond).opcode {
            opcode::kComparison => {
                *new_cond = Self::MaybeDuplicateComparison(this, Operation::Cast_ComparisonOp_const(cond), input_idx);
            }
            opcode::kWordBinop => {
                *new_cond = V_Word32::new_OpIndex(Self::MaybeDuplicateWordBinop(
                    this,
                    Operation::Cast_WordBinopOp_const(cond),
                    input_idx,
                ));
            }
            opcode::kShift => {
                *new_cond = V_Word32::new_OpIndex(Self::MaybeDuplicateShift(
                    this,
                    Operation::Cast_ShiftOp_const(cond),
                    input_idx,
                ));
            }
            _ => return false,
        }
        (*new_cond).base.valid()
    }
}

impl DuplicationOptimizationReducer_926a {
    #[inline]
    pub unsafe fn MaybeSinkComparison(this: *mut Self, comp: *const ComparisonOp, input_idx: OpIndex) -> V_Word32 {
        // Only for the first use of the comparison in the output graph (further
        // uses are handled by MaybeDuplicateComparison). We cannot require the
        // comparison to have a single use in the input graph, since its other
        // uses are often dead (for instance, a Phi that is not emitted).
        let output_idx =
            GraphVisitor_0735::MapToNewGraph_0(&raw mut (*Self::Asm(this)).base_GraphVisitor_0735, input_idx, -1);
        let output_op: *const Operation = Assembler_GraphVisitor_81c9::Get(Self::Asm(this), output_idx);
        if !Operation::Is_ComparisonOp(output_op) || !(*output_op).saturated_use_count.Is(0) {
            return V_Word32::new();
        }
        // Not if the comparison is in the current block: the InstructionSelector
        // can then combine it with the branch.
        let current_block = Assembler_GraphVisitor_81c9::current_block(Self::Asm(this)) as *const Block;
        if output_idx.id() >= Block::begin(current_block).id() {
            return V_Word32::new();
        }
        // Not into a loop header, where the comparison would be recomputed at each
        // iteration. (At this point, a loop header only has its forward
        // predecessor: its back edge is added later.)
        if Block::IsLoop(current_block) {
            return V_Word32::new();
        }
        // If the comparison is in the single predecessor of the current block, the
        // live ranges of its inputs are barely extended. Otherwise, as for
        // duplication (see MaybeCanDuplicateGenericBinop), not if both inputs are
        // only used by the comparison: this would keep 2 values alive instead of
        // 1, possibly across a loop.
        let predecessor = Block::LastPredecessor(current_block) as *const Block;
        let in_predecessor: bool = !predecessor.is_null()
            && Block::NeighboringPredecessor(predecessor).is_null()
            && Block::Contains(predecessor, output_idx);
        if !in_predecessor
            && (*Graph::Get_const(
                Assembler_GraphVisitor_81c9::input_graph(Self::Asm(this)),
                ComparisonOp::left_Any(comp).base,
            ))
            .saturated_use_count
            .Is(1)
            && (*Graph::Get_const(
                Assembler_GraphVisitor_81c9::input_graph(Self::Asm(this)),
                ComparisonOp::right_Any(comp).base,
            ))
            .saturated_use_count
            .Is(1)
        {
            return V_Word32::new();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::new_c472(this));
        AssemblerOpInterface_13d8::Comparison(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_0735
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            GraphVisitor_0735::MapToNewGraph_0_Any(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_0735,
                ComparisonOp::left_Any(comp),
                -1,
            )
            .base,
            GraphVisitor_0735::MapToNewGraph_0_Any(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_0735,
                ComparisonOp::right_Any(comp),
                -1,
            )
            .base,
            (*comp).kind,
            (*comp).rep,
        )
    }
}

impl DuplicationOptimizationReducer_4b8e {
    #[inline]
    pub unsafe fn MaybeSinkComparison(this: *mut Self, comp: *const ComparisonOp, input_idx: OpIndex) -> V_Word32 {
        // Only for the first use of the comparison in the output graph (further
        // uses are handled by MaybeDuplicateComparison). We cannot require the
        // comparison to have a single use in the input graph, since its other
        // uses are often dead (for instance, a Phi that is not emitted).
        let output_idx =
            GraphVisitor_d752::MapToNewGraph_0(&raw mut (*Self::Asm(this)).base_GraphVisitor_d752, input_idx, -1);
        let output_op: *const Operation = Assembler_GraphVisitor_46d9::Get(Self::Asm(this), output_idx);
        if !Operation::Is_ComparisonOp(output_op) || !(*output_op).saturated_use_count.Is(0) {
            return V_Word32::new();
        }
        // Not if the comparison is in the current block: the InstructionSelector
        // can then combine it with the branch.
        let current_block = Assembler_GraphVisitor_46d9::current_block(Self::Asm(this)) as *const Block;
        if output_idx.id() >= Block::begin(current_block).id() {
            return V_Word32::new();
        }
        // Not into a loop header, where the comparison would be recomputed at each
        // iteration. (At this point, a loop header only has its forward
        // predecessor: its back edge is added later.)
        if Block::IsLoop(current_block) {
            return V_Word32::new();
        }
        // If the comparison is in the single predecessor of the current block, the
        // live ranges of its inputs are barely extended. Otherwise, as for
        // duplication (see MaybeCanDuplicateGenericBinop), not if both inputs are
        // only used by the comparison: this would keep 2 values alive instead of
        // 1, possibly across a loop.
        let predecessor = Block::LastPredecessor(current_block) as *const Block;
        let in_predecessor: bool = !predecessor.is_null()
            && Block::NeighboringPredecessor(predecessor).is_null()
            && Block::Contains(predecessor, output_idx);
        if !in_predecessor
            && (*Graph::Get_const(
                Assembler_GraphVisitor_46d9::input_graph(Self::Asm(this)),
                ComparisonOp::left_Any(comp).base,
            ))
            .saturated_use_count
            .Is(1)
            && (*Graph::Get_const(
                Assembler_GraphVisitor_46d9::input_graph(Self::Asm(this)),
                ComparisonOp::right_Any(comp).base,
            ))
            .saturated_use_count
            .Is(1)
        {
            return V_Word32::new();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::new_098d(this));
        AssemblerOpInterface_7df2::Comparison(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_d752
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            GraphVisitor_d752::MapToNewGraph_0_Any(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_d752,
                ComparisonOp::left_Any(comp),
                -1,
            )
            .base,
            GraphVisitor_d752::MapToNewGraph_0_Any(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_d752,
                ComparisonOp::right_Any(comp),
                -1,
            )
            .base,
            (*comp).kind,
            (*comp).rep,
        )
    }
}

impl DuplicationOptimizationReducer_926a {
    #[inline]
    pub unsafe fn MaybeCanDuplicateGenericBinop(
        this: *mut Self,
        input_idx: OpIndex,
        left: OpIndex,
        right: OpIndex,
    ) -> bool {
        if (*Graph::Get_const(Assembler_GraphVisitor_81c9::input_graph(Self::Asm(this)), left))
            .saturated_use_count
            .Is(1)
            && (*Graph::Get_const(Assembler_GraphVisitor_81c9::input_graph(Self::Asm(this)), right))
                .saturated_use_count
                .Is(1)
        {
            // We don't duplicate binops when all of their inputs are used a single
            // time (this would increase register pressure by keeping 2 values alive
            // instead of 1).
            return false;
        }
        let binop_output_idx =
            GraphVisitor_0735::MapToNewGraph_0(&raw mut (*Self::Asm(this)).base_GraphVisitor_0735, input_idx, -1);
        if (*Assembler_GraphVisitor_81c9::Get(Self::Asm(this), binop_output_idx)).saturated_use_count.Is(0) {
            // This is the 1st use of {binop} in the output graph, so there is no need
            // to duplicate it just yet.
            return false;
        }
        true
    }
}

impl DuplicationOptimizationReducer_4b8e {
    #[inline]
    pub unsafe fn MaybeCanDuplicateGenericBinop(
        this: *mut Self,
        input_idx: OpIndex,
        left: OpIndex,
        right: OpIndex,
    ) -> bool {
        if (*Graph::Get_const(Assembler_GraphVisitor_46d9::input_graph(Self::Asm(this)), left))
            .saturated_use_count
            .Is(1)
            && (*Graph::Get_const(Assembler_GraphVisitor_46d9::input_graph(Self::Asm(this)), right))
                .saturated_use_count
                .Is(1)
        {
            // We don't duplicate binops when all of their inputs are used a single
            // time (this would increase register pressure by keeping 2 values alive
            // instead of 1).
            return false;
        }
        let binop_output_idx =
            GraphVisitor_d752::MapToNewGraph_0(&raw mut (*Self::Asm(this)).base_GraphVisitor_d752, input_idx, -1);
        if (*Assembler_GraphVisitor_46d9::Get(Self::Asm(this), binop_output_idx)).saturated_use_count.Is(0) {
            // This is the 1st use of {binop} in the output graph, so there is no need
            // to duplicate it just yet.
            return false;
        }
        true
    }
}

impl DuplicationOptimizationReducer_926a {
    #[inline]
    pub unsafe fn MaybeDuplicateWordBinop(this: *mut Self, binop: *const WordBinopOp, input_idx: OpIndex) -> OpIndex {
        if !Self::MaybeCanDuplicateGenericBinop(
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
        let _disable_gvn = rt::scoped(DisableValueNumbering::new_c472(this));
        AssemblerOpInterface_13d8::WordBinop(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_0735
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            GraphVisitor_0735::MapToNewGraph_0_Word(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_0735,
                WordBinopOp::left_Word(binop),
                -1,
            ),
            GraphVisitor_0735::MapToNewGraph_0_Word(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_0735,
                WordBinopOp::right_Word(binop),
                -1,
            ),
            (*binop).kind,
            (*binop).rep,
        )
        .base
    }
}

impl DuplicationOptimizationReducer_4b8e {
    #[inline]
    pub unsafe fn MaybeDuplicateWordBinop(this: *mut Self, binop: *const WordBinopOp, input_idx: OpIndex) -> OpIndex {
        if !Self::MaybeCanDuplicateGenericBinop(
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
        let _disable_gvn = rt::scoped(DisableValueNumbering::new_098d(this));
        AssemblerOpInterface_7df2::WordBinop(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_d752
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            GraphVisitor_d752::MapToNewGraph_0_Word(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_d752,
                WordBinopOp::left_Word(binop),
                -1,
            ),
            GraphVisitor_d752::MapToNewGraph_0_Word(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_d752,
                WordBinopOp::right_Word(binop),
                -1,
            ),
            (*binop).kind,
            (*binop).rep,
        )
        .base
    }
}

impl DuplicationOptimizationReducer_926a {
    #[inline]
    pub unsafe fn MaybeDuplicateComparison(this: *mut Self, comp: *const ComparisonOp, input_idx: OpIndex) -> V_Word32 {
        if !Self::MaybeCanDuplicateGenericBinop(
            this,
            input_idx,
            ComparisonOp::left_Any(comp).base,
            ComparisonOp::right_Any(comp).base,
        ) {
            return V_Word32::new();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::new_c472(this));
        AssemblerOpInterface_13d8::Comparison(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_0735
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            GraphVisitor_0735::MapToNewGraph_0_Any(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_0735,
                ComparisonOp::left_Any(comp),
                -1,
            )
            .base,
            GraphVisitor_0735::MapToNewGraph_0_Any(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_0735,
                ComparisonOp::right_Any(comp),
                -1,
            )
            .base,
            (*comp).kind,
            (*comp).rep,
        )
    }
}

impl DuplicationOptimizationReducer_4b8e {
    #[inline]
    pub unsafe fn MaybeDuplicateComparison(this: *mut Self, comp: *const ComparisonOp, input_idx: OpIndex) -> V_Word32 {
        if !Self::MaybeCanDuplicateGenericBinop(
            this,
            input_idx,
            ComparisonOp::left_Any(comp).base,
            ComparisonOp::right_Any(comp).base,
        ) {
            return V_Word32::new();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::new_098d(this));
        AssemblerOpInterface_7df2::Comparison(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_d752
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            GraphVisitor_d752::MapToNewGraph_0_Any(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_d752,
                ComparisonOp::left_Any(comp),
                -1,
            )
            .base,
            GraphVisitor_d752::MapToNewGraph_0_Any(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_d752,
                ComparisonOp::right_Any(comp),
                -1,
            )
            .base,
            (*comp).kind,
            (*comp).rep,
        )
    }
}

impl DuplicationOptimizationReducer_926a {
    #[inline]
    pub unsafe fn MaybeDuplicateShift(this: *mut Self, shift: *const ShiftOp, input_idx: OpIndex) -> OpIndex {
        if !Self::MaybeCanDuplicateGenericBinop(
            this,
            input_idx,
            ShiftOp::left_Word(shift).base,
            ShiftOp::right(shift).base,
        ) {
            return OpIndex::Invalid();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::new_c472(this));
        AssemblerOpInterface_13d8::Shift(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_0735
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            GraphVisitor_0735::MapToNewGraph_0_Word(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_0735,
                ShiftOp::left_Word(shift),
                -1,
            ),
            ConstOrV_Word32_u32::new_Word32(GraphVisitor_0735::MapToNewGraph_0_Word32(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_0735,
                ShiftOp::right(shift),
                -1,
            )),
            (*shift).kind,
            (*shift).rep,
        )
        .base
    }
}

impl DuplicationOptimizationReducer_4b8e {
    #[inline]
    pub unsafe fn MaybeDuplicateShift(this: *mut Self, shift: *const ShiftOp, input_idx: OpIndex) -> OpIndex {
        if !Self::MaybeCanDuplicateGenericBinop(
            this,
            input_idx,
            ShiftOp::left_Word(shift).base,
            ShiftOp::right(shift).base,
        ) {
            return OpIndex::Invalid();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::new_098d(this));
        AssemblerOpInterface_7df2::Shift(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_d752
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            GraphVisitor_d752::MapToNewGraph_0_Word(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_d752,
                ShiftOp::left_Word(shift),
                -1,
            ),
            ConstOrV_Word32_u32::new_Word32(GraphVisitor_d752::MapToNewGraph_0_Word32(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_d752,
                ShiftOp::right(shift),
                -1,
            )),
            (*shift).kind,
            (*shift).rep,
        )
        .base
    }
}
